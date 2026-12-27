//! Every picture of the world on one sheet, for looking at them: `art_sheet FILE`.
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};
use worldbox2::art::{beings, buildings, nature, pen::Pen};

fn main() {
    let file = std::env::args().nth(1).expect("file");
    let what = std::env::args().nth(2).unwrap_or_default();
    let mut all: Vec<Vec<Pen>> = Vec::new();
    if what != "beings" {
        all.push((0..15).flat_map(|k| (0..nature::VARIANTS).map(move |v| nature::resource(k, v))).collect());
        for (m, s) in [(0, 0), (1, 3), (2, 2), (3, 1)] {
            all.push((0..22).map(|k| buildings::building(k, m, s, k % buildings::VARIANTS)).collect());
        }
    } else {
        all.push((0..beings::SIZE.len()).flat_map(|k| (0..beings::FRAMES).map(move |f| beings::being(k, f))).collect());
        all.push((0..10).map(beings::equipment).collect());
        all.push((0..2).map(|k| beings::boat(k, 0)).chain([buildings::sails()]).collect());
    }
    let mut sheet = Pixmap::new(2600, 2000).expect("sheet");
    sheet.fill(Color::from_rgba8(126, 172, 92, 255));
    let mut y = 10;
    for row in &all {
        let (mut x, mut tall) = (10, 0);
        for p in row {
            let (w, h) = (p.map.width() as i32, p.map.height() as i32);
            if x + w > 2590 {
                (x, y, tall) = (10, y + tall + 8, 0);
            }
            sheet.draw_pixmap(x, y, p.map.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            x += w + 8;
            tall = tall.max(h);
        }
        y += tall + 14;
    }
    sheet.save_png(file).expect("save");
}
