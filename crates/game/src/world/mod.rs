//! Draws the world into a texture: the ground, the shadows, what stands on it, the clouds and the light.

pub mod atlas;
pub mod camera;
mod disasters;
pub mod looks;
mod objects;

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use crate::view::{CHUNK, View};
use atlas::Atlas;
pub use camera::Camera;
pub use objects::{Brush, Effect, EffectKind, Overlay};

const SCENE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const OUT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const MASK: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
/// Side of the squares in which territory is shown, in tiles.
const BLOCK: usize = 6;

/// One rectangle for the card.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Instance {
    pub pos: [f32; 2],
    pub size: [f32; 2],
    pub uv: [f32; 4],
    pub colour: [u8; 4],
    pub kind: u32,
    pub param: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    cam: [f32; 2],
    size: [f32; 2],
    world: [f32; 2],
    scale: f32,
    time: f32,
    season: [f32; 4],
    snow: f32,
    realms: f32,
    /// Squares of the pixel art grid in a tile.
    grid: f32,
    quality: f32,
    wind: [f32; 2],
    shake: [f32; 2],
    sun: [f32; 4],
}

/// The size of the window: everything that is remade when it changes.
struct Screen {
    size: [u32; 2],
    scene: wgpu::TextureView,
    mask: wgpu::TextureView,
    small: [wgpu::TextureView; 2],
    out: wgpu::Texture,
    ground: Option<wgpu::BindGroup>,
    post: [wgpu::BindGroup; 4],
}

/// The world on the card: remade when another world opens.
struct Land {
    world: u64,
    base: wgpu::Texture,
    extra: wgpu::Texture,
    relief: wgpu::Texture,
    owner: wgpu::Texture,
    colours: wgpu::Buffer,
    counted: u64,
}

struct Pipes {
    ground: wgpu::RenderPipeline,
    sprites: wgpu::RenderPipeline,
    shadows: wgpu::RenderPipeline,
    bright: wgpu::RenderPipeline,
    blur: [wgpu::RenderPipeline; 2],
    finish: wgpu::RenderPipeline,
}

/// What the player chose about how the world is drawn.
#[derive(Clone, Copy)]
pub struct Options {
    pub realms: bool,
    /// Shadows cast by mountains and by everything that stands.
    pub shadows: bool,
    pub bloom: bool,
    pub clouds: bool,
    /// Colour of the light over everything, and how dark the night is, 0 to 1.
    pub sun: [f32; 4],
}

impl Default for Options {
    fn default() -> Self {
        Self { realms: true, shadows: true, bloom: true, clouds: true, sun: [1.0, 1.0, 1.0, 0.0] }
    }
}

pub struct Painter {
    pipes: Pipes,
    pub atlas: Atlas,
    globals: wgpu::Buffer,
    looks: wgpu::Buffer,
    noise: wgpu::TextureView,
    wrap: wgpu::Sampler,
    edge: wgpu::Sampler,
    instances: wgpu::Buffer,
    sprite_group: wgpu::BindGroup,
    shadow_group: wgpu::BindGroup,
    screen: Option<Screen>,
    land: Option<Land>,
    list: Vec<Instance>,
    builder: objects::Builder,
    time: f32,
    /// The snow line on the screen: it follows the one of the world without its steps.
    snow: f32,
    /// How many things were drawn in the last frame.
    pub drawn: usize,
}

fn texture(device: &wgpu::Device, size: [u32; 2], format: wgpu::TextureFormat, extra: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("world"),
        size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | extra,
        view_formats: &[],
    })
}

fn view(t: &wgpu::Texture) -> wgpu::TextureView {
    t.create_view(&Default::default())
}

