#![windows_subsystem = "windows"]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};
use game_ui_kit::Input;
use worldbox2::app::Game;
use worldbox2::files::{Files, LIMITS};
use worldbox2::sound::Sound;
use worldbox2::{ui, update};

struct Window {
    game: Game,
    sound: Option<Sound>,
    last: Instant,
    fullscreen: Option<bool>,
    /// Folder to tell that the window is up, right after an update.
    tell: Option<PathBuf>,
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let (limit, fullscreen) = (self.game.app.choices.limit, self.game.app.choices.fullscreen);
        let rate = LIMITS[limit.min(LIMITS.len() - 1)];
        if rate.is_finite() && rate > 0.0 {
            let due = self.last + Duration::from_secs_f64(1.0 / rate);
            // Windows sleeps in big steps, so the last bit is waited awake.
            if let Some(rest) = due.checked_duration_since(Instant::now() + Duration::from_millis(2)) {
                std::thread::sleep(rest);
            }
            while Instant::now() < due {
                std::hint::spin_loop();
            }
        }
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32();
        self.last = now;
        if self.fullscreen != Some(fullscreen) {
            self.fullscreen = Some(fullscreen);
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(fullscreen));
        }
        self.game.frame(ui, dt);
        if let Some(state) = frame.wgpu_render_state()
            && self.game.paint(&state.device, &state.queue)
            && let Some(picture) = self.game.picture()
        {
            let view = picture.create_view(&Default::default());
            let mut renderer = state.renderer.write();
            match self.game.app.picture {
                Some(id) => renderer.update_egui_texture_from_wgpu_texture(&state.device, &view, wgpu::FilterMode::Nearest, id),
                None => self.game.app.picture = Some(renderer.register_native_texture(&state.device, &view, wgpu::FilterMode::Nearest)),
            }
        }
        let awake = ctx.input(|i| i.focused);
        match &mut self.sound {
            Some(s) => s.update(&mut self.game.app, awake),
            None => self.game.app.sounds.clear(),
        }
        if let Some(home) = self.tell.take() {
            update::started(&home);
        }
        if self.game.app.quit || self.game.app.updater.step == update::Step::Done {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }

    fn on_exit(&mut self) {
        self.game.app.finish();
    }
}

/// Keeps two windows from writing the same worlds. Lives as long as the program.
fn claim(home: &std::path::Path) -> Option<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    let _ = std::fs::create_dir_all(home);
    std::fs::OpenOptions::new().write(true).create(true).truncate(false).share_mode(0).open(home.join("aberto")).ok()
}

/// The game is already open: its window comes to the front instead of a second one.
fn wake_other() {
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow};
    unsafe {
        if let Ok(h) = FindWindowW(None, windows::core::w!("WorldBox 2")) {
            if IsIconic(h).as_bool() {
                let _ = ShowWindow(h, SW_RESTORE);
            }
            let _ = SetForegroundWindow(h);
        }
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = args.first().map(String::as_str);
    if arg == Some("--version") {
        std::process::exit(update::version_code(update::VERSION));
    }
    let home = std::env::var_os("WORLDBOX2_HOME").map(PathBuf::from).or_else(|| std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("worldbox-2")));
    let Some(home) = home else { return Ok(()) };
    if arg == Some("--watch-update") {
        update::watch(&home, args.get(1).and_then(|p| p.parse().ok()).unwrap_or(0));
        return Ok(());
    }
    let after_update = arg == Some("--after-update");
    // Right after an update the old version may still be closing.
    let mut held = None;
    for _ in 0..if after_update { 80 } else { 1 } {
        held = claim(&home);
        if held.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(if after_update { 250 } else { 0 }));
    }
    if held.is_none() {
        wake_other();
        return Ok(());
    }
    if !after_update {
        update::clean(&home);
    }
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    setup.instance_descriptor.backends = wgpu::Backends::from_env().unwrap_or(wgpu::Backends::VULKAN | wgpu::Backends::DX12);
    setup.power_preference = wgpu::PowerPreference::HighPerformance;
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/icon.png")).unwrap_or_default();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("WorldBox 2").with_inner_size([1600.0, 900.0]).with_min_inner_size([960.0, 540.0]).with_icon(icon),
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: WgpuConfiguration { wgpu_setup: WgpuSetup::CreateNew(setup), ..Default::default() },
        ..Default::default()
    };
    let game = Game::new(Files { home: Some(home.clone()) }, Input::new());
    // MUTE is for the tests that open the real window out of sight.
    let sound = if std::env::var_os("WORLDBOX2_MUTE").is_some() { None } else { Sound::new() };
    let tell = after_update.then(|| home.clone());
    let done = eframe::run_native(
        "WorldBox 2",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_fonts(ui::look::fonts());
            Ok(Box::new(Window { game, sound, last: Instant::now(), fullscreen: None, tell }))
        }),
    );
    drop(held);
    done
}
