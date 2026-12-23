use super::*;
use std::{io::Write, time::Duration};
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> HANDLE;
}
#[link(name = "user32")]
extern "system" {
    fn GetGuiResources(p: HANDLE, f: u32) -> u32;
}
#[test]
#[ignore = "two-hour wall clock soak with real hidden layered windows"]
fn soak() {
    unsafe {
        let cls = wide(CLASS);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(DefWindowProcW),
            hInstance: GetModuleHandleW(null()),
            lpszClassName: cls.as_ptr(),
            ..zeroed()
        };
        assert_ne!(RegisterClassW(&wc), 0);
        let mut log = std::fs::File::create(crate::test_output("soak.csv")).unwrap();
        writeln!(log, "seconds,frames,mean_depth,frame_p95_ms,gdi,user").unwrap();
        let mut weather = weather::Weather::default();
        let mut world = scene::Scene::default();
        let mut p = Pet::new();
        let c = Config {
            play: false,
            ..Config::default()
        };
        let mut art = Art::new();
        let mut props = props::Props::new(&art.tiles);
        let hwnd = layer(true);
        assert!(!hwnd.is_null());
        let mut times = vec![];
        let mut total = 0;
        let mut lastframe = None;
        for i in 0..100 {
            let factor = if i % 2 == 0 { 2 } else { 1 };
            weather.draw(
                (
                    RECT {
                        left: 0,
                        top: 0,
                        right: 1920 * factor,
                        bottom: 1080 * factor,
                    },
                    1.,
                ),
                0.033,
                40,
                &mut world.snow,
                true,
                |_| {},
            );
            weather.hide()
        }
        let now = Instant::now();
        let mut prev = now;
        let mut next = now;
        let mut report = 60;
        loop {
            let t = Instant::now();
            let dt = (t - prev).as_secs_f32();
            prev = t;
            let home = [1700., 1060.];
            world.layout(&c, 1920., 1080., 1., home);
            p.step(dt, 1.);
            world.advance(&c, &mut p, home, dt, true);
            let mut surface = world.snow.clone();
            weather.draw(
                (
                    RECT {
                        left: 0,
                        top: 0,
                        right: 1920,
                        bottom: 1080,
                    },
                    1.,
                ),
                dt,
                16,
                &mut surface,
                true,
                |v| world.draw(v, &mut props, true),
            );
            world.snow = surface;
            if lastframe != Some(p.frame()) {
                assert!(paint(hwnd, 1604, 820, &art.frame(&p, 160), 255));
                lastframe = Some(p.frame())
            }
            total += 1;
            times.push(dt * 1000.);
            if now.elapsed().as_secs() >= report {
                times.sort_by(f32::total_cmp);
                let p95 = times[times.len() * 95 / 100];
                let depth = world.snow.h.iter().sum::<f32>() / 240.;
                writeln!(
                    log,
                    "{report},{total},{depth:.3},{p95:.2},{},{}",
                    GetGuiResources(GetCurrentProcess(), 0),
                    GetGuiResources(GetCurrentProcess(), 1)
                )
                .unwrap();
                log.flush().unwrap();
                if [300, 900, 1800, 3600].contains(&report) {
                    assert!((depth - 16. * report as f32 / 3600.).abs() <= 1.)
                }
                times.clear();
                if report >= 7200 {
                    break;
                }
                report += 60;
            }
            next += Duration::from_nanos(33333333);
            if next < t {
                next = t
            }
            std::thread::sleep(next.saturating_duration_since(Instant::now()));
        }
        DestroyWindow(hwnd);
    }
}
