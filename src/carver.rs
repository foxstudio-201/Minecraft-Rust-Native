//! Native implementation of the two 26.4.1 ordinary cave carver profiles.
//! Source configs are read from the local reference JAR. Canyon is a separate stage.
use serde_json::Value;
use std::{collections::BTreeSet, path::Path};
type Result<T> = std::result::Result<T, String>;
pub const MIN_Y: i32 = -63;
pub const MAX_Y: i32 = 312;
#[derive(Clone)]
struct Legacy(u64);
impl Legacy {
    fn new(seed: u64) -> Self {
        Self((seed ^ 0x5deece66d) & ((1u64 << 48) - 1))
    }
    fn bits(&mut self, b: u32) -> u32 {
        self.0 = (self.0.wrapping_mul(0x5deece66d).wrapping_add(11)) & ((1u64 << 48) - 1);
        (self.0 >> (48 - b)) as u32
    }
    fn int(&mut self, n: u32) -> u32 {
        assert!(n > 0);
        if n.is_power_of_two() {
            return ((n as u64 * self.bits(31) as u64) >> 31) as u32;
        }
        loop {
            let a = self.bits(31);
            let v = a % n;
            if (a.wrapping_sub(v).wrapping_add(n - 1) as i32) >= 0 {
                return v;
            }
        }
    }
    fn float(&mut self) -> f32 {
        self.bits(24) as f32 * (1. / 16777216.)
    }
    fn long(&mut self) -> u64 {
        let a = self.bits(32) as i32 as i64;
        let b = self.bits(32) as i32 as i64;
        (a << 32).wrapping_add(b) as u64
    }
    fn feature(seed: u64, cx: i32, cz: i32) -> Self {
        let mut r = Self::new(seed);
        let a = r.long();
        let b = r.long();
        Self::new((cx as i64 as u64).wrapping_mul(a) ^ (cz as i64 as u64).wrapping_mul(b) ^ seed)
    }
}
#[derive(Clone, Copy)]
enum Float {
    Const(f32),
    Uniform(f32, f32),
    Trapezoid(f32, f32, f32),
}
impl Float {
    fn parse(v: &Value) -> Result<Self> {
        if let Some(n) = v.as_f64() {
            return Ok(Self::Const(n as f32));
        }
        let f = |name: &str| {
            v[name]
                .as_f64()
                .map(|x| x as f32)
                .ok_or_else(|| format!("Missing carver float {name}"))
        };
        match v["type"].as_str() {
            Some("minecraft:uniform") => {
                Ok(Self::Uniform(f("min_inclusive")?, f("max_exclusive")?))
            }
            Some("minecraft:trapezoid") => Ok(Self::Trapezoid(f("min")?, f("max")?, f("plateau")?)),
            _ => Err("Unsupported source carver float provider".into()),
        }
    }
    fn sample(self, r: &mut Legacy) -> f32 {
        match self {
            Self::Const(v) => v,
            Self::Uniform(a, b) => a + r.float() * (b - a),
            Self::Trapezoid(a, b, p) => {
                let len = b - a;
                let half = (len - p) / 2.;
                let other = len - half;
                a + r.float() * other + r.float() * half
            }
        }
    }
}
#[derive(Clone)]
pub struct CaveProfile {
    name: String,
    prob: f32,
    ymin: i32,
    ymax: i32,
    count_min: u32,
    count_max: u32,
    thickness: Float,
    weird: bool,
    room: Float,
    horizontal: Float,
    vertical: Float,
    start_vertical: Float,
    floor: Float,
}
impl CaveProfile {
    fn load(r: &mut crate::assets::Reference, name: &str) -> Result<Self> {
        let v: Value = serde_json::from_slice(
            &r.read(&format!("data/minecraft/worldgen/carver/{name}.json"))?,
        )
        .map_err(|e| e.to_string())?;
        if v["type"] != "minecraft:cave"
            || v["count"]["type"] != "minecraft:very_biased_to_bottom"
            || v["y"]["type"] != "minecraft:uniform"
        {
            return Err("Unsupported source cave profile".into());
        }
        let anchor = |a: &Value| -> Result<i32> {
            if let Some(n) = a["absolute"].as_i64() {
                Ok(n as i32)
            } else if let Some(n) = a["above_bottom"].as_i64() {
                Ok(-64 + n as i32)
            } else if let Some(n) = a["below_top"].as_i64() {
                Ok(319 - n as i32)
            } else {
                Err("Unsupported carver anchor".into())
            }
        };
        Ok(Self {
            name: name.into(),
            prob: v["probability"].as_f64().ok_or("Missing probability")? as f32,
            ymin: anchor(&v["y"]["min_inclusive"])?,
            ymax: anchor(&v["y"]["max_inclusive"])?,
            count_min: v["count"]["min_inclusive"]
                .as_u64()
                .ok_or("Missing count min")? as u32,
            count_max: v["count"]["max_inclusive"]
                .as_u64()
                .ok_or("Missing count max")? as u32,
            thickness: Float::parse(&v["thickness"])?,
            weird: v["weird_thickness_bias"].as_bool().unwrap_or(false),
            room: Float::parse(&v["room_vertical_radius_multiplier"])?,
            horizontal: Float::parse(&v["horizontal_radius_multiplier"])?,
            vertical: Float::parse(&v["vertical_radius_multiplier"])?,
            start_vertical: if v.get("start_vertical_radius_multiplier").is_some() {
                Float::parse(&v["start_vertical_radius_multiplier"])?
            } else {
                Float::Const(1.)
            },
            floor: Float::parse(&v["floor_level"])?,
        })
    }
    fn start(&self, r: &mut Legacy) -> bool {
        r.float() <= self.prob
    }
    fn carve(&self, r: &mut Legacy, target: (i32, i32), origin: (i32, i32), mask: &mut Mask) {
        let a = r.int(self.count_max - self.count_min + 1);
        let b = r.int(a + 1);
        let count = self.count_min + r.int(b + 1);
        // Source WorldCarver.getRange()=4; sectionToBlockCoord(2*4-1)=112.
        const RANGE: i32 = 112;
        for _ in 0..count {
            let x = (origin.0 * 16 + r.int(16) as i32) as f64;
            let y = (self.ymin + r.int((self.ymax - self.ymin + 1) as u32) as i32) as f64;
            let z = (origin.1 * 16 + r.int(16) as i32) as f64;
            let hm = self.horizontal.sample(r) as f64;
            let vm = self.vertical.sample(r) as f64;
            let sv = self.start_vertical.sample(r) as f64;
            let floor = self.floor.sample(r) as f64;
            let mut n = 1;
            if r.int(4) == 0 {
                let rm = self.room.sample(r) as f64;
                let thick = 1. + r.float() * 6.;
                let rad = 1.5 + (sin(1.5707963705062866) * thick) as f64;
                ellipse(target, [x + 1., y, z], rad, rad * rm, mask, |x, y, z| {
                    y <= floor || x * x + y * y + z * z >= 1.
                });
                n += r.int(4);
            }
            for _ in 0..n {
                let yaw = r.float() * std::f32::consts::TAU;
                let pitch = (r.float() - 0.5) / 4.;
                let mut thick = self.thickness.sample(r);
                if self.weird && r.int(10) == 0 {
                    thick *= r.float() * r.float() * 3. + 1.;
                }
                let len = RANGE - r.int((RANGE / 4) as u32) as i32;
                let seed = r.long();
                tunnel(
                    target,
                    seed,
                    [x, y, z],
                    hm,
                    vm,
                    thick,
                    yaw,
                    pitch,
                    0,
                    len,
                    sv,
                    floor,
                    mask,
                );
            }
        }
    }
}
fn sin(v: f64) -> f32 {
    let i = ((v.abs() * 10430.378350470453 + 0.5) as u64 & 65535) as usize;
    let s = match i {
        0 | 32768 => 0.,
        16384 => 1.,
        49152 => -1.,
        _ => (i as f64 * std::f64::consts::PI * 2. / 65536.).sin() as f32,
    };
    if v < 0. { -s } else { s }
}
fn cos(v: f64) -> f32 {
    let i = ((v.abs() * 10430.378350470453 + 16384. + 0.5) as u64 & 65535) as usize;
    match i {
        0 | 32768 => 0.,
        16384 => 1.,
        49152 => -1.,
        _ => (i as f64 * std::f64::consts::PI * 2. / 65536.).sin() as f32,
    }
}
pub struct Mask {
    cells: Vec<bool>,
}
impl Mask {
    fn new() -> Self {
        Self {
            cells: vec![false; 16 * 16 * 384],
        }
    }
    pub fn get(&self, x: usize, z: usize, y: i32) -> bool {
        (-64..320).contains(&y) && self.cells[(x * 16 + z) * 384 + (y + 64) as usize]
    }
    fn set(&mut self, x: i32, z: i32, y: i32) {
        debug_assert!((0..16).contains(&x) && (0..16).contains(&z) && (MIN_Y..=MAX_Y).contains(&y));
        self.cells[((x * 16 + z) * 384 + y + 64) as usize] = true
    }
    pub fn count(&self) -> usize {
        self.cells.iter().filter(|&&b| b).count()
    }
}
fn ellipse_y(
    target: (i32, i32),
    p: [f64; 3],
    hr: f64,
    vr: f64,
    m: &mut Mask,
    skip: impl Fn(f64, f64, f64, i32) -> bool,
) {
    let (x0, z0) = (target.0 * 16, target.1 * 16);
    let mid = [(x0 + 8) as f64, (z0 + 8) as f64];
    let limit = 16. + hr * 2.;
    if (p[0] - mid[0]).abs() > limit || (p[2] - mid[1]).abs() > limit {
        return;
    }
    let xmin = ((p[0] - hr).floor() as i32 - x0 - 1).max(0);
    let xmax = ((p[0] + hr).floor() as i32 - x0).min(15);
    let zmin = ((p[2] - hr).floor() as i32 - z0 - 1).max(0);
    let zmax = ((p[2] + hr).floor() as i32 - z0).min(15);
    let ymin = ((p[1] - vr).floor() as i32 - 1).max(MIN_Y);
    let ymax = ((p[1] + vr).floor() as i32 + 1).min(MAX_Y);
    for x in xmin..=xmax {
        let nx = ((x0 + x) as f64 + 0.5 - p[0]) / hr;
        for z in zmin..=zmax {
            let nz = ((z0 + z) as f64 + 0.5 - p[2]) / hr;
            if nx * nx + nz * nz >= 1. {
                continue;
            }
            for y in (ymin + 1..=ymax).rev() {
                let ny = (y as f64 - 0.5 - p[1]) / vr;
                if !skip(nx, ny, nz, y) {
                    m.set(x, z, y);
                }
            }
        }
    }
}
fn ellipse(
    target: (i32, i32),
    p: [f64; 3],
    hr: f64,
    vr: f64,
    m: &mut Mask,
    skip: impl Fn(f64, f64, f64) -> bool,
) {
    ellipse_y(target, p, hr, vr, m, |x, y, z, _| skip(x, y, z))
}
fn reach(target: (i32, i32), p: [f64; 3], step: i32, end: i32, thick: f32) -> bool {
    let dx = p[0] - (target.0 * 16 + 8) as f64;
    let dz = p[2] - (target.1 * 16 + 8) as f64;
    let remaining = (end - step) as f64;
    let lim = (thick + 2. + 16.) as f64;
    dx * dx + dz * dz - remaining * remaining <= lim * lim
}
fn tunnel(
    target: (i32, i32),
    seed: u64,
    mut p: [f64; 3],
    hm: f64,
    vm: f64,
    thick: f32,
    mut yaw: f32,
    mut pitch: f32,
    start: i32,
    end: i32,
    ys: f64,
    floor: f64,
    mask: &mut Mask,
) {
    let mut r = Legacy::new(seed);
    let branch = r.int((end / 2) as u32) as i32 + end / 4;
    let slow = r.int(6) == 0;
    let (mut vy, mut vp) = (0f32, 0f32);
    for step in start..end {
        let rad =
            1.5 + (sin((std::f32::consts::PI * step as f32 / end as f32) as f64) * thick) as f64;
        let vr = rad * ys;
        let cp = cos(pitch as f64);
        p[0] += (cos(yaw as f64) * cp) as f64;
        p[1] += sin(pitch as f64) as f64;
        p[2] += (sin(yaw as f64) * cp) as f64;
        pitch *= if slow { 0.92 } else { 0.7 };
        pitch += vp * 0.1;
        yaw += vy * 0.1;
        vp *= 0.9;
        vy *= 0.75;
        vp += (r.float() - r.float()) * r.float() * 2.;
        vy += (r.float() - r.float()) * r.float() * 4.;
        if step == branch && thick > 1. {
            let seed = r.long();
            let t = r.float() * 0.5 + 0.5;
            tunnel(
                target,
                seed,
                p,
                hm,
                vm,
                t,
                yaw - std::f32::consts::FRAC_PI_2,
                pitch / 3.,
                step,
                end,
                1.,
                floor,
                mask,
            );
            let seed = r.long();
            let t = r.float() * 0.5 + 0.5;
            tunnel(
                target,
                seed,
                p,
                hm,
                vm,
                t,
                yaw + std::f32::consts::FRAC_PI_2,
                pitch / 3.,
                step,
                end,
                1.,
                floor,
                mask,
            );
            return;
        }
        if r.int(4) == 0 {
            continue;
        }
        if !reach(target, p, step, end, thick) {
            return;
        }
        ellipse(target, p, rad * hm, vr * vm, mask, |x, y, z| {
            y <= floor || x * x + y * y + z * z >= 1.
        });
    }
}
struct CanyonProfile {
    prob: f32,
    ymin: i32,
    ymax: i32,
    rotation: Float,
    ys: Float,
    thick: Float,
    dist: Float,
    hr: Float,
    smooth: u32,
    vr_default: f32,
    vr_center: f32,
}
impl CanyonProfile {
    fn load(r: &mut crate::assets::Reference) -> Result<Self> {
        let v: Value =
            serde_json::from_slice(&r.read("data/minecraft/worldgen/carver/canyon.json")?)
                .map_err(|e| e.to_string())?;
        if v["type"] != "minecraft:canyon" || v["y"]["type"] != "minecraft:uniform" {
            return Err("Unsupported source canyon shape".into());
        }
        let shape = &v["shape"];
        Ok(Self {
            prob: v["probability"]
                .as_f64()
                .ok_or("Missing canyon probability")? as f32,
            ymin: v["y"]["min_inclusive"]["absolute"]
                .as_i64()
                .ok_or("Missing canyon bottom anchor")? as i32,
            ymax: v["y"]["max_inclusive"]["absolute"]
                .as_i64()
                .ok_or("Missing canyon top anchor")? as i32,
            rotation: Float::parse(&v["vertical_rotation"])?,
            ys: Float::parse(&shape["y_scale"])?,
            thick: Float::parse(&shape["thickness"])?,
            dist: Float::parse(&shape["distance_factor"])?,
            hr: Float::parse(&shape["horizontal_radius_factor"])?,
            smooth: shape["width_smoothness"]
                .as_u64()
                .filter(|x| *x > 0)
                .ok_or("Missing canyon smoothness")? as u32,
            vr_default: shape["vertical_radius_default_factor"]
                .as_f64()
                .ok_or("Missing canyon default radius")? as f32,
            vr_center: shape["vertical_radius_center_factor"]
                .as_f64()
                .ok_or("Missing canyon center radius")? as f32,
        })
    }
    fn start(&self, r: &mut Legacy) -> bool {
        r.float() <= self.prob
    }
    fn carve(&self, r: &mut Legacy, target: (i32, i32), origin: (i32, i32), mask: &mut Mask) {
        let mut p = [
            (origin.0 * 16 + r.int(16) as i32) as f64,
            (self.ymin + r.int((self.ymax - self.ymin + 1) as u32) as i32) as f64,
            (origin.1 * 16 + r.int(16) as i32) as f64,
        ];
        let mut yaw = r.float() * std::f32::consts::TAU;
        let mut pitch = self.rotation.sample(r);
        let ys = self.ys.sample(r) as f64;
        let thick = self.thick.sample(r);
        let end = (112f32 * self.dist.sample(r)) as i32;
        let mut r = Legacy::new(r.long());
        let mut widths = [0f32; 384];
        let mut width = 1.;
        for (i, v) in widths.iter_mut().enumerate() {
            if i == 0 || r.int(self.smooth) == 0 {
                width = 1. + r.float() * r.float();
            }
            *v = width * width;
        }
        let (mut vy, mut vp) = (0f32, 0f32);
        for step in 0..end {
            let rad = 1.5
                + (sin((std::f32::consts::PI * step as f32 / end as f32) as f64) * thick) as f64;
            let hr = rad * self.hr.sample(&mut r) as f64;
            let center = 1. - (0.5 - step as f32 / end as f32).abs() * 2.;
            let vf = self.vr_default + self.vr_center * center;
            let vr = vf as f64 * (rad * ys) * (0.75 + r.float() * 0.25) as f64;
            let cp = cos(pitch as f64);
            p[0] += (cos(yaw as f64) * cp) as f64;
            p[1] += sin(pitch as f64) as f64;
            p[2] += (sin(yaw as f64) * cp) as f64;
            pitch *= 0.7;
            pitch += vp * 0.05;
            yaw += vy * 0.05;
            vp *= 0.8;
            vy *= 0.5;
            vp += (r.float() - r.float()) * r.float() * 2.;
            vy += (r.float() - r.float()) * r.float() * 4.;
            if r.int(4) == 0 {
                continue;
            }
            if !reach(target, p, step, end, thick) {
                return;
            }
            ellipse_y(target, p, hr, vr, mask, |x, y, z, block_y| {
                (x * x + z * z) * widths[(block_y + 63) as usize] as f64 + y * y / 6. >= 1.
            });
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
pub struct Trace {
    pub origin: (i32, i32),
    pub index: usize,
    pub start: bool,
    pub next: u64,
}
pub struct CaveCarvers {
    profiles: [CaveProfile; 2],
    canyon: Option<CanyonProfile>,
}
impl CaveCarvers {
    pub fn load(r: &mut crate::assets::Reference) -> Result<Self> {
        Ok(Self {
            profiles: [
                CaveProfile::load(r, "cave")?,
                CaveProfile::load(r, "cave_extra_underground")?,
            ],
            canyon: None,
        })
    }
    pub fn enable_canyon(mut self, r: &mut crate::assets::Reference) -> Result<Self> {
        self.canyon = Some(CanyonProfile::load(r)?);
        Ok(self)
    }
    pub fn generate(&self, seed: u64, target: (i32, i32)) -> (Mask, Vec<Trace>) {
        let mut mask = Mask::new();
        let mut trace = Vec::new();
        for dx in -8..=8 {
            for dz in -8..=8 {
                let origin = (target.0 + dx, target.1 + dz);
                for (index, profile) in self.profiles.iter().enumerate() {
                    let mut r =
                        Legacy::feature(seed.wrapping_add(index as u64), origin.0, origin.1);
                    let start = profile.start(&mut r);
                    if start {
                        profile.carve(&mut r, target, origin, &mut mask);
                    }
                    trace.push(Trace {
                        origin,
                        index,
                        start,
                        next: r.long(),
                    });
                }
                if let Some(profile) = self.canyon.as_ref() {
                    let index = 2;
                    let mut r =
                        Legacy::feature(seed.wrapping_add(index as u64), origin.0, origin.1);
                    let start = profile.start(&mut r);
                    if start {
                        profile.carve(&mut r, target, origin, &mut mask)
                    }
                    trace.push(Trace {
                        origin,
                        index,
                        start,
                        next: r.long(),
                    });
                }
            }
        }
        (mask, trace)
    }
    pub fn verify(&self, dir: &Path) -> Result<String> {
        let (mut rows, mut cells, mut starts) = (0, 0, 0);
        let chunks = if self.canyon.is_some() {
            &[
                (-24, -17),
                (-24, -10),
                (-23, -10),
                (-24, 8),
                (-24, 10),
                (-24, 11),
                (-24, 12),
                (-23, 7),
                (-23, 10),
                (-23, 16),
            ][..]
        } else {
            &[
                (0, 0),
                (1, 0),
                (64, 176),
                (88, 144),
                (-184, 432),
                (-5, 4),
                (7, -11),
            ][..]
        };
        for &(cx, cz) in chunks {
            let (mask, tr) = self.generate(2641, (cx, cz));
            let expected = std::fs::read_to_string(dir.join(format!("schedule_{cx}_{cz}.tsv")))
                .map_err(|e| e.to_string())?;
            if expected.lines().count() != tr.len() {
                return Err("Source cave schedule count".into());
            }
            for (l, t) in expected.lines().zip(&tr) {
                let v = l.split_whitespace().collect::<Vec<_>>();
                let origin = (v[0].parse::<i32>().unwrap(), v[1].parse::<i32>().unwrap());
                let index = v[2].parse::<usize>().unwrap();
                let start = v[5] == "true";
                let next = v[7].parse::<i64>().unwrap() as u64;
                if t.origin != origin
                    || t.index != index
                    || t.start != start
                    || t.next != next
                    || v[4]
                        != if index == 2 {
                            "canyon"
                        } else {
                            &self.profiles[index].name
                        }
                {
                    return Err(format!("Source cave trace ({cx},{cz}) {l}: {t:?}"));
                }
                rows += 1;
                starts += usize::from(start);
            }
            let expected = std::fs::read_to_string(dir.join(format!("mask_{cx}_{cz}.tsv")))
                .map_err(|e| e.to_string())?
                .lines()
                .map(|l| {
                    let v = l
                        .split_whitespace()
                        .map(|x| x.parse::<i32>().unwrap())
                        .collect::<Vec<_>>();
                    (v[0], v[1], v[2])
                })
                .collect::<BTreeSet<_>>();
            let mut got = BTreeSet::new();
            for x in 0..16 {
                for z in 0..16 {
                    for y in -64..320 {
                        if mask.get(x, z, y) {
                            got.insert((cx * 16 + x as i32, y, cz * 16 + z as i32));
                        }
                    }
                }
            }
            if got != expected {
                return Err(format!(
                    "Source cave mask ({cx},{cz}): native {} source {}, extra {:?}, missing {:?}",
                    got.len(),
                    expected.len(),
                    got.difference(&expected).take(5).collect::<Vec<_>>(),
                    expected.difference(&got).take(5).collect::<Vec<_>>()
                ));
            }
            cells += got.len();
        }
        Ok(format!(
            "source_cave_schedule_rows={rows}\nsource_cave_starts={starts}\nsource_cave_mask_cells={cells}\nsource_cave_mismatches=0\n"
        ))
    }
}
#[test]
fn source_cave_mask_if_supplied() {
    let Ok(dir) = std::env::var("XYO_CAVE_CARVER_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    println!(
        "{}",
        CaveCarvers::load(&mut r)
            .unwrap()
            .verify(Path::new(&dir))
            .unwrap()
    );
}

#[test]
fn source_canyon_mask_if_supplied() {
    let Ok(dir) = std::env::var("XYO_CANYON_CARVER_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    println!(
        "{}",
        CaveCarvers::load(&mut r)
            .unwrap()
            .enable_canyon(&mut r)
            .unwrap()
            .verify(Path::new(&dir))
            .unwrap()
    );
}
