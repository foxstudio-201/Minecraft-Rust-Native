//! Native startup and first title navigation using installed vanilla resources.
use crate::{
    assets::{self, Image, Reference},
    render,
};
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};
use windows_sys::Win32::Graphics::OpenGL::*;
type Result<T> = std::result::Result<T, String>;
const BASE: &str = "assets/minecraft/";
const CUBEMAP: u32 = 0x8513;
const CX: u32 = 0x8515;
const CLAMP_EDGE: u32 = 0x812f;
const WRAP_R: u32 = 0x8072;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Title,
    Worlds,
    Create,
    Options,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    None,
    Worlds,
    Back,
    Play,
    Quit,
    Create,
    Options,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rect {
    i: i32,
    j: i32,
    w: i32,
    h: i32,
}
impl Rect {
    fn contains(self, x: i32, y: i32) -> bool {
        x >= self.i && y >= self.j && x < self.i + self.w && y < self.j + self.h
    }
}
fn title_rows(w: i32, h: i32) -> [Rect; 5] {
    let y = h / 4 + 48;
    [
        Rect {
            i: w / 2 - 100,
            j: y,
            w: 200,
            h: 20,
        },
        Rect {
            i: w / 2 - 100,
            j: y + 24,
            w: 200,
            h: 20,
        },
        Rect {
            i: w / 2 - 100,
            j: y + 48,
            w: 200,
            h: 20,
        },
        Rect {
            i: w / 2 - 100,
            j: y + 96,
            w: 98,
            h: 20,
        },
        Rect {
            i: w / 2 + 2,
            j: y + 96,
            w: 98,
            h: 20,
        },
    ]
}
fn world_rows(w: i32, h: i32) -> [Rect; 6] {
    let x = w / 2 - 154;
    let y = h - 52;
    [
        Rect {
            i: x,
            j: y,
            w: 150,
            h: 20,
        },
        Rect {
            i: x + 158,
            j: y,
            w: 150,
            h: 20,
        },
        Rect {
            i: x,
            j: y + 24,
            w: 71,
            h: 20,
        },
        Rect {
            i: x + 79,
            j: y + 24,
            w: 71,
            h: 20,
        },
        Rect {
            i: x + 158,
            j: y + 24,
            w: 71,
            h: 20,
        },
        Rect {
            i: x + 237,
            j: y + 24,
            w: 71,
            h: 20,
        },
    ]
}
pub fn action(page: Page, width: i32, height: i32, x: i32, y: i32, exists: bool) -> Action {
    let (w, h) = render::gui_dimensions(width, height);
    let x = x * w / width.max(1);
    let y = y * h / height.max(1);
    match page {
        Page::Title => {
            let r = title_rows(w, h);
            if r[0].contains(x, y) {
                Action::Worlds
            } else if r[3].contains(x, y) {
                Action::Options
            } else if r[4].contains(x, y) {
                Action::Quit
            } else {
                Action::None
            }
        }
        Page::Worlds => {
            let r = world_rows(w, h);
            if r[5].contains(x, y) {
                Action::Back
            } else if !exists && r[1].contains(x, y) {
                Action::Create
            } else if exists && r[0].contains(x, y) {
                Action::Play
            } else {
                Action::None
            }
        }
        Page::Create | Page::Options => Action::None,
    }
}
pub fn parse_seed(text: &str) -> Option<u64> {
    let text = text.trim_matches(|c: char| c <= '\u{20}');
    if text.is_empty() {
        return None;
    }
    if let Ok(n) = text.parse::<i64>() {
        return Some(n as u64);
    }
    let hash = text
        .encode_utf16()
        .fold(0i32, |h, v| h.wrapping_mul(31).wrapping_add(v as i32));
    Some(hash as i64 as u64)
}
fn metadata_path(world: &Path) -> std::path::PathBuf {
    world.with_extension("xyo-name.json")
}
pub fn world_name(world: &Path) -> String {
    std::fs::read(metadata_path(world))
        .ok()
        .and_then(|v| serde_json::from_slice::<Value>(&v).ok())
        .and_then(|v| v["name"].as_str().map(str::to_owned))
        .unwrap_or_else(|| {
            world
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Native world")
                .into()
        })
}
pub fn save_name(world: &Path, name: &str) -> Result<()> {
    let p = metadata_path(world);
    let data = serde_json::to_vec(&serde_json::json!({"name":name})).map_err(|e| e.to_string())?;
    use std::io::Write;
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(p)
        .and_then(|mut f| f.write_all(&data))
        .map_err(|e| e.to_string())
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreateClick {
    None,
    Back,
    Confirm,
}
#[derive(Clone, Debug)]
pub struct CreateForm {
    pub name: String,
    pub seed: String,
    pub flat: bool,
    tab: usize,
    focus: Option<usize>,
}
impl CreateForm {
    pub fn new(name: String, seed: String) -> Self {
        Self {
            name,
            seed,
            flat: false,
            tab: 0,
            focus: Some(0),
        }
    }
    pub fn valid(&self) -> bool {
        !self.name.trim().is_empty()
    }
    pub fn input(&mut self, c: char) {
        if let Some(f) = self.focus {
            let text = if f == 0 {
                &mut self.name
            } else {
                &mut self.seed
            };
            if c == '\u{8}' {
                text.pop();
            } else if !c.is_control() && c.is_ascii() && text.len() < 48 {
                text.push(c);
            }
        }
    }
    pub fn click(&mut self, width: i32, height: i32, x: i32, y: i32) -> CreateClick {
        let (w, h) = render::gui_dimensions(width, height);
        let (x, y) = (x * w / width.max(1), y * h / height.max(1));
        for (i, t) in create_tabs(w).into_iter().enumerate() {
            if t.contains(x, y) {
                self.tab = i;
                self.focus = None;
                return CreateClick::None;
            }
        }
        let f = create_footer(w, h);
        if f[1].contains(x, y) {
            return CreateClick::Back;
        }
        if f[0].contains(x, y) && self.valid() {
            return CreateClick::Confirm;
        }
        if self.tab == 1
            && (Rect {
                i: w / 2 - 155,
                j: 42,
                w: 150,
                h: 20,
            })
            .contains(x, y)
        {
            self.flat = !self.flat;
            self.focus = None;
            return CreateClick::None;
        }
        self.focus = if self.tab == 0 && create_name(w).contains(x, y) {
            Some(0)
        } else if self.tab == 1 && create_seed(w).contains(x, y) {
            Some(1)
        } else {
            None
        };
        CreateClick::None
    }
}
fn create_tabs(w: i32) -> [Rect; 3] {
    let width = 130.min(w / 3);
    std::array::from_fn(|i| Rect {
        i: w / 2 - width * 3 / 2 + i as i32 * width,
        j: 0,
        w: width,
        h: 24,
    })
}
fn create_footer(w: i32, h: i32) -> [Rect; 2] {
    [
        Rect {
            i: w / 2 - 154,
            j: h - 28,
            w: 150,
            h: 20,
        },
        Rect {
            i: w / 2 + 4,
            j: h - 28,
            w: 150,
            h: 20,
        },
    ]
}
fn create_name(w: i32) -> Rect {
    Rect {
        i: w / 2 - 104,
        j: 48,
        w: 208,
        h: 20,
    }
}
fn create_seed(w: i32) -> Rect {
    Rect {
        i: w / 2 - 154,
        j: 88,
        w: 308,
        h: 20,
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PauseAction {
    None,
    Resume,
    SaveTitle,
    Options,
}
fn pause_rows(w: i32, h: i32) -> [Rect; 6] {
    // PauseScreen grid: source layout 50 px first top padding; 24 px subsequent rows,
    // whole grid vertical alignment .25 and original 98/204 button widths.
    let y = ((h - 166).max(0) as f32 * 0.25) as i32 + 50;
    [
        Rect {
            i: w / 2 - 102,
            j: y,
            w: 204,
            h: 20,
        },
        Rect {
            i: w / 2 - 102,
            j: y + 24,
            w: 98,
            h: 20,
        },
        Rect {
            i: w / 2 + 4,
            j: y + 24,
            w: 98,
            h: 20,
        },
        Rect {
            i: w / 2 - 102,
            j: y + 72,
            w: 98,
            h: 20,
        },
        Rect {
            i: w / 2 + 4,
            j: y + 72,
            w: 98,
            h: 20,
        },
        Rect {
            i: w / 2 - 102,
            j: y + 96,
            w: 204,
            h: 20,
        },
    ]
}
pub fn pause_action(width: i32, height: i32, x: i32, y: i32) -> PauseAction {
    let (w, h) = render::gui_dimensions(width, height);
    let (x, y) = (x * w / width.max(1), y * h / height.max(1));
    let r = pause_rows(w, h);
    if r[0].contains(x, y) {
        PauseAction::Resume
    } else if r[3].contains(x, y) {
        PauseAction::Options
    } else if r[5].contains(x, y) {
        PauseAction::SaveTitle
    } else {
        PauseAction::None
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeOptions {
    pub ambient_occlusion:bool,
    pub gamma_bits:u64,
    pub fov: i32,
    pub sensitivity: u16,
    pub invert_x: bool,
    pub invert_y: bool,
    pub scroll_log: i16,
    pub discrete_scroll: bool,
    pub improved_fog: bool,
    pub improved_transparency: bool,
    pub cloud_status: u8,
    pub cloud_range: i32,
}
impl Default for NativeOptions {
    fn default() -> Self {
        Self {
            ambient_occlusion:true,gamma_bits:0.5f64.to_bits(),
            fov: 70,
            sensitivity: 50,
            invert_x: false,
            invert_y: false,
            scroll_log: 0,
            discrete_scroll: false,
            improved_fog: true,
            improved_transparency: false,
            cloud_status: 2,
            cloud_range: 128,
        }
    }
}
impl NativeOptions {
    pub fn gamma(&self)->f64{f64::from_bits(self.gamma_bits)}
    pub fn load(world: &Path) -> Self {
        let p = world.with_extension("xyo-options.json");
        let mut out = Self::default();
        if let Some(v) = std::fs::read(p)
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        {
            if let Some(f) = v["fov"].as_i64().filter(|f| (30..=110).contains(f)) {
                out.fov = f as i32;
            }
            if let Some(v) = v["sensitivity"].as_u64().filter(|v| *v <= 100) {
                out.sensitivity = v as u16;
            }
            out.invert_x = v["invert_x"].as_bool().unwrap_or(false);
            out.invert_y = v["invert_y"].as_bool().unwrap_or(false);
            if let Some(n) = v["scroll_log"]
                .as_i64()
                .filter(|n| (-200..=100).contains(n))
            {
                out.scroll_log = n as i16;
            }
            out.discrete_scroll = v["discrete_scroll"].as_bool().unwrap_or(false);
            out.ambient_occlusion=v["ambient_occlusion"].as_bool().unwrap_or(true);
            if let Some(gamma)=v["gamma"].as_f64().filter(|&g|(0.0..=1.0).contains(&g)){out.gamma_bits=gamma.to_bits();}
            out.improved_fog = v["improved_fog"].as_bool().unwrap_or(true);
            out.improved_transparency = v["improved_transparency"].as_bool().unwrap_or(false);
            out.cloud_status = v["cloud_status"].as_u64().filter(|v| *v <= 2).unwrap_or(2) as u8;
            out.cloud_range = v["cloud_range"]
                .as_i64()
                .filter(|v| (2..=128).contains(v))
                .unwrap_or(128) as i32;
        }
        out
    }
    pub fn scroll_multiplier(self) -> f64 {
        10f64.powf(self.scroll_log as f64 / 100.)
    }
    pub fn mouse_delta(self, dx: f64, dy: f64) -> (f32, f32) {
        // Actual MouseHandler.turnPlayer normal unsmoothed branch, Entity.turn float multiplier.
        let f = self.sensitivity as f64 / 100. * 0.6000000238418579 + 0.20000000298023224;
        let g = f * f * f * 8.;
        let x = (dx * g) as f32 * 0.15f32;
        let y = (dy * g) as f32 * 0.15f32;
        (
            if self.invert_x { -x } else { x },
            if self.invert_y { -y } else { y },
        )
    }
    pub fn save(&self, world: &Path) -> Result<()> {
        let p = world.with_extension("xyo-options.json");
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(
            p,
            serde_json::to_vec(&serde_json::json!({"gamma":self.gamma(),"ambient_occlusion":self.ambient_occlusion,"fov":self.fov,"sensitivity":self.sensitivity,"invert_x":self.invert_x,"invert_y":self.invert_y,"scroll_log":self.scroll_log,"discrete_scroll":self.discrete_scroll,"improved_fog":self.improved_fog,"improved_transparency":self.improved_transparency,"cloud_status":self.cloud_status,"cloud_range":self.cloud_range})).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())
    }
}
fn option_slider(w: i32) -> Rect {
    Rect {
        i: w / 2 - 154,
        j: 33,
        w: 150,
        h: 20,
    }
}
fn option_done(w: i32, h: i32) -> Rect {
    Rect {
        i: w / 2 - 100,
        j: h - 27,
        w: 200,
        h: 20,
    }
}
pub fn option_input(
    opt: &mut NativeOptions,
    width: i32,
    height: i32,
    x: i32,
    y: i32,
    drag: bool,
) -> bool {
    let (w, h) = render::gui_dimensions(width, height);
    let (x, y) = (x * w / width.max(1), y * h / height.max(1));
    let r = option_slider(w);
    if drag && r.contains(x, y) {
        opt.fov = 30
            + ((x - r.i - 4) as f32 / (r.w - 8) as f32)
                .clamp(0., 1.)
                .mul_add(80., 0.)
                .round() as i32;
    }
    option_done(w, h).contains(x, y)
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingsTab {
    Main,
    Controls,
    Mouse,
    Video(i32),
}
pub fn settings_input(
    opt: &mut NativeOptions,
    tab: &mut SettingsTab,
    width: i32,
    height: i32,
    x: i32,
    y: i32,
    held: bool,
    edge: bool,
) -> bool {
    let (w, h) = render::gui_dimensions(width, height);
    let (mx, my) = (x * w / width.max(1), y * h / height.max(1));
    if edge && option_done(w, h).contains(mx, my) {
        match tab {
            SettingsTab::Main => return true,
            SettingsTab::Controls | SettingsTab::Video(_) => *tab = SettingsTab::Main,
            SettingsTab::Mouse => *tab = SettingsTab::Controls,
        }
        return false;
    }
    match tab {
        SettingsTab::Main => {
            if edge
                && (Rect {
                    i: w / 2 + 4,
                    j: 90,
                    w: 150,
                    h: 20,
                })
                .contains(mx, my)
            {
                *tab = SettingsTab::Controls;
            } else if edge
                && (Rect {
                    i: w / 2 - 154,
                    j: 90,
                    w: 150,
                    h: 20,
                })
                .contains(mx, my)
            {
                *tab = SettingsTab::Video(0);
            } else if held {
                option_input(opt, width, height, x, y, true);
            }
        }
        SettingsTab::Controls => {
            if edge
                && (Rect {
                    i: w / 2 - 154,
                    j: 36,
                    w: 150,
                    h: 20,
                })
                .contains(mx, my)
            {
                *tab = SettingsTab::Mouse;
            }
        }
        SettingsTab::Video(scroll) => {
            let bottom = h - 33;
            if my >= 33 && my < bottom {
                for (r, key, _header) in video_rows(w, *scroll) {
                    if !r.contains(mx, my) {
                        continue;
                    }
                    match key {
                        "options.improvedFog" if edge => opt.improved_fog = !opt.improved_fog,
                        "options.ao" if edge =>opt.ambient_occlusion=!opt.ambient_occlusion,
                        "options.gamma" if held=>opt.gamma_bits=((mx-r.i-4)as f64/(r.w-8)as f64).clamp(0.,1.).to_bits(),
                        "options.improvedTransparency" if edge => {
                            opt.improved_transparency = !opt.improved_transparency
                        }
                        "options.renderClouds" if edge => {
                            opt.cloud_status = (opt.cloud_status + 1) % 3
                        }
                        "options.renderCloudsDistance" if held => {
                            opt.cloud_range = 2
                                + (((mx - r.i - 4) as f32 / (r.w - 8) as f32).clamp(0., 1.) * 126.)
                                    .round() as i32
                        }
                        _ => {}
                    }
                }
            }
        }
        SettingsTab::Mouse => {
            let s = Rect {
                i: w / 2 - 154,
                j: 36,
                w: 150,
                h: 20,
            };
            if held && s.contains(mx, my) {
                opt.sensitivity = (((mx - s.i - 4) as f32 / (s.w - 8) as f32).clamp(0., 1.) * 100.)
                    .round() as u16;
            }
            let wheel = Rect {
                i: w / 2 + 4,
                j: 36,
                w: 150,
                h: 20,
            };
            if held && wheel.contains(mx, my) {
                opt.scroll_log = -200
                    + (((mx - wheel.i - 4) as f32 / (wheel.w - 8) as f32).clamp(0., 1.) * 300.)
                        .round() as i16;
            }
            if edge
                && (Rect {
                    i: w / 2 - 154,
                    j: 60,
                    w: 150,
                    h: 20,
                })
                .contains(mx, my)
            {
                opt.discrete_scroll = !opt.discrete_scroll;
            }
            if edge
                && (Rect {
                    i: w / 2 + 4,
                    j: 60,
                    w: 150,
                    h: 20,
                })
                .contains(mx, my)
            {
                opt.invert_x = !opt.invert_x;
            }
            if edge
                && (Rect {
                    i: w / 2 - 154,
                    j: 84,
                    w: 150,
                    h: 20,
                })
                .contains(mx, my)
            {
                opt.invert_y = !opt.invert_y;
            }
        }
    }
    false
}
// Source OptionsList rows, 25px item height; unsupported controls stay disabled.
const VIDEO_ROWS: [(&str, &str); 20] = [
    ("options.video.display.header", ""),
    ("options.fullscreen.exclusive.mode", ""),
    ("options.framerateLimit", "options.vsync"),
    ("options.inactivityFpsLimit", "options.guiScale"),
    ("options.fullscreen", "options.exclusiveFullscreen"),
    ("options.gamma", "options.graphicsApi"),
    ("options.preferDXGIPresent.experimental", ""),
    ("options.video.quality.header", ""),
    ("options.graphics.preset", ""),
    ("options.biomeBlendRadius", "options.renderDistance"),
    (
        "options.prioritizeChunkUpdates",
        "options.simulationDistance",
    ),
    ("options.ao", "options.renderClouds"),
    ("options.particles", "options.mipmapLevels"),
    ("options.entityShadows", "options.entityDistanceScaling"),
    (
        "options.accessibility.menu_background_blurriness",
        "options.renderCloudsDistance",
    ),
    ("options.cutoutLeaves", "options.weatherRadius"),
    ("options.textureFiltering", "options.maxAnisotropy"),
    ("options.improvedFog", "options.improvedTransparency"),
    ("options.video.preferences.header", ""),
    ("options.autosaveIndicator", "options.vignette"),
];
fn video_rows(w: i32, scroll: i32) -> Vec<(Rect, &'static str, bool)> {
    let mut rows = Vec::new();
    for (i, (a, b)) in VIDEO_ROWS
        .into_iter()
        .chain([("options.attackIndicator", "options.chunkFade")])
        .enumerate()
    {
        let j = 37 + i as i32 * 25 - scroll;
        let header = a.ends_with(".header");
        if header || b.is_empty() && [1usize, 8].contains(&i) {
            rows.push((
                Rect {
                    i: w / 2 - 155,
                    j,
                    w: 310,
                    h: 20,
                },
                a,
                header,
            ));
        } else {
            rows.push((
                Rect {
                    i: w / 2 - 155,
                    j,
                    w: 150,
                    h: 20,
                },
                a,
                false,
            ));
            if !b.is_empty() {
                rows.push((
                    Rect {
                        i: w / 2 + 5,
                        j,
                        w: 150,
                        h: 20,
                    },
                    b,
                    false,
                ));
            }
        }
    }
    rows
}
pub fn settings_scroll(tab: &mut SettingsTab, height: i32, width: i32, delta: f64) {
    if let SettingsTab::Video(scroll) = tab {
        let (_, h) = render::gui_dimensions(width, height);
        let max = (21 * 25 + 8 - (h - 66)).max(0);
        *scroll = (*scroll - (delta * 12.5).round() as i32).clamp(0, max);
    }
}
pub(crate) fn test_video_controls(o: &mut NativeOptions, tab: &mut SettingsTab) -> Result<()> {
    let (w, h) = render::gui_dimensions(1280, 720);
    let SettingsTab::Video(scroll) = *tab else {
        return Err("Video screen absent".into());
    };
    let fog = video_rows(w, scroll)
        .into_iter()
        .find(|(_, k, _)| *k == "options.improvedFog")
        .unwrap()
        .0;
    settings_input(
        o,
        tab,
        1280,
        720,
        (fog.i + fog.w / 2) * 1280 / w,
        (fog.j + 10) * 720 / h,
        true,
        true,
    );
    if o.improved_fog {
        return Err("Improved fog control did not toggle".into());
    }
    let trans = video_rows(w, scroll)
        .into_iter()
        .find(|(_, k, _)| *k == "options.improvedTransparency")
        .unwrap()
        .0;
    settings_input(
        o,
        tab,
        1280,
        720,
        (trans.i + trans.w / 2) * 1280 / w,
        (trans.j + 10) * 720 / h,
        true,
        true,
    );
    if !o.improved_transparency {
        return Err("Improved transparency source UI did not toggle".into());
    }
    settings_scroll(tab, 720, 1280, 10.);
    let SettingsTab::Video(scroll) = *tab else {
        unreachable!()
    };
    let rows = video_rows(w, scroll);
    for key in ["options.renderClouds", "options.renderCloudsDistance"] {
        let r = rows.iter().find(|(_, k, _)| *k == key).unwrap().0;
        if !(33..h - 33).contains(&(r.j + 10)) {
            return Err(format!(
                "Cloud option not visible {key} scroll={scroll} row={}",
                r.j
            ));
        }
        let x = if key == "options.renderCloudsDistance" {
            r.i + 20
        } else {
            r.i + r.w / 2
        };
        settings_input(
            o,
            tab,
            1280,
            720,
            x * 1280 / w,
            (r.j + 10) * 720 / h,
            true,
            true,
        );
    }
    if o.cloud_status != 0 || o.cloud_range >= 128 {
        return Err("Cloud controls did not update".into());
    }
    Ok(())
}
#[test]
fn source_video_control_persistence_input() {
    let mut o = NativeOptions::default();
    let mut tab = SettingsTab::Video(0);
    settings_scroll(&mut tab, 720, 1280, -100.);
    test_video_controls(&mut o, &mut tab).unwrap();
}
#[test]
fn source_video_options_connected_rows() {
    let mut o = NativeOptions::default();
    let mut tab = SettingsTab::Main;
    assert!(!settings_input(
        &mut o, &mut tab, 1280, 720, 380, 300, true, true
    ));
    assert_eq!(tab, SettingsTab::Video(0));
    let (w, h) = render::gui_dimensions(1280, 720);
    settings_scroll(&mut tab, 720, 1280, -100.);
    let SettingsTab::Video(s) = tab else { panic!() };
    let (r, _, _) = video_rows(w, s)
        .into_iter()
        .find(|(_, k, _)| *k == "options.improvedFog")
        .unwrap();
    assert!(r.j >= 33 && r.j + 20 < h - 33);
    assert!(!settings_input(
        &mut o,
        &mut tab,
        1280,
        720,
        (r.i + r.w / 2) * 1280 / w,
        (r.j + 10) * 720 / h,
        true,
        true
    ));
    assert!(!o.improved_fog);
}
#[derive(Default)]
pub struct WheelState {
    x: f64,
    y: f64,
}
impl WheelState {
    pub fn event(&mut self, opts: NativeOptions, x: f64, y: f64, selected: usize) -> usize {
        fn sign(v: f64) -> f64 {
            if v > 0. {
                1.
            } else if v < 0. {
                -1.
            } else {
                0.
            }
        }
        let scale = opts.scroll_multiplier();
        let (x, y) = if opts.discrete_scroll {
            (sign(x) * scale, sign(y) * scale)
        } else {
            (x * scale, y * scale)
        };
        if self.x != 0. && sign(x) != sign(self.x) {
            self.x = 0.;
        }
        if self.y != 0. && sign(y) != sign(self.y) {
            self.y = 0.;
        }
        self.x += x;
        self.y += y;
        let (ix, iy) = (self.x as i32, self.y as i32);
        self.x -= ix as f64;
        self.y -= iy as f64;
        let n = if iy == 0 { -ix } else { iy };
        (selected as i32 - n.signum()).rem_euclid(9) as usize
    }
}
pub fn verify_scroll(path: &Path) -> Result<usize> {
    let data = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut last = None;
    let mut state = WheelState::default();
    let mut selected = 0;
    let mut count = 0;
    for line in data.trim_start_matches('\u{feff}').lines() {
        let v = line.split('\t').collect::<Vec<_>>();
        if v.len() != 5 {
            return Err("Invalid scroll oracle row".into());
        }
        let log = v[0].parse::<i16>().map_err(|e| e.to_string())?;
        let discrete = v[1].parse::<bool>().map_err(|e| e.to_string())?;
        if last != Some((log, discrete)) {
            state = WheelState::default();
            selected = 0;
            last = Some((log, discrete));
        }
        let x = v[2].parse::<f64>().map_err(|e| e.to_string())?;
        let y = v[3].parse::<f64>().map_err(|e| e.to_string())?;
        let expected = v[4].parse::<usize>().map_err(|e| e.to_string())?;
        selected = state.event(
            NativeOptions {
                scroll_log: log,
                discrete_scroll: discrete,
                ..NativeOptions::default()
            },
            x,
            y,
            selected,
        );
        if selected != expected {
            return Err(format!(
                "Original scroll mismatch row {}: {} vs {}",
                count + 1,
                selected,
                expected
            ));
        }
        count += 1;
    }
    if count != 150 {
        return Err(format!("Expected 150 oracle rows, got {count}"));
    }
    Ok(count)
}
#[derive(Clone, Copy)]
struct Tex {
    id: u32,
    w: i32,
    h: i32,
}
unsafe fn texture(image: &Image, linear: bool) -> Tex {
    unsafe {
        let mut id = 0;
        glGenTextures(1, &mut id);
        glBindTexture(GL_TEXTURE_2D, id);
        let filter = if linear { GL_LINEAR } else { GL_NEAREST };
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, filter as i32);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, filter as i32);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, CLAMP_EDGE as i32);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, CLAMP_EDGE as i32);
        glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
        glTexImage2D(
            GL_TEXTURE_2D,
            0,
            GL_RGBA as i32,
            image.width as i32,
            image.height as i32,
            0,
            GL_RGBA,
            GL_UNSIGNED_BYTE,
            image.rgba.as_ptr().cast(),
        );
        Tex {
            id,
            w: image.width as i32,
            h: image.height as i32,
        }
    }
}
fn image(r: &mut Reference, path: &str) -> Result<Image> {
    assets::png(r.read(&format!("{BASE}{path}"))?)
}
#[derive(Clone, Copy)]
struct Glyph {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    advance: i32,
}
struct Font {
    tex: Tex,
    glyphs: BTreeMap<char, Glyph>,
}
impl Font {
    unsafe fn load(r: &mut Reference) -> Result<Self> {
        let spec: Value =
            serde_json::from_slice(&r.read(&format!("{BASE}font/include/default.json"))?)
                .map_err(|e| e.to_string())?;
        let provider = spec["providers"]
            .as_array()
            .ok_or("No font providers")?
            .iter()
            .find(|v| v["file"] == "minecraft:font/ascii.png")
            .ok_or("Original ASCII font provider missing")?;
        let rows = provider["chars"].as_array().ok_or("Font rows missing")?;
        let img = image(r, "textures/font/ascii.png")?;
        let cols = rows
            .first()
            .and_then(Value::as_str)
            .ok_or("Missing font row")?
            .chars()
            .count();
        let cw = img.width / cols;
        let ch = img.height / rows.len();
        if cw == 0 || ch == 0 || provider["ascent"].as_i64() != Some(7) || cw != 8 || ch != 8 {
            return Err("Unexpected source ASCII font geometry".into());
        }
        let mut glyphs = BTreeMap::new();
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.as_str().ok_or("Invalid font row")?.chars().enumerate() {
                if c == '\0' {
                    continue;
                }
                let mut width = 0;
                for gx in 0..cw {
                    for gy in 0..ch {
                        if img.rgba[((y * ch + gy) * img.width + x * cw + gx) * 4 + 3] != 0 {
                            width = width.max(gx + 1);
                        }
                    }
                }
                glyphs.insert(
                    c,
                    Glyph {
                        x: (x * cw) as i32,
                        y: (y * ch) as i32,
                        w: width as i32,
                        h: ch as i32,
                        advance: width as i32 + 1,
                    },
                );
            }
        }
        glyphs.insert(
            ' ',
            Glyph {
                x: 0,
                y: 0,
                w: 0,
                h: 0,
                advance: 4,
            },
        );
        Ok(Self {
            tex: unsafe { texture(&img, false) },
            glyphs,
        })
    }
    fn width(&self, text: &str) -> i32 {
        text.chars()
            .map(|c| {
                self.glyphs
                    .get(&c)
                    .or_else(|| self.glyphs.get(&'?'))
                    .map_or(0, |g| g.advance)
            })
            .sum()
    }
    unsafe fn draw(&self, text: &str, x: f32, y: f32, color: [f32; 4], shadow: bool) {
        unsafe {
            if shadow {
                self.draw(
                    text,
                    x + 1.,
                    y + 1.,
                    [color[0] * 0.25, color[1] * 0.25, color[2] * 0.25, color[3]],
                    false,
                );
            }
            let mut at = x;
            for c in text.chars() {
                if let Some(g) = self.glyphs.get(&c).or_else(|| self.glyphs.get(&'?')) {
                    if g.w > 0 {
                        blit(
                            self.tex,
                            [at, y, g.w as f32, g.h as f32],
                            [g.x as f32, g.y as f32, g.w as f32, g.h as f32],
                            color,
                        );
                    }
                    at += g.advance as f32;
                }
            }
        }
    }
    unsafe fn centered(&self, text: &str, x: i32, y: i32, color: [f32; 4]) {
        unsafe {
            self.draw(
                text,
                (x - self.width(text) / 2) as f32,
                y as f32,
                color,
                true,
            )
        }
    }
}
unsafe fn blit(tex: Tex, d: [f32; 4], s: [f32; 4], color: [f32; 4]) {
    unsafe {
        glEnable(GL_TEXTURE_2D);
        glBindTexture(GL_TEXTURE_2D, tex.id);
        glColor4f(color[0], color[1], color[2], color[3]);
        let [u, v, uw, vh] = s;
        let (u0, v0, u1, v1) = (
            u / tex.w as f32,
            v / tex.h as f32,
            (u + uw) / tex.w as f32,
            (v + vh) / tex.h as f32,
        );
        let [x, y, w, h] = d;
        glBegin(GL_QUADS);
        for (px, py, s, t) in [
            (x, y, u0, v0),
            (x + w, y, u1, v0),
            (x + w, y + h, u1, v1),
            (x, y + h, u0, v1),
        ] {
            glTexCoord2f(s, t);
            glVertex2f(px, py);
        }
        glEnd();
    }
}
const WHITE: [f32; 4] = [1., 1., 1., 1.];
unsafe fn logical_blit(tex: Tex, d: [f32; 4], s: [f32; 4], logical: [f32; 2]) {
    unsafe {
        let sx = tex.w as f32 / logical[0];
        let sy = tex.h as f32 / logical[1];
        blit(tex, d, [s[0] * sx, s[1] * sy, s[2] * sx, s[3] * sy], WHITE);
    }
}
unsafe fn menu_tile(tex: Tex, r: Rect) {
    unsafe {
        glBindTexture(GL_TEXTURE_2D, tex.id);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_REPEAT as i32);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT as i32);
        blit(
            tex,
            [r.i as f32, r.j as f32, r.w as f32, r.h as f32],
            [
                0.,
                0.,
                r.w as f32 * tex.w as f32 / 32.,
                r.h as f32 * tex.h as f32 / 32.,
            ],
            WHITE,
        );
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, CLAMP_EDGE as i32);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, CLAMP_EDGE as i32);
    }
}
unsafe fn whole(tex: Tex, x: f32, y: f32, w: f32, h: f32) {
    unsafe {
        blit(
            tex,
            [x, y, w, h],
            [0., 0., tex.w as f32, tex.h as f32],
            WHITE,
        )
    }
}
unsafe fn fill(r: Rect, col: [f32; 4]) {
    unsafe {
        glDisable(GL_TEXTURE_2D);
        glColor4f(col[0], col[1], col[2], col[3]);
        glBegin(GL_QUADS);
        for (x, y) in [
            (r.i, r.j),
            (r.i + r.w, r.j),
            (r.i + r.w, r.j + r.h),
            (r.i, r.j + r.h),
        ] {
            glVertex2f(x as f32, y as f32);
        }
        glEnd();
    }
}
unsafe fn slice(tex: Tex, r: Rect, b: i32) {
    unsafe {
        let xs = [0, b, r.w - b, r.w];
        let ys = [0, b, r.h - b, r.h];
        let us = [0, b, tex.w - b, tex.w];
        let vs = [0, b, tex.h - b, tex.h];
        for y in 0..3 {
            for x in 0..3 {
                blit(
                    tex,
                    [
                        (r.i + xs[x]) as f32,
                        (r.j + ys[y]) as f32,
                        (xs[x + 1] - xs[x]) as f32,
                        (ys[y + 1] - ys[y]) as f32,
                    ],
                    [
                        us[x] as f32,
                        vs[y] as f32,
                        (us[x + 1] - us[x]) as f32,
                        (vs[y + 1] - vs[y]) as f32,
                    ],
                    WHITE,
                );
            }
        }
    }
}
unsafe fn ortho(w: i32, h: i32) {
    unsafe {
        glDisable(GL_DEPTH_TEST);
        glDisable(GL_ALPHA_TEST);
        glDisable(GL_FOG);
        glEnable(GL_BLEND);
        glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
        glMatrixMode(GL_PROJECTION);
        glLoadIdentity();
        glOrtho(0., w as f64, h as f64, 0., -1., 1.);
        glMatrixMode(GL_MODELVIEW);
        glLoadIdentity();
    }
}
pub struct StartupUi {
    cube: u32,
    overlay: Tex,
    logo: Tex,
    edition: Tex,
    mojang: Tex,
    btn: [Tex; 3],
    icons: [Tex; 3],
    background: Tex,
    list: Tex,
    header: Tex,
    footer: Tex,
    field: Tex,
    world_icon: Tex,
    tabs: [Tex; 4],
    field_active: Tex,
    pause_icons: [Tex; 3],
    sliders: [Tex; 4],
    font: Font,
    lang: Value,
    splash: String,
}
impl StartupUi {
    pub unsafe fn load(r: &mut Reference, seed: u64) -> Result<Self> {
        let cube_images = [1, 3, 5, 4, 0, 2]
            .into_iter()
            .map(|i| {
                image(
                    r,
                    &format!("textures/gui/title/background/panorama_{i}.png"),
                )
            })
            .collect::<Result<Vec<_>>>()?;
        let mut cube = 0;
        unsafe {
            glGenTextures(1, &mut cube);
            glBindTexture(CUBEMAP, cube);
            for (face, img) in cube_images.iter().enumerate() {
                if img.width != img.height || img.width <= 1 {
                    return Err("Original panorama face is not square".into());
                }
                let stride = img.width * 4;
                let flipped = img
                    .rgba
                    .chunks_exact(stride)
                    .rev()
                    .flat_map(|r| r.iter().copied())
                    .collect::<Vec<_>>();
                glTexImage2D(
                    CX + face as u32,
                    0,
                    GL_RGBA as i32,
                    img.width as i32,
                    img.height as i32,
                    0,
                    GL_RGBA,
                    GL_UNSIGNED_BYTE,
                    flipped.as_ptr().cast(),
                );
            }
            for par in [GL_TEXTURE_WRAP_S, GL_TEXTURE_WRAP_T, WRAP_R] {
                glTexParameteri(CUBEMAP, par, CLAMP_EDGE as i32);
            }
            glTexParameteri(CUBEMAP, GL_TEXTURE_MIN_FILTER, GL_LINEAR as i32);
            glTexParameteri(CUBEMAP, GL_TEXTURE_MAG_FILTER, GL_LINEAR as i32);
        }
        let mut get =
            |p: &str, lin: bool| -> Result<Tex> { Ok(unsafe { texture(&image(r, p)?, lin) }) };
        let overlay = get("textures/gui/title/background/panorama_overlay.png", true)?;
        let logo = get("textures/gui/title/minecraft.png", false)?;
        let edition = get("textures/gui/title/edition.png", false)?;
        let mojang = get("textures/gui/title/mojangstudios.png", false)?;
        let btn = [
            get("textures/gui/sprites/widget/button.png", false)?,
            get("textures/gui/sprites/widget/button_highlighted.png", false)?,
            get("textures/gui/sprites/widget/button_disabled.png", false)?,
        ];
        let icons = [
            get("textures/gui/sprites/friends/friends.png", false)?,
            get("textures/gui/sprites/icon/language.png", false)?,
            get("textures/gui/sprites/icon/accessibility.png", false)?,
        ];
        let background = get("textures/gui/menu_background.png", false)?;
        let list = get("textures/gui/menu_list_background.png", false)?;
        let header = get("textures/gui/header_separator.png", false)?;
        let footer = get("textures/gui/footer_separator.png", false)?;
        let field = get("textures/gui/sprites/widget/text_field.png", false)?;
        let tabs = [
            get("textures/gui/sprites/widget/tab.png", false)?,
            get("textures/gui/sprites/widget/tab_highlighted.png", false)?,
            get("textures/gui/sprites/widget/tab_selected.png", false)?,
            get(
                "textures/gui/sprites/widget/tab_selected_highlighted.png",
                false,
            )?,
        ];
        let sliders = [
            get("textures/gui/sprites/widget/slider.png", false)?,
            get("textures/gui/sprites/widget/slider_highlighted.png", false)?,
            get("textures/gui/sprites/widget/slider_handle.png", false)?,
            get(
                "textures/gui/sprites/widget/slider_handle_highlighted.png",
                false,
            )?,
        ];
        let pause_icons = [
            get("textures/gui/sprites/pause_menu/other_players.png", false)?,
            get("textures/gui/sprites/pause_menu/bug.png", false)?,
            get("textures/gui/sprites/pause_menu/feedback.png", false)?,
        ];
        let field_active = get(
            "textures/gui/sprites/widget/text_field_highlighted.png",
            false,
        )?;
        let world_icon = get("textures/misc/unknown_server.png", false)?;
        let font = unsafe { Font::load(r)? };
        let lang = serde_json::from_slice(&r.read(&format!("{BASE}lang/en_us.json"))?)
            .map_err(|e| e.to_string())?;
        let splashes = String::from_utf8(r.read(&format!("{BASE}texts/splashes.txt"))?)
            .map_err(|e| e.to_string())?;
        let choices = splashes
            .lines()
            .filter(|s| {
                !s.is_empty() && s.len() < 50 && s.chars().all(|c| c.is_ascii_graphic() || c == ' ')
            })
            .collect::<Vec<_>>();
        let splash = choices
            .get(seed as usize % choices.len().max(1))
            .copied()
            .ok_or("No source splash text")?
            .to_owned();
        Ok(Self {
            cube,
            overlay,
            logo,
            edition,
            mojang,
            btn,
            icons,
            background,
            list,
            header,
            footer,
            field,
            world_icon,
            tabs,
            field_active,
            pause_icons,
            sliders,
            font,
            lang,
            splash,
        })
    }
    fn tr(&self, k: &str) -> &str {
        self.lang
            .get(k)
            .and_then(Value::as_str)
            .unwrap_or("Missing localization")
    }
    unsafe fn button(&self, r: Rect, label: &str, active: bool, hover: bool) {
        unsafe {
            slice(
                self.btn[if !active {
                    2
                } else if hover {
                    1
                } else {
                    0
                }],
                r,
                3,
            );
            self.font.centered(
                label,
                r.i + r.w / 2,
                r.j + (r.h - 8) / 2,
                if active {
                    WHITE
                } else {
                    [0.63, 0.63, 0.63, 1.]
                },
            );
        }
    }
    pub unsafe fn loading(&self, width: i32, height: i32, progress: f32) {
        unsafe {
            let (w, h) = render::gui_dimensions(width, height);
            glViewport(0, 0, width, height);
            glClearColor(239. / 255., 50. / 255., 61. / 255., 1.);
            glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
            ortho(w, h);
            let q = ((w as f64 * 0.75).min(h as f64) * 0.25) as f32;
            let half = q * 2.;
            let x = w / 2;
            let y = h / 2;
            logical_blit(
                self.mojang,
                [x as f32 - half, y as f32 - q * 0.5, half, q],
                [-0.0625, 0., 120., 60.],
                [120., 120.],
            );
            logical_blit(
                self.mojang,
                [x as f32, y as f32 - q * 0.5, half, q],
                [0.0625, 60., 120., 60.],
                [120., 120.],
            );
            let left = (x as f32 - half) as i32;
            let right = (x as f32 + half) as i32;
            let cy = (h as f64 * 0.8325) as i32;
            let top = cy - 5;
            let bot = cy + 5;
            fill(
                Rect {
                    i: left + 1,
                    j: top,
                    w: right - left - 2,
                    h: 1,
                },
                WHITE,
            );
            fill(
                Rect {
                    i: left + 1,
                    j: bot - 1,
                    w: right - left - 2,
                    h: 1,
                },
                WHITE,
            );
            fill(
                Rect {
                    i: left,
                    j: top,
                    w: 1,
                    h: 10,
                },
                WHITE,
            );
            fill(
                Rect {
                    i: right - 1,
                    j: top,
                    w: 1,
                    h: 10,
                },
                WHITE,
            );
            let p = ((right - left - 2) as f32 * progress.clamp(0., 1.)).ceil() as i32;
            if p > 2 {
                fill(
                    Rect {
                        i: left + 2,
                        j: top + 2,
                        w: p - 2,
                        h: 6,
                    },
                    WHITE,
                );
            }
            glFinish();
        }
    }
    unsafe fn panorama(&self, width: i32, height: i32, spin: f32) {
        unsafe {
            glViewport(0, 0, width, height);
            glDisable(GL_DEPTH_TEST);
            glDisable(GL_BLEND);
            glDisable(GL_FOG);
            glDisable(GL_ALPHA_TEST);
            glDisable(GL_TEXTURE_2D);
            glClearColor(0., 0., 0., 1.);
            glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
            glMatrixMode(GL_PROJECTION);
            glLoadIdentity();
            let near = 0.05;
            let top = near * (85f64.to_radians() / 2.).tan();
            let right = top * width as f64 / height as f64;
            glFrustum(-right, right, -top, top, near, 10.);
            glMatrixMode(GL_MODELVIEW);
            glLoadIdentity();
            glRotatef(190., 1., 0., 0.);
            glRotatef(-spin, 0., 1., 0.);
            glEnable(CUBEMAP);
            glBindTexture(CUBEMAP, self.cube);
            glColor4f(1., 1., 1., 1.);
            glBegin(GL_QUADS);
            for axis in 0..3 {
                for side in [-1., 1.] {
                    for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                        let mut v = [0.; 3];
                        v[axis] = side;
                        v[(axis + 1) % 3] = a;
                        v[(axis + 2) % 3] = b;
                        glTexCoord3f(v[0], v[1], v[2]);
                        glVertex3f(v[0], v[1], v[2]);
                    }
                }
            }
            glEnd();
            glDisable(CUBEMAP);
            let (w, h) = render::gui_dimensions(width, height);
            ortho(w, h);
            whole(self.overlay, 0., 0., w as f32, h as f32);
        }
    }
    pub unsafe fn draw(
        &self,
        page: Page,
        width: i32,
        height: i32,
        mouse: (i32, i32),
        spin: f32,
        world: &Path,
        exists: bool,
    ) {
        unsafe {
            let (w, h) = render::gui_dimensions(width, height);
            let mx = mouse.0 * w / width.max(1);
            let my = mouse.1 * h / height.max(1);
            match page {
                Page::Title => {
                    self.panorama(width, height, spin);
                    logical_blit(
                        self.logo,
                        [(w / 2 - 128) as f32, 30., 256., 44.],
                        [0., 0., 256., 44.],
                        [256., 64.],
                    );
                    logical_blit(
                        self.edition,
                        [(w / 2 - 64) as f32, 67., 128., 14.],
                        [0., 0., 128., 14.],
                        [128., 16.],
                    );
                    glPushMatrix();
                    glTranslatef(w as f32 / 2. + 123., 69., 0.);
                    glRotatef(-20., 0., 0., 1.);
                    let scale = (1.8 - (spin * 3.14159265).sin().abs() * 0.1) * 100.
                        / (self.font.width(&self.splash) + 32) as f32;
                    glScalef(scale, scale, 1.);
                    self.font.centered(&self.splash, 0, -8, [1., 1., 0., 1.]);
                    glPopMatrix();
                    let r = title_rows(w, h);
                    for (i, k) in [
                        "menu.singleplayer",
                        "menu.multiplayer",
                        "menu.online",
                        "menu.options",
                        "menu.quit",
                    ]
                    .iter()
                    .enumerate()
                    {
                        let enabled = i == 0 || i == 3 || i == 4;
                        self.button(r[i], self.tr(k), enabled, r[i].contains(mx, my));
                    }
                    for i in 0..3 {
                        let rect = Rect {
                            i: w / 2 - 34 + i as i32 * 24,
                            j: r[0].j + 72,
                            w: 20,
                            h: 20,
                        };
                        self.button(rect, "", false, false);
                        let ico = self.icons[i];
                        whole(ico, (rect.i + 2) as f32, (rect.j + 2) as f32, 16., 16.);
                    }
                    self.font.draw(
                        "Minecraft 26.4.1 / Rust Native dev",
                        2.,
                        (h - 10) as f32,
                        WHITE,
                        true,
                    );
                    let c = self.tr("title.credits");
                    self.font.draw(
                        c,
                        (w - self.font.width(c) - 2) as f32,
                        (h - 10) as f32,
                        WHITE,
                        true,
                    );
                }
                Page::Create | Page::Options => unreachable!("Use dedicated form renderer"),
                Page::Worlds => {
                    self.panorama(width, height, spin);
                    menu_tile(self.background, Rect { i: 0, j: 0, w, h });
                    // Original SelectWorldScreen HeaderAndFooterLayout: header 49, footer 60, row width 270, 8/4 gap footer.
                    self.font
                        .centered(self.tr("selectWorld.title"), w / 2, 8, WHITE);
                    let search = Rect {
                        i: w / 2 - 100,
                        j: 21,
                        w: 200,
                        h: 20,
                    };
                    slice(self.field, search, 3);
                    self.font.draw(
                        self.tr("gui.selectWorld.search"),
                        (search.i + 4) as f32,
                        (search.j + 6) as f32,
                        [0.55, 0.55, 0.55, 1.],
                        false,
                    );
                    menu_tile(
                        self.list,
                        Rect {
                            i: 0,
                            j: 49,
                            w,
                            h: (h - 109).max(0),
                        },
                    );
                    whole(self.header, 0., 47., w as f32, 2.);
                    whole(self.footer, 0., (h - 60) as f32, w as f32, 2.);
                    if exists {
                        let row = Rect {
                            i: w / 2 - 135,
                            j: 53,
                            w: 270,
                            h: 36,
                        };
                        fill(row, [1., 1., 1., 1.]);
                        fill(
                            Rect {
                                i: row.i + 1,
                                j: row.j + 1,
                                w: 268,
                                h: 34,
                            },
                            [0., 0., 0., 1.],
                        );
                        whole(
                            self.world_icon,
                            (row.i + 2) as f32,
                            (row.j + 2) as f32,
                            32.,
                            32.,
                        );
                        let n = world_name(world);
                        self.font
                            .draw(&n, (row.i + 38) as f32, (row.j + 2) as f32, WHITE, true);
                        self.font.draw(
                            "26.4.1 Rust Native dev",
                            (row.i + 38) as f32,
                            (row.j + 14) as f32,
                            [0.63, 0.63, 0.63, 1.],
                            true,
                        );
                        self.font.draw(
                            "Native world (provisional terrain)",
                            (row.i + 38) as f32,
                            (row.j + 24) as f32,
                            [0.63, 0.63, 0.63, 1.],
                            true,
                        );
                    } else {
                        self.font.centered(
                            "No native world in this launcher instance",
                            w / 2,
                            75,
                            WHITE,
                        );
                    }
                    let r = world_rows(w, h);
                    for (i, k) in [
                        "selectWorld.select",
                        "selectWorld.create",
                        "selectWorld.edit",
                        "selectWorld.delete",
                        "selectWorld.recreate",
                        "gui.back",
                    ]
                    .iter()
                    .enumerate()
                    {
                        let enabled = i == 5 || i == 0 && exists || i == 1 && !exists;
                        self.button(r[i], self.tr(k), enabled, r[i].contains(mx, my));
                    }
                }
            }
            glFinish();
        }
    }
    pub unsafe fn draw_create(
        &self,
        form: &CreateForm,
        width: i32,
        height: i32,
        mouse: (i32, i32),
        spin: f32,
    ) {
        unsafe {
            let (w, h) = render::gui_dimensions(width, height);
            let (mx, my) = (mouse.0 * w / width.max(1), mouse.1 * h / height.max(1));
            self.panorama(width, height, spin);
            menu_tile(self.background, Rect { i: 0, j: 0, w, h });
            menu_tile(
                self.list,
                Rect {
                    i: 0,
                    j: 24,
                    w,
                    h: (h - 60).max(0),
                },
            );
            whole(self.header, 0., 22., w as f32, 2.);
            whole(self.footer, 0., (h - 36) as f32, w as f32, 2.);
            for (i, r) in create_tabs(w).into_iter().enumerate() {
                let selected = i == form.tab;
                let tex =
                    self.tabs[(if selected { 2 } else { 0 }) + usize::from(r.contains(mx, my))];
                whole(tex, r.i as f32, r.j as f32, r.w as f32, r.h as f32);
                self.font.centered(
                    self.tr([
                        "createWorld.tab.game.title",
                        "createWorld.tab.world.title",
                        "createWorld.tab.more.title",
                    ][i]),
                    r.i + r.w / 2,
                    8,
                    WHITE,
                );
            }
            let field = |r: Rect, label: &str, value: &str, active: bool| {
                self.font
                    .draw(label, r.i as f32, (r.j - 12) as f32, WHITE, true);
                slice(
                    if active {
                        self.field_active
                    } else {
                        self.field
                    },
                    r,
                    3,
                );
                let t = if value.len() > 36 {
                    &value[value.len() - 36..]
                } else {
                    value
                };
                self.font
                    .draw(t, (r.i + 4) as f32, (r.j + 6) as f32, WHITE, false);
            };
            let gray = [0.63, 0.63, 0.63, 1.];
            match form.tab {
                0 => {
                    field(
                        create_name(w),
                        self.tr("selectWorld.enterName"),
                        &form.name,
                        form.focus == Some(0),
                    );
                    self.font
                        .centered("Native development world", w / 2, 72, gray);
                    for (i, k) in [
                        "selectWorld.gameMode",
                        "options.difficulty",
                        "selectWorld.allowCommands",
                    ]
                    .iter()
                    .enumerate()
                    {
                        self.button(
                            Rect {
                                i: w / 2 - 105,
                                j: 88 + i as i32 * 36,
                                w: 210,
                                h: 20,
                            },
                            self.tr(k),
                            false,
                            false,
                        );
                    }
                    self.font
                        .centered("Game modes not implemented", w / 2, 188, gray);
                }
                1 => {
                    self.button(
                        Rect {
                            i: w / 2 - 155,
                            j: 42,
                            w: 150,
                            h: 20,
                        },
                        &format!(
                            "{}: {}",
                            self.tr("selectWorld.mapType"),
                            self.tr(if form.flat {
                                "generator.minecraft.flat"
                            } else {
                                "generator.minecraft.normal"
                            })
                        ),
                        true,
                        false,
                    );
                    self.button(
                        Rect {
                            i: w / 2 + 5,
                            j: 42,
                            w: 150,
                            h: 20,
                        },
                        self.tr("selectWorld.customizeType"),
                        false,
                        false,
                    );
                    field(
                        create_seed(w),
                        self.tr("selectWorld.enterSeed"),
                        &form.seed,
                        form.focus == Some(1),
                    );
                    self.font
                        .centered(self.tr("selectWorld.seedInfo"), w / 2, 113, gray);
                    self.button(
                        Rect {
                            i: w / 2 - 155,
                            j: 130,
                            w: 310,
                            h: 20,
                        },
                        &format!(
                            "{}: {}",
                            self.tr("selectWorld.mapFeatures"),
                            self.tr("options.off")
                        ),
                        false,
                        false,
                    );
                    self.button(
                        Rect {
                            i: w / 2 - 155,
                            j: 158,
                            w: 310,
                            h: 20,
                        },
                        self.tr("selectWorld.bonusItems"),
                        false,
                        false,
                    );
                    self.font.centered(
                        if form.flat {
                            "Original flat layers; structures disabled"
                        } else {
                            "Provisional terrain; vanilla generation pending"
                        },
                        w / 2,
                        184,
                        gray,
                    );
                }
                _ => {
                    for (i, k) in [
                        "selectWorld.gameRules",
                        "selectWorld.dataPacks",
                        "selectWorld.experiments",
                    ]
                    .iter()
                    .enumerate()
                    {
                        self.button(
                            Rect {
                                i: w / 2 - 105,
                                j: 55 + i as i32 * 28,
                                w: 210,
                                h: 20,
                            },
                            self.tr(k),
                            false,
                            false,
                        );
                    }
                    self.font.centered(
                        "Not implemented in this development build",
                        w / 2,
                        148,
                        gray,
                    );
                }
            }
            for (i, r) in create_footer(w, h).into_iter().enumerate() {
                self.button(
                    r,
                    self.tr(if i == 0 {
                        "selectWorld.create"
                    } else {
                        "gui.cancel"
                    }),
                    i == 1 || form.valid(),
                    r.contains(mx, my),
                );
            }
            glFinish();
        }
    }
    pub unsafe fn draw_food_counts(
        &self,
        p: &crate::world::Player,
        width: i32,
        height: i32,
        inventory: bool,
    ) {
        unsafe {
            let (gw, gh) = render::gui_dimensions(width, height);
            ortho(gw, gh);
            let (left, top) = render::inventory_origin(gw, gh);
            for i in 0..9 {
                if p.hotbar[i] != crate::world::AIR && p.hotbar_counts[i] > 1 {
                    let count = p.hotbar_counts[i].to_string();
                    let (x, y) = if inventory {
                        (left + 9 + 18 * i as i32, top + 112)
                    } else {
                        (gw / 2 - 88 + 20 * i as i32, gh - 19)
                    };
                    self.font.draw(
                        &count,
                        (x + 17 - self.font.width(&count)) as f32,
                        (y + 9) as f32,
                        WHITE,
                        true,
                    );
                }
            }
            if !inventory && p.offhand.count > 1 {
                let n = p.offhand.count.to_string();
                self.font.draw(
                    &n,
                    (gw / 2 - 117 + 17 - self.font.width(&n)) as f32,
                    (gh - 10) as f32,
                    WHITE,
                    true,
                );
            }
        }
    }
    pub unsafe fn draw_table_text(
        &self,
        p: &crate::world::Player,
        width: i32,
        height: i32,
        mouse: (i32, i32),
        result: crate::world::ItemStack,
    ) {
        unsafe {
            let (gw, gh) = render::gui_dimensions(width, height);
            ortho(gw, gh);
            let (left, top) = render::survival_origin(gw, gh);
            let color = [64. / 255., 64. / 255., 64. / 255., 1.];
            self.font.draw(
                self.tr("container.crafting"),
                (left + 29) as f32,
                (top + 6) as f32,
                color,
                false,
            );
            self.font.draw(
                self.tr("container.inventory"),
                (left + 8) as f32,
                (top + 72) as f32,
                color,
                false,
            );
            for slot in 0..46 {
                let (x, y) = crate::craft::table_slot_pos(slot).unwrap();
                let s = if slot == 0 {
                    result
                } else if slot < 10 {
                    p.table_crafting[slot - 1]
                } else {
                    p.inventory_stack(slot - 10)
                };
                if s.count > 1 {
                    let n = s.count.to_string();
                    self.font.draw(
                        &n,
                        (left + x + 17 - self.font.width(&n)) as f32,
                        (top + y + 9) as f32,
                        WHITE,
                        true,
                    );
                }
            }
            if p.carried.count > 1 {
                let n = p.carried.count.to_string();
                let (mx, my) = (mouse.0 * gw / width.max(1), mouse.1 * gh / height.max(1));
                self.font.draw(
                    &n,
                    (mx + 9 - self.font.width(&n)) as f32,
                    (my + 1) as f32,
                    WHITE,
                    true,
                );
            }
        }
    }
    pub unsafe fn draw_furnace_text(
        &self,
        p: &crate::world::Player,
        width: i32,
        height: i32,
        mouse: (i32, i32),
        f: &crate::furnace::Furnace,
    ) {
        unsafe {
            let (gw, gh) = render::gui_dimensions(width, height);
            ortho(gw, gh);
            let (left, top) = render::survival_origin(gw, gh);
            let color = [64. / 255., 64. / 255., 64. / 255., 1.];
            self.font.draw(
                self.tr("container.furnace"),
                (left + (176 - self.font.width(self.tr("container.furnace"))) / 2) as f32,
                (top + 6) as f32,
                color,
                false,
            );
            self.font.draw(
                self.tr("container.inventory"),
                (left + 8) as f32,
                (top + 72) as f32,
                color,
                false,
            );
            for slot in 0..39 {
                let (x, y) = crate::furnace::slot_pos(slot).unwrap();
                let s = if slot < 3 {
                    f.slots[slot]
                } else {
                    p.inventory_stack(slot - 3)
                };
                if s.count > 1 {
                    let n = s.count.to_string();
                    self.font.draw(
                        &n,
                        (left + x + 17 - self.font.width(&n)) as f32,
                        (top + y + 9) as f32,
                        WHITE,
                        true,
                    );
                }
            }
            if p.carried.count > 1 {
                let n = p.carried.count.to_string();
                let (mx, my) = (mouse.0 * gw / width.max(1), mouse.1 * gh / height.max(1));
                self.font.draw(
                    &n,
                    (mx + 9 - self.font.width(&n)) as f32,
                    (my + 1) as f32,
                    WHITE,
                    true,
                );
            }
        }
    }
    pub unsafe fn draw_survival_text(
        &self,
        p: &crate::world::Player,
        width: i32,
        height: i32,
        mouse: (i32, i32),
        result: crate::world::ItemStack,
    ) {
        unsafe {
            let (gw, gh) = render::gui_dimensions(width, height);
            ortho(gw, gh);
            let (left, top) = render::survival_origin(gw, gh);
            self.font.draw(
                self.tr("container.crafting"),
                (left + 97) as f32,
                (top + 6) as f32,
                [64. / 255., 64. / 255., 64. / 255., 1.],
                false,
            );
            for i in 0..37 {
                let s = p.inventory_stack(i);
                if s.count > 1 {
                    let (x, y) = crate::world::inventory_slot_pos(i + 9).unwrap();
                    let n = s.count.to_string();
                    self.font.draw(
                        &n,
                        (left + x + 17 - self.font.width(&n)) as f32,
                        (top + y + 9) as f32,
                        WHITE,
                        true,
                    );
                }
            }
            for i in 0..4 {
                let s = p.crafting[i];
                if s.count > 1 {
                    let (x, y) = crate::world::inventory_slot_pos(i + 1).unwrap();
                    let n = s.count.to_string();
                    self.font.draw(
                        &n,
                        (left + x + 17 - self.font.width(&n)) as f32,
                        (top + y + 9) as f32,
                        WHITE,
                        true,
                    );
                }
            }
            if result.count > 1 {
                let n = result.count.to_string();
                self.font.draw(
                    &n,
                    (left + 154 + 17 - self.font.width(&n)) as f32,
                    (top + 28 + 9) as f32,
                    WHITE,
                    true,
                );
            }
            if p.carried.count > 1 {
                let n = p.carried.count.to_string();
                let (mx, my) = (mouse.0 * gw / width.max(1), mouse.1 * gh / height.max(1));
                self.font.draw(
                    &n,
                    (mx + 9 - self.font.width(&n)) as f32,
                    (my + 1) as f32,
                    WHITE,
                    true,
                );
            }
        }
    }
    pub unsafe fn draw_death(&self, width: i32, height: i32, mouse: (i32, i32), flow: DeathFlow) {
        unsafe {
            let (w, h) = render::gui_dimensions(width, height);
            ortho(w, h);
            // DeathScreen.extractDeathBackground: ARGB 0x60500000 -> 0xa0803030.
            glDisable(GL_TEXTURE_2D);
            glBegin(GL_QUADS);
            glColor4f(80. / 255., 0., 0., 96. / 255.);
            glVertex2f(0., 0.);
            glVertex2f(w as f32, 0.);
            glColor4f(128. / 255., 48. / 255., 48. / 255., 160. / 255.);
            glVertex2f(w as f32, h as f32);
            glVertex2f(0., h as f32);
            glEnd();
            let (mx, my) = (mouse.0 * w / width.max(1), mouse.1 * h / height.max(1));
            let rows = death_rows(w, h, flow.confirm);
            if flow.confirm {
                self.font.centered(
                    self.tr("deathScreen.quit.confirm"),
                    w / 2,
                    death_confirm_title(h),
                    WHITE,
                );
                self.button(
                    rows[0],
                    self.tr("deathScreen.titleScreen"),
                    flow.active(),
                    rows[0].contains(mx, my),
                );
                self.button(
                    rows[1],
                    self.tr("deathScreen.respawn"),
                    flow.active(),
                    rows[1].contains(mx, my),
                );
            } else {
                glPushMatrix();
                glScalef(2., 2., 1.);
                self.font
                    .centered(self.tr("deathScreen.title"), w / 4, 30, WHITE);
                glPopMatrix();
                let format = self.tr("deathScreen.score.value").replace("%1$s", "%s");
                if let Some((before, after)) = format.split_once("%s") {
                    let total =
                        self.font.width(before) + self.font.width("0") + self.font.width(after);
                    let left = w / 2 - total / 2;
                    let mid = left + self.font.width(before);
                    self.font.draw(before, left as f32, 100., WHITE, true);
                    self.font
                        .draw("0", mid as f32, 100., [1., 1., 85. / 255., 1.], true);
                    self.font.draw(
                        after,
                        (mid + self.font.width("0")) as f32,
                        100.,
                        WHITE,
                        true,
                    );
                }
                self.button(
                    rows[0],
                    self.tr("deathScreen.respawn"),
                    flow.active(),
                    rows[0].contains(mx, my),
                );
                self.button(
                    rows[1],
                    self.tr("deathScreen.titleScreen"),
                    flow.active(),
                    rows[1].contains(mx, my),
                );
            }
            glFinish();
        }
    }
    pub unsafe fn draw_pause(&self, width: i32, height: i32, mouse: (i32, i32)) {
        unsafe {
            let (w, h) = render::gui_dimensions(width, height);
            ortho(w, h);
            fill(Rect { i: 0, j: 0, w, h }, [0., 0., 0., 0.65]);
            self.font.centered(self.tr("menu.game"), w / 2, 40, WHITE);
            let (mx, my) = (mouse.0 * w / width.max(1), mouse.1 * h / height.max(1));
            let r = pause_rows(w, h);
            for (i, key) in [
                "menu.returnToGame",
                "gui.advancements",
                "gui.stats",
                "menu.options",
                "options.worldOptions.button",
                "menu.returnToMenu",
            ]
            .iter()
            .enumerate()
            {
                self.button(
                    r[i],
                    self.tr(key),
                    i == 0 || i == 3 || i == 5,
                    r[i].contains(mx, my),
                );
            }
            for i in 0..4 {
                let b = Rect {
                    i: w / 2 - 46 + i as i32 * 24,
                    j: r[0].j + 48,
                    w: 20,
                    h: 20,
                };
                self.button(b, "", false, false);
                let tex = if i == 0 {
                    self.icons[0]
                } else {
                    self.pause_icons[i - 1]
                };
                let n = [16., 16., 13., 20.][i];
                whole(
                    tex,
                    (b.i + 10) as f32 - n / 2.,
                    (b.j + 10) as f32 - n / 2.,
                    n,
                    n,
                );
            }
            glFinish();
        }
    }
    pub unsafe fn draw_options(
        &self,
        opt: NativeOptions,
        width: i32,
        height: i32,
        mouse: (i32, i32),
        spin: f32,
        in_game: bool,
    ) {
        unsafe {
            let (w, h) = render::gui_dimensions(width, height);
            let (mx, my) = (mouse.0 * w / width.max(1), mouse.1 * h / height.max(1));
            if !in_game {
                self.panorama(width, height, spin);
            } else {
                ortho(w, h);
                fill(Rect { i: 0, j: 0, w, h }, [0., 0., 0., 0.65]);
            }
            menu_tile(self.background, Rect { i: 0, j: 0, w, h });
            self.font
                .centered(self.tr("options.title"), w / 2, 16, WHITE);
            whole(self.header, 0., 59., w as f32, 2.);
            whole(self.footer, 0., (h - 33) as f32, w as f32, 2.);
            let r = option_slider(w);
            let hover = r.contains(mx, my);
            slice(self.sliders[usize::from(hover)], r, 3);
            let n = (opt.fov - 30) as f32 / 80.;
            let x = r.i + ((r.w - 8) as f32 * n).round() as i32;
            slice(
                self.sliders[2 + usize::from(hover)],
                Rect {
                    i: x,
                    j: r.j,
                    w: 8,
                    h: 20,
                },
                2,
            );
            let fmt = if opt.fov == 70 {
                self.tr("options.fov.min").to_owned()
            } else if opt.fov == 110 {
                self.tr("options.fov.max").to_owned()
            } else {
                opt.fov.to_string()
            };
            self.font.centered(
                &format!(
                    "{}: {}",
                    self.tr("options.fov"),
                    if opt.fov == 70 { "Normal" } else { &fmt }
                ),
                r.i + r.w / 2,
                r.j + 6,
                WHITE,
            );
            self.button(
                Rect {
                    i: w / 2 + 4,
                    j: r.j,
                    w: 150,
                    h: 20,
                },
                self.tr("options.online"),
                false,
                false,
            );
            for (i, k) in [
                "options.skinCustomisation",
                "options.sounds",
                "options.video",
                "options.controls",
                "options.language",
                "options.chat",
                "options.resourcepack",
                "options.accessibility",
                "options.telemetry",
                "options.credits_and_attribution",
            ]
            .iter()
            .enumerate()
            {
                let b = Rect {
                    i: w / 2 - 154 + (i as i32 % 2) * 158,
                    j: 66 + (i as i32 / 2) * 24,
                    w: 150,
                    h: 20,
                };
                self.button(b, self.tr(k), i == 2 || i == 3, b.contains(mx, my));
            }
            let done = option_done(w, h);
            self.button(done, self.tr("gui.done"), true, done.contains(mx, my));
            glFinish();
        }
    }
    pub unsafe fn draw_settings(
        &self,
        opt: NativeOptions,
        tab: SettingsTab,
        width: i32,
        height: i32,
        mouse: (i32, i32),
        spin: f32,
        in_game: bool,
    ) {
        if let SettingsTab::Video(scroll) = tab {
            unsafe {
                self.draw_video_settings(opt, scroll, width, height, mouse, spin, in_game);
            }
            return;
        }
        if tab == SettingsTab::Main {
            unsafe {
                self.draw_options(opt, width, height, mouse, spin, in_game);
            }
            return;
        }
        unsafe {
            let (w, h) = render::gui_dimensions(width, height);
            let (mx, my) = (mouse.0 * w / width.max(1), mouse.1 * h / height.max(1));
            if !in_game {
                self.panorama(width, height, spin);
            } else {
                ortho(w, h);
                fill(Rect { i: 0, j: 0, w, h }, [0., 0., 0., 0.65]);
            }
            menu_tile(self.background, Rect { i: 0, j: 0, w, h });
            self.font.centered(
                self.tr(if tab == SettingsTab::Controls {
                    "controls.title"
                } else {
                    "options.mouse_settings.title"
                }),
                w / 2,
                16,
                WHITE,
            );
            whole(self.header, 0., 31., w as f32, 2.);
            whole(self.footer, 0., (h - 33) as f32, w as f32, 2.);
            let rect = |i: usize| Rect {
                i: w / 2 - 154 + (i as i32 % 2) * 158,
                j: 36 + (i as i32 / 2) * 24,
                w: 150,
                h: 20,
            };
            if tab == SettingsTab::Controls {
                for (i, k) in [
                    "options.mouse_settings",
                    "controls.keybinds",
                    "key.sneak",
                    "key.sprint",
                    "key.attack",
                    "key.use",
                    "options.autoJump",
                    "options.sprintWindow",
                    "options.quitShortcuts",
                ]
                .iter()
                .enumerate()
                {
                    let b = rect(i);
                    self.button(b, self.tr(k), i == 0, b.contains(mx, my));
                }
            } else {
                let r = rect(0);
                let hover = r.contains(mx, my);
                slice(self.sliders[usize::from(hover)], r, 3);
                let x = r.i + ((r.w - 8) as f32 * opt.sensitivity as f32 / 100.).round() as i32;
                slice(
                    self.sliders[2 + usize::from(hover)],
                    Rect {
                        i: x,
                        j: r.j,
                        w: 8,
                        h: 20,
                    },
                    2,
                );
                let value = if opt.sensitivity == 0 {
                    self.tr("options.sensitivity.min").to_owned()
                } else if opt.sensitivity == 100 {
                    self.tr("options.sensitivity.max").to_owned()
                } else {
                    format!("{}%", opt.sensitivity * 2)
                };
                self.font.centered(
                    &format!("{}: {}", self.tr("options.sensitivity"), value),
                    r.i + r.w / 2,
                    r.j + 6,
                    WHITE,
                );
                for (i, k) in [
                    "options.mouseWheelSensitivity",
                    "options.discrete_mouse_scroll",
                    "options.invertMouseX",
                    "options.invertMouseY",
                    "options.allowCursorChanges",
                ]
                .iter()
                .enumerate()
                {
                    let b = rect(i + 1);
                    if i == 0 {
                        let hover = b.contains(mx, my);
                        slice(self.sliders[usize::from(hover)], b, 3);
                        let x = b.i
                            + ((b.w - 8) as f32 * (opt.scroll_log + 200) as f32 / 300.).round()
                                as i32;
                        slice(
                            self.sliders[2 + usize::from(hover)],
                            Rect {
                                i: x,
                                j: b.j,
                                w: 8,
                                h: 20,
                            },
                            2,
                        );
                        self.font.centered(
                            &format!("{}: {:.2}", self.tr(k), opt.scroll_multiplier()),
                            b.i + b.w / 2,
                            b.j + 6,
                            WHITE,
                        );
                        continue;
                    }
                    if i == 1 {
                        self.button(
                            b,
                            &format!(
                                "{}: {}",
                                self.tr(k),
                                self.tr(if opt.discrete_scroll {
                                    "options.on"
                                } else {
                                    "options.off"
                                })
                            ),
                            true,
                            b.contains(mx, my),
                        );
                        continue;
                    }
                    let label = if i == 2 || i == 3 {
                        format!(
                            "{}: {}",
                            self.tr(k),
                            self.tr(if if i == 2 { opt.invert_x } else { opt.invert_y } {
                                "options.on"
                            } else {
                                "options.off"
                            })
                        )
                    } else {
                        self.tr(k).to_owned()
                    };
                    self.button(b, &label, i == 2 || i == 3, b.contains(mx, my));
                }
            }
            let done = option_done(w, h);
            self.button(done, self.tr("gui.done"), true, done.contains(mx, my));
            glFinish();
        }
    }
    unsafe fn draw_video_settings(
        &self,
        opt: NativeOptions,
        scroll: i32,
        width: i32,
        height: i32,
        mouse: (i32, i32),
        spin: f32,
        in_game: bool,
    ) {
        unsafe {
            let (w, h) = render::gui_dimensions(width, height);
            let (mx, my) = (mouse.0 * w / width.max(1), mouse.1 * h / height.max(1));
            if !in_game {
                self.panorama(width, height, spin)
            } else {
                ortho(w, h);
                fill(Rect { i: 0, j: 0, w, h }, [0., 0., 0., 0.65]);
            }
            menu_tile(self.background, Rect { i: 0, j: 0, w, h });
            self.font
                .centered(self.tr("options.videoTitle"), w / 2, 16, WHITE);
            glEnable(GL_SCISSOR_TEST);
            glScissor(0, 33 * height / h, width, ((h - 66) * height / h).max(1));
            for (r, key, header) in video_rows(w, scroll) {
                if header {
                    self.font.centered(self.tr(key), w / 2, r.j + 6, WHITE);
                    continue;
                }
                let enabled = matches!(
                    key,
                    "options.improvedFog"
                        | "options.renderClouds"
                        | "options.renderCloudsDistance"
                        | "options.improvedTransparency"
                );
                let hover = r.contains(mx, my) && my >= 33 && my < h - 33;
                if key == "options.gamma" {
                    slice(self.sliders[usize::from(hover)],r,3);
                    let x=r.i+((r.w-8)as f64*opt.gamma()).round()as i32;
                    slice(self.sliders[2+usize::from(hover)],Rect{i:x,j:r.j,w:8,h:20},2);
                    let percent=(opt.gamma()*100.)as i32;
                    let value=match percent{0=>self.tr("options.gamma.min").to_owned(),50=>self.tr("options.gamma.default").to_owned(),100=>self.tr("options.gamma.max").to_owned(),n=>format!("{n}%")};
                    self.font.centered(&format!("{}: {}",self.tr(key),value),r.i+r.w/2,r.j+6,WHITE);
                    continue;
                }
                if key == "options.renderCloudsDistance" {
                    slice(self.sliders[usize::from(hover)], r, 3);
                    let x = r.i
                        + ((r.w - 8) as f32 * (opt.cloud_range - 2) as f32 / 126.).round() as i32;
                    slice(
                        self.sliders[2 + usize::from(hover)],
                        Rect {
                            i: x,
                            j: r.j,
                            w: 8,
                            h: 20,
                        },
                        2,
                    );
                    self.font.centered(
                        &format!("{}: {}", self.tr(key), opt.cloud_range),
                        r.i + r.w / 2,
                        r.j + 6,
                        WHITE,
                    );
                    continue;
                }
                let label = match key {
                    "options.ao"=>format!("{}: {}",self.tr(key),self.tr(if opt.ambient_occlusion{"options.on"}else{"options.off"})),
                    "options.improvedFog" => format!(
                        "{}: {}",
                        self.tr(key),
                        self.tr(if opt.improved_fog {
                            "options.on"
                        } else {
                            "options.off"
                        })
                    ),
                    "options.renderClouds" => format!(
                        "{}: {}",
                        self.tr(key),
                        self.tr(
                            ["options.off", "options.clouds.fast", "options.clouds.fancy"]
                                [opt.cloud_status as usize]
                        )
                    ),
                    "options.improvedTransparency" => {
                        format!(
                            "{}: {}",
                            self.tr(key),
                            self.tr(if opt.improved_transparency {
                                "options.on"
                            } else {
                                "options.off"
                            })
                        )
                    }
                    _ => self.tr(key).to_owned(),
                };
                self.button(r, &label, enabled, hover);
            }
            glDisable(GL_SCISSOR_TEST);
            whole(self.header, 0., 31., w as f32, 2.);
            whole(self.footer, 0., (h - 33) as f32, w as f32, 2.);
            let done = option_done(w, h);
            self.button(done, self.tr("gui.done"), true, done.contains(mx, my));
            glFinish();
        }
    }
    pub unsafe fn dispose(&self) {
        unsafe {
            let tex = [
                self.cube,
                self.overlay.id,
                self.logo.id,
                self.edition.id,
                self.mojang.id,
                self.btn[0].id,
                self.btn[1].id,
                self.btn[2].id,
                self.icons[0].id,
                self.icons[1].id,
                self.icons[2].id,
                self.background.id,
                self.list.id,
                self.header.id,
                self.footer.id,
                self.field.id,
                self.world_icon.id,
                self.tabs[0].id,
                self.tabs[1].id,
                self.tabs[2].id,
                self.tabs[3].id,
                self.field_active.id,
                self.pause_icons[0].id,
                self.pause_icons[1].id,
                self.pause_icons[2].id,
                self.sliders[0].id,
                self.sliders[1].id,
                self.sliders[2].id,
                self.sliders[3].id,
                self.font.tex.id,
            ];
            glDeleteTextures(tex.len() as i32, tex.as_ptr());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_scroll_accumulator_wrap() {
        let mut w = WheelState::default();
        let o = NativeOptions::default();
        let mut selected = 0;
        for x in [0.25, 0.25, 0.25] {
            selected = w.event(o, 0., x, selected);
            assert_eq!(selected, 0);
        }
        selected = w.event(o, 0., 0.25, selected);
        assert_eq!(selected, 8);
        selected = w.event(o, 0., -1., selected);
        assert_eq!(selected, 0);
        selected = w.event(o, 0., -0.8, selected);
        assert_eq!(selected, 0);
        selected = w.event(o, 0., 0.4, selected);
        assert_eq!(selected, 0);
        selected = w.event(o, 0., 0.6, selected);
        assert_eq!(selected, 8);
        let d = NativeOptions {
            discrete_scroll: true,
            ..o
        };
        assert_eq!(w.event(d, 0., -0.01, 8), 0);
    }
    #[test]
    fn mouse_source_formula_and_invert() {
        let a = NativeOptions::default();
        let (x, y) = a.mouse_delta(100., -50.);
        assert!((x - 15.).abs() < 0.00001 && (y + 7.5).abs() < 0.00001);
        let b = NativeOptions {
            invert_x: true,
            invert_y: true,
            ..a
        };
        assert_eq!(b.mouse_delta(100., -50.), (-x, -y));
    }
    #[test]
    fn pause_actions_source_rows() {
        let r = pause_rows(427, 240);
        assert_eq!(r[0].w, 204);
        assert_eq!(r[5].j - r[0].j, 96);
        assert_eq!(
            pause_action(1280, 720, 640, (r[0].j + 10) * 3),
            PauseAction::Resume
        );
        assert_eq!(
            pause_action(1280, 720, 640, (r[5].j + 10) * 3),
            PauseAction::SaveTitle
        );
    }
    #[test]
    fn creation_seed_and_form() {
        assert_eq!(parse_seed("   "), None);
        assert_eq!(parse_seed("-1"), Some(u64::MAX));
        assert_eq!(
            parse_seed("Minecraft"),
            Some((-1595926131i32) as i64 as u64)
        );
        let mut f = CreateForm::new("World".into(), "42".into());
        f.input('s');
        assert_eq!(f.name, "Worlds");
        f.input('\u{8}');
        assert_eq!(f.name, "World");
        assert_eq!(
            action(Page::Worlds, 1280, 720, 800, 592, false),
            Action::Create
        );
    }
    #[test]
    fn original_title_layout_and_navigation() {
        let r = title_rows(427, 240);
        assert_eq!(
            r[0],
            Rect {
                i: 113,
                j: 108,
                w: 200,
                h: 20
            }
        );
        assert_eq!(r[4].j, 204);
        assert_eq!(
            action(Page::Title, 1280, 720, 640, 350, true),
            Action::Worlds
        );
        assert_eq!(action(Page::Title, 1280, 720, 640, 420, true), Action::None);
        let footer = world_rows(427, 240);
        let click = (footer[0].i + 10, footer[0].j + 10);
        assert_eq!(
            action(
                Page::Worlds,
                1280,
                720,
                (click.0 * 1280 + 426) / 427,
                click.1 * 3,
                true
            ),
            Action::Play
        );
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct DeathFlow {
    pub confirm: bool,
    pub ticks: u8,
}
#[derive(Debug, PartialEq, Eq)]
pub enum DeathAction {
    None,
    Respawn,
    Title,
}
fn death_confirm_title(h: i32) -> i32 {
    (h - 61) / 2
}
fn death_rows(w: i32, h: i32, confirm: bool) -> [Rect; 2] {
    if confirm {
        let x = (w - 304) / 2;
        let y = death_confirm_title(h) + 41;
        [
            Rect {
                i: x,
                j: y,
                w: 150,
                h: 20,
            },
            Rect {
                i: x + 154,
                j: y,
                w: 150,
                h: 20,
            },
        ]
    } else {
        [
            Rect {
                i: w / 2 - 100,
                j: h / 4 + 72,
                w: 200,
                h: 20,
            },
            Rect {
                i: w / 2 - 100,
                j: h / 4 + 96,
                w: 200,
                h: 20,
            },
        ]
    }
}
impl DeathFlow {
    pub fn active(self) -> bool {
        self.ticks >= 20
    }
    pub fn tick(&mut self) {
        self.ticks = (self.ticks + 1).min(20);
    }
    pub fn escape(&mut self) {
        if self.confirm && self.active() {
            self.confirm = false;
            self.ticks = 0;
        }
    }
    pub fn click(&mut self, w: i32, h: i32, x: i32, y: i32) -> DeathAction {
        if !self.active() {
            return DeathAction::None;
        }
        let (gw, gh) = render::gui_dimensions(w, h);
        let (x, y) = (x * gw / w.max(1), y * gh / h.max(1));
        let rows = death_rows(gw, gh, self.confirm);
        if rows[0].contains(x, y) {
            return if self.confirm {
                DeathAction::Title
            } else {
                DeathAction::Respawn
            };
        }
        if rows[1].contains(x, y) {
            if self.confirm {
                return DeathAction::Respawn;
            }
            self.confirm = true;
            self.ticks = 0;
        }
        DeathAction::None
    }
}
pub fn verify_death_layout(path: &Path) -> Result<String> {
    let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut rows, mut errors) = (0, 0);
    for l in s.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<i32>().map_err(|e| e.to_string());
        if p[0] != "C" {
            return Err("Unknown death layout".into());
        }
        let (w, h) = (n(1)?, n(2)?);
        let r = death_rows(w, h, true);
        rows += 1;
        errors += (death_confirm_title(h) != n(3)?
            || n(4)? != 0
            || r[0].i != n(5)?
            || r[0].j != n(6)?
            || r[0].w != n(7)?
            || r[0].h != n(8)?
            || r[1].i != n(9)?
            || r[1].j != n(10)?) as usize;
    }
    if rows != 25 || errors != 0 {
        return Err(format!("Death layout oracle {rows}, mismatch {errors}"));
    }
    Ok(format!(
        "source_confirmation_layout_cases={rows}\nsource_confirmation_layout_mismatches={errors}\n"
    ))
}

pub(crate) fn test_source_lighting_controls(o:&mut NativeOptions)->Result<(SettingsTab,SettingsTab)>{
    let(w,h)=render::gui_dimensions(1280,720);
    if !o.ambient_occlusion||o.gamma()!=0.5{return Err("Source visual defaults mismatch".into());}
    let row=|key:&str,scroll:i32|video_rows(w,scroll).into_iter().find(|(_,k,_)|*k==key).unwrap().0;
    let gamma_scroll=(row("options.gamma",0).j-50).max(0);
    let mut gamma_tab=SettingsTab::Video(gamma_scroll);let r=row("options.gamma",gamma_scroll);
    assert!((33..h-33).contains(&(r.j+10)));
    settings_input(o,&mut gamma_tab,1280,720,(r.i+r.w-4)*1280/w,(r.j+10)*720/h,true,true);
    assert!(o.gamma()>0.95,"Source gamma slider high");
    settings_input(o,&mut gamma_tab,1280,720,(r.i+4)*1280/w,(r.j+10)*720/h,true,true);
    assert!(o.gamma()<0.05,"Source gamma slider low");
    let ao_scroll=(row("options.ao",0).j-50).max(0);
    let mut ao_tab=SettingsTab::Video(ao_scroll);let r=row("options.ao",ao_scroll);
    settings_input(o,&mut ao_tab,1280,720,(r.i+r.w/2)*1280/w,(r.j+10)*720/h,true,true);
    assert!(!o.ambient_occlusion,"Source AO click toggle");
    Ok((gamma_tab,ao_tab))
}
#[test]fn source_lighting_video_controls_default_and_input(){
    let mut options=NativeOptions::default();test_source_lighting_controls(&mut options).unwrap();
}
