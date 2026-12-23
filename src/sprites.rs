use image::RgbaImage;
pub fn sprites() -> Vec<RgbaImage> {
    let mut a = image::load_from_memory(include_bytes!("../圣诞精灵全套表情动作贴纸图集.png"))
        .unwrap()
        .into_rgba8();
    let mut out = vec![];
    for y in 0..1024 {
        for x in 0..1536 {
            if a[(x, y)][3] < 80 {
                continue;
            }
            let mut stack = vec![(x, y)];
            let mut pts = vec![];
            let (mut l, mut r, mut b) = (x, x, y);
            while let Some((u, v)) = stack.pop() {
                if u >= 1536 || v >= 1024 || a[(u, v)][3] < 80 {
                    continue;
                }
                pts.push((u, v, a[(u, v)]));
                a[(u, v)][3] = 0;
                l = l.min(u);
                r = r.max(u);
                b = b.max(v);
                stack.extend([
                    (u.wrapping_sub(1), v),
                    (u + 1, v),
                    (u, v.wrapping_sub(1)),
                    (u, v + 1),
                ]);
            }
            if pts.len() < 800 {
                continue;
            }
            let mut tile = RgbaImage::new(r - l + 1, b - y + 1);
            for (u, v, c) in pts {
                tile[(u - l, v - y)] = c
            }
            out.push(tile)
        }
    }
    out
}