impl Painter {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let atlas = Atlas::new(device);
        let pipes = pipes(device);
        let levels = looks::noise();
        let noise = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("noise"),
            size: wgpu::Extent3d { width: looks::NOISE as u32, height: looks::NOISE as u32, depth_or_array_layers: 1 },
            mip_level_count: levels.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (m, data) in levels.iter().enumerate() {
            let side = looks::NOISE as u32 >> m;
            write(queue, &noise, m as u32, [0, 0], [side, side], 4, bytemuck::cast_slice(data));
        }
        let noise = view(&noise);
        let sampler = |address, mip| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                address_mode_u: address,
                address_mode_v: address,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: mip,
                ..Default::default()
            })
        };
        let wrap = sampler(wgpu::AddressMode::Repeat, wgpu::MipmapFilterMode::Linear);
        let edge = sampler(wgpu::AddressMode::ClampToEdge, wgpu::MipmapFilterMode::Linear);
        let globals = device.create_buffer(&wgpu::BufferDescriptor { label: Some("globals"), size: size_of::<Globals>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let looks = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("looks"), contents: bytemuck::cast_slice(&looks::looks()), usage: wgpu::BufferUsages::STORAGE });
        let sheet = view(&atlas.texture);
        let group = |pipe: &wgpu::RenderPipeline| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("sprites"),
                layout: &pipe.get_bind_group_layout(0),
                entries: &[
                    bind(0, globals.as_entire_binding()),
                    bind(1, wgpu::BindingResource::TextureView(&sheet)),
                    bind(2, wgpu::BindingResource::TextureView(&noise)),
                    bind(3, wgpu::BindingResource::Sampler(&edge)),
                    bind(4, wgpu::BindingResource::Sampler(&wrap)),
                ],
            })
        };
        let (sprite_group, shadow_group) = (group(&pipes.sprites), group(&pipes.shadows));
        let instances = instance_buffer(device, 4096);
        Self { pipes, atlas, globals, looks, noise, wrap, edge, instances, sprite_group, shadow_group, screen: None, land: None, list: Vec::new(), builder: Default::default(), time: 0.0, snow: -1.0, drawn: 0 }
    }

    /// The picture of the last frame, for the interface to show.
    pub fn picture(&self) -> Option<&wgpu::Texture> {
        self.screen.as_ref().map(|s| &s.out)
    }

    /// Draws one frame. `blend` goes from 0 to 1 between two steps of the simulation. Returns true when the
    /// picture is a new texture.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, world: &mut View, cam: &Camera, options: &Options, overlay: &Overlay, blend: f32, dt: f32) -> bool {
        self.time = (self.time + dt) % 7200.0;
        let size = [cam.screen[0] as u32, cam.screen[1] as u32].map(|v| v.max(8));
        let fresh = self.screen.as_ref().is_none_or(|s| s.size != size);
        if fresh {
            self.screen = Some(self.make_screen(device, size));
        }
        let new_land = self.land.as_ref().is_none_or(|l| l.world != world.world || l.base.width() as usize != world.width || l.base.height() as usize != world.height);
        if new_land {
            self.land = Some(make_land(device, world));
            world.dirty.fill(true);
        }
        self.snow = if new_land || self.snow < 0.0 { world.snow_line } else { self.snow + (world.snow_line - self.snow) * (1.0 - (-dt * 1.6).exp()) };
        self.upload(queue, world);
        if fresh || new_land {
            self.bind_ground(device);
        }

        self.list.clear();
        self.builder.build(&mut self.list, &mut self.atlas, queue, world, cam, options, overlay, blend, self.time);
        self.drawn = self.list.len();
        if self.instances.size() < (self.list.len() * size_of::<Instance>()) as u64 {
            self.instances = instance_buffer(device, self.list.len().next_power_of_two());
        }
        queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&self.list));
        queue.write_buffer(
            &self.globals,
            0,
            bytemuck::bytes_of(&Globals {
                cam: [cam.x, cam.y],
                size: size.map(|v| v as f32),
                world: [world.width as f32, world.height as f32],
                scale: cam.scale,
                time: self.time,
                season: world.season(),
                snow: self.snow,
                realms: if options.realms { 1.0 } else { 0.0 },
                grid: grid(cam.scale),
                quality: if options.shadows { 1.0 } else { 0.0 },
                wind: world.wind,
                shake: overlay.shake,
                sun: options.sun,
            }),
        );

        let screen = self.screen.as_ref().expect("made above");
        let mut e = device.create_command_encoder(&Default::default());
        let count = self.list.len() as u32;
        {
            let mut pass = begin(&mut e, &screen.mask, Some(wgpu::Color::TRANSPARENT));
            if options.shadows {
                pass.set_pipeline(&self.pipes.shadows);
                pass.set_bind_group(0, &self.shadow_group, &[]);
                pass.set_vertex_buffer(0, self.instances.slice(..));
                pass.draw(0..4, 0..count);
            }
        }
        {
            let mut pass = begin(&mut e, &screen.scene, Some(wgpu::Color::BLACK));
            pass.set_pipeline(&self.pipes.ground);
            pass.set_bind_group(0, screen.ground.as_ref(), &[]);
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&self.pipes.sprites);
            pass.set_bind_group(0, &self.sprite_group, &[]);
            pass.set_vertex_buffer(0, self.instances.slice(..));
            pass.draw(0..4, 0..count);
        }
        for (target, pipe, group) in [(&screen.small[0], &self.pipes.bright, &screen.post[0]), (&screen.small[1], &self.pipes.blur[0], &screen.post[1]), (&screen.small[0], &self.pipes.blur[1], &screen.post[2])] {
            let mut pass = begin(&mut e, target, Some(wgpu::Color::BLACK));
            if options.bloom {
                pass.set_pipeline(pipe);
                pass.set_bind_group(0, group, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        {
            let out = view(&screen.out);
            let mut pass = begin(&mut e, &out, None);
            pass.set_pipeline(&self.pipes.finish);
            pass.set_bind_group(0, &screen.post[3], &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit([e.finish()]);
        fresh
    }

    fn make_screen(&self, device: &wgpu::Device, size: [u32; 2]) -> Screen {
        let target = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let quarter = size.map(|v| v.div_ceil(4));
        let scene = view(&texture(device, size, SCENE, target));
        let mask = view(&texture(device, size, MASK, target));
        let small = [0, 1].map(|_| view(&texture(device, quarter, SCENE, target)));
        let out = texture(device, size, OUT, target | wgpu::TextureUsages::COPY_SRC);
        let one = |pipe: &wgpu::RenderPipeline, t: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("post"),
                layout: &pipe.get_bind_group_layout(0),
                entries: &[bind(0, wgpu::BindingResource::TextureView(t)), bind(2, wgpu::BindingResource::Sampler(&self.edge))],
            })
        };
        let last = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("post"),
            layout: &self.pipes.finish.get_bind_group_layout(0),
            entries: &[
                bind(0, wgpu::BindingResource::TextureView(&scene)),
                bind(1, wgpu::BindingResource::TextureView(&small[0])),
                bind(2, wgpu::BindingResource::Sampler(&self.edge)),
            ],
        });
        let post = [one(&self.pipes.bright, &scene), one(&self.pipes.blur[0], &small[0]), one(&self.pipes.blur[1], &small[1]), last];
        Screen { size, scene, mask, small, out, ground: None, post }
    }

    fn bind_ground(&mut self, device: &wgpu::Device) {
        let (Some(screen), Some(land)) = (&mut self.screen, &self.land) else { return };
        let (base, extra, relief, owner) = (view(&land.base), view(&land.extra), view(&land.relief), view(&land.owner));
        let t = wgpu::BindingResource::TextureView;
        screen.ground = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ground"),
            layout: &self.pipes.ground.get_bind_group_layout(0),
            entries: &[
                bind(0, self.globals.as_entire_binding()),
                bind(1, t(&base)),
                bind(2, t(&extra)),
                bind(3, t(&relief)),
                bind(4, t(&owner)),
                bind(5, t(&self.noise)),
                bind(6, wgpu::BindingResource::Sampler(&self.wrap)),
                bind(7, wgpu::BindingResource::Sampler(&self.edge)),
                bind(8, self.looks.as_entire_binding()),
                bind(9, land.colours.as_entire_binding()),
                bind(10, t(&screen.mask)),
            ],
        }));
    }

    /// Sends the chunks that changed.
    fn upload(&mut self, queue: &wgpu::Queue, world: &mut View) {
        let Some(land) = &mut self.land else { return };
        let (cw, ch) = world.chunks();
        let all = world.dirty.iter().filter(|d| **d).count() * 3 > world.dirty.len();
        let rects: Vec<[usize; 4]> = if all {
            vec![[0, 0, world.width, world.height]]
        } else {
            // chunks side by side go together
            let mut out = Vec::new();
            for cy in 0..ch {
                let mut cx = 0;
                while cx < cw {
                    if !world.dirty[cy * cw + cx] {
                        cx += 1;
                        continue;
                    }
                    let from = cx;
                    while cx < cw && world.dirty[cy * cw + cx] {
                        cx += 1;
                    }
                    out.push([from * CHUNK, cy * CHUNK, (cx * CHUNK).min(world.width), ((cy + 1) * CHUNK).min(world.height)]);
                }
            }
            out
        };
        for [x0, y0, x1, y1] in rects {
            let (w, h) = (x1 - x0, y1 - y0);
            let cut = |v: &[[u8; 4]]| -> Vec<u8> { (y0..y1).flat_map(|y| bytemuck::cast_slice(&v[y * world.width + x0..y * world.width + x1]).to_vec()).collect() };
            let (at, size) = ([x0 as u32, y0 as u32], [w as u32, h as u32]);
            write(queue, &land.base, 0, at, size, 4, &cut(&world.base));
            write(queue, &land.extra, 0, at, size, 4, &cut(&world.extra));
            // the smooth height also changes a little beyond the edge
            let (rx0, ry0) = (x0.saturating_sub(2), y0.saturating_sub(2));
            let (rx1, ry1) = ((x1 + 2).min(world.width), (y1 + 2).min(world.height));
            let relief = smooth_height(world, [rx0, ry0, rx1, ry1]);
            write(queue, &land.relief, 0, [rx0 as u32, ry0 as u32], [(rx1 - rx0) as u32, (ry1 - ry0) as u32], 2, bytemuck::cast_slice(&relief));
        }
        world.dirty.fill(false);
        self.builder.world_changed(all);

        if land.counted == 0 || world.tick < land.counted || world.tick - land.counted >= 200 || all {
            land.counted = world.tick.max(1);
            let blocks = count_blocks(world);
            write(queue, &land.owner, 0, [0, 0], [land.owner.width(), land.owner.height()], 2, bytemuck::cast_slice(&blocks));
        }
        let mut colours: Vec<[f32; 4]> = world.realms.iter().map(|c| { let [r, g, b] = looks::linear(u32::from_be_bytes([0, c[0], c[1], c[2]])); [r, g, b, 1.0] }).collect();
        colours.resize(MAX_REALMS, [1.0; 4]);
        queue.write_buffer(&land.colours, 0, bytemuck::cast_slice(&colours));
    }
}

