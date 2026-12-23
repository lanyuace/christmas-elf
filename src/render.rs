use super::*;
use image::{imageops::*, RgbaImage};
use std::collections::HashMap;
pub struct Art {
    pub tiles: Vec<RgbaImage>,
    cache: HashMap<(usize, bool), RgbaImage>,
    size: i32,
}
impl Art {
    pub fn new() -> Self {
        Self {
            tiles: sprites::sprites(),
            cache: HashMap::new(),
            size: 0,
        }
    }
    pub unsafe fn icon(&self) -> HICON {
        let mut buf = std::io::Cursor::new(Vec::new());
        thumbnail(&self.tiles[0], 48, 48)
            .write_to(&mut buf, image::ImageFormat::Png)
            .unwrap();
        CreateIconFromResourceEx(
            buf.get_ref().as_ptr(),
            buf.get_ref().len() as u32,
            1,
            0x30000,
            32,
            32,
            0,
        )
    }
    fn get(&mut self, id: usize, flip: bool) -> &RgbaImage {
        self.cache.entry((id, flip)).or_insert_with(|| {
            let generated;
            let tile = if (49..57).contains(&id) {
                generated = walk_pose(&self.tiles[8], id - 49);
                &generated
            } else {
                &self.tiles[id]
            };
            let factor = self.size as f32 / 160. * if (26..40).contains(&id) { 0.49 } else { 0.77 };
            let mut im = resize(
                tile,
                (tile.width() as f32 * factor) as u32,
                (tile.height() as f32 * factor) as u32,
                FilterType::Triangle,
            );
            if flip {
                flip_horizontal_in_place(&mut im)
            }
            im
        })
    }
    pub fn frame(&mut self, p: &Pet, n: i32) -> RgbaImage {
        if n != self.size {
            self.size = n;
            self.cache.clear()
        }
        let (id, lift, flip, prop) = p.frame();
        let mut im = RgbaImage::new((n * 12 / 10) as u32, (n * 15 / 10) as u32);
        let a = self.get(id, flip);
        let x = (im.width() - a.width()) / 2;
        let y = im.height() as i32 - a.height() as i32 - lift * n / 160;
        overlay(&mut im, a, x as i64, y as i64);
        if let Some((i, h)) = prop {
            let a = self.get(i, false);
            let y = im.height() as i32 - h * n / 160 - a.height() as i32;
            let x = if p.act == Hug {
                (n * 6 / 10 - a.width() as i32 / 2).max(0)
            } else {
                n * 9 / 10
            };
            overlay(&mut im, a, x as i64, y as i64)
        }
        im
    }
    pub fn height(&mut self, i: usize, flip: bool) -> i32 {
        self.get(i, flip).height() as i32
    }
}
// Hip and boot joints in the native 150 x 182 side pose. Swing the free foot,
// keeping the stance boot on the same baseline. Never reflect the face mid-step.
fn walk_pose(src: &RgbaImage, phase: usize) -> RgbaImage {
    let (w, h) = src.dimensions();
    let mut out = RgbaImage::new(w, h);
    let y0 = 153;
    let bob = [0, 1, 2, 1, 0, 1, 2, 1][phase];
    for (side, left, right, pivot) in [(0, 42, 82, 67), (4, 82, 121, 96)] {
        let step = (phase + side) % 8;
        let travel = [13, 6, -1, -8, -14, -9, 0, 9][step];
        let lift = [0, 0, 0, 0, 0, 5, 9, 5][step];
        for y in y0..h {
            let k = (y - y0) as f32 / (h - y0) as f32;
            for x in left..right {
                let pixel = src[(x, y)];
                if pixel[3] == 0 {
                    continue;
                }
                let dx = travel - (pivot - 82) / 2;
                let u = (x as f32 + dx as f32 * k).round() as u32;
                let v = (y as f32 - lift as f32 * k).round() as u32;
                if u < w {
                    out[(u, v)] = pixel
                }
            }
        }
    }
    let upper = crop_imm(src, 0, 0, w, 161).to_image();
    overlay(&mut out, &upper, 0, -bob);
    out
}
// UpdateLayeredWindow takes a top-down DIB in premultiplied BGRA.
pub unsafe fn paint(w: HWND, x: i32, y: i32, im: &RgbaImage, alpha: u8) -> bool {
    let size = SIZE {
        cx: im.width() as i32,
        cy: im.height() as i32,
    };
    let mut info: BITMAPINFO = zeroed();
    let h = &mut info.bmiHeader;
    h.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    h.biWidth = size.cx;
    h.biHeight = -size.cy;
    h.biPlanes = 1;
    h.biBitCount = 32;
    let dc = CreateCompatibleDC(null_mut());
    let mut ptr = null_mut();
    let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut ptr, null_mut(), 0);
    if bmp.is_null() {
        DeleteDC(dc);
        return false;
    }
    let old = SelectObject(dc, bmp);
    let bytes = std::slice::from_raw_parts_mut(ptr as *mut u8, im.len());
    for (dest, src) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(im.pixels()) {
        let [r, g, b, a] = src.0;
        let mul = |v: u8| ((v as u16 * a as u16 + 127) / 255) as u8;
        dest.copy_from_slice(&[mul(b), mul(g), mul(r), a])
    }
    let blend = BLENDFUNCTION {
        BlendOp: 0,
        BlendFlags: 0,
        SourceConstantAlpha: alpha,
        AlphaFormat: 1,
    };
    let ok = UpdateLayeredWindow(
        w,
        null_mut(),
        &POINT { x, y },
        &size,
        dc,
        &POINT { x: 0, y: 0 },
        0,
        &blend,
        ULW_ALPHA,
    );
    SelectObject(dc, old);
    DeleteObject(bmp);
    DeleteDC(dc);
    ok != 0
}
#[test]
fn atlas() {
    let mut a = Art::new();
    assert_eq!(a.tiles.len(), 49);
    let mut contact = RgbaImage::new(980, 980);
    for (i, tile) in a.tiles.iter().enumerate() {
        overlay(
            &mut contact,
            &thumbnail(tile, 132, 132),
            (i % 7 * 140) as i64,
            (i / 7 * 140) as i64,
        );
    }
    contact.save(crate::test_output("poses.png")).unwrap();
    let mut strip = RgbaImage::new(1200, 182);
    for i in 0..8 {
        overlay(&mut strip, &walk_pose(&a.tiles[8], i), i as i64 * 150, 0)
    }
    strip.save(crate::test_output("walk.png")).unwrap();
    let p = Pet::new();
    for n in [80, 160, 320] {
        let im = a.frame(&p, n);
        assert_eq!(im[(0, 0)][3], 0);
        assert!(im.pixels().filter(|p| p[3] >= 240).count() > (n * n / 4) as usize)
    }
}
#[test]
fn preview() {
    let mut a = Art::new();
    let mut p = Pet::new();
    let mut sheet = RgbaImage::from_pixel(960, 480, image::Rgba([32, 62, 66, 255]));
    for (i, act) in [
        Welcome,
        Idle,
        Walk,
        Jump,
        Sleep,
        Happy,
        Drag,
        Feed(36),
        Gift,
        Dance,
    ]
    .into_iter()
    .enumerate()
    {
        p.start(act);
        p.t = 0.41;
        let im = a.frame(&p, 160);
        println!("{i} {:?}", im.pixels().map(|p| p[3]).max());
        overlay(&mut sheet, &im, (i % 5 * 192) as i64, (i / 5 * 240) as i64)
    }
    sheet.save(crate::test_output("preview.png")).unwrap()
}
