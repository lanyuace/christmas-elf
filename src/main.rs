#![windows_subsystem = "windows"]
mod config;
mod surface;
mod weather;
mod bubble;
mod props;
mod scene;
mod pet;
mod render;
mod sprites;
mod ui;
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
const CLASS: &str = "ChristmasDesktopPet.v1";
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
        590,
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
    let mut snow = Snow(vec![]);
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
    let mut previous = None;
    let mut sound = Vec::<u8>::new();
    let mut frames = 0u64;
    let mut msg: MSG = zeroed();
    SetTimer(w, 1, 33, None);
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
                            assert_eq!(n, 200);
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
                            assert!(!shown && snow.0.is_empty());
                            cmd = 5
                        }
                        22 => {
                            assert!(shown);
                            cmd = 7
                        }
                        24 => {
                            assert!(snow.0.is_empty());
                            cmd = 11
                        }
                        _ => (),
                    }
                }
                let now = Instant::now();
                let dt = (now - last).as_secs_f32().min(0.2);
                last = now;
                let area = monitor(pos[0].saturating_add(n / 2), pos[1].saturating_add(n));
                if frames == 1 || check.elapsed().as_millis() > 700 {
                    hidden = !test && c.auto_hide && fullscreen(area.rcMonitor);
                    check = now
                }
                let visible = c.visible && !hidden || pet.act == Bye;
                if visible != shown || frames == 1 {
                    SetTimer(w, 1, if visible { 33 } else { 350 }, None);
                }
                if !visible {
                    if shown {
                        ShowWindow(w, SW_HIDE);
                        shown = false;
                        previous = None;
                        snow.tick(0, area.rcWork, 0., &art)
                    }
                } else {
                    if (!paused && press.is_none()) || pet.act == Bye {
                        pet.step(dt, c.speed as f32 / 100.);
                        if pet.act == Bye && pet.t > 0.75 {
                            break;
                        }
                        let delta = pet.dx.trunc() as i32;
                        pet.dx -= delta as f32;
                        pos[0] = pos[0].saturating_add(delta);
                    }
                    let size = c.scale * 160 / 100;
                    if size != n {
                        pos[0] = pos[0].saturating_add((n - size) * 6 / 10);
                        pos[1] = pos[1].saturating_add((n - size) * 15 / 10);
                        n = size
                    }
                    let old = pos;
                    clamp(&mut pos, area.rcWork, n);
                    if old[0] != pos[0] {
                        pet.dir = if pos[0] == area.rcWork.left { 1 } else { -1 }
                    }
                    let opacity = (c.opacity * 255 / 100) as u8;
                    let alpha = if pet.act == Bye {
                        (opacity as f32 * (1. - pet.t / 0.75).max(0.)) as u8
                    } else {
                        opacity
                    };
                    let key = (pos, n, pet.frame(), alpha);
                    if previous != Some(key) {
                        if !paint(w, pos[0], pos[1], &art.frame(&pet, n), alpha) {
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
                    flake_dt += dt;
                    if flake_dt >= 0.06 || !c.snow {
                        if !paused || !c.snow {
                            snow.tick(
                                if c.snow { c.density as usize } else { 0 },
                                area.rcWork,
                                flake_dt,
                                &art,
                            )
                        }
                        flake_dt = 0.;
                    }
                }
            }
            WM_LBUTTONDOWN if msg.hwnd == w => {
                SetCapture(w);
                press = Some((cursor(), pos, false))
            }
            WM_MOUSEMOVE if press.is_some() => {
                let (start, base, rub) = press.as_mut().unwrap();
                let p = cursor();
                let dx = p.x - start.x;
                let dy = p.y - start.y;
                let dist = dx.abs().max(dy.abs());
                if dist > 14 || pet.act == Drag {
                    pet.interact(Drag);
                    pos = [base[0] + dx, base[1] + dy];
                    clamp(&mut pos, monitor(p.x, p.y).rcWork, n)
                } else if dist >= 3 {
                    *rub = true;
                    pet.interact(Happy)
                }
            }
            WM_LBUTTONUP if press.is_some() => {
                ReleaseCapture();
                let (_, _, rub) = press.take().unwrap();
                if pet.act == Drag {
                    pet.interact(Idle);
                    c.pos = Some(pos);
                    if !test {
                        let _ = c.save();
                    }
                } else {
                    action = Some(if pet.act == Sleep {
                        Wake
                    } else if rub {
                        Happy
                    } else {
                        Jump
                    })
                }
            }
            WM_LBUTTONDBLCLK if msg.hwnd == w => action = Some(Gift),
            WM_RBUTTONUP if msg.hwnd == w => cmd = ui::menu(w, &c, paused),
            TRAY => match l as u32 {
                WM_RBUTTONUP => cmd = ui::menu(w, &c, paused),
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

        if press.is_some() && (GetCapture() != w || cmd != 0) {
            press = None;
            ReleaseCapture();
            pet.interact(Idle)
        }
        if pet.act == Bye {
            continue;
        }
        match cmd {
            1 => action = Some(Happy),
            2 => action = Some(Dance),
            3 => action = Some(Gift),
            4 => action = Some(if pet.act == Sleep { Wake } else { Sleep }),
            30..=32 => action = Some(Feed([29, 31, 36][cmd - 30])),
            5 | 20 => {
                c.visible = !c.visible;
                SetTimer(w, 1, 33, None);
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
                "圣诞精灵  1.0.1\n单击跳跃，轻抚送心，大幅拖动可搬家。\n",
                "双击拆礼物，右键投喂或打开设置。\n托盘单击可显示或隐藏精灵。"
            )),
            11 => {
                if !shown {
                    break;
                }
                pet.interact(Bye);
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
            if a == Gift {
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
    snow.tick(0, r, 0., &art);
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