/// 16 to a tile, as the pictures. From far, fewer, so that a square is never smaller than a pixel of the screen.
fn grid(scale: f32) -> f32 {
    [20.0, 10.0, 5.0, 2.0].into_iter().find(|g| *g <= scale * 1.01).unwrap_or(1.0)
}

const MAX_REALMS: usize = 1024;

fn make_land(device: &wgpu::Device, world: &View) -> Land {
    let copy = wgpu::TextureUsages::COPY_DST;
    let size = [world.width as u32, world.height as u32];
    Land {
        world: world.world,
        base: texture(device, size, wgpu::TextureFormat::Rgba8Uint, copy),
        extra: texture(device, size, wgpu::TextureFormat::Rgba8Uint, copy),
        relief: texture(device, size, wgpu::TextureFormat::R16Float, copy),
        owner: texture(device, [world.width.div_ceil(BLOCK) as u32, world.height.div_ceil(BLOCK) as u32], wgpu::TextureFormat::R16Uint, copy),
        colours: device.create_buffer(&wgpu::BufferDescriptor { label: Some("realms"), size: (MAX_REALMS * 16) as u64, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }),
        counted: 0,
    }
}

/// The height without the steps of the tiles: the mean of 25 around, nearer ones counting more.
fn smooth_height(world: &View, [x0, y0, x1, y1]: [usize; 4]) -> Vec<half::f16> {
    const W: [f32; 5] = [1.0, 4.0, 6.0, 4.0, 1.0];
    let (w, h) = (world.width as i32, world.height as i32);
    // across, then down
    let (ys0, ys1) = (y0 as i32 - 2, y1 as i32 + 2);
    let across: Vec<f32> = (ys0..ys1)
        .flat_map(|y| {
            let row = &world.base[(y.clamp(0, h - 1) * w) as usize..][..w as usize];
            (x0 as i32..x1 as i32).map(move |x| (0..5).map(|k| W[k as usize] * row[(x + k - 2).clamp(0, w - 1) as usize][0] as f32).sum::<f32>() / 16.0)
        })
        .collect();
    let n = x1 - x0;
    (0..(y1 - y0) * n)
        .map(|i| {
            let (x, y) = (i % n, i / n);
            half::f16::from_f32((0..5).map(|k| W[k] * across[(y + k) * n + x]).sum::<f32>() / 16.0)
        })
        .collect()
}

