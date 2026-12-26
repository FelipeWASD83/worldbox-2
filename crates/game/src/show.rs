//! The whole game with no window: the same frames, drawn into a picture. For photos and tests.

use egui::{Context, Event, Pos2, RawInput, Rect, vec2};

use crate::app::Game;
use crate::ui::look;

const TARGET: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct Host {
    pub game: Game,
    pub ctx: Context,
    pub size: [u32; 2],
    device: wgpu::Device,
    queue: wgpu::Queue,
    egui: egui_wgpu::Renderer,
    many: wgpu::Texture,
    out: wgpu::Texture,
    time: f64,
}

impl Host {
    pub fn new(game: Game, size: [u32; 2]) -> Option<Self> {
        let (device, queue) = crate::gpu::headless()?;
        let egui = egui_wgpu::Renderer::new(&device, TARGET, egui_wgpu::RendererOptions { msaa_samples: 4, ..Default::default() });
        let texture = |samples, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("host"),
                size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: samples,
                dimension: wgpu::TextureDimension::D2,
                format: TARGET,
                usage,
                view_formats: &[],
            })
        };
        let many = texture(4, wgpu::TextureUsages::RENDER_ATTACHMENT);
        let out = texture(1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
        let ctx = Context::default();
        ctx.set_fonts(look::fonts());
        Some(Self { game, ctx, size, device, queue, egui, many, out, time: 0.0 })
    }

    pub fn frame(&mut self, events: Vec<Event>, dt: f64) {
        self.time += dt;
        let ppp = self.ctx.pixels_per_point();
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(self.size[0] as f32, self.size[1] as f32) / ppp)),
            time: Some(self.time),
            predicted_dt: dt as f32,
            focused: true,
            events,
            max_texture_side: Some(8192),
            ..Default::default()
        };
        let game = &mut self.game;
        let mut output = self.ctx.run_ui(input, |ui| game.frame(ui, dt as f32));
        for (id, deltas) in &output.textures_delta.set {
            for delta in deltas {
                self.egui.update_texture(&self.device, &self.queue, *id, delta);
            }
        }
        if self.game.paint(&self.device, &self.queue)
            && let Some(picture) = self.game.picture()
        {
            let view = picture.create_view(&Default::default());
            match self.game.app.picture {
                Some(id) => self.egui.update_egui_texture_from_wgpu_texture(&self.device, &view, wgpu::FilterMode::Nearest, id),
                None => self.game.app.picture = Some(self.egui.register_native_texture(&self.device, &view, wgpu::FilterMode::Nearest)),
            }
        }
        let jobs = self.ctx.tessellate(std::mem::take(&mut output.shapes), output.pixels_per_point);
        let screen = egui_wgpu::ScreenDescriptor { size_in_pixels: self.size, pixels_per_point: output.pixels_per_point };
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let extra = self.egui.update_buffers(&self.device, &self.queue, &mut encoder, &jobs, &screen);
        {
            let (many, one) = (self.many.create_view(&Default::default()), self.out.create_view(&Default::default()));
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("interface"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &many,
                    resolve_target: Some(&one),
                    depth_slice: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Discard },
                })],
                ..Default::default()
            });
            self.egui.render(&mut pass.forget_lifetime(), &jobs, &screen);
        }
        self.queue.submit(extra.into_iter().chain([encoder.finish()]));
        for id in &output.textures_delta.free {
            self.egui.free_texture(id);
        }
        output.textures_delta.clear();
    }

    pub fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * 20.0).ceil() as usize {
            self.frame(vec![], 1.0 / 20.0);
            self.finish();
        }
    }

    /// Waits until the card has drawn everything it was asked to.
    pub fn finish(&self) {
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }

    pub fn photo(&self) -> image::RgbaImage {
        crate::gpu::read(&self.device, &self.queue, &self.out)
    }

    pub fn card(&self) -> String {
        let i = self.device.adapter_info();
        format!("{} ({})", i.name, i.backend)
    }
}
