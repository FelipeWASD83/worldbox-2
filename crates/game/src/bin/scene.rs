//! Photographs the world without a window: `scene SAVE OUT_PREFIX x,y,scale[,WxH][,opts] ...`, where x < 0 frames
//! the whole world. With `FPS=1` it measures the drawing instead.

use std::time::Instant;

use worldbox2::view::View;
use worldbox2::world::{Camera, Options, Overlay, Painter};
use worldbox2::{feed, gpu};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut world = sim::save::unpack(&std::fs::read_to_string(&args[0]).expect("read the save")).unwrap_or_else(|_| panic!("open the save"));
    let mut view = View::default();
    feed::feed(&mut view, &mut world, 1);
    let (device, queue) = gpu::headless().expect("a card");
    let mut painter = Painter::new(&device, &queue);
    for (k, shot) in args[2..].iter().enumerate() {
        let part: Vec<&str> = shot.split(',').collect();
        let n = |i: usize| part[i].parse::<f32>().expect("number");
        let size = part.get(3).unwrap_or(&"3440x1440").split_once('x').expect("size");
        let extra = part.get(4).copied().unwrap_or("");
        let mut cam = Camera::new([view.width as f32, view.height as f32]);
        cam.resize(size.0.parse().expect("width"), size.1.parse().expect("height"));
        cam.loose = extra.contains("loose");
        if n(0) >= 0.0 {
            cam.look_at(n(0), n(1), n(2));
        }
        for (name, year) in [("spring", 0.12), ("summer", 0.37), ("autumn", 0.62), ("winter", 0.87)] {
            if extra.contains(name) {
                view.year = year;
            }
        }
        let options = Options { realms: !extra.contains("plain"), clouds: !extra.contains("clear"), ..Default::default() };
        let mut one = |dt| painter.draw(&device, &queue, &mut view, &cam, &options, &Overlay::default(), 0.5, dt);
        one(3.0);
        one(0.016);
        if std::env::var_os("FPS").is_some() {
            let wait = || device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
            wait();
            let mut times: Vec<f64> = (0..300)
                .map(|_| {
                    let t = Instant::now();
                    one(0.016);
                    wait();
                    t.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            times.sort_by(f64::total_cmp);
            println!("{shot}: median {:.2} ms, 1% worst {:.2} ms, {} things", times[150], times[297], painter.drawn);
            continue;
        }
        let picture = gpu::read(&device, &queue, painter.picture().expect("drawn"));
        let file = format!("{}{}.png", args[1], k + 1);
        picture.save(&file).expect("save the photo");
        println!("{file}: {} things", painter.drawn);
    }
}
