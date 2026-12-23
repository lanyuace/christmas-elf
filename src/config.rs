use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Config {
    pub version: u8,
    pub pos: Option<[i32; 2]>,
    pub count: u64,
    pub visible: bool,
    pub snow: bool,
    pub accumulation: i32,
    pub minutes: i32,
    pub play: bool,
    pub tree: bool,
    pub sleigh: bool,
    pub wishes: i32,
    pub sound: bool,
    pub pass: bool,
    pub auto_hide: bool,
    pub startup: bool,
    pub scale: i32,
    pub speed: i32,
    pub density: i32,
    pub opacity: i32,
    pub volume: i32,
    pub keys: String,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            pos: None,
            count: 0,
            visible: true,
            snow: true,
            accumulation: 1,
            minutes: 60,
            play: true,
            tree: true,
            sleigh: true,
            wishes: 1,
            sound: true,
            pass: false,
            auto_hide: true,
            startup: false,
            scale: 100,
            speed: 100,
            density: 16,
            opacity: 100,
            volume: 45,
            keys: "HPS".into(),
        }
    }
}
fn path() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default())
        .join("ChristmasDesktopPet/config.toml")
}
impl Config {
    pub fn parse(s: &str) -> Self {
        let mut c: Self = toml::from_str(s).unwrap_or_else(|_| {
            let Ok(mut table) = toml::from_str::<toml::Table>(s) else {
                return Self::default();
            };
            // A damaged entry must not erase unrelated personal preferences.
            table.retain(|key, value| {
                let mut one = toml::Table::new();
                one.insert(key.to_owned(), value.clone());
                toml::Value::Table(one).try_into::<Self>().is_ok()
            });
            toml::Value::Table(table).try_into().unwrap_or_default()
        });
        if c.version != 1 {
            return Self::default();
        }
        c.scale = c.scale.clamp(50, 200);
        if !(0..=1).contains(&c.accumulation) {
            c.accumulation = 1
        }
        if ![15, 30, 60, 120].contains(&c.minutes) {
            c.minutes = 60
        }
        if !(0..=2).contains(&c.wishes) {
            c.wishes = 1
        }
        c.speed = c.speed.clamp(50, 200);
        c.density = c.density.clamp(4, 40);
        c.opacity = c.opacity.clamp(20, 100);
        c.volume = c.volume.clamp(0, 100);
        if c.keys.len() != 3 || !c.keys.bytes().all(|k| k.is_ascii_uppercase()) {
            c.keys = "HPS".into()
        }
        c
    }
    pub fn load() -> Self {
        Self::parse(&fs::read_to_string(path()).unwrap_or_default())
    }
    pub fn save(&self) -> std::io::Result<()> {
        let p = path();
        fs::create_dir_all(p.parent().unwrap())?;
        let t = p.with_extension("tmp");
        fs::write(&t, toml::to_string(self).unwrap())?;
        fs::rename(t, p)
    }
}
#[test]
fn recovery() {
    assert_eq!(Config::parse("accumulation=2").accumulation, 1);
    assert_eq!(Config::parse("accumulation=3").accumulation, 1);
    let migrated=Config::parse("version=1\nkeys='ABC'\npos=[-200,60]\nscale=125\nvolume=12\naccumulation='bad'\nminutes=7\nwishes=17\nplay=false");
    assert_eq!(
        (migrated.keys, migrated.pos, migrated.scale, migrated.volume),
        ("ABC".into(), Some([-200, 60]), 125, 12)
    );
    assert_eq!(
        (
            migrated.accumulation,
            migrated.minutes,
            migrated.wishes,
            migrated.play
        ),
        (1, 60, 1, false)
    );
    assert_eq!(Config::parse("!"), Config::default());
    assert_eq!(Config::parse("scale=-123").scale, 50);
    let c = Config {
        pos: Some([-321, 50]),
        ..Config::default()
    };
    assert_eq!(Config::parse(&toml::to_string(&c).unwrap()), c)
}
