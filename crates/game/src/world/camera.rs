//! Where the player is looking. The zoom and the drag are eased, so the wheel never jumps.

#[derive(Clone, Copy)]
pub struct Camera {
    /// Middle of the screen, in tiles.
    pub x: f32,
    pub y: f32,
    /// Pixels per tile.
    pub scale: f32,
    /// Where the zoom is going, and the point of the screen it holds still.
    goal: f32,
    hold: [f32; 2],
    pub world: [f32; 2],
    pub screen: [f32; 2],
    /// True until the player moves it: a new size of the window frames the world again.
    pub framed: bool,
    glide: Option<[f32; 2]>,
    /// The menu puts the world out of the middle of the screen.
    pub loose: bool,
}

pub const NEAREST: f32 = 48.0;
/// Where the zoom rests: each pixel of the picture covers whole pixels of the screen.
const RESTS: [f32; 13] = [1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0, 40.0, 48.0];

impl Camera {
    pub fn new(world: [f32; 2]) -> Self {
        Self { x: world[0] / 2.0, y: world[1] / 2.0, scale: 4.0, goal: 4.0, hold: [0.0; 2], world, screen: [1920.0, 1080.0], framed: true, glide: None, loose: false }
    }

    fn farthest(&self) -> f32 {
        (self.screen[0] / self.world[0]).min(self.screen[1] / self.world[1]) * 0.86
    }

    pub fn resize(&mut self, w: f32, h: f32) {
        self.screen = [w.max(1.0), h.max(1.0)];
        if self.framed {
            self.frame_all();
        }
    }

    /// The whole world fills the screen, with no empty band where that is possible.
    pub fn frame_all(&mut self) {
        let fit = (self.screen[0] / self.world[0]).min(self.screen[1] / self.world[1]);
        self.look_at(self.world[0] / 2.0, self.world[1] / 2.0, fit);
        self.framed = true;
    }

    pub fn look_at(&mut self, x: f32, y: f32, scale: f32) {
        (self.x, self.y, self.scale, self.goal, self.framed, self.glide) = (x, y, scale, scale, false, None);
        self.keep_inside();
    }

    /// Goes there smoothly.
    pub fn glide_to(&mut self, x: f32, y: f32, scale: Option<f32>) {
        self.glide = Some([x, y]);
        self.framed = false;
        if let Some(s) = scale {
            self.goal = s.clamp(self.farthest(), NEAREST);
            self.hold = [self.screen[0] / 2.0, self.screen[1] / 2.0];
        }
    }

    pub fn to_world(&self, px: f32, py: f32) -> [f32; 2] {
        [self.x + (px - self.screen[0] / 2.0) / self.scale, self.y + (py - self.screen[1] / 2.0) / self.scale]
    }

    pub fn to_screen(&self, x: f32, y: f32) -> [f32; 2] {
        [(x - self.x) * self.scale + self.screen[0] / 2.0, (y - self.y) * self.scale + self.screen[1] / 2.0]
    }

    /// One notch closer or farther, holding still the point under the pointer.
    pub fn zoom(&mut self, closer: bool, at: [f32; 2]) {
        let next = if closer { RESTS.iter().find(|r| **r > self.goal * 1.02) } else { RESTS.iter().rev().find(|r| **r < self.goal * 0.98) };
        let far = self.farthest();
        self.goal = next.copied().unwrap_or(if closer { NEAREST } else { far }).clamp(far, NEAREST);
        self.hold = at;
        self.framed = false;
        self.glide = None;
    }

    /// Moves by pixels of the screen.
    pub fn drag(&mut self, dx: f32, dy: f32) {
        self.x -= dx / self.scale;
        self.y -= dy / self.scale;
        self.framed = false;
        self.glide = None;
        self.keep_inside();
    }

    pub fn step(&mut self, dt: f32) {
        let k = 1.0 - (-dt * 14.0).exp();
        if (self.goal / self.scale - 1.0).abs() > 0.0005 {
            let before = self.to_world(self.hold[0], self.hold[1]);
            self.scale *= (self.goal / self.scale).powf(k);
            let after = self.to_world(self.hold[0], self.hold[1]);
            self.x += before[0] - after[0];
            self.y += before[1] - after[1];
            self.keep_inside();
        } else {
            self.scale = self.goal;
        }
        if let Some([x, y]) = self.glide {
            let k = 1.0 - (-dt * 7.0).exp();
            self.x += (x - self.x) * k;
            self.y += (y - self.y) * k;
            self.keep_inside();
            if (x - self.x).abs() + (y - self.y).abs() < 0.02 {
                self.glide = None;
            }
        }
    }

    fn keep_inside(&mut self) {
        if self.loose {
            return;
        }
        let fit = |at: f32, world: f32, screen: f32| {
            // a little of the sand around the world can always be seen
            let half = screen / self.scale / 2.0;
            let margin = half * 0.62;
            at.clamp(margin.min(world / 2.0), (world - margin).max(world / 2.0))
        };
        self.x = fit(self.x, self.world[0], self.screen[0]);
        self.y = fit(self.y, self.world[1], self.screen[1]);
    }

    /// Tiles on the screen: left, top, right, bottom.
    pub fn area(&self) -> [f32; 4] {
        let [x0, y0] = self.to_world(0.0, 0.0);
        let [x1, y1] = self.to_world(self.screen[0], self.screen[1]);
        [x0, y0, x1, y1]
    }
}
