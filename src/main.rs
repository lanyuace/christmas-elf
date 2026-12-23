#![windows_subsystem = "windows"]
mod bubble;
mod config;
mod desktop;
mod pet;
mod props;
mod render;
mod scene;
#[cfg(test)]
mod soak;
mod sprites;
mod surface;
mod ui;
mod weather;
use config::Config;
use pet::{Action::*, Pet};
use render::*;
use std::{
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    Media::Audio::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};
const TRAY: u32 = WM_APP + 1;
const CMD: u32 = WM_APP + 2;
#[cfg(not(test))]
const CLASS: &str = "ChristmasDesktopPet.v1";
#[cfg(test)]
const CLASS: &str = "ChristmasDesktopPet.IntegrationTests";
#[link(name = "wtsapi32")]
extern "system" {
    fn WTSRegisterSessionNotification(w: HWND, flags: u32) -> i32;
    fn WTSUnRegisterSessionNotification(w: HWND) -> i32;
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
unsafe fn cursor() -> POINT {
    let mut p = zeroed();
    GetCursorPos(&mut p);
    p
}
unsafe fn monitor(x: i32, y: i32) -> MONITORINFO {
    let mut m: MONITORINFO = zeroed();
    m.cbSize = size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(
        MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST),
        &mut m,
    );
    m
}
unsafe fn fullscreen(r: RECT) -> bool {
    let w = GetForegroundWindow();
    let mut a: RECT = zeroed();
    let mut name = [0; 64];
    let n = GetClassNameW(w, name.as_mut_ptr(), 64);
    !matches!(
        String::from_utf16_lossy(&name[..n as usize]).as_str(),
        "Progman" | "WorkerW" | "Shell_TrayWnd"
    ) && GetWindowRect(w, &mut a) != 0
        && a.left <= r.left
        && a.right >= r.right
        && a.top <= r.top
        && a.bottom >= r.bottom
}
unsafe extern "system" fn proc(w: HWND, m: u32, k: usize, l: isize) -> isize {
    match m {
        WM_WTSSESSION_CHANGE if k == 7 || k == 8 => {
            PostMessageW(w, CMD, if k == 7 { 125 } else { 126 }, 0);
            0
        }
        WM_COMMAND | WM_HSCROLL | WM_CLOSE => {
            PostMessageW(
                w,
                CMD,
                match m {
                    WM_COMMAND => k & 65535,
                    WM_HSCROLL => 27,
                    _ => 28,
                },
                0,
            );
            0
        }
        WM_ENDSESSION => {
            if k != 0 {
                PostQuitMessage(0)
            }
            0
        }
        _ => DefWindowProcW(w, m, k, l),
    }
}
unsafe fn layer(pass: bool) -> HWND {
    CreateWindowExW(
        WS_EX_TOOLWINDOW
            | WS_EX_LAYERED
            | WS_EX_NOACTIVATE
            | WS_EX_TOPMOST
            | if pass { WS_EX_TRANSPARENT } else { 0 },
        wide(CLASS).as_ptr(),
        wide("圣诞精灵").as_ptr(),
        WS_POPUP,
        0,
        0,
        1,
        1,
        null_mut(),
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    )
}
unsafe fn note(s: &str) {
    MessageBoxW(
        null_mut(),
        wide(s).as_ptr(),
        wide("圣诞精灵").as_ptr(),
        MB_TOPMOST | MB_ICONINFORMATION,
    );
}
fn clamp(p: &mut [i32; 2], r: RECT, n: i32) {
    p[0] = p[0].clamp(r.left, (r.right - n * 12 / 10).max(r.left));
    p[1] = p[1].clamp(r.top, (r.bottom - n * 15 / 10).max(r.top));
}
fn main() {
    unsafe { run() }
}
unsafe fn run() {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let test = std::env::args().any(|s| s == "--smoke");
    let existing = FindWindowW(wide(CLASS).as_ptr(), null());
    if !test && !existing.is_null() {
        PostMessageW(existing, CMD, 9, 0);
        return;
    }
    let mut art = Art::new();
    let icon = art.icon();
    let cls = wide(CLASS);
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc),
        style: CS_DBLCLKS,
        hInstance: GetModuleHandleW(null()),
        hIcon: icon,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hbrBackground: (COLOR_BTNFACE + 1) as HBRUSH,
        lpszClassName: cls.as_ptr(),
        ..zeroed()
    };
    if RegisterClassW(&wc) == 0 {
        return note("窗口注册失败");
    }
    let mut c = if test {
        Config::default()
    } else {
        Config::load()
    };
    let w = layer(c.pass);
    let panel = CreateWindowExW(
        WS_EX_TOPMOST,
        cls.as_ptr(),
        wide("圣诞精灵设置").as_ptr(),
        WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        448,
        630,
        null_mut(),
        null_mut(),
        wc.hInstance,
        null(),
    );
    assert!(!panel.is_null() && !w.is_null());
    ui::settings(panel, &c);
    let mut tray: NOTIFYICONDATAW = zeroed();
    tray.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    tray.hWnd = w;
    tray.uID = 1;
    tray.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    tray.hIcon = icon;
    tray.uCallbackMessage = TRAY;
    let tip = wide("圣诞精灵 · 右键打开菜单");
    tray.szTip[..tip.len()].copy_from_slice(&tip);
    let taskbar = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
    let tray_ok = Shell_NotifyIconW(NIM_ADD, &tray) != 0;
    if !tray_ok {
        ShowWindow(panel, SW_SHOW);
    }
    for (i, key) in c.keys.bytes().enumerate() {
        if !test
            && RegisterHotKey(
                w,
                i as i32 + 1,
                MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                key as u32,
            ) == 0
        {
            SetWindowTextW(panel, wide("圣诞精灵设置 · 部分快捷键已被占用").as_ptr());
        }
    }
    let mut pet = Pet::new();
    let mut snow = weather::Weather::default();
    let mut world = scene::Scene::default();
    let mut props = props::Props::new(&art.tiles);
    let mut label = bubble::Label::default();
    let mut clicked: Option<Instant> = None;
    let mut stroked: Option<Instant> = None;
    let mut hover = 0f32;
    let mut hover_cd = 0f32;
    let mut gesture = 12f32;
    let mut demo_state = None;
    let mut last_scene = 0;
    let mut displayed = [0, 0];
    let mut screen = [0; 4];
    let mut locked = false;
    let mut last_menu = false;
    let mut dirty = true;
    let r = monitor(0, 0).rcWork;
    let mut pos = c.pos.unwrap_or([r.right - 224, r.bottom - 254]);
    let mut n = if c.pos.is_some() {
        c.scale * 160 / 100
    } else {
        160
    };
    let mut paused = false;
    let mut hidden = false;
    let mut shown = false;
    let mut press: Option<(POINT, [i32; 2], bool)> = None;
    let mut last = Instant::now();
    let mut check = last;
    let mut flake_dt = 0.;
    let mut weather_clock = 0.;
    let mut was_desktop = false;
    let mut previous = None;
    let mut sound = Vec::<u8>::new();
    let mut frames = 0u64;
    let mut msg: MSG = zeroed();
    SetTimer(w, 1, 16, None);
    WTSRegisterSessionNotification(w, 0);
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        let (m, k, l) = (msg.message, msg.wParam, msg.lParam);
        let mut cmd = 0;
        let mut action = None;
        if pet.act == Bye
            && matches!(
                m,
                WM_LBUTTONDOWN
                    | WM_MOUSEMOVE
                    | WM_LBUTTONUP
                    | WM_LBUTTONDBLCLK
                    | WM_RBUTTONUP
                    | TRAY
            )
        {
            continue;
        }
        match m {
            WM_TIMER if msg.hwnd == w => {
                frames += 1;
                if test {
                    match frames {
                        2 => {
                            assert!(shown && tray_ok && !icon.is_null());
                            cmd = 9
                        }
                        5 => {
                            assert!(IsWindowVisible(panel) != 0);
                            SendDlgItemMessageW(
                                panel,
                                50,
                                windows_sys::Win32::UI::Controls::TBM_SETPOS,
                                1,
                                125,
                            );
                            cmd = 27
                        }
                        7 => {
                            assert!(n >= 200);
                            cmd = 26;
                            pet.interact(Walk);
                            pet.dir = -1
                        }
                        12 => {
                            PostMessageW(w, WM_LBUTTONDOWN, 1, 0);
                            PostMessageW(w, WM_LBUTTONUP, 0, 0);
                        }
                        14 => {
                            assert_eq!(pet.act, Jump);
                            assert_eq!(c.count, 1);
                        }
                        16 => {
                            assert!(pos[0] < r.right - 248);
                            cmd = 5
                        }
                        19 => {
                            assert!(!shown && snow.empty());
                            cmd = 5
                        }
                        22 => {
                            assert!(shown);
                            cmd = 7
                        }
                        24 => {
                            assert!(snow.empty());
                            cmd = 109
                        }
                        28 => {
                            assert!(world.preview.is_some());
                            cmd = 109
                        }
                        30 => {
                            assert!(world.preview.is_none());
                            cmd = 100
                        }
                        32 => {
                            assert_eq!(world.job, 100);
                            cmd = 111
                        }
                        34 => {
                            PostMessageW(w, WM_LBUTTONDOWN, 1, 0);
                            PostMessageW(w, WM_LBUTTONUP, 0, 0);
                            PostMessageW(w, WM_LBUTTONDBLCLK, 1, 0);
                        }
                        36 => {
                            assert_eq!(pet.act, Gift);
                            assert_eq!(c.count, 2);
                            cmd = 6
                        }
                        38 => {
                            assert!(paused);
                            cmd = 109
                        }
                        41 => cmd = 109,
                        43 => {
                            assert!(paused);
                            cmd = 100
                        }
                        45 => cmd = 11,
                        _ => (),
                    }
                }
                let now = Instant::now();
                let delta = (now - last).as_secs_f32();
                let dt = if last_menu || !shown || delta > 2. {
                    0.
                } else {
                    delta
                };
                last_menu = false;
                last = now;
                let cx = pos[0].saturating_add(n / 2);
                let cy = pos[1].saturating_add(n);
                let mut area = monitor(cx, cy);
                let mut dpi = 96;
                let mut dy = 96;
                GetDpiForMonitor(
                    MonitorFromPoint(POINT { x: cx, y: cy }, MONITOR_DEFAULTTONEAREST),
                    MDT_EFFECTIVE_DPI,
                    &mut dpi,
                    &mut dy,
                );
                let scale = dpi.max(96) as f32 / 96.;
                if area.rcWork.bottom == area.rcMonitor.bottom {
                    let mut data: APPBARDATA = zeroed();
                    data.cbSize = size_of::<APPBARDATA>() as u32;
                    if SHAppBarMessage(ABM_GETSTATE, &mut data) & 1 != 0 {
                        area.rcWork.bottom -= (4. * scale) as i32
                    }
                }
                let work = area.rcWork;
                let bounds = [work.left, work.top, work.right, work.bottom];
                if bounds != screen {
                    screen = bounds;
                    dirty = true;
                    snow.hide();
                    world.work_area_changed(&mut pet);
                    if let Some(old) = demo_state.take() {
                        paused = old;
                    }
                }
                if frames == 1 || check.elapsed().as_millis() > 700 {
                    hidden = !test && c.auto_hide && fullscreen(area.rcMonitor);
                    check = now
                }
                let visible =
                    (c.visible || world.preview.is_some()) && !hidden && !locked || pet.act == Bye;
                if visible != shown || frames == 1 {
                    SetTimer(w, 1, if visible { 16 } else { 350 }, None);
                }
                if !visible {
                    if shown {
                        ShowWindow(w, SW_HIDE);
                        shown = false;
                        previous = None;
                        snow.hide();
                        label.hide();
                        world.bubble.dismiss();
                        clicked = None;
                        dirty = true;
                    }
                } else {
                    if clicked.is_some_and(|i| {
                        test || i.elapsed().as_millis() >= GetDoubleClickTime() as u128
                    }) {
                        clicked = None;
                        action = Some(Jump);
                    }
                    let desktop = test || desktop::foreground(w) || world.preview.is_some();
                    if desktop != was_desktop {
                        dirty = true;
                        was_desktop = desktop
                    }
                    if (!paused && press.is_none()) || pet.act == Bye {
                        if world.job == 0 {
                            pet.step(dt, c.speed as f32 / 100.);
                        }
                        hover_cd -= dt;
                        gesture -= dt;
                        if pet.act == Idle && !c.pass && WindowFromPoint(cursor()) == w {
                            hover += dt;
                            if hover >= 1.2 && hover_cd <= 0. {
                                pet.start(Track(cursor().x < pos[0] + n * 6 / 10));
                                hover_cd = 20.;
                                hover = 0.
                            }
                        } else {
                            hover = 0.;
                            if matches!(pet.act, Track(_)) {
                                if WindowFromPoint(cursor()) == w {
                                    pet.act = Track(cursor().x < pos[0] + n * 6 / 10)
                                } else {
                                    pet.start(Look(1))
                                }
                            }
                        }
                        if pet.act == Idle && gesture <= 0. {
                            let near = world
                                .tree
                                .is_some_and(|x| (x - world.center[0]).abs() < 190.);
                            pet.gesture(c.snow, desktop && near);
                            gesture = fastrand::i32(18..=38) as f32
                        }
                        if pet.act == Bye && pet.t > 0.75 {
                            break;
                        }
                        let delta = pet.dx.trunc() as i32;
                        pet.dx -= delta as f32;
                        pos[0] = pos[0].saturating_add(delta);
                    }
                    let size = (c.scale as f32 * 1.6 * scale).round() as i32;
                    if size != n {
                        pos[0] = pos[0].saturating_add((n - size) * 6 / 10);
                        pos[1] = pos[1].saturating_add((n - size) * 15 / 10);
                        n = size
                    }
                    let old = pos;
                    clamp(&mut pos, area.rcWork, n);
                    if old[0] != pos[0] {
                        pet.turn = 0.16;
                        pet.dir = if pos[0] == area.rcWork.left { 1 } else { -1 }
                    }
                    let opacity = (c.opacity * 255 / 100) as u8;
                    let alpha = if pet.act == Bye {
                        (opacity as f32 * (1. - pet.t / 0.75).max(0.)) as u8
                    } else {
                        opacity
                    };
                    let home = [
                        (pos[0] - work.left + n * 6 / 10) as f32 / scale,
                        (pos[1] - work.top + n * 15 / 10) as f32 / scale,
                    ];
                    world.layout(
                        &c,
                        (work.right - work.left) as f32 / scale,
                        (work.bottom - work.top) as f32 / scale,
                        c.scale as f32 / 100.,
                        home,
                    );
                    if !paused && press.is_none() && pet.act != Bye {
                        world.advance(&c, &mut pet, home, dt, desktop)
                    }
                    if world.preview.is_none() {
                        if let Some(old) = demo_state.take() {
                            paused = old;
                            dirty = true
                        }
                    }
                    if last_scene != world.job {
                        if last_scene != 0 {
                            PlaySoundW(null(), null_mut(), 0);
                        }
                        if world.job == scene::RIDE && c.sound && !test {
                            PlaySoundW(null(), null_mut(), 0);
                            sound = ui::bell(c.volume, true);
                            PlaySoundW(
                                sound.as_ptr().cast(),
                                null_mut(),
                                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
                            );
                        }
                        last_scene = world.job;
                    }
                    if paused || press.is_some() || pet.act == Bye {
                        world.bubble.dismiss()
                    }
                    displayed = if world.job != 0 {
                        [
                            work.left + (world.center[0] * scale).round() as i32 - n * 6 / 10,
                            work.top + (world.center[1] * scale).round() as i32 - n * 15 / 10,
                        ]
                    } else {
                        pos
                    };
                    clamp(&mut displayed, work, n);
                    let key = (displayed, n, pet.frame(), alpha);
                    if previous != Some(key) {
                        if !paint(w, displayed[0], displayed[1], &art.frame(&pet, n), alpha) {
                            if test {
                                panic!("layer")
                            }
                            note("透明窗口绘制失败");
                            break;
                        }
                        previous = Some(key);
                    }
                    if !shown {
                        ShowWindow(w, SW_SHOWNOACTIVATE);
                        shown = true
                    }
                    let (pose, lift, flip, _) = pet.frame();
                    label.draw(
                        &world.bubble,
                        work,
                        displayed[0] + n * 6 / 10,
                        displayed[1] + n * 15 / 10 - art.height(pose, flip) - lift * n / 160,
                        scale,
                    );
                    if !paused {
                        flake_dt += dt;
                        weather_clock += dt
                    }
                    let interval = if snow.slow { 0.05 } else { 1. / 30. };
                    if dirty || weather_clock >= interval {
                        let mut surfaces = world.snow.clone();
                        let count = if c.snow || world.preview.is_some() {
                            c.density
                        } else {
                            0
                        };
                        if count == 0 && !desktop && world.gift <= 0. && world.job != scene::RIDE {
                            snow.hide()
                        } else {
                            snow.draw(
                                (work, scale),
                                flake_dt,
                                count,
                                &mut surfaces,
                                desktop,
                                |canvas| {
                                    world.draw(canvas, &mut props, desktop);
                                    world.effects(canvas, &mut props, &pet);
                                },
                            );
                        }
                        world.snow = surfaces;
                        weather_clock = if dirty {
                            0.
                        } else {
                            (weather_clock - interval).min(interval)
                        };
                        flake_dt = 0.;
                        dirty = false;
                    }
                }
            }
            WM_LBUTTONDOWN if msg.hwnd == w => {
                SetCapture(w);
                press = Some((cursor(), displayed, false))
            }
            WM_MOUSEMOVE if press.is_some() => {
                let (start, base, rub) = press.as_mut().unwrap();
                let p = cursor();
                let dx = p.x - start.x;
                let dy = p.y - start.y;
                let dist = dx.abs().max(dy.abs());
                if dist > (14 * GetDpiForWindow(w).max(96) / 96) as i32 || pet.act == Drag {
                    world.restore(&mut pet);
                    demo_state = None;
                    world.stop(&mut pet);
                    clicked = None;
                    paused = false;
                    pet.interact(Drag);
                    pos = [base[0] + dx, base[1] + dy];
                    clamp(&mut pos, monitor(p.x, p.y).rcWork, n)
                } else if dist >= 3 {
                    world.restore(&mut pet);
                    world.stop(&mut pet);
                    *rub = true;
                    pet.interact(Happy)
                }
            }
            WM_LBUTTONUP if press.is_some() => {
                ReleaseCapture();
                let (_, _, rub) = press.take().unwrap();
                if pet.act == Drag {
                    pet.interact(Land);
                    c.pos = Some(pos);
                    if !test {
                        let _ = c.save();
                    }
                } else {
                    if pet.act == Sleep {
                        action = Some(Wake)
                    } else if rub {
                        action = Some(if stroked.is_some_and(|t| t.elapsed().as_secs_f32() < 2.) {
                            Hug
                        } else {
                            Happy
                        });
                        stroked = Some(Instant::now())
                    } else {
                        clicked = Some(Instant::now())
                    }
                }
            }
            WM_LBUTTONDBLCLK if msg.hwnd == w => {
                clicked = None;
                action = Some(Gift)
            }
            WM_RBUTTONUP if msg.hwnd == w => cmd = 124,
            TRAY => match l as u32 {
                WM_RBUTTONUP => cmd = 124,
                WM_LBUTTONUP => cmd = 5,
                _ => (),
            },
            WM_HOTKEY => {
                cmd = match k {
                    1 => 5,
                    2 => 6,
                    _ => 9,
                }
            }
            CMD => {
                cmd = if k == 28 {
                    if msg.hwnd == panel {
                        26
                    } else {
                        11
                    }
                } else {
                    k
                }
            }
            _ => {
                if m == taskbar {
                    Shell_NotifyIconW(NIM_ADD, &tray);
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        if cmd == 124 {
            world.bubble.dismiss();
            label.hide();
            last_menu = true;
            cmd = ui::menu(w, &c, paused, &world)
        }
        if cmd != 0 {
            dirty = true;
            clicked = None
        }
        if world.preview.is_some() && matches!(cmd,1..=5|7|11|20..=21|30..=32|100..=108|110..=120) {
            world.restore(&mut pet);
            paused = demo_state.take().unwrap_or(false);
        }
        if press.is_some() && (GetCapture() != w || cmd != 0) {
            press = None;
            ReleaseCapture();
            pet.interact(Idle)
        }
        if pet.act == Bye {
            continue;
        }
        match cmd {
            100..=105 => {
                world.restore(&mut pet);
                paused = false;
                c.visible = true;
                world.start(cmd, &mut pet, &c, true)
            }
            106 => c.tree = !c.tree,
            107 => {
                world.tree = None;
                c.tree = true
            }
            108 => c.sleigh = !c.sleigh,
            109 => {
                if world.preview.is_some() {
                    paused = demo_state.take().unwrap_or(false)
                } else {
                    demo_state = Some(paused);
                    paused = false
                }
                world.demo(&mut pet, &c);
                SetTimer(w, 1, 16, None);
            }
            110 => c.play = !c.play,
            111 => world.clear(&mut pet),
            112..=113 => {
                c.accumulation = (cmd - 112) as i32;
                if cmd == 112 {
                    world.clear(&mut pet)
                }
            }
            117..=120 => c.minutes = [15, 30, 60, 120][cmd - 117],
            121..=123 => {
                c.wishes = (cmd - 121) as i32;
                world.bubble.dismiss()
            }
            125 => locked = true,
            126 => locked = false,
            1 => action = Some(Happy),
            2 => action = Some(Dance),
            3 => action = Some(Gift),
            4 => {
                action = Some(if matches!(pet.act, Sleep | Doze) {
                    Wake
                } else {
                    Doze
                })
            }
            30..=32 => action = Some(Feed([29, 31, 36][cmd - 30])),
            5 | 20 => {
                c.visible = !c.visible;
                SetTimer(w, 1, 16, None);
            }
            6 => paused = !paused,
            7 | 21 => c.snow = !c.snow,
            8 | 23 => {
                c.pass = !c.pass;
                let ex = GetWindowLongW(w, GWL_EXSTYLE) as u32;
                let style = if c.pass {
                    ex | WS_EX_TRANSPARENT
                } else {
                    ex & !WS_EX_TRANSPARENT
                };
                SetWindowLongW(w, GWL_EXSTYLE, style as i32);
            }
            9 => {
                ShowWindow(panel, SW_RESTORE);
                SetForegroundWindow(panel);
            }
            10 => note(concat!(
                "圣诞精灵  ",
                env!("CARGO_PKG_VERSION"),
                "\n单击跳跃，轻抚送心，大幅拖动可搬家。\n",
                "双击拆礼物，右键投喂或打开设置。\n托盘单击可显示或隐藏精灵。"
            )),
            11 => {
                world.restore(&mut pet);
                world.stop(&mut pet);
                if !shown {
                    break;
                }
                pet.interact(Bye);
                clicked = None;
            }
            22 => {
                c.sound = !c.sound;
                if !c.sound {
                    PlaySoundW(null(), null_mut(), 0);
                }
            }
            24 => {
                c.auto_hide = !c.auto_hide;
                hidden = false;
            }
            25 => {
                if ui::startup(!c.startup) {
                    c.startup = !c.startup
                } else {
                    note("无法修改登录启动项")
                }
            }
            26 => {
                ShowWindow(panel, SW_HIDE);
            }
            27 => ui::sliders(panel, &mut c),
            _ => (),
        }
        if let Some(a) = action {
            demo_state = None;
            last_scene = 0;
            world.interaction(a, &mut pet, &c);
            paused = false;
            c.visible = true;
            pet.interact(a);
            c.count = c.count.saturating_add(1);
            if c.sound && !test {
                PlaySoundW(null(), null_mut(), 0);
                sound.clear();
                sound.extend(ui::bell(c.volume, matches!(a, Gift | Dance)));
                PlaySoundW(
                    sound.as_ptr().cast(),
                    null_mut(),
                    SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
                );
            }
            if a == Gift && c.wishes == 0 {
                let mut b = tray;
                b.uFlags = NIF_INFO;
                let title = wide("精灵的圣诞礼物");
                b.szInfoTitle[..title.len()].copy_from_slice(&title);
                let s = wide(
                    fastrand::choice([
                        "圣诞快乐！愿你每天都有好心情。",
                        "愿你的愿望都能实现！",
                        "Merry Christmas!",
                        "冬日有暖阳，今晚有好梦。",
                    ])
                    .unwrap(),
                );
                b.szInfo[..s.len()].copy_from_slice(&s);
                b.dwInfoFlags = NIIF_NOSOUND;
                Shell_NotifyIconW(NIM_MODIFY, &b);
            }
        }
        if cmd != 0 || action.is_some() {
            ui::sync(panel, &c);
            if !test && cmd != 27 {
                c.pos = Some(pos);
                if c.save().is_err() {
                    SetWindowTextW(panel, wide("圣诞精灵设置 · 保存失败").as_ptr());
                }
            }
        }
    }
    if !test {
        c.pos = Some(pos);
        let _ = c.save();
    }
    PlaySoundW(null(), null_mut(), 0);
    KillTimer(w, 1);
    for id in 1..=3 {
        UnregisterHotKey(w, id);
    }
    snow.hide();
    WTSUnRegisterSessionNotification(w);
    Shell_NotifyIconW(NIM_DELETE, &tray);
    DestroyWindow(panel);
    DestroyWindow(w);
    DestroyIcon(icon);
    if test {
        assert!(frames > 24)
    }
}
#[test]
fn bounds() {
    let mut p = [-5000, 900];
    clamp(
        &mut p,
        RECT {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1080,
        },
        160,
    );
    assert_eq!(p, [-1920, 840])
}
#[test]
fn scaled_work_areas() {
    for dpi in [96, 144, 192] {
        let n = 160 * dpi / 96;
        for [left, top, right, bottom] in [
            [-1920, 0, 0, 1040],
            [0, 40, 1920, 1080],
            [40, 0, 1920, 1080],
            [0, 0, 1880, 1080],
            [1920, -360, 4480, 1080 - 4 * dpi / 96],
        ] {
            let work = RECT {
                left,
                top,
                right,
                bottom,
            };
            for mut point in [[left - 500, top - 600], [right + 500, bottom + 500]] {
                clamp(&mut point, work, n);
                assert!(point[0] >= left && point[0] + n * 12 / 10 <= right);
                assert!(point[1] >= top && point[1] + n * 15 / 10 <= bottom);
            }
        }
    }
}

#[cfg(test)]
fn test_output(file: &str) -> std::path::PathBuf {
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&out).expect("create test output directory");
    out.join(file)
}
