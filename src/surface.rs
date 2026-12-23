use super::Config;
#[derive(Clone, Default)]
pub struct Surface {
    pub h: Vec<f32>,
    pub melt: f32,
}
impl Surface {
    pub fn resize(&mut self, width: i32) {
        let n = ((width.max(1) + 7) / 8) as usize;
        let old = self.h.len();
        if n == old {
            return;
        }
        self.h = (0..n)
            .map(|i| self.h.get(i * old / n).copied().unwrap_or(0.))
            .collect();
    }
    pub fn clear(&mut self) {
        self.h.fill(0.);
        self.melt = 0.;
    }
    pub fn tick(&mut self, c: &Config, dt: f32) {
        if c.accumulation == 0 {
            self.clear();
            return;
        }
        if dt <= 0. {
            return;
        }
        if !c.snow {
            if self.melt <= 0. {
                self.melt = 300.;
            }
            let k = (1. - dt / self.melt).max(0.);
            self.melt -= dt;
            for v in &mut self.h {
                *v *= k
            }
            return;
        }
        self.melt = 0.;
        let dh = 16. * (c.density as f32 / 16.).sqrt() * dt / (60. * c.minutes as f32);
        for (i, v) in self.h.iter_mut().enumerate() {
            let x = i as f32;
            *v = (*v + dh * (1. + 0.13 * (x * 0.31).sin() + 0.07 * (x * 0.84).cos())).min(20.);
        }
    }
    pub fn height(&self, x: f32) -> f32 {
        let t = (x / 8.).max(0.);
        let i = t as usize;
        let a = self.h.get(i).copied().unwrap_or(0.);
        a + (self.h.get(i + 1).copied().unwrap_or(a) - a) * t.fract()
    }
    pub fn impact(&mut self, x: f32) {
        let i = (x / 8.) as usize;
        if i > 0 && i + 1 < self.h.len() {
            let d = 0.001f32
                .min(self.h[i - 1])
                .min(self.h[i + 1])
                .min((20. - self.h[i]) * 0.5);
            self.h[i - 1] -= d;
            self.h[i + 1] -= d;
            self.h[i] += 2. * d;
        }
    }
    #[cfg(test)]
    pub fn depth(&self, center: i32) -> f32 {
        self.h
            .get((center / 8 - 10).max(0) as usize..(center / 8 + 10).max(0) as usize)
            .filter(|s| s.len() == 20)
            .map_or(0., |s| s.iter().sum::<f32>() / 20.)
    }
    pub fn nearest(&self, x: i32, need: f32) -> Option<i32> {
        self.h
            .windows(20)
            .enumerate()
            .filter(|(_, s)| s.iter().sum::<f32>() >= need * 20. - 0.001)
            .map(|(i, _)| i as i32 * 8 + 80)
            .min_by_key(|&p| (p - x).abs())
    }
    pub fn best(&self) -> f32 {
        self.h
            .windows(20)
            .map(|s| s.iter().sum::<f32>() / 20.)
            .fold(0., f32::max)
    }
    pub fn sweep(&mut self, center: i32) {
        let i = (center / 8 - 5).max(0) as usize;
        let mut dust = 0.;
        for v in self.h.iter_mut().skip(i).take(10) {
            *v *= 0.5;
            dust += *v
        }
        for j in [i.saturating_sub(1), i + 10] {
            if let Some(v) = self.h.get_mut(j) {
                *v = (*v + dust * 0.15).min(20.)
            }
        }
    }
    pub fn take(&mut self, x: i32, cells: usize, d: f32) {
        for v in self.h.iter_mut().skip((x / 8).max(0) as usize).take(cells) {
            *v = (*v - d).max(0.)
        }
    }
}
#[test]
fn hour() {
    let mut s = Surface::default();
    s.resize(1920);
    let mut c = Config::default();
    for sec in 1..=3600 {
        s.tick(&c, 1.);
        if [300, 900, 1800, 3600].contains(&sec) {
            assert!((s.h.iter().sum::<f32>() / 240. - 16. * sec as f32 / 3600.).abs() < 0.1)
        }
    }
    let x = s.nearest(450, 12.).unwrap();
    let old = s.depth(x);
    s.sweep(x);
    s.sweep(x);
    s.tick(&c, 1.);
    assert!(s.depth(x) < old - 3.);
    s.resize(2560);
    assert!(s.best() > 15.);
    c.snow = false;
    s.tick(&c, 150.);
    assert!(s.best() < 10.);
    s.tick(&c, 150.);
    assert_eq!(s.best(), 0.);
}
