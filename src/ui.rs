use super::*;
use windows_sys::Win32::{System::Registry::*, UI::Controls::*};
pub unsafe fn startup(on: bool) -> bool {
    let mut h = null_mut();
    if RegOpenKeyExW(
        HKEY_CURRENT_USER,
        wide(r"Software\Microsoft\Windows\CurrentVersion\Run").as_ptr(),
        0,
        KEY_SET_VALUE,
        &mut h,
    ) != 0
    {
        return false;
    }
    let name = wide("ChristmasDesktopPet");
    let status = if on {
        let Ok(path) = std::env::current_exe() else {
            RegCloseKey(h);
            return false;
        };
        let s = wide(&format!("\"{}\"", path.display()));
        RegSetValueExW(
            h,
            name.as_ptr(),
            0,
            REG_SZ,
            s.as_ptr().cast(),
            (s.len() * 2) as u32,
        )
    } else {
        RegDeleteValueW(h, name.as_ptr())
    };
    RegCloseKey(h);
    status == 0 || (!on && status == 2)
}
pub unsafe fn menu(w: HWND, c: &Config, paused: bool, s: &scene::Scene) -> usize {
    let m = CreatePopupMenu();
    let food = CreatePopupMenu();
    let holiday = CreatePopupMenu();
    let games = CreatePopupMenu();
    let opts = CreatePopupMenu();
    let words = CreatePopupMenu();
    let add = |menu, id, title: &str, on: bool, enabled: bool| {
        AppendMenuW(
            menu,
            if enabled {
                if on {
                    MF_CHECKED
                } else {
                    0
                }
            } else {
                MF_GRAYED
            },
            id,
            wide(title).as_ptr(),
        );
    };
    for (k, title) in [
        (100, "装饰圣诞树"),
        (101, "摇铃叫雪橇"),
        (102, "扫雪"),
        (103, "推雪球"),
        if s.man.is_some() {
            (105, "看雪人")
        } else {
            (104, "堆雪人")
        },
    ] {
        let reason = s.reason(k, c);
        let label = if reason.is_empty() {
            title.to_string()
        } else {
            format!("{title} · {reason}")
        };
        add(
            if k < 102 { holiday } else { games },
            k,
            &label,
            false,
            reason.is_empty(),
        )
    }
    add(holiday, 106, "显示圣诞树", c.tree, true);
    add(holiday, 107, "把树移到精灵旁", false, true);
    add(holiday, 108, "驯鹿送礼", c.sleigh, true);
    add(
        holiday,
        109,
        if s.preview.is_some() {
            "取消预览"
        } else {
            "预览圣诞夜 · 15 秒"
        },
        false,
        true,
    );
    add(games, 110, "自动玩雪", c.play, true);
    add(games, 111, "一键清雪", false, true);
    for (i, title) in ["关闭积雪", "任务栏上沿积雪"].iter().enumerate() {
        add(opts, 112 + i, title, c.accumulation == i as i32, true)
    }
    AppendMenuW(opts, MF_SEPARATOR, 0, null());
    for (i, n) in [15, 30, 60, 120].into_iter().enumerate() {
        add(
            opts,
            117 + i,
            &format!("{n} 分钟积成厚雪"),
            c.minutes == n,
            true,
        )
    }
    for (i, title) in ["关闭", "正常 · 3–6 分钟", "低频 · 10–15 分钟"]
        .iter()
        .enumerate()
    {
        add(words, 121 + i, title, c.wishes == i as i32, true)
    }
    for (i, s) in ["圣诞糖果", "姜饼人", "热可可"].iter().enumerate() {
        AppendMenuW(food, 0, 30 + i, wide(s).as_ptr());
    }
    for (id, s) in [
        (1, "抚摸"),
        (food as usize, "投喂"),
        (2, "圣诞舞蹈"),
        (3, "拆礼物"),
        (4, "睡觉 / 唤醒"),
        (holiday as usize, "圣诞场景"),
        (games as usize, "玩雪"),
        (opts as usize, "积雪设置"),
        (words as usize, "头顶祝福"),
        (0, ""),
        (
            5,
            if c.visible {
                "隐藏精灵"
            } else {
                "显示精灵"
            },
        ),
        (
            6,
            if paused {
                "继续动画"
            } else {
                "暂停动画"
            },
        ),
        (7, "桌面飘雪"),
        (8, "鼠标穿透"),
        (9, "设置…"),
        (10, "关于圣诞精灵"),
        (0, ""),
        (11, "退出"),
    ] {
        let flags = if id == 0 {
            MF_SEPARATOR
        } else if [food, holiday, games, opts, words]
            .iter()
            .any(|&sub| id == sub as usize)
        {
            MF_POPUP
        } else if (id == 7 && c.snow) || (id == 8 && c.pass) {
            MF_CHECKED
        } else {
            0
        };
        AppendMenuW(m, flags, id, wide(s).as_ptr());
    }
    let p = cursor();
    SetForegroundWindow(w);
    let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, w, null()) as usize;
    PostMessageW(w, WM_NULL, 0, 0);
    DestroyMenu(m);
    id
}
pub unsafe fn settings(w: HWND, c: &Config) {
    InitCommonControls();
    let font = CreateFontW(
        -17,
        0,
        0,
        0,
        400,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        wide("Microsoft YaHei UI").as_ptr(),
    );
    let add = |kind: &str, s: &str, id: usize, x, y, width, height, style| {
        let a = CreateWindowExW(
            0,
            wide(kind).as_ptr(),
            wide(s).as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            x,
            y,
            width,
            height,
            w,
            id as HMENU,
            GetModuleHandleW(null()),
            null(),
        );
        SendMessageW(a, WM_SETFONT, font as usize, 1);
        a
    };
    add(
        "BUTTON",
        "桌面陪伴",
        0,
        16,
        12,
        398,
        155,
        BS_GROUPBOX as u32,
    );
    for (i, s) in [
        "显示精灵",
        "桌面飘雪",
        "互动音效",
        "鼠标穿透",
        "全屏自动隐藏",
        "登录时启动",
    ]
    .iter()
    .enumerate()
    {
        add(
            "BUTTON",
            s,
            20 + i,
            37 + i as i32 % 2 * 187,
            42 + i as i32 / 2 * 38,
            165,
            29,
            BS_AUTOCHECKBOX as u32,
        );
    }
    add(
        "BUTTON",
        "外观与动画",
        0,
        16,
        181,
        398,
        260,
        BS_GROUPBOX as u32,
    );
    for (i, (s, min, max)) in [
        ("精灵大小", 50, 200),
        ("动画速度", 50, 200),
        ("雪花数量", 4, 40),
        ("不透明度", 20, 100),
        ("音效音量", 0, 100),
    ]
    .iter()
    .enumerate()
    {
        let y = 215 + i as i32 * 44;
        add("STATIC", s, 0, 34, y, 88, 30, 0);
        let a = add("msctls_trackbar32", "", 50 + i, 122, y, 210, 32, 16);
        SendMessageW(a, TBM_SETRANGE, 1, (min | (max << 16)) as isize);
        add("STATIC", "", 60 + i, 338, y, 65, 28, 0);
    }
    add(
        "STATIC",
        &format!(
            "Ctrl + Alt + {} / {} / {}    显隐 · 暂停 · 设置",
            &c.keys[0..1],
            &c.keys[1..2],
            &c.keys[2..]
        ),
        0,
        28,
        459,
        385,
        30,
        0,
    );
    add("STATIC", "", 70, 28, 501, 230, 30, 0);
    add(
        "BUTTON",
        "完成",
        26,
        286,
        493,
        118,
        37,
        BS_DEFPUSHBUTTON as u32,
    );
    add(
        "BUTTON",
        "圣诞场景、积雪与头顶祝福…",
        124,
        22,
        542,
        390,
        32,
        0,
    );
    sync(w, c)
}
pub unsafe fn sync(w: HWND, c: &Config) {
    for (i, b) in [c.visible, c.snow, c.sound, c.pass, c.auto_hide, c.startup]
        .iter()
        .enumerate()
    {
        SendDlgItemMessageW(w, 20 + i as i32, BM_SETCHECK, *b as usize, 0);
    }
    for (i, v) in [c.scale, c.speed, c.density, c.opacity, c.volume]
        .iter()
        .enumerate()
    {
        SendDlgItemMessageW(w, 50 + i as i32, TBM_SETPOS, 1, *v as isize);
        SetDlgItemTextW(
            w,
            60 + i as i32,
            wide(&format!("{v}{}", if i == 2 { "" } else { "%" })).as_ptr(),
        );
    }
    SetDlgItemTextW(
        w,
        70,
        wide(&format!("已与精灵互动 {} 次", c.count)).as_ptr(),
    );
}
pub unsafe fn sliders(w: HWND, c: &mut Config) {
    let get = |id| SendDlgItemMessageW(w, id, WM_USER /* TBM_GETPOS */, 0, 0) as i32;
    c.scale = get(50);
    c.speed = get(51);
    c.density = get(52);
    c.opacity = get(53);
    c.volume = get(54);
}
pub fn bell(volume: i32, gift: bool) -> Vec<u8> {
    let mut wav=b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x22\x56\0\0\x44\xac\0\0\x02\0\x10\0data\0\0\0\0".to_vec();
    for i in 0..if gift { 24500 } else { 11500 } {
        let mut value = 0.;
        for (j, f) in [1046.5, 1318.5, 1568.].iter().enumerate() {
            let t = i as f32 / 22050. - j as f32 * 0.145;
            if t >= 0. && (gift || j == 0) {
                let phase = t * f * std::f32::consts::TAU;
                value += (phase.sin() + 0.2 * (phase * 2.01).sin())
                    * (-9. * t).exp()
                    * (t * 200.).min(1.)
            }
        }
        wav.extend(((value * volume as f32 * 140.) as i16).to_le_bytes());
    }
    let len = wav.len() as u32;
    wav[4..8].copy_from_slice(&(len - 8).to_le_bytes());
    wav[40..44].copy_from_slice(&(len - 44).to_le_bytes());
    wav
}
