//! The plastic toys of the main menu, one per option. One unit is one pixel of the interface; the text goes on top of
//! them, over the smooth plate each one leaves free.

use super::pen::{C, Fill, Pen, hex};

/// Toy, width, height, and the free plate for the text: left, top, width, height from the upper left corner.
pub const MOLDS: [(&str, f32, f32, [f32; 4]); 5] = [
    ("bucket", 176.0, 168.0, [14.0, 62.0, 148.0, 66.0]),
    ("castle", 132.0, 96.0, [8.0, 46.0, 116.0, 34.0]),
    ("fish", 148.0, 80.0, [18.0, 24.0, 96.0, 34.0]),
    ("wheel", 108.0, 82.0, [6.0, 26.0, 96.0, 30.0]),
    ("boat", 92.0, 76.0, [8.0, 48.0, 76.0, 20.0]),
];

const BLUE: C = hex(0x1a5bc2);
const SUN: C = hex(0xffcb2e);
const CORAL: C = hex(0xb0361c);
const TEAL: C = hex(0x0e6b5b);
const PLUM: C = hex(0x7444aa);
const SLATE: C = hex(0x4e5f78);

fn plastic(c: C) -> Fill {
    Fill::Side(c.light(0.16), c.dark(0.14))
}

pub fn mold(id: &str) -> Option<Pen> {
    let (_, w, h, _) = *MOLDS.iter().find(|m| m.0 == id)?;
    let mut pen = Pen::with_scale(w, h, 1.0, 1.0);
    let p = &mut pen;
    match id {
        "bucket" => {
            // the handle stands up behind the rim
            p.curve(&[(-74.0, 122.0), (-66.0, 166.0), (66.0, 166.0), (74.0, 122.0)], 7.0, SUN.dark(0.22));
            p.curve(&[(-74.0, 124.0), (-66.0, 167.0), (66.0, 167.0), (74.0, 124.0)], 4.0, SUN);
            p.poly(&[(-80.0, 116.0), (80.0, 116.0), (64.0, 6.0), (58.0, 1.0), (-58.0, 1.0), (-64.0, 6.0)], plastic(BLUE));
            p.poly(&[(-80.0, 116.0), (-72.0, 116.0), (-57.0, 2.0), (-62.0, 5.0)], BLUE.light(0.42));
            p.poly(&[(72.0, 116.0), (80.0, 116.0), (62.0, 4.0), (56.0, 2.0)], BLUE.dark(0.34));
            p.poly(&[(-66.0, 12.0), (65.0, 12.0), (63.6, 3.0), (-63.6, 3.0)], BLUE.dark(0.34));
            // sand heaped inside
            p.blob(&[(-74.0, 118.0), (-40.0, 134.0), (4.0, 142.0), (46.0, 132.0), (74.0, 118.0)], Fill::Side(hex(0xf6dc9c), hex(0xd9ac66)));
            p.round(-86.0, 108.0, 86.0, 122.0, 5.0, plastic(BLUE.light(0.12)));
            p.rect(-82.0, 118.0, 82.0, 120.6, BLUE.light(0.6));
            p.rect(-84.0, 108.0, 84.0, 110.6, BLUE.dark(0.3));
            for x in [-76.0, 76.0] {
                p.ellipse(x, 115.0, 6.0, 6.0, SUN);
                p.ellipse(x, 115.0, 2.4, 2.4, SUN.dark(0.4));
            }
        }
        "castle" => {
            p.poly(&[(-65.0, 1.0), (65.0, 1.0), (62.0, 52.0), (-62.0, 52.0)], plastic(CORAL));
            for x in [-62.0, -19.0, 24.0] {
                p.rect(x, 50.0, x + 38.0, 74.0, plastic(CORAL.light(0.05)));
                for k in 0..3 {
                    let q = x + k as f32 * 14.0;
                    p.rect(q, 73.0, q + 10.0, 82.0, CORAL.light(0.14));
                }
                p.rect(x, 50.0, x + 3.0, 82.0, CORAL.light(0.45));
                p.round(x + 15.0, 56.0, x + 23.0, 68.0, 3.0, CORAL.dark(0.45));
            }
            p.line(&[(5.0, 82.0), (5.0, 95.0)], 2.0, SUN.dark(0.3));
            p.poly(&[(6.0, 95.0), (22.0, 90.0), (6.0, 85.0)], SUN);
            p.rect(-64.0, 1.0, 64.0, 6.0, CORAL.dark(0.32));
        }
        "fish" => {
            p.poly(&[(40.0, 40.0), (72.0, 72.0), (66.0, 40.0), (72.0, 8.0)], plastic(TEAL.dark(0.1)));
            p.blob(&[(-72.0, 38.0), (-52.0, 66.0), (-6.0, 76.0), (38.0, 62.0), (52.0, 40.0), (38.0, 16.0), (-6.0, 3.0), (-52.0, 12.0)], plastic(TEAL));
            p.over(|p| {
                p.curve(&[(-66.0, 48.0), (-48.0, 65.0), (-4.0, 73.0), (34.0, 60.0)], 4.0, TEAL.light(0.5));
                p.curve(&[(-60.0, 18.0), (-30.0, 5.0), (10.0, 4.0), (42.0, 20.0)], 5.0, TEAL.dark(0.36));
            });
            p.ellipse(-56.0, 46.0, 5.0, 5.0, C(1.0, 1.0, 1.0, 1.0));
            p.ellipse(-57.0, 46.0, 2.4, 2.4, hex(0x241433));
            for y in [56.0, 40.0, 24.0] {
                p.line(&[(54.0, 40.0 + (y - 40.0) * 0.5), (68.0, y + (y - 40.0) * 0.6)], 2.0, TEAL.dark(0.4));
            }
        }
        "wheel" => {
            for k in 0..10 {
                let a = k as f32 * std::f32::consts::PI / 5.0;
                p.ellipse(a.cos() * 42.0, 41.0 + a.sin() * 31.0, 11.0, 9.0, plastic(PLUM.dark(0.06)));
            }
            p.ellipse(0.0, 41.0, 46.0, 34.0, plastic(PLUM));
            p.over(|p| {
                p.curve(&[(-42.0, 48.0), (-26.0, 70.0), (0.0, 74.0), (24.0, 70.0)], 4.0, PLUM.light(0.5));
                p.curve(&[(-26.0, 12.0), (0.0, 7.0), (26.0, 12.0), (42.0, 30.0)], 4.0, PLUM.dark(0.36));
            });
        }
        "boat" => {
            p.rect(-1.6, 26.0, 1.6, 75.0, SUN.dark(0.3));
            p.poly(&[(3.0, 32.0), (3.0, 72.0), (32.0, 32.0)], plastic(hex(0xf6f1e4)));
            p.poly(&[(-3.0, 32.0), (-3.0, 64.0), (-24.0, 32.0)], plastic(hex(0xe2dccb)));
            p.poly(&[(-45.0, 28.0), (45.0, 28.0), (36.0, 3.0), (32.0, 1.0), (-32.0, 1.0), (-36.0, 3.0)], plastic(SLATE));
            p.rect(-44.0, 25.0, 44.0, 28.0, SLATE.light(0.5));
            p.rect(-35.0, 1.0, 35.0, 4.0, SLATE.dark(0.34));
        }
        _ => return None,
    }
    pen.outline();
    Some(pen)
}
