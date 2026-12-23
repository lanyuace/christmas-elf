use super::*;
use bubble::Bubble;
use props::{Kind::*, Props};
use surface::Surface;
use weather::Canvas;
pub const DECOR: usize = 100;
pub const RIDE: usize = 101;
pub const SWEEP: usize = 102;
pub const ROLL: usize = 103;
pub const BUILD: usize = 104;
pub const VISIT: usize = 105;
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
#[derive(Clone)]
pub struct Scene {
    pub snow: Surface,
    pub bubble: Bubble,
    pub tree: Option<f32>,
    pub stage: u8,
    pub gift: f32,
    pub cooldown: f32,
    pub ball: Option<(f32, f32)>,
    pub man: Option<(f32, f32)>,
    pub job: usize,
    pub time: f32,
    target: f32,
    elapsed: f32,
    auto: f32,
    rest: f32,
    played: Vec<usize>,
    fed: bool,
    sent: bool,
    call: bool,
    pub center: [f32; 2],
    pub size: [f32; 2],
    pub unit: f32,
    pub preview: Option<Box<(Scene, Pet)>>,
    demo: f32,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            snow: Surface::default(),
            bubble: Bubble::default(),
            tree: None,
            stage: 0,
            gift: 0.,
            cooldown: 0.,
            ball: None,
            man: None,
            job: 0,
            time: 0.,
            target: 0.,
            elapsed: 0.,
            auto: 100.,
            rest: 0.,
            played: vec![],
            fed: false,
            sent: false,
            call: false,
            center: [0.; 2],
            size: [0.; 2],
            unit: 1.,
            preview: None,
            demo: 0.,
        }
    }
}
impl Scene {
    // A job holds contact positions in the previous monitor's coordinate system.
    // Preserve committed snow changes but discard all uncommitted contacts.
    pub fn work_area_changed(&mut self, p: &mut Pet) {
        self.restore(p);
        self.stop(p);
        self.tree = None;
        self.bubble.dismiss();
    }
    pub fn layout(&mut self, c: &Config, width: f32, height: f32, unit: f32, home: [f32; 2]) {
        if self.size != [width, height] || self.unit != unit {
            self.tree = None;
            let ratio = width / self.size[0].max(1.);
            self.target *= ratio;
            for obj in [&mut self.ball, &mut self.man].into_iter().flatten() {
                obj.0 *= ratio
            }
            self.size = [width, height];
            self.unit = unit;
            self.snow.resize(width.ceil() as i32)
        }
        if self.job == 0 {
            self.center = home
        }
        if !c.tree && self.preview.is_none() {
            self.tree = None
        } else if self.tree.is_none() {
            let pad = self.tree_size() * 0.44 + 12.;
            let d = pad + 78. * unit;
            self.tree = [home[0] - d, home[0] + d, pad, width - pad]
                .into_iter()
                .find(|&x| {
                    x >= pad
                        && x <= width - pad
                        && (home[0] - x).abs() >= d - 1.
                        && self.man.is_none_or(|m| (m.0 - x).abs() > pad + 55.)
                });
        }
    }
    fn tree_size(&self) -> f32 {
        (125. * self.unit).clamp(80., 180.)
    }
    pub fn need(&self, k: usize) -> f32 {
        match k {
            SWEEP => 3.,
            ROLL => 7.,
            BUILD if self.ball.is_some() => 8.,
            BUILD => 12.,
            _ => 0.,
        }
    }
    pub fn reason(&self, k: usize, c: &Config) -> String {
        match k {
            DECOR if !c.tree => "请先打开圣诞树".into(),
            RIDE if !c.sleigh => "送礼已关闭".into(),
            RIDE if self.gift > 0. => "双击我拆礼物".into(),
            RIDE if self.cooldown > 0. || self.job == RIDE => {
                format!("{} 秒", self.cooldown.ceil().max(1.))
            }
            ROLL if self.ball.is_some() => "已有雪球".into(),
            SWEEP..=BUILD if c.accumulation == 0 => "积雪已关闭".into(),
            SWEEP..=BUILD if self.snow.best() < self.need(k) => {
                format!("还差 {:.1} 像素雪", self.need(k) - self.snow.best())
            }
            _ => String::new(),
        }
    }
    pub fn clear(&mut self, p: &mut Pet) {
        self.restore(p);
        self.snow.clear();
        self.ball = None;
        self.man = None;
        if self.job >= SWEEP {
            self.stop(p)
        }
    }
    pub fn stop(&mut self, p: &mut Pet) {
        if self.job != 0 {
            p.start(Idle)
        }
        self.job = 0;
        self.time = 0.;
    }
    pub fn restore(&mut self, p: &mut Pet) {
        if let Some(old) = self.preview.take() {
            (*self, *p) = *old
        }
    }
    pub fn demo(&mut self, p: &mut Pet, c: &Config) {
        if self.preview.is_some() {
            self.restore(p);
            return;
        }
        let old = Box::new((self.clone(), p.clone()));
        self.preview = Some(old);
        self.demo = 0.;
        self.snow.h.fill(16.);
        self.man = None;
        self.ball = None;
        self.gift = 0.;
        self.stage = 3;
        self.cooldown = 0.;
        self.call = false;
        self.bubble = Bubble::default();
        self.start(BUILD, p, c, true);
    }
    fn decorate(&mut self, c: &Config) {
        if !c.tree {
            return;
        }
        self.stage = (self.stage + 1).min(3);
        if self.stage == 3 && !self.sent && c.sleigh {
            self.call = true
        }
        self.bubble
            .say(Some(if self.stage == 3 { 13 } else { 12 }), c)
    }
    pub fn interaction(&mut self, a: pet::Action, p: &mut Pet, c: &Config) {
        self.restore(p);
        self.stop(p);
        match a {
            pet::Action::Gift => {
                self.gift = 0.;
                self.decorate(c);
                self.bubble.say(None, c)
            }
            Feed(_) => self.fed = fastrand::f32() < 0.3,
            Wake if self.snow.best() >= 12. => self.bubble.say(Some(16), c),
            _ => (),
        }
    }
    pub fn start(&mut self, k: usize, p: &mut Pet, c: &Config, manual: bool) {
        if self.preview.is_none() && !self.reason(k, c).is_empty() {
            return;
        }
        self.stop(p);
        let x = self.center[0];
        self.target = match k {
            DECOR => self.tree.unwrap_or(x),
            RIDE => {
                self.sent = true;
                self.call = false;
                self.cooldown = 30.;
                self.tree.unwrap_or(x)
            }
            VISIT => self.man.map_or(x, |m| m.0),
            _ => {
                let near = if k == BUILD {
                    self.ball.map_or(x, |b| b.0)
                } else {
                    x
                };
                let margin = if k == ROLL { 90. } else { 54. };
                let pos = self
                    .snow
                    .h
                    .windows(20)
                    .enumerate()
                    .filter(|(_, s)| s.iter().sum::<f32>() >= self.need(k) * 20. - 0.001)
                    .map(|(i, _)| i as i32 * 8 + 80)
                    .filter(|&pos| {
                        let dir = if pos as f32 > self.size[0] / 2. {
                            1.
                        } else {
                            -1.
                        };
                        let reach = match k {
                            BUILD => 60. * self.unit + 37.,
                            ROLL => 46. * self.unit + 85.,
                            _ => 62. * self.unit,
                        };
                        let start = pos as f32 - dir * reach;
                        let safe = |x: f32| {
                            x >= margin
                                && x <= self.size[0] - margin
                                && self.tree.is_none_or(|a| {
                                    (a - x).abs() > self.tree_size() * 0.43 + margin
                                })
                        };
                        safe(start) && safe(pos as f32)
                    })
                    .min_by_key(|&pos| (pos - near as i32).abs());
                let Some(pos) = pos.or_else(|| self.snow.nearest(near as i32, self.need(k))) else {
                    p.start(Catch);
                    return;
                };
                pos as f32
            }
        };
        self.job = k;
        self.time = 0.;
        if manual {
            p.quiet = 0.
        }
        p.start(pet::Action::Scene(6, false));
    }
    fn duration(&self) -> f32 {
        match self.job {
            DECOR => 4.,
            RIDE => 6.6,
            SWEEP => 4.,
            ROLL => 5.,
            BUILD => 8.,
            _ => 3.,
        }
    }
    fn dir(&self) -> f32 {
        if self.target > self.size[0] / 2. {
            1.
        } else {
            -1.
        }
    }
    pub fn advance(&mut self, c: &Config, p: &mut Pet, home: [f32; 2], dt: f32, desktop: bool) {
        let preview = self.preview.is_some();
        if preview {
            let was = self.demo;
            self.demo += dt;
            if self.demo >= 15. {
                self.restore(p);
                return;
            }
            if was < 8. && self.demo >= 8. {
                self.start(RIDE, p, c, true)
            }
        } else {
            self.snow.tick(c, dt);
            if c.accumulation == 0 {
                self.clear(p)
            }
            if !c.sleigh {
                self.call = false;
                if self.job == RIDE {
                    self.stop(p)
                }
            }
            if !c.tree && self.job == DECOR {
                self.stop(p)
            }
        }
        self.elapsed += dt;
        let idle = p.act == Idle;
        if matches!(p.act, Sleep | Drag | Doze) {
            self.bubble.dismiss()
        } else {
            self.bubble.tick(c, dt, idle)
        }
        self.gift = (self.gift - dt).max(0.);
        self.cooldown -= dt;
        for obj in [&mut self.ball, &mut self.man] {
            if let Some((_, life)) = obj {
                *life -= dt;
                if !c.snow && !preview {
                    *life = life.min(self.snow.melt.max(0.))
                }
                if *life <= 0. {
                    *obj = None
                }
            }
        }
        self.auto -= dt;
        self.rest -= dt;
        if idle && desktop && !preview {
            if self.call && self.cooldown <= 0. && self.gift <= 0. {
                self.start(RIDE, p, c, false)
            } else if self.fed && c.tree {
                self.fed = false;
                self.start(DECOR, p, c, false)
            } else if c.play && p.quiet >= 15. && self.auto <= 0. && self.rest <= 0. {
                self.auto = fastrand::i32(90..=150) as f32;
                let mut choices = vec![BUILD, ROLL, SWEEP];
                if self.man.is_some() {
                    choices[0] = VISIT
                }
                choices.retain(|&k| self.reason(k, c).is_empty());
                choices.sort_by_key(|k| self.played.contains(k));
                if let Some(&k) = choices.first() {
                    if !self.played.contains(&k) {
                        self.played.push(k)
                    }
                    self.rest = 180.;
                    self.start(k, p, c, false)
                }
            }
        }
        if self.job == 0 {
            self.center = home;
            return;
        }
        if !desktop && !preview && self.job != RIDE {
            self.stop(p);
            self.center = home;
            return;
        }
        let before = self.time;
        self.time += dt * if preview { 1. } else { c.speed as f32 / 100. };
        let t = self.time;
        let d = self.dir();
        let x = self.target;
        let u = self.unit;
        let cross = |v: f32| before < v && t >= v;
        let end = self.duration();
        let approach = smooth(t / 0.65).min(smooth((end - t) / 0.65));
        let hand = x - d * match self.job {
            DECOR => 48. * u + self.tree_size() * 0.2,
            BUILD | VISIT => 60. * u + 37.,
            SWEEP => 62. * u,
            _ => 46. * u,
        };
        let floor = self.size[1] - self.snow.height(hand) * 0.65;
        let mut dest = hand;
        let mut pose = match self.job {
            DECOR => {
                if cross(2.3) {
                    self.decorate(c)
                }
                if t < 1.4 {
                    6
                } else if t < 2.5 {
                    45
                } else if t < 3. {
                    6
                } else {
                    9
                }
            }
            RIDE => {
                if cross(4.6) {
                    self.gift = 30.;
                    self.bubble.say(Some(15), c)
                }
                if t < 0.6 {
                    42
                } else if t < 4.4 {
                    6
                } else if t < 4.8 {
                    21
                } else if t < 5.4 {
                    18
                } else if (t * 5.) as i32 % 2 == 0 {
                    9
                } else {
                    10
                }
            }
            SWEEP => {
                for v in [1.4, 2.6] {
                    if cross(v) {
                        self.snow.sweep(x as i32);
                        self.bubble.say(Some(18), c)
                    }
                }
                if t < 1. {
                    6
                } else if t < 3.2 {
                    21
                } else {
                    13
                }
            }
            ROLL => {
                let step = |a: f32| ((a - 0.9) / 3.2 * 20.).clamp(0., 20.) as usize;
                for i in step(before)..step(t) {
                    self.snow.take(
                        x as i32 - 80 + if d > 0. { i } else { 19 - i } as i32 * 8,
                        1,
                        4.,
                    )
                }
                dest += d * (((t - 0.9) / 3.2).clamp(0., 1.) * 149. - 85.);
                if cross(4.1) {
                    self.ball = Some((x + d * 80., 90.));
                    self.bubble.say(Some(17), c)
                }
                if t < 4.1 {
                    21
                } else {
                    1
                }
            }
            BUILD => {
                if cross(2.) {
                    let used = self.ball.take().is_some();
                    self.snow
                        .take(x as i32 - 80, 20, if used { 5. } else { 8. });
                    self.man = Some((x, 600.))
                }
                if cross(6.) {
                    self.bubble.say(Some(16), c)
                }
                if t < 2. {
                    21
                } else if t < 4. {
                    6
                } else if t < 6. {
                    8
                } else {
                    9
                }
            }
            _ => {
                if t < 1.6 {
                    6
                } else {
                    1
                }
            }
        };
        if self.job == RIDE {
            self.center = home
        } else {
            let margin = (96. * u).min(self.size[0] / 2.);
            dest = dest.clamp(margin, self.size[0] - margin);
            self.center = [
                home[0] + (dest - home[0]) * approach,
                home[1] + (floor - home[1]) * approach
                    - 24. * (approach * std::f32::consts::PI).sin(),
            ];
            if approach < 0.99 {
                pose = 49 + (((self.center[0] - home[0]).abs() / 7.) as usize % 8)
            }
        }
        p.act = pet::Action::Scene(
            pose,
            if self.job == RIDE {
                x < home[0]
            } else if pose >= 49 {
                (dest < home[0]) != (t > end - 0.65)
            } else {
                d < 0.
            },
        );
        if t >= end {
            self.stop(p);
            self.center = home
        }
    }
    pub fn effects(&self, v: &mut Canvas, props: &mut Props, p: &Pet) {
        let [x, y] = self.center;
        let t = p.t;
        let u = self.unit;
        let mut emit = |kind, x: f32, y: f32, h: f32, a: f32| {
            if a > 0. {
                v.image(
                    x,
                    y,
                    props.get(kind, (h * v.scale).round() as i32, false),
                    a.min(1.),
                )
            }
        };
        match p.act {
            Catch => {
                let q = smooth(t / 0.85);
                emit(
                    Crystal,
                    x - u * 51.,
                    y - u * (180. - 111. * q),
                    16. * u,
                    (1.2 - t) * 4.,
                )
            }
            Shake => {
                for j in -4..=4 {
                    let k = j as f32;
                    let q = (t - k.abs() * 0.08).max(0.);
                    emit(
                        Puff,
                        x + u * k * (9. + q * 13.),
                        y - u * (130. + 28. * (q * 5.).sin() - 35. * q),
                        u * 8.,
                        (1. - q) * q * 3.,
                    )
                }
            }
            Warm => {
                for j in 0..3 {
                    let q = (t - j as f32 * 0.24).clamp(0., 1.);
                    emit(
                        Puff,
                        x + u * (16. + q * 38.),
                        y - u * (60. + 30. * q),
                        u * (12. + 16. * q),
                        q * (1. - q) * 2.5,
                    )
                }
            }
            _ => (),
        }
    }
    pub fn draw(&self, v: &mut Canvas, props: &mut Props, ground: bool) {
        let [w, h] = self.size;
        let t = self.time;
        let d = self.dir();
        let x = self.target;
        let mut draw = |k, x: f32, y: f32, height: f32, flip, alpha: f32| {
            let tile = props.get(k, (height * v.scale).round() as i32, flip);
            v.image(x, y, tile, alpha)
        };
        if ground {
            if let Some(a) = self.tree {
                let glow = if self.job == DECOR && t > 2.3 {
                    1. + 0.06 * ((t - 2.3) * 8.).sin().max(0.)
                } else {
                    1.
                };
                draw(
                    Tree(self.stage),
                    a,
                    h - self.snow.height(a) * 0.5,
                    self.tree_size() * glow,
                    false,
                    1.,
                )
            } else if self.job == DECOR {
                draw(
                    Tree(self.stage),
                    self.center[0] + 35. * self.unit,
                    self.center[1] - 35. * self.unit,
                    44. * self.unit,
                    false,
                    1.,
                )
            }
            if let Some((a, life)) = self.man {
                let stage = if self.job == BUILD && t < 6. {
                    if t < 3.7 {
                        0
                    } else if t < 5. {
                        1
                    } else {
                        2
                    }
                } else if self.job == VISIT && (t * 5.) as i32 % 3 == 1 {
                    4
                } else {
                    3
                };
                draw(
                    Man(stage),
                    a,
                    h - self.snow.height(a) * 0.5,
                    104. * (life / 20.).min(1.),
                    false,
                    1.,
                )
            }
            if let Some((a, life)) = self.ball {
                draw(
                    Ball(1),
                    a,
                    h - self.snow.height(a),
                    32.,
                    false,
                    (life / 3.).min(1.),
                )
            }
            match self.job {
                SWEEP if (0.7..3.3).contains(&t) => {
                    draw(
                        Broom((((t - 0.7) * 5.24).cos() * -3. + 3.) as u8),
                        x,
                        h - self.snow.height(x) * 0.45,
                        50. * self.unit,
                        d < 0.,
                        1.,
                    );
                    for contact in [1.4, 2.6] {
                        let age = (t - contact) / 0.45;
                        if (0.0..1.0).contains(&age) {
                            for j in 1..=6 {
                                let a = j as f32;
                                draw(
                                    Puff,
                                    x + d * (12. + age * a * 8.),
                                    h - 8. - (age * std::f32::consts::PI).sin() * (5. + a * 4.),
                                    5. + a,
                                    false,
                                    1. - age,
                                )
                            }
                        }
                    }
                }
                ROLL if (0.65..4.1).contains(&t) => {
                    let k = ((t - 0.9) / 3.2).clamp(0., 1.);
                    let a = x + d * (k * 160. - 80.);
                    draw(
                        Ball((k * 38.) as u8 % 8),
                        a,
                        h - self.snow.height(a),
                        10. + 22. * k,
                        d < 0.,
                        1.,
                    )
                }
                BUILD if (0.7..2.).contains(&t) => draw(
                    Ball((t * 9.) as u8 % 8),
                    x - d * 25. * (2. - t),
                    h,
                    35. + (t - 0.7) * 20.,
                    false,
                    1.,
                ),
                BUILD if (2.1..3.7).contains(&t) => {
                    let k = smooth((t - 2.1) / 1.6);
                    let a = x - d * 25. * (1. - k);
                    let y = h - 47. * k;
                    draw(Ball(0), a, y, 45., false, 1.);
                }
                BUILD if (3.7..6.).contains(&t) => {
                    let k = smooth((t - 3.7) / 0.45).min(smooth((6. - t) / 0.4));
                    if t > 5. {
                        draw(Scarf, x - d * 14. * (6. - t), h - 21., 50., d < 0., k)
                    }
                }
                _ => (),
            }
        }
        let drop = self
            .tree
            .map_or(
                self.center[0] + if self.center[0] > w / 2. { -64. } else { 64. },
                |a| a + if a > w / 2. { -48. } else { 48. },
            )
            .clamp(22., (w - 22.).max(22.));
        let floor = if ground { h - 6. } else { self.center[1] };
        if self.job == RIDE && t >= 0.6 {
            let short = w < 640. * self.unit;
            let flip = drop < w / 2.;
            let entry = if flip { w + 140. } else { -140. };
            let exit = if flip { -140. } else { w + 140. };
            let stop = drop.clamp(0.2 * w, 0.8 * w);
            let k = smooth((t - 0.6) / 3.);
            let out = smooth((t - 4.6) / 2.);
            let a = entry + (stop - entry) * k + (exit - stop) * out;
            let y = (floor - 140. - 60. * (k * std::f32::consts::PI).sin() - 100. * out).max(110.);
            draw(Sled((t * 12.) as u8 % 8, short), a, y, 105., flip, 1.);
            if (3.6..4.6).contains(&t) {
                let q = (t - 3.6).powi(2);
                draw(
                    props::Kind::Gift,
                    stop + (drop - stop) * q,
                    y + (floor - y) * q,
                    44.,
                    false,
                    1.,
                )
            }
        }
        if self.gift > 0. {
            draw(
                props::Kind::Gift,
                drop,
                floor,
                44.,
                false,
                self.gift.min(1.),
            )
        }
        if ground {
            let u = self.unit;
            let shoulder =
                |height: f32| [self.center[0] + d * 21. * u, self.center[1] - height * u];
            let contact = match self.job {
                SWEEP if (0.7..3.3).contains(&t) => {
                    let angle = ((t - 0.7) * 5.24).cos() * -3. + 3.;
                    Some((
                        shoulder(22.),
                        [
                            x + d * (-14. + angle * 1.2) * u,
                            h - 31. * u - self.snow.height(x) * 0.45,
                        ],
                    ))
                }
                ROLL if (0.9..4.1).contains(&t) => {
                    let k = ((t - 0.9) / 3.2).clamp(0., 1.);
                    let a = x + d * (k * 160. - 80.);
                    Some((
                        shoulder(23.),
                        [
                            a - d * (5. + 11. * k),
                            h - self.snow.height(a) - 6. - 11. * k,
                        ],
                    ))
                }
                BUILD if (2.1..3.7).contains(&t) => {
                    let k = smooth((t - 2.1) / 1.6);
                    Some((shoulder(43.), [x - d * (46. - 25. * k), h - 47. * k - 16.]))
                }
                BUILD if (3.7..6.).contains(&t) => {
                    let k = smooth((t - 3.7) / 1.1);
                    let y = h - 60. - 22. * k + 25. * smooth((t - 5.) / 0.8);
                    Some((
                        shoulder(43.),
                        [x - d * (31. - 26. * k + 20. * smooth((t - 5.) / 0.8)), y],
                    ))
                }
                VISIT if (0.65..1.6).contains(&t) => {
                    Some((shoulder(43.), [x - d * 24., h - 49. - 5. * (t * 8.).sin()]))
                }
                _ => None,
            };
            if let Some((a, b)) = contact {
                props::reach(v, a, b, u)
            }
        }
    }
}
#[test]
fn interrupted_contacts() {
    let c = Config {
        play: false,
        ..Config::default()
    };
    let home = [600., 500.];
    for (action, contact) in [(SWEEP, 1.4), (ROLL, 1.06), (BUILD, 2.)] {
        for before in [true, false] {
            let mut p = Pet::new();
            let mut s = Scene::default();
            s.layout(&c, 1200., 700., 1., home);
            s.snow.h.fill(16.);
            s.start(action, &mut p, &c, true);
            s.advance(
                &c,
                &mut p,
                home,
                contact + if before { -0.01 } else { 0.01 },
                true,
            );
            let saved = s.snow.h.clone();
            assert_eq!(saved.iter().any(|v| *v < 16.), !before);
            for _ in 0..600 {
                s.advance(&c, &mut p, home, 0., true)
            }
            assert_eq!(s.snow.h, saved);
            let mut cleared = s.clone();
            cleared.clear(&mut p.clone());
            assert_eq!(cleared.job, 0);
            assert!(cleared.snow.h.iter().all(|v| *v == 0.));
            assert!(cleared.ball.is_none() && cleared.man.is_none());
            let mut dragged = s.clone();
            let mut other = p.clone();
            dragged.stop(&mut other);
            other.interact(Drag);
            dragged.advance(&c, &mut other, home, 0., true);
            assert_eq!(dragged.snow.h, saved);
            assert_eq!(other.act, Drag);
            s.work_area_changed(&mut p);
            assert_eq!(s.snow.h, saved);
            assert_eq!(s.job, 0);
            assert_eq!(p.act, Idle);
            s.layout(&c, 800., 540., 1., home);
            let resampled = s.snow.h.clone();
            s.advance(&c, &mut p, home, 0.1, true);
            assert!(s
                .snow
                .h
                .iter()
                .zip(resampled)
                .all(|(&a, b)| a >= b && a - b < 0.001));
        }
    }
}
#[test]
fn contacts_and_preview() {
    let mut p = Pet::new();
    let mut s = Scene::default();
    let c = Config::default();
    let home = [460., 400.];
    s.layout(&c, 960., 540., 1., home);
    s.snow.h.fill(16.);
    s.start(SWEEP, &mut p, &c, true);
    s.advance(&c, &mut p, home, 1., true);
    assert!(s.snow.depth(464) >= 16.);
    s.advance(&c, &mut p, home, 0.5, true);
    assert!(s.snow.depth(464) < 14.);
    s.stop(&mut p);
    let saved = s.snow.h.clone();
    s.demo(&mut p, &c);
    for _ in 0..151 {
        s.advance(&c, &mut p, home, 0.1, true);
        if s.preview.is_none() {
            break;
        }
    }
    assert!(s.preview.is_none());
    assert_eq!(s.snow.h, saved);
    assert_eq!(s.gift, 0.);
}
#[test]
fn play_transactions() {
    for speed in [50, 100, 200] {
        let c = Config {
            speed,
            ..Config::default()
        };
        let home = [600., 500.];
        let mut p = Pet::new();
        let mut s = Scene::default();
        s.layout(&c, 1240., 700., 1., home);
        s.snow.h.fill(16.);
        let step = |s: &mut Scene, p: &mut Pet, t: f32| {
            s.advance(&c, p, home, t * 100. / speed as f32, true)
        };
        s.start(ROLL, &mut p, &c, true);
        step(&mut s, &mut p, 0.7);
        assert!(s.ball.is_none());
        step(&mut s, &mut p, 3.5);
        assert!(s.ball.is_some());
        assert_eq!(s.snow.h.iter().filter(|&&v| v < 15.).count(), 20);
        s.stop(&mut p);
        s.start(BUILD, &mut p, &c, true);
        step(&mut s, &mut p, 1.95);
        assert!(s.ball.is_some());
        assert!(s.man.is_none());
        step(&mut s, &mut p, 0.1);
        assert!(s.ball.is_none());
        assert!(s.man.is_some());
        let sum = s.snow.h.iter().sum::<f32>();
        s.stop(&mut p);
        step(&mut s, &mut p, 0.5);
        assert!(s.snow.h.iter().sum::<f32>() >= sum);
        s.clear(&mut p);
        assert_eq!(s.snow.best(), 0.);
        assert!(s.man.is_none());
    }
}
#[test]
fn delivery() {
    let c = Config::default();
    let mut p = Pet::new();
    let mut s = Scene::default();
    let home = [750., 650.];
    s.layout(&c, 960., 700., 1., home);
    for _ in 0..3 {
        s.start(DECOR, &mut p, &c, true);
        s.advance(&c, &mut p, home, 4., true);
    }
    assert_eq!(s.stage, 3);
    s.advance(&c, &mut p, home, 0.05, true);
    assert_eq!(s.job, RIDE);
    s.advance(&c, &mut p, home, 4.7, true);
    assert!(s.gift > 0.);
    let old = s.time;
    s.start(RIDE, &mut p, &c, true);
    assert_eq!(s.time, old);
    s.interaction(pet::Action::Gift, &mut p, &c);
    assert_eq!(s.gift, 0.);
    assert!(!s.call);
    assert!(!s.reason(RIDE, &c).is_empty());
    s.advance(&c, &mut p, home, 31., true);
    assert!(s.reason(RIDE, &c).is_empty());
    s.start(RIDE, &mut p, &c, true);
    s.advance(&c, &mut p, home, 7., true);
    s.advance(&c, &mut p, home, 31., true);
    assert_eq!(s.gift, 0.);
    assert_eq!(s.job, 0);
}
