use Action::*;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Idle,
    Walk,
    Run,
    Jump,
    Sleep,
    Wake,
    Happy,
    Drag,
    Feed(usize),
    Gift,
    Dance,
    Welcome,
    Bye,
    Look(usize),
    Scene(usize, bool),
    Land,
    Doze,
    Hug,
    Catch,
    Shake,
    Warm,
    Ribbon,
    Wave,
    Track(bool),
}
#[derive(Clone)]
pub struct Pet {
    pub act: Action,
    pub t: f32,
    pub dir: i32,
    pub quiet: f32,
    walk: f32,
    jump: f32,
    look: f32,
    blink: f32,
    pub dx: f32,
    pub stride: f32,
    pub turn: f32,
    pub blend: f32,
    pub previous: usize,
    recent: Vec<Action>,
}
impl Pet {
    pub fn new() -> Self {
        Self {
            act: Welcome,
            t: 0.,
            dir: -1,
            quiet: 0.,
            walk: range(20, 45),
            jump: range(60, 120),
            look: range(10, 25),
            blink: range(3, 8),
            dx: 0.,
            stride: 0.,
            turn: 0.,
            recent: vec![],
            blend: 0.,
            previous: 0,
        }
    }
    pub fn start(&mut self, a: Action) {
        self.previous = self.frame().0;
        self.blend = if matches!(
            a,
            Drag | Bye | Jump | Land | Scene(..) | Sleep | Doze | Wake
        ) {
            0.
        } else {
            0.14
        };
        if matches!(a, Walk | Run) {
            self.stride = 0.;
        }
        self.turn = 0.;
        self.t = 0.;
        self.act = a
    }
    pub fn interact(&mut self, a: Action) {
        self.quiet = 0.;
        self.start(a)
    }
    pub fn step(&mut self, dt: f32, speed: f32) {
        let d = dt * speed;
        self.blend = (self.blend - d).max(0.);
        self.t += d;
        if matches!(self.act, Drag | Sleep | Bye | Scene(..)) {
            return;
        }
        self.quiet += dt;
        self.walk -= dt;
        self.jump -= dt;
        self.look -= dt;
        self.blink -= dt;
        if self.act == Idle {
            if self.quiet >= 298.8 {
                self.start(Doze)
            } else if self.walk <= 0. {
                self.walk = range(20, 45);
                self.dir = if fastrand::bool() { 1 } else { -1 };
                self.start(if fastrand::u8(0..5) == 0 { Run } else { Walk })
            } else if self.jump <= 0. {
                self.jump = range(60, 120);
                self.start(Jump)
            } else if self.look <= 0. {
                self.look = range(10, 25);
                self.gesture(false, false)
            } else if self.blink < -0.16 {
                self.blink = range(3, 8)
            }
        } else {
            if matches!(self.act, Walk | Run) {
                let run = self.act == Run;
                let end = if run { 2. } else { 4. };
                let k = (self.t.min(end - self.t) / 0.13).clamp(0., 1.);
                self.turn = (self.turn - d).max(0.);
                let dist = d
                    * if run { 135. } else { 53. }
                    * k
                    * k
                    * (3. - 2. * k)
                    * (1. - self.turn / 0.16);
                self.dx += dist * self.dir as f32;
                self.stride += dist;
            }
            if self.t
                >= match self.act {
                    Walk => 4.,
                    Run => 2.,
                    Jump => 0.85,
                    Land => 0.28,
                    Doze => 1.2,
                    Dance | Gift => 3.4,
                    Feed(_) => 2.4,
                    _ => 1.7,
                }
            {
                self.start(if self.act == Doze { Sleep } else { Idle })
            }
        }
    }
    pub fn gesture(&mut self, snow: bool, tree: bool) {
        let mut choices = vec![Look(2), Look(6), Look(11), Look(17), Look(45), Wave];
        if snow {
            choices.extend([Catch, Shake, Warm]);
        }
        if tree {
            choices.push(Ribbon)
        }
        choices.retain(|a| !self.recent.contains(a));
        if let Some(a) = fastrand::choice(choices) {
            self.recent.push(a);
            if self.recent.len() > 3 {
                self.recent.remove(0);
            }
            self.start(a)
        }
    }
    // Pose, vertical lift, horizontal reflection, optional prop and height.
    pub fn frame(&self) -> (usize, i32, bool, Option<(usize, i32)>) {
        let t = self.t;
        let beat = (t * 4.) as usize;
        let bob = |rate: f32, h: f32| ((t * rate).sin().abs() * h) as i32;
        let (id, y, prop) = match self.act {
            Idle => (usize::from(self.blink <= 0.), bob(1., 3.), None),
            Walk | Run => {
                let phase = ((self.stride / 7.) as usize) % 8;
                (
                    if self.turn > 0.08 || t < 0.075 {
                        0
                    } else if self.turn > 0. || t < 0.13 {
                        6
                    } else {
                        49 + phase
                    },
                    0,
                    None,
                )
            }
            Jump => (
                if t < 0.12 || t > 0.68 {
                    1
                } else if t < 0.18 || t > 0.62 {
                    14
                } else {
                    12
                },
                {
                    let u = if t < 0.38 {
                        (0.38 - t) / 0.26
                    } else {
                        (t - 0.38) / 0.30
                    };
                    (65. * (1. - u * u)).max(0.) as i32
                },
                Some((38, 120 + (t * 65.) as i32)),
            ),
            Sleep => (24, bob(0.85, 2.), None),
            Doze => (
                if t < 0.3 {
                    17
                } else if t < 0.7 {
                    21
                } else {
                    22
                },
                0,
                None,
            ),
            Wake => (
                if t < 0.35 {
                    25
                } else if t < 0.75 {
                    20
                } else if t < 1.3 {
                    12
                } else {
                    1
                },
                bob(2., 2.),
                None,
            ),
            Land => (if t < 0.14 { 1 } else { 0 }, bob(11., 4.), None),
            Scene(i, flip) => return (i, 0, flip, None),
            Track(left) => return (6, 0, left, None),
            Catch => (
                if t < 0.4 {
                    6
                } else if t < 1.2 {
                    15
                } else {
                    1
                },
                0,
                None,
            ),
            Warm => (
                if t < 0.3 {
                    2
                } else if beat.is_multiple_of(2) {
                    17
                } else {
                    1
                },
                0,
                None,
            ),
            Shake => ([17, 15, 1, 13][beat % 4], bob(6., 2.), None),
            Hug => (if t < 0.4 { 13 } else { 1 }, bob(3., 2.), Some((39, 30))),
            Ribbon => (if t < 0.5 { 6 } else { 47 }, 0, None),
            Wave => (if beat.is_multiple_of(2) { 9 } else { 10 }, 0, None),
            Happy => (13, bob(5., 6.), Some((37, 115 + (t * 39.) as i32))),
            Drag => (15, 0, None),
            Feed(food) => {
                if t < 1.6 {
                    (
                        if beat.is_multiple_of(2) { 0 } else { 1 },
                        bob(6., 3.),
                        Some((food, (130. - t.min(1.) * 70.) as i32)),
                    )
                } else {
                    (9, 4, Some((37, 145)))
                }
            }
            Gift if t < 1.1 => (
                if t < 0.6 { 18 } else { 48 },
                bob(6., 5.),
                Some((34, 118 + bob(5., 15.))),
            ),
            Gift | Dance => (
                [10, 12, 14, 9][beat / 2 % 4],
                bob(std::f32::consts::TAU, 18.),
                Some((
                    if beat.is_multiple_of(2) { 38 } else { 37 },
                    155 + bob(4., 18.),
                )),
            ),
            Welcome => (42, bob(3., 8.), Some((26, 125))),
            Bye => (41, 0, None),
            Look(i) => (i, 0, None),
        };
        let id = if self.blend > 0. && self.previous != id && !matches!(self.act, Walk | Run) {
            match (self.previous, id) {
                (20..=25, _) => {
                    if self.blend > 0.07 {
                        20
                    } else {
                        17
                    }
                }
                (4..=8 | 49..=56, _) => 6,
                (9..=15, _) => {
                    if self.blend > 0.07 {
                        13
                    } else {
                        1
                    }
                }
                (_, 9..=15) => {
                    if self.blend > 0.07 {
                        1
                    } else {
                        13
                    }
                }
                (_, 18 | 42 | 45 | 48) => 2,
                _ => 0,
            }
        } else {
            id
        };
        (
            id,
            y,
            matches!(self.act, Walk | Run) && id != 0 && ((self.dir < 0) != (id == 5)),
            prop,
        )
    }
}
fn range(a: i32, b: i32) -> f32 {
    fastrand::i32(a..=b) as f32
}
#[test]
fn sleeps_until_interaction() {
    let mut p = Pet::new();
    for _ in 0..4000 {
        p.step(0.1, 1.)
    }
    assert_eq!(p.act, Sleep);
    p.interact(Wake);
    p.step(2., 1.);
    assert_eq!(p.act, Idle)
}
#[test]
fn walk_and_drag() {
    let mut p = Pet::new();
    p.start(Idle);
    p.walk = 0.;
    p.step(0.1, 1.);
    p.step(0.1, 1.);
    assert!(p.dx.abs() > 4.);
    p.interact(Drag);
    p.step(99., 1.);
    assert_eq!(p.act, Drag)
}
