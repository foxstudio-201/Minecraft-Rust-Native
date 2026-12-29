//! Original 26.4.1 ServerLevel.advanceWeatherCycle and Level weather interpolation.
//! World event RNG is intentionally provided by the caller; fixture starts exact LegacyRandomSource seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LegacyWeatherRng {
    pub state: u64,
}
impl LegacyWeatherRng {
    const MASK: u64 = (1 << 48) - 1;
    pub fn seeded(seed: u64) -> Self {
        Self {
            state: (seed ^ 0x5deece66d) & Self::MASK,
        }
    }
    fn bits(&mut self, n: u32) -> u32 {
        self.state = self.state.wrapping_mul(0x5deece66d).wrapping_add(11) & Self::MASK;
        (self.state >> (48 - n)) as u32
    }
    pub fn bounded(&mut self, b: u32) -> u32 {
        assert!(b > 0 && b <= i32::MAX as u32);
        if b.is_power_of_two() {
            return ((b as u64 * self.bits(31) as u64) >> 31) as u32;
        }
        loop {
            let n = self.bits(31);
            let v = n % b;
            if (n.wrapping_sub(v).wrapping_add(b - 1) as i32) >= 0 {
                return v;
            }
        }
    }
    /// Original LegacyRandomSource unsigned 26 + 27 bit double.
    pub fn next_long(&mut self) -> i64 {
        let hi = self.bits(32) as i32 as i64;
        let lo = self.bits(32) as i32 as i64;
        (hi << 32).wrapping_add(lo)
    }
    fn inclusive(&mut self, lo: i32, hi: i32) -> i32 {
        lo + self.bounded((hi - lo + 1) as u32) as i32
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weather {
    pub clear: i32,
    pub rain_time: i32,
    pub thunder_time: i32,
    pub raining: bool,
    pub thundering: bool,
    pub previous_rain: f32,
    pub rain: f32,
    pub previous_thunder: f32,
    pub thunder: f32,
}
impl Default for Weather {
    fn default() -> Self {
        Self {
            clear: 0,
            rain_time: 0,
            thunder_time: 0,
            raining: false,
            thundering: false,
            previous_rain: 0.,
            rain: 0.,
            previous_thunder: 0.,
            thunder: 0.,
        }
    }
}
impl Weather {
    pub fn tick(&mut self, can_weather: bool, advance: bool, rng: &mut LegacyWeatherRng) {
        if !can_weather {
            return;
        }
        if advance {
            if self.clear > 0 {
                self.clear -= 1;
                self.thunder_time = if self.thundering { 0 } else { 1 };
                self.rain_time = if self.raining { 0 } else { 1 };
                self.thundering = false;
                self.raining = false;
            } else {
                if self.thunder_time > 0 {
                    self.thunder_time -= 1;
                    if self.thunder_time == 0 {
                        self.thundering = !self.thundering
                    }
                } else {
                    self.thunder_time = if self.thundering {
                        rng.inclusive(3600, 15600)
                    } else {
                        rng.inclusive(12000, 180000)
                    };
                }
                if self.rain_time > 0 {
                    self.rain_time -= 1;
                    if self.rain_time == 0 {
                        self.raining = !self.raining
                    }
                } else {
                    self.rain_time = if self.raining {
                        rng.inclusive(12000, 24000)
                    } else {
                        rng.inclusive(12000, 180000)
                    };
                }
            }
        }
        self.previous_thunder = self.thunder;
        self.thunder = (if self.thundering {
            self.thunder + 0.01
        } else {
            self.thunder - 0.01
        })
        .clamp(0., 1.);
        self.previous_rain = self.rain;
        self.rain = (if self.raining {
            self.rain + 0.01
        } else {
            self.rain - 0.01
        })
        .clamp(0., 1.);
    }
    pub fn sample(&self, partial: f32) -> (f32, f32) {
        let rain = self.previous_rain + partial * (self.rain - self.previous_rain);
        (
            rain,
            (self.previous_thunder + partial * (self.thunder - self.previous_thunder)) * rain,
        )
    }
    /// ServerLevel.prepareWeather at a fresh load: saved weather data is boolean/timer,
    /// and current rain/thunder strengths initially become 1 only while raining.
    pub fn prepare(&mut self) {
        self.previous_rain = 0.;
        self.previous_thunder = 0.;
        self.rain = if self.raining { 1. } else { 0. };
        self.thunder = if self.raining && self.thundering {
            1.
        } else {
            0.
        };
    }
}
pub fn verify(path: &std::path::Path) -> Result<String, String> {
    let mut weather = Weather::default();
    let mut rng = LegacyWeatherRng::seeded(0);
    let mut advance = true;
    let (mut cases, mut ticks, mut end) = (0, 0, 0);
    for line in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let p = line.split_whitespace().collect::<Vec<_>>();
        match p[0] {
            "R" => {
                if p[1] != "net.minecraft.world.level.levelgen.LegacyRandomSource" {
                    return Err("Unknown source RNG".into());
                }
            }
            "C" => {
                rng = LegacyWeatherRng::seeded(p[2].parse().unwrap());
                advance = p[3] == "true";
                let rain = p[9].parse::<f32>().unwrap();
                let thunder = p[10].parse::<f32>().unwrap();
                weather = Weather {
                    clear: p[6].parse().unwrap(),
                    rain_time: p[7].parse().unwrap(),
                    thunder_time: p[8].parse().unwrap(),
                    raining: p[4] == "true",
                    thundering: p[5] == "true",
                    previous_rain: rain,
                    rain,
                    previous_thunder: thunder,
                    thunder,
                };
                cases += 1;
            }
            "T" => {
                weather.tick(true, advance, &mut rng);
                if (
                    weather.clear,
                    weather.rain_time,
                    weather.thunder_time,
                    weather.raining,
                    weather.thundering,
                ) != (
                    p[3].parse().unwrap(),
                    p[4].parse().unwrap(),
                    p[5].parse().unwrap(),
                    p[6] == "true",
                    p[7] == "true",
                ) {
                    return Err(format!("Weather timer {line}, actual {weather:?}"));
                }
                let (rain, thunder) = weather.sample(0.37);
                let actual = [
                    weather.previous_rain,
                    weather.rain,
                    weather.previous_thunder,
                    weather.thunder,
                    rain,
                    thunder,
                ];
                for (a, b) in actual.iter().zip(&p[8..]) {
                    if a.to_bits() != b.parse::<f32>().unwrap().to_bits() {
                        return Err(format!(
                            "Weather float source mismatch {line}, actual {actual:?}"
                        ));
                    }
                }
                ticks += 1;
            }
            "E" => {
                let actual = rng.next_long();
                if actual != p[2].parse::<i64>().unwrap() {
                    return Err(format!("Weather source next RNG {line}, got {actual}"));
                }
                end += 1
            }
            _ => return Err("Unknown weather oracle row".into()),
        }
    }
    if (cases, ticks, end) != (144, 18432, 144) {
        return Err("Incomplete weather source fixture".into());
    }
    Ok(format!(
        "source_weather_cases={cases}\nsource_weather_ticks={ticks}\nsource_weather_bit_mismatches=0\nsource_weather_rng_end_matches={end}\n"
    ))
}
#[test]
fn source_weather_when_supplied() {
    if let Ok(dir) = std::env::var("XYO_WEATHER_REFERENCE") {
        println!(
            "{}",
            verify(&std::path::PathBuf::from(dir).join("source-weather.tsv")).unwrap()
        );
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WeatherColumn {
    pub x: i32,
    pub z: i32,
    pub bottom: i32,
    pub top: i32,
    pub u: f32,
    pub v: f32,
    pub light: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct WeatherVertex {
    pub p: [f32; 3],
    pub uv: [f32; 2],
    pub color: u32,
    pub light: u32,
}
impl LegacyWeatherRng {
    pub(crate) fn next_float(&mut self) -> f32 {
        self.bits(24) as f32 * (1. / 16777216.)
    }
    pub(crate) fn next_double(&mut self) -> f64 {
        (((self.bits(26) as u64) << 27) + self.bits(27) as u64) as f64 * (1. / 9007199254740992.)
    }
    fn gaussian_pair(&mut self) -> (f64, f64) {
        loop {
            let a = 2. * self.next_double() - 1.;
            let b = 2. * self.next_double() - 1.;
            let s = a * a + b * b;
            if s >= 1. || s == 0. {
                continue;
            }
            let k = (-2. * s.ln() / s).sqrt();
            return (a * k, b * k);
        }
    }
}
pub fn column(
    snow: bool,
    time: i64,
    x: i32,
    z: i32,
    bottom: i32,
    top: i32,
    light: u32,
    partial: f32,
) -> (WeatherColumn, LegacyWeatherRng) {
    let a = x
        .wrapping_mul(x)
        .wrapping_mul(3121)
        .wrapping_add(x.wrapping_mul(45238971));
    let b = z
        .wrapping_mul(z)
        .wrapping_mul(418711)
        .wrapping_add(z.wrapping_mul(13761));
    let mut rng = LegacyWeatherRng::seeded((a ^ b) as i64 as u64);
    let n = (time & 131071) as i32;
    let (u, v, light) = if snow {
        let t = n as f32 + partial;
        let d = rng.next_double();
        let (g, h) = rng.gaussian_pair();
        let u = (d + ((t * 0.01) * (g as f32)) as f64) as f32;
        let v = (rng.next_double() + ((t * (h as f32)) * 0.001) as f64) as f32;
        let v = -((time & 511) as f32 + partial) / 512. + v;
        let b = ((light >> 4 & 15) * 3 + 15) / 4;
        let s = ((light >> 20 & 15) * 3 + 15) / 4;
        (u, v, b << 4 | s << 20)
    } else {
        let speed = 3. + rng.next_float();
        let offset = a.wrapping_add(b) & 255;
        let v = (-((n + offset) as f32 + partial) / 32. * speed) % 32.;
        (0., v, light)
    };
    (
        WeatherColumn {
            x,
            z,
            bottom,
            top,
            u,
            v,
            light,
        },
        rng,
    )
}
impl WeatherColumn {
    pub fn mesh(
        self,
        camera: [f64; 3],
        alpha: f32,
        radius: i32,
        intensity: f32,
    ) -> [WeatherVertex; 4] {
        let x = (self.x as f64 + 0.5 - camera[0]) as f32;
        let z = (self.z as f64 + 0.5 - camera[2]) as f32;
        let d = x * x + z * z;
        let t = (d / (radius * radius) as f32).min(1.);
        let a = (alpha + t * (0.5 - alpha)) * intensity;
        let color = ((a * 255.).floor() as u32) << 24 | 0xffffff;
        let dx = (self.x - camera[0].floor() as i32) as f32;
        let dz = (self.z - camera[2].floor() as i32) as f32;
        let len = (dx * dx + dz * dz).sqrt();
        let hx = -dz / len / 2.;
        let hz = dx / len / 2.;
        let top = (self.top as f64 - camera[1]) as f32;
        let bottom = (self.bottom as f64 - camera[1]) as f32;
        let x0 = x - hx;
        let x1 = x + hx;
        let z0 = z - hz;
        let z1 = z + hz;
        let v0 = self.bottom as f32 * 0.25 + self.v;
        let v1 = self.top as f32 * 0.25 + self.v;
        let u0 = self.u + 0.;
        let u1 = self.u + 1.;
        [
            (x0, top, z0, u0, v0),
            (x1, top, z1, u1, v0),
            (x1, bottom, z1, u1, v1),
            (x0, bottom, z0, u0, v1),
        ]
        .map(|(x, y, z, u, v)| WeatherVertex {
            p: [x, y, z],
            uv: [u, v],
            color,
            light: self.light,
        })
    }
}
pub fn verify_columns(path: &std::path::Path) -> Result<String, String> {
    let mut c = WeatherColumn {
        x: 0,
        z: 0,
        bottom: 0,
        top: 0,
        u: 0.,
        v: 0.,
        light: 0,
    };
    let mut rng = LegacyWeatherRng::seeded(0);
    let mut mesh = c.mesh([0., 0., 0.], 1., 10, 1.);
    let (mut cases, mut vertices, mut states) = (0, 0, 0);
    for l in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let p = l.split_whitespace().collect::<Vec<_>>();
        match p[0] {
            "C" => {
                let (c0, r) = column(
                    p[2] == "true",
                    p[3].parse().unwrap(),
                    p[4].parse().unwrap(),
                    p[5].parse().unwrap(),
                    p[6].parse().unwrap(),
                    p[7].parse().unwrap(),
                    p[9].parse().unwrap(),
                    p[8].parse().unwrap(),
                );
                c = c0;
                rng = r;
                mesh = c.mesh(
                    [
                        p[10].parse().unwrap(),
                        p[11].parse().unwrap(),
                        p[12].parse().unwrap(),
                    ],
                    p[13].parse().unwrap(),
                    p[14].parse().unwrap(),
                    p[15].parse().unwrap(),
                );
                cases += 1;
            }
            "I" => {
                if c.u.to_bits() != p[2].parse::<f32>().unwrap().to_bits()
                    || c.v.to_bits() != p[3].parse::<f32>().unwrap().to_bits()
                    || c.light != p[4].parse::<u32>().unwrap()
                    || rng.next_long() != p[5].parse::<i64>().unwrap()
                {
                    return Err(format!("Actual source column mismatch {l}: {c:?}"));
                }
                states += 1;
            }
            "V" => {
                let v = mesh[p[2].parse::<usize>().unwrap()];
                let actual = [v.p[0], v.p[1], v.p[2], v.uv[0], v.uv[1]];
                if actual
                    .iter()
                    .zip(&p[3..8])
                    .any(|(a, b)| a.to_bits() != b.parse::<f32>().unwrap().to_bits())
                    || v.color != p[8].parse::<i32>().unwrap() as u32
                    || v.light != p[9].parse::<u32>().unwrap()
                {
                    return Err(format!("Weather source vertex mismatch {l}: {v:?}"));
                }
                vertices += 1;
            }
            _ => return Err("Unknown source weather column row".into()),
        }
    }
    if (cases, vertices, states) != (288, 1152, 288) {
        return Err("Incomplete source column oracle".into());
    }
    Ok(format!(
        "source_weather_columns={cases}\nsource_weather_vertices={vertices}\nsource_weather_column_rng_matches={states}\nsource_weather_column_bit_mismatches=0\n"
    ))
}
#[test]
fn source_weather_columns_when_supplied() {
    if let Ok(dir) = std::env::var("XYO_WEATHER_REFERENCE") {
        println!(
            "{}",
            verify_columns(&std::path::PathBuf::from(dir).join("source-weather-columns.tsv"))
                .unwrap()
        );
    }
}

pub struct WeatherAssets {
    pub images: [crate::assets::Image; 2],
    pub profiles: crate::worldgen::PrecipitationProfiles,
    pub motion_blocking: Vec<bool>,
    pub motion_states: std::collections::BTreeMap<crate::registry::StateId, bool>,
}
impl WeatherAssets {
    pub fn source_file() -> Result<std::path::PathBuf, String> {
        use sha2::{Digest as _, Sha256};
        let path = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .parent()
            .ok_or("No native executable directory")?
            .join("source-data")
            .join("weather-2641")
            .join("source-weather-height-states.tsv");
        let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
        if format!("{:x}", Sha256::digest(&bytes))
            != "3c4added7e8ace86929b76f7c66f314461b1721f9c5e9c8ce15474d55d856c5e"
        {
            return Err("Source weather motion-blocking cache hash mismatch".into());
        }
        Ok(path)
    }
    pub fn load(
        reference: &mut crate::assets::Reference,
        path: &std::path::Path,
    ) -> Result<Self, String> {
        let mut profiles = std::collections::BTreeMap::new();
        for line in std::fs::read_to_string(path)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let (state, value) = line.split_once('\t').ok_or("Source weather height row")?;
            let ps = crate::lightblocks::parse_state(state)?;
            if profiles
                .insert(ps.id, value.parse::<bool>().map_err(|e| e.to_string())?)
                .is_some()
            {
                return Err("Duplicate weather height profile".into());
            }
        }
        if profiles.len() != 321 && profiles.len() != 449 && profiles.len() !=1109 {
            return Err(format!(
                "Incomplete 26.4.1 weather height profiles: {}",
                profiles.len()
            ));
        }
        let motion_blocking = (0..=crate::world::MAX_STATE)
            .map(|id| {
                profiles
                    .get(&crate::palette::game_state(id).id)
                    .copied()
                    .ok_or_else(|| format!("Missing source weather state id {id}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            images: [
                crate::assets::png(
                    reference.read("assets/minecraft/textures/environment/rain.png")?,
                )?,
                crate::assets::png(
                    reference.read("assets/minecraft/textures/environment/snow.png")?,
                )?,
            ],
            profiles: crate::worldgen::PrecipitationProfiles::load(reference)?,
            motion_blocking,
            motion_states: profiles,
        })
    }
}
pub struct WeatherFrame {
    pub meshes: [Vec<WeatherVertex>; 2],
    pub counts: [usize; 2],
    pub skipped_none: usize,
    pub roof_skipped: usize,
}
#[derive(Clone, Copy)]
struct WeatherColumnContext {
    kind: usize,
    x: i32,
    z: i32,
    bottom: i32,
    top: i32,
    light: u32,
}
pub struct WeatherColumnCache {
    camera_block: [i32; 3],
    revision: u64,
    radius: i32,
    columns: Vec<WeatherColumnContext>,
    counts: [usize; 2],
    skipped_none: usize,
    roof_skipped: usize,
}
impl WeatherColumnCache {
    pub fn valid(&self, w: &crate::world::World, camera: [f32; 3], radius: i32) -> bool {
        self.camera_block == camera.map(|v| v.floor() as i32)
            && self.revision == w.revision
            && self.radius == radius
    }
    pub fn build(
        w: &crate::world::World,
        camera: [f32; 3],
        radius: i32,
        assets: &crate::worldgen::PrecipitationProfiles,
        motion: &[bool],
        states: &std::collections::BTreeMap<crate::registry::StateId, bool>,
        light: &crate::lightblocks::ProofLighting,
    ) -> Result<Self, String> {
        use crate::worldgen::Precipitation;
        let camera_block = camera.map(|v| v.floor() as i32);
        let [cx, cy, cz] = camera_block;
        let mut cache = Self {
            camera_block,
            revision: w.revision,
            radius,
            columns: Vec::new(),
            counts: [0, 0],
            skipped_none: 0,
            roof_skipped: 0,
        };
        // Context is invariant until a block/eye voxel or light volume changes; UV,
        // positions and alpha still use the original source formulas every frame.
        for z in cz - radius..=cz + radius {
            for x in cx - radius..=cx + radius {
                let mut h = w.min_y();
                for y in (w.min_y()..w.max_y()).rev() {
                    let id = w.get(x, y, z);
                    let blocking =
                        if crate::wet_fence_stairs::is_fence(id) || crate::world::stair_state(id).is_some() || (id>crate::world::MAX_STATE&&crate::world::block_valid(id)) {
                            let state = crate::palette::effective_state(w, (x, y, z), id);
                            *states
                                .get(&state.id)
                                .ok_or("Missing exact dynamic weather motion predicate")?
                        } else {
                            motion[id as usize]
                        };
                    if blocking {
                        h = y + 1;
                        break;
                    }
                }
                let bottom = (cy - radius).max(h);
                let top = (cy + radius).max(h);
                if top == bottom {
                    cache.roof_skipped += 1;
                    continue;
                }
                let biome = w
                    .source_biome(x, cy, z)
                    .unwrap_or_else(|| "minecraft:plains".to_string());
                let (_, kind) = assets.sample(&biome, [x, cy, z])?;
                let kind = match kind {
                    Precipitation::None => {
                        cache.skipped_none += 1;
                        continue;
                    }
                    Precipitation::Rain => 0,
                    Precipitation::Snow => 1,
                };
                let (b, s) = light.levels((x, cy.max(h), z));
                let packed = crate::lightdata::pack(b as u32, s as u32);
                cache.counts[kind] += 1;
                cache.columns.push(WeatherColumnContext {
                    kind,
                    x,
                    z,
                    bottom,
                    top,
                    light: packed,
                });
            }
        }
        Ok(cache)
    }
    pub fn frame(&self, w: &crate::world::World, camera: [f32; 3], partial: f32) -> WeatherFrame {
        let (intensity, _) = w.weather.sample(partial);
        let mut frame = WeatherFrame {
            meshes: std::array::from_fn(|i| Vec::with_capacity(self.counts[i] * 4)),
            counts: self.counts,
            skipped_none: self.skipped_none,
            roof_skipped: self.roof_skipped,
        };
        let camera = camera.map(f64::from);
        for ctx in &self.columns {
            let (c, _) = column(
                ctx.kind == 1,
                w.clock.game_time,
                ctx.x,
                ctx.z,
                ctx.bottom,
                ctx.top,
                ctx.light,
                partial,
            );
            frame.meshes[ctx.kind].extend(c.mesh(
                camera,
                if ctx.kind == 0 { 1. } else { 0.8 },
                self.radius,
                intensity,
            ));
        }
        frame
    }
}
impl WeatherFrame {
    pub fn fingerprint(&self) -> u64 {
        let mut hash = 0xcbf29ce484222325u64;
        for m in &self.meshes {
            for v in m {
                for b in
                    v.p.iter()
                        .chain(v.uv.iter())
                        .map(|v| v.to_bits())
                        .chain([v.color, v.light])
                {
                    hash ^= b as u64;
                    hash = hash.wrapping_mul(0x100000001b3);
                }
            }
        }
        hash
    }
}
impl Weather {
    pub fn encode(self, rng: LegacyWeatherRng) -> String {
        format!(
            "world_weather {} {} {} {} {} {}\n",
            self.clear, self.rain_time, self.thunder_time, self.raining, self.thundering, rng.state
        )
    }
    pub fn decode(line: &str) -> Option<(Self, LegacyWeatherRng)> {
        let p = line.split_whitespace().collect::<Vec<_>>();
        if p.len() != 7 || p[0] != "world_weather" {
            return None;
        }
        let mut w = Self {
            clear: p[1].parse().ok()?,
            rain_time: p[2].parse().ok()?,
            thunder_time: p[3].parse().ok()?,
            raining: p[4].parse().ok()?,
            thundering: p[5].parse().ok()?,
            ..Default::default()
        };
        let rng = LegacyWeatherRng {
            state: p[6].parse().ok()?,
        };
        if rng.state > LegacyWeatherRng::MASK
            || w.clear < 0
            || w.rain_time < 0
            || w.thunder_time < 0
        {
            return None;
        }
        w.prepare();
        Some((w, rng))
    }
}
#[test]
fn source_weather_assets_when_supplied() {
    let Ok(dir) = std::env::var("XYO_WEATHER_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let a = WeatherAssets::load(
        &mut r,
        &std::path::PathBuf::from(std::env::var("XYO_WEATHER_HEIGHT_REFERENCE").unwrap_or(dir))
            .join("source-weather-height-states.tsv"),
    )
    .unwrap();
    assert_eq!(
        a.images.each_ref().map(|i| (i.width, i.height)),
        [(64, 256), (64, 256)]
    );
    assert_eq!(
        a.motion_blocking.len(),
        crate::world::MAX_STATE as usize + 1
    );
    assert!(!a.motion_blocking[crate::world::AIR as usize]);
    assert!(a.motion_blocking[crate::world::STONE as usize]);
    assert!(a.motion_blocking[crate::world::WATER_START as usize]);
    // Source 26.4.1 bound heightmap tag includes dry and wet oak fence.
    assert!(a.motion_blocking[crate::world::FENCE as usize]);
    let state = crate::lightblocks::parse_state(
        "minecraft:oak_fence[east=false,north=false,south=false,waterlogged=true,west=false]",
    )
    .unwrap();
    assert_eq!(a.motion_states.get(&state.id), Some(&true));
    println!(
        "Original rain/snow PNG 64x256, 321 source predicates mapped to {} current native states",
        a.motion_blocking.len()
    );
}

#[test]
fn source_weather_prepare_when_supplied() {
    let Ok(dir) = std::env::var("XYO_WEATHER_REFERENCE") else {
        return;
    };
    let data =
        std::fs::read_to_string(std::path::PathBuf::from(dir).join("source-weather-prepare.tsv"))
            .unwrap();
    let mut n = 0;
    for l in data.lines() {
        let p = l.split_whitespace().collect::<Vec<_>>();
        let mut w = Weather {
            raining: p[0] == "true",
            thundering: p[1] == "true",
            clear: p[2].parse().unwrap(),
            rain_time: p[3].parse().unwrap(),
            thunder_time: p[4].parse().unwrap(),
            rain: 0.47,
            thunder: 0.65,
            ..Default::default()
        };
        // A native mid-transition save contains the same integer flags/timers as
        // source WeatherData. Fresh ServerLevel.prepareWeather resets its levels.
        let (restored, rng) = Weather::decode(&w.encode(LegacyWeatherRng::seeded(2641))).unwrap();
        assert_eq!(rng, LegacyWeatherRng::seeded(2641));
        w.prepare();
        assert_eq!(w, restored);
        let got = [
            restored.previous_rain,
            restored.rain,
            restored.previous_thunder,
            restored.thunder,
        ];
        for (a, b) in got.iter().zip(&p[5..]) {
            assert_eq!(a.to_bits(), b.parse::<f32>().unwrap().to_bits());
        }
        n += 1;
    }
    assert_eq!(n, 4);
}








