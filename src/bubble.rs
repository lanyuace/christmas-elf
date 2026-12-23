use super::*;
use image::{Rgba, RgbaImage};
const WORDS: [&str; 19] = [
    "圣诞快乐呀！",
    "叮叮当，轮到你许愿啦",
    "你的圣诞袜挂好了吗？",
    "姜饼人偷偷笑了",
    "平安果分你一半",
    "今晚想听哪首圣诞歌？",
    "北极邮局来信啦",
    "愿你有个暖暖的圣诞节",
    "我替你留了一块姜饼",
    "圣诞雪落在帽尖啦",
    "接住一片圣诞雪！",
    "雪地里有鹿蹄印吗？",
    "星星该挂在最上面",
    "圣诞树亮起来啦！",
    "听，是驯鹿的铃声",
    "双击我拆礼物吧！",
    "给雪人系条红围巾吧",
    "雪球越滚越大啦",
    "给雪橇扫条路！",
];
#[derive(Clone)]
pub struct Bubble {
    recent: Vec<usize>,
    pub current: Option<usize>,
    age: f32,
    wait: f32,
    cool: f32,
}
impl Default for Bubble {
    fn default() -> Self {
        Self {
            recent: vec![],
            current: None,
            age: 0.,
            wait: fastrand::i32(45..=90) as f32,
            cool: 0.,
        }
    }
}
impl Bubble {
    #[cfg(test)]
    pub fn sample(&self) -> Option<(RgbaImage, f32)> {
        self.current.map(|id| {
            (
                unsafe { caption(WORDS[id], 14) },
                (self.age / 0.18).min((3.4 - self.age) / 0.22).clamp(0., 1.),
            )
        })
    }
    pub fn dismiss(&mut self) {
        if self.current.take().is_some() {
            self.wait = self.wait.max(45.)
        }
    }
    pub fn say(&mut self, id: Option<usize>, c: &Config) {
        if c.wishes == 0 || self.cool > 0. {
            return;
        }
        let end = if c.snow { 12 } else { 9 };
        let pick = id.filter(|i| !self.recent.contains(i)).or_else(|| {
            fastrand::choice(
                (0..end)
                    .filter(|i| !self.recent.contains(i))
                    .collect::<Vec<_>>(),
            )
        });
        if let Some(i) = pick {
            self.recent.push(i);
            if self.recent.len() > 8 {
                self.recent.remove(0);
            }
            self.age = 0.;
            self.cool = 60.;
            self.current = Some(i);
            self.wait = if c.wishes == 2 {
                fastrand::i32(600..=900)
            } else {
                fastrand::i32(180..=360)
            } as f32;
        }
    }
    pub fn tick(&mut self, c: &Config, dt: f32, idle: bool) {
        self.cool -= dt;
        self.age += dt;
        if self.age >= 3.4 || c.wishes == 0 {
            self.dismiss()
        }
        if idle {
            self.wait -= dt;
            if self.wait <= 0. {
                self.say(None, c)
            }
        }
    }
}
#[derive(Default)]
pub struct Label {
    window: HWND,
    key: Option<(usize, i32)>,
    im: RgbaImage,
}
pub fn placement(r: RECT, x: i32, y: i32, w: i32, h: i32, gap: i32) -> [i32; 2] {
    let side = y - h - gap < r.top;
    let left = if side {
        if x + w + gap * 9 < r.right {
            x + gap * 9
        } else {
            x - w - gap * 9
        }
    } else {
        x - w / 2
    };
    [
        left.clamp(r.left, (r.right - w).max(r.left)),
        (if side { y + gap } else { y - h - gap }).clamp(r.top, (r.bottom - h).max(r.top)),
    ]
}
impl Label {
    pub unsafe fn hide(&self) {
        if !self.window.is_null() {
            ShowWindow(self.window, SW_HIDE);
        }
    }
    pub unsafe fn draw(&mut self, b: &Bubble, r: RECT, x: i32, y: i32, scale: f32) {
        let Some(id) = b.current else {
            return self.hide();
        };
        let size = (14. * scale).round() as i32;
        if self.key != Some((id, size)) {
            self.im = caption(WORDS[id], size);
            self.key = Some((id, size));
        }
        if self.window.is_null() {
            self.window = layer(true)
        }
        let [l, t] = placement(
            r,
            x,
            y,
            self.im.width() as i32,
            self.im.height() as i32,
            (8. * scale) as i32,
        );
        let alpha = (255. * (b.age / 0.18).min((3.4 - b.age) / 0.22).clamp(0., 1.)) as u8;
        paint(self.window, l, t, &self.im, alpha);
        ShowWindow(self.window, SW_SHOWNOACTIVATE);
    }
}
impl Drop for Label {
    fn drop(&mut self) {
        unsafe {
            if !self.window.is_null() {
                DestroyWindow(self.window);
            }
        }
    }
}
unsafe fn caption(s: &str, size: i32) -> RgbaImage {
    let w = (s.chars().count() as i32 + 2) * size;
    let h = size * 5 / 2;
    let mut im = RgbaImage::new(w as u32, h as u32);
    let dc = CreateCompatibleDC(null_mut());
    let mut info: BITMAPINFO = zeroed();
    let bi = &mut info.bmiHeader;
    bi.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bi.biWidth = w;
    bi.biHeight = -h;
    bi.biPlanes = 1;
    bi.biBitCount = 32;
    let mut bits = null_mut();
    let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if bmp.is_null() {
        DeleteDC(dc);
        return im;
    }
    let old = SelectObject(dc, bmp);
    let font = CreateFontW(
        -size,
        0,
        0,
        0,
        500,
        0,
        0,
        0,
        1,
        0,
        0,
        4,
        0,
        wide("Microsoft YaHei UI").as_ptr(),
    );
    let prev = SelectObject(dc, font);
    PatBlt(dc, 0, 0, w, h, WHITENESS);
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: w,
        bottom: h,
    };
    DrawTextW(
        dc,
        wide(s).as_ptr(),
        -1,
        &mut rect,
        DT_CENTER | DT_SINGLELINE | DT_VCENTER,
    );
    GdiFlush();
    let buf = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize);
    for (x, y, p) in im.enumerate_pixels_mut() {
        let x = x as i32;
        let y = y as i32;
        let dx = x - x.clamp(size, w - size);
        let dy = y - y.clamp(size, h - size);
        let d = ((dx * dx + dy * dy) as f32).sqrt();
        if d <= size as f32 {
            let a = buf[(y * w + x) as usize] & 255;
            *p = if d > size as f32 - 1. {
                Rgba([159, 104, 72, 200])
            } else {
                Rgba([
                    (74 + 181 * a / 255) as u8,
                    (42 + 207 * a / 255) as u8,
                    (32 + 201 * a / 255) as u8,
                    252,
                ])
            }
        }
    }
    SelectObject(dc, prev);
    SelectObject(dc, old);
    DeleteObject(font);
    DeleteObject(bmp);
    DeleteDC(dc);
    im
}
#[test]
fn rotation() {
    let mut b = Bubble::default();
    let c = Config::default();
    for _ in 0..100 {
        let prev = b.recent.clone();
        b.tick(&c, 1000., true);
        assert!(!prev.contains(&b.current.unwrap()));
    }
    for s in WORDS {
        assert!(s.chars().count() <= 16)
    }
    for x in [-1000, -1] {
        for y in [-100, 799] {
            let [l, t] = placement(
                RECT {
                    left: -1000,
                    top: -100,
                    right: 0,
                    bottom: 800,
                },
                x,
                y,
                200,
                35,
                8,
            );
            assert!((-1000..=-200).contains(&l) && (-100..=765).contains(&t))
        }
    }
}
#[test]
fn rendered_messages() {
    let mut b = Bubble::default();
    let mut c = Config::default();
    b.say(Some(15), &c);
    assert_eq!(b.current, Some(15));
    b.tick(&c, 3.5, false);
    b.say(None, &c);
    assert_eq!(b.current, None);
    b.tick(&c, 57., false);
    b.say(None, &c);
    assert!(b.current.is_some());
    c.wishes = 0;
    b.tick(&c, 0., true);
    assert_eq!(b.current, None);
    for size in [14, 21, 28] {
        for word in WORDS {
            let im = unsafe { caption(word, size) };
            assert!(
                im.pixels().filter(|p| p[3] > 200 && p[0] < 130).count() > 20,
                "{word}"
            );
        }
    }
}
