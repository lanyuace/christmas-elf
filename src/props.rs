use image::{imageops::*, Rgba, RgbaImage};
use std::collections::HashMap;
const INK: u32 = 0x48231e;
const RED: u32 = 0xd62234;
#[cfg(test)]
const GOLD: u32 = 0xffbd32;
const WHITE: u32 = 0xfffcf2;
struct Pen(RgbaImage);
impl Pen {
    fn oval(&mut self, x: i32, y: i32, a: i32, b: i32, c: u32) {
        let (w, h) = self.0.dimensions();
        for j in (y - b).max(0)..=(y + b).min(h as i32 - 1) {
            let d = (a as f32 * (1. - ((j - y) as f32 / b.max(1) as f32).powi(2)).sqrt()).round()
                as i32;
            for i in (x - d).max(0)..=(x + d).min(w as i32 - 1) {
                self.0[(i as u32, j as u32)] = Rgba([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255])
            }
        }
    }
    fn bead(&mut self, x: i32, y: i32, a: i32, b: i32, c: u32) {
        self.oval(x, y, a + 2, b + 2, INK);
        self.oval(x, y, a, b, c)
    }
    fn line(&mut self, x: i32, y: i32, u: i32, v: i32, r: i32, c: u32) {
        let n = (x - u).abs().max((y - v).abs()).max(1);
        for t in 0..=n {
            self.oval(x + (u - x) * t / n, y + (v - y) * t / n, r, r, c)
        }
    }
    #[cfg(test)]
    fn deer(&mut self, x: i32, y: i32, t: f32) {
        let fur = 0xc77a41;
        for j in 0..4 {
            let a = x - 16 + (j / 2) * 29 + (j % 2) * 5;
            let b = a + ((t + j as f32 * std::f32::consts::PI).sin() * 11.) as i32;
            let h = y + 22 + ((t + j as f32 * std::f32::consts::PI).cos() * 6.) as i32;
            self.line(a, y + 5, b, h, 5, INK);
            self.line(a, y + 5, b, h, 3, fur);
            self.oval(b, h, 5, 3, INK);
        }
        self.bead(x - 25, y - 8, 7, 5, WHITE);
        self.bead(x, y, 24, 14, fur);
        self.oval(x, y + 6, 16, 6, 0xffdcad);
        for a in [-12, -5, 2] {
            self.oval(x + a, y - 6, 2, 2, WHITE)
        }
        for k in [-1, 1] {
            let a = x + 17 + k * 9;
            self.line(a, y - 33, a + k * 7, y - 54, 3, INK);
            self.line(a + k * 4, y - 44, a + 13 * k, y - 48, 3, INK);
            self.line(a + k * 5, y - 47, a, y - 52, 2, INK);
            self.bead(a + k * 10, y - 31, 8, 5, fur);
        }
        self.line(x + 9, y - 7, x + 25, y - 4, 4, INK);
        self.line(x + 9, y - 7, x + 25, y - 4, 3, RED);
        self.bead(x + 18, y - 22, 18, 17, fur);
        self.oval(x + 26, y - 16, 12, 8, 0xffdfb0);
        self.oval(x + 21, y - 25, 4, 5, INK);
        self.oval(x + 22, y - 27, 1, 2, WHITE);
        self.oval(x + 12, y - 18, 4, 2, 0xff9881);
        self.bead(x + 36, y - 19, 5, 4, RED);
        self.oval(x + 35, y - 21, 2, 1, WHITE);
        self.bead(x + 25, y - 3, 4, 4, GOLD);
    }
}
#[derive(Clone, Copy, Hash, Eq, PartialEq, Debug)]
pub enum Kind {
    Tree(u8),
    Sled(u8, bool),
    Man(u8),
    Ball(u8),
    Broom(u8),
    Gift,
    Crystal,
    Puff,
    Scarf,
}
use Kind::*;
pub struct Props {
    cache: HashMap<(Kind, i32, bool), RgbaImage>,
    sources: HashMap<Kind, RgbaImage>,
    #[cfg(test)]
    tree: RgbaImage,
    #[cfg(test)]
    gift: RgbaImage,
}
impl Props {
    pub fn new(_tiles: &[RgbaImage]) -> Self {
        Self {
            cache: HashMap::new(),
            sources: HashMap::new(),
            #[cfg(test)]
            tree: _tiles[26].clone(),
            #[cfg(test)]
            gift: _tiles[34].clone(),
        }
    }
    pub fn get(&mut self, kind: Kind, h: i32, flip: bool) -> &RgbaImage {
        let h = h.max(1);
        if self.cache.len() > 180 {
            self.cache.clear()
        }
        self.cache.entry((kind, h, flip)).or_insert_with(|| {
            let source = self.sources.entry(kind).or_insert_with(|| {
                let bytes: &[u8] = include!("assets.in");
                image::load_from_memory(bytes)
                    .expect("embedded artwork")
                    .into_rgba8()
            });
            let mut im = resize(
                source,
                (source.width() * h as u32 / source.height()).max(1),
                h as u32,
                FilterType::CatmullRom,
            );
            if flip {
                flip_horizontal_in_place(&mut im)
            }
            im
        })
    }
    #[cfg(test)]
    fn original(&self, kind: Kind) -> RgbaImage {
        let (w, height) = match kind {
            Tree(_) => (150, 180),
            Sled(_, true) => (86, 100),
            Sled(..) => (300, 120),
            Broom(_) => (100, 100),
            _ => (120, 120),
        };
        let mut p = Pen(RgbaImage::new(w, height));
        match kind {
            Tree(stage) => {
                overlay(
                    &mut p.0,
                    &resize(&self.tree, w, height, FilterType::CatmullRom),
                    0,
                    0,
                );
                // Unlit treetop and deep green foliage before the ornament is hung.
                for (x, y, pixel) in p.0.enumerate_pixels_mut() {
                    if y < 34 && stage < 3 {
                        if y < 16 || x.abs_diff(75) > y - 16 {
                            pixel[3] = 0
                        } else {
                            *pixel = Rgba([10, 92, 49, 255])
                        }
                    } else if y > 32
                        && y < 150
                        && stage == 0
                        && pixel[0] > pixel[1] / 2
                        && pixel[1] > 30
                    {
                        *pixel = Rgba([14, 100, 41, pixel[3]])
                    }
                }
                if stage >= 1 {
                    for (i, (x, y)) in [
                        (74, 48),
                        (50, 84),
                        (93, 100),
                        (33, 121),
                        (67, 137),
                        (116, 128),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        p.bead(x, y, 7, 7, [RED, GOLD, 0xde3156][i % 3]);
                        p.oval(x - 2, y - 3, 2, 2, WHITE)
                    }
                }
                if stage >= 2 {
                    for j in 0..3 {
                        for i in -4i32..=4 {
                            let x = 75 + i * (7 + j * 3);
                            let y = 70 + j * 37 - i * i;
                            p.oval(x, y, 4, 4, GOLD);
                            p.oval(x, y, 2, 2, WHITE)
                        }
                    }
                }
                if stage == 3 {
                    for j in 0..8 {
                        let a = j as f32 * std::f32::consts::FRAC_PI_4;
                        let x = 75 + (a.cos() * 30.) as i32;
                        let y = 20 + (a.sin() * 27.) as i32;
                        p.line(x, y, x + 1, y + 4, 2, GOLD)
                    }
                    p.oval(75, 17, 8, 7, WHITE)
                }
            }
            Crystal => {
                for i in 0..6 {
                    let a = i as f32 * std::f32::consts::TAU / 6.;
                    p.line(
                        60,
                        60,
                        60 + (a.cos() * 54.) as i32,
                        60 + (a.sin() * 54.) as i32,
                        5,
                        WHITE,
                    );
                    for k in [-1., 1.] {
                        let (x, y) = (60 + (a.cos() * 32.) as i32, 60 + (a.sin() * 32.) as i32);
                        p.line(
                            x,
                            y,
                            x + ((a + k).cos() * 18.) as i32,
                            y + ((a + k).sin() * 18.) as i32,
                            4,
                            WHITE,
                        );
                    }
                }
            }
            Puff => {
                p.oval(45, 65, 36, 29, WHITE);
                p.oval(76, 48, 38, 33, WHITE);
                p.oval(79, 74, 32, 23, WHITE)
            }
            Scarf => {
                p.line(22, 26, 96, 26, 15, INK);
                p.line(22, 26, 96, 26, 12, RED);
                p.line(84, 26, 100, 85, 12, RED);
                p.line(86, 72, 105, 66, 4, GOLD)
            }
            Gift => overlay(
                &mut p.0,
                &resize(&self.gift, 110, 110, FilterType::Triangle),
                5,
                10,
            ),
            Ball(frame) => {
                p.bead(60, 60, 56, 56, 0xc6d7df);
                p.oval(57, 54, 52, 49, WHITE);
                let a = frame as f32 * std::f32::consts::FRAC_PI_4;
                p.oval(
                    60 + (a.cos() * 38.) as i32,
                    60 + (a.sin() * 38.) as i32,
                    8,
                    5,
                    0xdbe4e8,
                )
            }
            Man(stage) => {
                for k in [-1, 1] {
                    p.line(60, 88, 60 + k * 53, 65, 3, INK);
                    p.line(60 + k * 46, 69, 60 + k * 47, 59, 2, INK)
                }
                p.bead(60, 83, 38, 34, 0xcedde1);
                p.oval(57, 78, 34, 29, WHITE);
                for y in [82, 97] {
                    p.oval(60, y, 4, 4, INK)
                }
                if stage >= 1 {
                    p.bead(60, 39, 30, 28, WHITE);
                    for x in [49, 71] {
                        p.oval(x, 37, 3, if stage == 4 { 1 } else { 4 }, INK);
                        p.oval(x, 47, 6, 3, 0xffafa0)
                    }
                    if stage >= 2 {
                        for j in 0..18 {
                            let r = 5 - j / 4;
                            p.oval(60 + j, 43, r, r, 0xe97122)
                        }
                    }
                    if stage >= 3 {
                        p.line(38, 65, 82, 65, 8, INK);
                        p.line(38, 65, 82, 65, 6, RED);
                        p.line(75, 65, 85, 89, 6, RED);
                        p.line(79, 81, 88, 78, 2, GOLD);
                        p.oval(58, 17, 25, 14, RED);
                        p.line(35, 22, 83, 22, 6, INK);
                        p.line(35, 22, 83, 22, 4, WHITE);
                        p.bead(86, 12, 8, 8, WHITE)
                    }
                }
            }
            Broom(frame) => {
                let x = 24 + frame as i32 * 7;
                p.line(20, 6, x, 72, 5, INK);
                p.line(20, 6, x, 72, 3, 0xbf7545);
                for j in -8i32..=8 {
                    p.line(
                        x + j,
                        72,
                        x + j * 2,
                        96,
                        2,
                        if j % 3 == 0 { 0xbc6e35 } else { GOLD },
                    )
                }
                p.line(x - 9, 73, x + 9, 73, 4, RED);
                for j in 0..4 {
                    p.oval(x + 16 + j * 3, 92 - j * 4, 3, 3, WHITE)
                }
            }
            Sled(frame, short) => {
                let t = frame as f32 * std::f32::consts::FRAC_PI_4;
                if short {
                    p.deer(38, 64, t)
                } else {
                    let a = 69 + (t.sin() * 4.) as i32;
                    let b = 63 - (t.sin() * 4.) as i32;
                    for (x, y) in [(174, a), (251, b)] {
                        p.line(96, 71, x + 14, y - 4, 2, INK);
                        p.line(96, 71, x + 14, y - 4, 1, GOLD)
                    }
                    p.deer(174, a, t);
                    p.deer(251, b, t + std::f32::consts::PI);
                    p.line(22, 96, 116, 96, 5, INK);
                    p.line(116, 96, 128, 82, 5, INK);
                    p.line(22, 96, 116, 96, 3, GOLD);
                    p.line(116, 96, 128, 82, 3, GOLD);
                    for x in [40, 88] {
                        p.line(x, 79, x, 94, 3, INK)
                    }
                    p.bead(52, 54, 35, 28, 0x196342);
                    overlay(
                        &mut p.0,
                        &resize(&self.gift, 48, 48, FilterType::Triangle),
                        61,
                        25,
                    );
                    p.bead(62, 72, 50, 17, RED);
                    p.line(13, 43, 24, 71, 9, INK);
                    p.line(13, 43, 24, 71, 7, RED);
                    p.line(23, 62, 108, 62, 4, GOLD);
                    p.oval(63, 75, 7, 7, GOLD);
                    p.oval(63, 75, 4, 4, WHITE)
                }
            }
        }
        p.0
    }
}
pub fn reach(v: &mut crate::weather::Canvas, a: [f32; 2], b: [f32; 2], u: f32) {
    let s = v.scale;
    let r = (7. * s * u).round().max(4.) as i32;
    let margin = r * 2;
    let dx = ((b[0] - a[0]) * s).round() as i32;
    let dy = ((b[1] - a[1]) * s).round() as i32;
    let w = dx.abs() + margin * 2;
    let h = dy.abs() + margin * 3;
    let mut p = Pen(RgbaImage::new(w as u32, h as u32));
    let x = margin - dx.min(0);
    let y = margin - dy.min(0);
    let ex = x + dx / 2;
    let ey = y + dy / 2 + r;
    let hand = (x + dx, y + dy);
    let cut = (hand.0 - dx.signum() * r, hand.1 - dy.signum() * r / 2);
    for (width, c) in [(r + 2, INK), (r, RED)] {
        p.line(x, y, ex, ey, width, c);
        p.line(ex, ey, cut.0, cut.1, width, c)
    }
    p.line(x, y - r / 2, ex, ey - r / 2, (r / 5).max(1), 0xed5754);
    p.bead(cut.0, cut.1, r, r, WHITE);
    p.bead(hand.0, hand.1, r, r - 1, 0x66372d);
    p.oval(hand.0 + 1, hand.1 - r / 3, r / 2, r / 4, 0x96614a);
    v.image(
        a[0] + (w / 2 - x) as f32 / s,
        a[1] + (h - y) as f32 / s,
        &p.0,
        1.,
    );
}
#[test]
fn sheet() {
    let mut p = Props::new(&crate::sprites::sprites());
    let mut sheet = RgbaImage::from_pixel(920, 220, Rgba([38, 71, 76, 255]));
    for (x, k, h) in [
        (10, Tree(3), 180),
        (178, Sled(2, false), 150),
        (570, Man(3), 135),
        (723, Broom(4), 110),
        (850, Ball(3), 45),
    ] {
        overlay(&mut sheet, p.get(k, h, false), x, 204 - h as i64)
    }
    sheet.save(crate::test_output("props.png")).unwrap()
}
#[test]
#[ignore = "regenerate checked-in assets after editing the drawing routines"]
fn export_assets() {
    let tiles = crate::sprites::sprites();
    let p = Props::new(&tiles);
    std::fs::create_dir_all("assets").unwrap();
    let mut entries = vec![];
    for i in 0..8 {
        entries.push((Sled(i, false), 120, format!("sleigh-{i}")));
        entries.push((Sled(i, true), 100, format!("deer-{i}")));
        entries.push((Ball(i), 120, format!("snowball-{i}")));
        if i <= 6 {
            entries.push((Broom(i), 100, format!("broom-{i}")))
        }
        if i <= 4 {
            entries.push((Man(i), 120, format!("snowman-{i}")))
        }
        if i <= 3 {
            entries.push((Tree(i), 180, format!("tree-{i}")))
        }
    }
    for (kind, name) in [
        (Crystal, "crystal"),
        (Puff, "puff"),
        (Scarf, "scarf"),
        (Gift, "gift"),
    ] {
        entries.push((kind, 120, name.to_string()))
    }
    let mut manifest =
        String::from("# Normalized attachment point, measured from the upper left.\n");
    let mut source = String::from("match kind {\n");
    for (kind, height, name) in entries {
        let file = format!("assets/{name}.png");
        let original = p.original(kind);
        assert_eq!(original.height(), height);
        original.save(&file).unwrap();
        manifest += &format!("{name} = [0.5, 1.0]\n");
        source += &format!("    {kind:?} => include_bytes!(\"../{file}\"),\n")
    }
    source += "    _ => unreachable!(),\n}\n";
    std::fs::write("src/assets.in", source).unwrap();
    std::fs::write("assets/anchors.toml", manifest).unwrap();
    let mut png = std::io::Cursor::new(Vec::new());
    thumbnail(&tiles[0], 128, 128)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let mut ico = vec![0u8, 0, 1, 0, 1, 0, 128, 128, 0, 0, 1, 0, 32, 0];
    ico.extend((png.get_ref().len() as u32).to_le_bytes());
    ico.extend(22u32.to_le_bytes());
    ico.extend(png.into_inner());
    std::fs::write("assets/elf.ico", ico).unwrap();
}