/// The realm with most tiles in each block, plus one. Fewer than an eighth of the tiles do not count.
fn count_blocks(world: &View) -> Vec<u16> {
    let (bw, bh) = (world.width.div_ceil(BLOCK), world.height.div_ceil(BLOCK));
    let mut out = vec![0u16; bw * bh];
    let mut votes: Vec<(i16, u32)> = Vec::new();
    for by in 0..bh {
        for bx in 0..bw {
            votes.clear();
            for y in by * BLOCK..((by + 1) * BLOCK).min(world.height) {
                for x in bx * BLOCK..((bx + 1) * BLOCK).min(world.width) {
                    let r = world.territory[y * world.width + x];
                    if r < 0 {
                        continue;
                    }
                    match votes.iter_mut().find(|v| v.0 == r) {
                        Some(v) => v.1 += 1,
                        None => votes.push((r, 1)),
                    }
                }
            }
            if let Some(&(r, n)) = votes.iter().max_by_key(|v| v.1)
                && n * 8 >= (BLOCK * BLOCK) as u32
                && (r as usize) < MAX_REALMS
            {
                out[by * bw + bx] = r as u16 + 1;
            }
        }
    }
    out
}

fn write(queue: &wgpu::Queue, t: &wgpu::Texture, mip: u32, at: [u32; 2], size: [u32; 2], bytes: u32, data: &[u8]) {
    queue.write_texture(
        wgpu::TexelCopyTextureInfo { texture: t, mip_level: mip, origin: wgpu::Origin3d { x: at[0], y: at[1], z: 0 }, aspect: wgpu::TextureAspect::All },
        data,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size[0] * bytes), rows_per_image: None },
        wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
    );
}

