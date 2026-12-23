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
            let tile = &self.tiles[id];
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
            overlay(&mut im, a, (n * 9 / 10) as i64, y as i64)
        }
        im
    }
    pub fn flake(&self, n: u32) -> RgbaImage {
        resize(&self.tiles[35], n, n, FilterType::Triangle)
    }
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
    for (dest, src) in bytes.chunks_exact_mut(4).zip(im.pixels()) {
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
pub struct Snow(pub Vec<(HWND, f32, f32, f32)>);
impl Snow {
    pub unsafe fn tick(&mut self, n: usize, r: RECT, dt: f32, art: &Art) {
        while self.0.len() > n {
            DestroyWindow(self.0.pop().unwrap().0);
        }
        while self.0.len() < n {
            let w = layer(true);
            let s = fastrand::u32(9..21);
            let x = fastrand::i32(r.left..r.right) as f32;
            let y = fastrand::i32(r.top..r.bottom) as f32;
            paint(w, x as i32, y as i32, &art.flake(s), 190);
            ShowWindow(w, SW_SHOWNOACTIVATE);
            self.0.push((w, x, y, fastrand::f32() * 30. + 22.));
        }
        for (w, x, y, v) in &mut self.0 {
            *y += dt * *v;
            if *y > r.bottom as f32 {
                *y = r.top as f32;
                *x = fastrand::i32(r.left..r.right) as f32
            }
            SetWindowPos(
                *w,
                null_mut(),
                (*x + (*y / 55.).sin() * 14.) as i32,
                *y as i32,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOSIZE,
            );
        }
    }
}
#[test]
fn atlas() {
    let mut a = Art::new();
    assert_eq!(a.tiles.len(), 49);
    let mut contact=RgbaImage::new(980,980);
    for (i,tile) in a.tiles.iter().enumerate(){
        overlay(&mut contact,&thumbnail(tile,132,132),(i%7*140) as i64,(i/7*140) as i64);
    }
    contact.save("target/poses.png").unwrap();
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
    sheet.save("target/preview.png").unwrap()
}