fn bind(binding: u32, resource: wgpu::BindingResource<'_>) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry { binding, resource }
}

fn begin<'a>(e: &'a mut wgpu::CommandEncoder, to: &wgpu::TextureView, clear: Option<wgpu::Color>) -> wgpu::RenderPass<'a> {
    e.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("world"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: to,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear.unwrap_or(wgpu::Color::BLACK)), store: wgpu::StoreOp::Store },
        })],
        ..Default::default()
    })
}

fn instance_buffer(device: &wgpu::Device, count: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor { label: Some("instances"), size: (count * size_of::<Instance>()) as u64, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
}

fn pipes(device: &wgpu::Device) -> Pipes {
    let shader = |name, code: &str| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(name), source: wgpu::ShaderSource::Wgsl(code.into()) });
    let terrain = shader("terrain", include_str!("terrain.wgsl"));
    let sprites = shader("sprites", include_str!("sprites.wgsl"));
    let post = shader("post", include_str!("post.wgsl"));
    let attributes = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Unorm8x4, 4 => Uint32, 5 => Float32x2];
    let layout = wgpu::VertexBufferLayout { array_stride: size_of::<Instance>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &attributes };
    let make = |m: &wgpu::ShaderModule, vs: &str, fs: &str, format, blend, quads: bool| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(fs),
            layout: None,
            vertex: wgpu::VertexState { module: m, entry_point: Some(vs), compilation_options: Default::default(), buffers: if quads { std::slice::from_ref(Box::leak(Box::new(Some(layout.clone())))) } else { &[] } },
            primitive: wgpu::PrimitiveState { topology: if quads { wgpu::PrimitiveTopology::TriangleStrip } else { wgpu::PrimitiveTopology::TriangleList }, ..Default::default() },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: m, entry_point: Some(fs), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })] }),
            multiview_mask: None,
            cache: None,
        })
    };
    let max = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Max };
    Pipes {
        ground: make(&terrain, "vs", "fs", SCENE, None, false),
        sprites: make(&sprites, "vs", "fs", SCENE, Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), true),
        // shadows do not add up where they cross
        shadows: make(&sprites, "shadow_vs", "shadow_fs", MASK, Some(wgpu::BlendState { color: max, alpha: max }), true),
        bright: make(&post, "vs", "bright", SCENE, None, false),
        blur: [make(&post, "vs", "blur_x", SCENE, None, false), make(&post, "vs", "blur_y", SCENE, None, false)],
        finish: make(&post, "vs", "finish", OUT, None, false),
    }
}
