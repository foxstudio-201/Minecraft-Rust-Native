use crate::{assets::Reference, lighting::Uniforms};
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use std::path::Path;
type Result<T> = std::result::Result<T, String>;
const SKY_FACTOR: &str = "minecraft:visual/sky_light_factor";
const BLOCK_TINT: &str = "minecraft:visual/block_light_tint";
const SKY_COLOR: &str = "minecraft:visual/sky_light_color";
const AMBIENT: &str = "minecraft:visual/ambient_light_color";
const NIGHT: &str = "minecraft:visual/night_vision_color";
const DIMENSIONS: [&str; 3] = ["overworld", "the_nether", "the_end"];
#[derive(Clone, Copy, Debug)]
pub struct Attributes {
    pub sky_factor: f32,
    pub block_tint: [f32; 3],
    pub sky_color: [f32; 3],
    pub ambient: [f32; 3],
    pub night_color: [f32; 3],
}
impl Attributes {
    fn flat(self) -> [f32; 13] {
        [
            self.sky_factor,
            self.block_tint[0],
            self.block_tint[1],
            self.block_tint[2],
            self.sky_color[0],
            self.sky_color[1],
            self.sky_color[2],
            self.ambient[0],
            self.ambient[1],
            self.ambient[2],
            self.night_color[0],
            self.night_color[1],
            self.night_color[2],
        ]
    }
    pub fn lightmap(self, flicker: f32, gamma: f32) -> Uniforms {
        Uniforms {
            sky: self.sky_factor,
            block: flicker + 1.4,
            night: 0.,
            darkness: 0.,
            boss: 0.,
            brightness: gamma,
            block_tint: self.block_tint,
            sky_color: self.sky_color,
            ambient: self.ambient,
            night_color: self.night_color,
        }
    }
}
fn rgb(v: &str) -> Result<[f32; 3]> {
    let s = v.strip_prefix('#').ok_or("Source RGB hex prefix")?;
    if s.len() != 6 {
        return Err("Source RGB length".into());
    }
    let n = u32::from_str_radix(s, 16).map_err(|_| "Invalid source RGB")?;
    Ok([
        ((n >> 16) & 255) as f32 / 255.,
        ((n >> 8) & 255) as f32 / 255.,
        (n & 255) as f32 / 255.,
    ])
}
fn f32_value(v: &Value) -> Result<f32> {
    let val = v.as_f64().ok_or("Expected source scalar")? as f32;
    if !val.is_finite() {
        return Err("Invalid source scalar".into());
    }
    Ok(val)
}
pub(crate) fn source_rgb(v: &Value) -> Result<[f32; 3]> {
    color_value(v)
}
fn color_value(v: &Value) -> Result<[f32; 3]> {
    rgb(v.as_str().ok_or("Expected source RGB")?)
}
fn dimension(v: &Value) -> Result<Attributes> {
    let a = v["attributes"]
        .as_object()
        .ok_or("Missing original dimension attributes")?;
    let color = |key, default| a.get(key).map(color_value).unwrap_or_else(|| rgb(default));
    Ok(Attributes {
        sky_factor: a.get(SKY_FACTOR).map(f32_value).unwrap_or(Ok(1.))?,
        block_tint: color(BLOCK_TINT, "#ffd88c")?,
        sky_color: color(SKY_COLOR, "#ffffff")?,
        ambient: color(AMBIENT, "#000000")?,
        night_color: color(NIGHT, "#999999")?,
    })
}
#[derive(Clone)]
struct Track<const N: usize> {
    period: i64,
    keys: Vec<(i64, [f32; N])>,
}
impl<const N: usize> Track<N> {
    fn read(v: &Value, period: i64, parse: impl Fn(&Value) -> Result<[f32; N]>) -> Result<Self> {
        if period <= 0
            || !matches!(v["modifier"].as_str(), Some("multiply" | "maximum") | None)
            || v.get("ease").is_some()
        {
            return Err("Unsupported source timeline modifier/ease".into());
        }
        let mut keys = Vec::new();
        for k in v["keyframes"]
            .as_array()
            .ok_or("Missing original timeline keyframes")?
        {
            let t = k["ticks"]
                .as_i64()
                .ok_or("Missing original keyframe tick")?;
            if t < 0 || t >= period || keys.last().is_some_and(|(last, _)| t <= *last) {
                return Err("Unexpected light keyframe order".into());
            }
            keys.push((t, parse(&k["value"])?));
        }
        if keys.len() < 2 {
            return Err("Insufficient source keyframes".into());
        }
        Ok(Self { period, keys })
    }
    fn at(&self, tick: i64) -> [f32; N] {
        let t = tick.rem_euclid(self.period);
        let n = self.keys.partition_point(|(k, _)| *k <= t);
        let (lo, a) = if n == 0 {
            let (k, v) = self.keys[self.keys.len() - 1];
            (k - self.period, v)
        } else {
            self.keys[n - 1]
        };
        let (hi, b) = if n == self.keys.len() {
            let (k, v) = self.keys[0];
            (k + self.period, v)
        } else {
            self.keys[n]
        };
        let f = (t - lo) as f32 / (hi - lo) as f32;
        std::array::from_fn(|i| mix(a[i], b[i], f))
    }
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn color_mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| mix(a[i], b[i], t))
}
pub struct Environment {
    dimensions: [Attributes; 3],
    factor: Track<1>,
    color: Track<3>,
}
impl Environment {
    pub fn from_reference(r: &mut Reference) -> Result<Self> {
        let mut d = Vec::new();
        for name in DIMENSIONS {
            d.push(dimension(&r.base_json(&format!(
                "data/minecraft/dimension_type/{name}.json"
            ))?)?);
        }
        let day = r.base_json("data/minecraft/timeline/day.json")?;
        let period = day["period_ticks"]
            .as_i64()
            .ok_or("No original day period")?;
        let factor = Track::read(&day["tracks"][SKY_FACTOR], period, |v| Ok([f32_value(v)?]))?;
        let color = Track::read(&day["tracks"][SKY_COLOR], period, color_value)?;
        Ok(Self {
            dimensions: d.try_into().map_err(|_| "Dimension length")?,
            factor,
            color,
        })
    }
    pub fn sample(&self, dim: usize, tick: i64, rain: f32, thunder: f32) -> Result<Attributes> {
        let mut a = *self.dimensions.get(dim).ok_or("Unknown dimension")?;
        if !(0.0..=1.).contains(&rain) || !(0.0..=rain).contains(&thunder) {
            return Err("Invalid weather inputs".into());
        }
        if dim == 0 {
            a.sky_factor *= self.factor.at(tick)[0];
            let sky = self.color.at(tick);
            for i in 0..3 {
                a.sky_color[i] *= sky[i];
            }
            // Values from WeatherAttributes static original client, alpha-blend modifier first then weather intensity mix.
            let target = rgb("#7a7aff")?;
            for (amount, alpha, color_alpha) in [
                (rain - thunder, 0.3125, 79. / 255.),
                (thunder, 0.52734375, 134. / 255.),
            ] {
                if amount > 0. {
                    let modified = mix(a.sky_factor, 0.24, alpha);
                    a.sky_factor = mix(a.sky_factor, modified, amount);
                    a.sky_color = color_mix(
                        a.sky_color,
                        color_mix(a.sky_color, target, color_alpha),
                        amount,
                    );
                }
            }
        }
        Ok(a)
    }
}
pub fn flicker_tick(previous: f32, r: [f32; 4]) -> f32 {
    (previous + (r[0] - r[1]) * r[2] * r[3] * 0.1) * 0.9
}
fn get(path: &Path, max: u64) -> Result<Vec<u8>> {
    if std::fs::metadata(path).map_err(|e| e.to_string())?.len() > max {
        return Err("Environment oracle too large".into());
    }
    std::fs::read(path).map_err(|e| e.to_string())
}
struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}
impl Reader<'_> {
    fn word(&mut self) -> Result<[u8; 4]> {
        let out = self
            .data
            .get(self.at..self.at + 4)
            .ok_or("Truncated environment oracle")?
            .try_into()
            .unwrap();
        self.at += 4;
        Ok(out)
    }
    fn int(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(self.word()?))
    }
    fn float(&mut self) -> Result<f32> {
        let f = f32::from_be_bytes(self.word()?);
        if !f.is_finite() {
            return Err("Invalid oracle number".into());
        }
        Ok(f)
    }
}
pub fn verify(r: &mut Reference, dir: &Path, output: &Path) -> Result<String> {
    let env = Environment::from_reference(r)?;
    let data = get(&dir.join("environment-values.bin"), 16 * 1024 * 1024)?;
    let mut oracle = Reader { data: &data, at: 0 };
    if oracle.int()? != 3 {
        return Err("Invalid environment dimension count".into());
    }
    let mut rows = 0;
    let mut max = 0f32;
    let mut report = String::new();
    let mut samples = Vec::new();
    for dim in 0..3 {
        let cases = oracle.int()?;
        if cases != if dim == 0 { 5 } else { 1 } {
            return Err("Invalid weather case count".into());
        }
        for case in 0..cases {
            let rain = oracle.float()?;
            let thunder = oracle.float()?;
            let count = oracle.int()?;
            if count != if dim == 0 { 24000 } else { 1 } {
                return Err("Invalid timeline length".into());
            }
            let mut case_max = 0f32;
            for tick in 0..count {
                let a = env.sample(dim, tick as i64, rain, thunder)?;
                let got = a.flat();
                for (i, value) in got.iter().enumerate() {
                    let src = oracle.float()?;
                    let diff = (*value - src).abs();
                    case_max = case_max.max(diff);
                    if diff > 2e-6 {
                        return Err(format!(
                            "Environment oracle mismatch dim={dim} weather={case} tick={tick} attr={i}: {value} vs {src}"
                        ));
                    }
                }
                rows += 1;
                if [0, 6000, 12000, 18000].contains(&tick) {
                    samples.push(json!({"dim":DIMENSIONS[dim],"rain":rain,"thunder":thunder,"tick":tick,"sky_factor":a.sky_factor,"block_tint":a.block_tint,"sky_color":a.sky_color,"ambient":a.ambient,"night_color":a.night_color}));
                }
            }
            max = max.max(case_max);
            report.push_str(&format!("dimension={} rain={rain} thunder={thunder} ticks={count} max_abs_error={case_max:.8} PASS\n",DIMENSIONS[dim]));
        }
    }
    if oracle.at != data.len() {
        return Err("Environment oracle trailing data".into());
    }
    let flicker = get(&dir.join("flicker-values.bin"), 100000)?;
    let mut f = Reader {
        data: &flicker,
        at: 0,
    };
    let count = f.int()?;
    if count != 1024 {
        return Err("Invalid flicker oracle length".into());
    }
    let mut flick = 0.;
    let mut err = 0f32;
    for _ in 0..count {
        let random = [f.float()?, f.float()?, f.float()?, f.float()?];
        flick = flicker_tick(flick, random);
        let expected = f.float()?;
        err = err.max((flick - expected).abs());
    }
    if err > 1e-7 || f.at != flicker.len() {
        return Err(format!("Source extractor flicker mismatch {err}"));
    }
    std::fs::write(
        output.join("environment-samples.json"),
        serde_json::to_vec_pretty(&json!(samples)).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(format!(
        "actual_source_environment=EnvironmentAttributeSystem_AttributeTrackSampler_WeatherAttributes\nsource_oracle_sha1={:x}\nrows={rows}\nfloat_components={}\nmax_absolute_error={max:.8}\n{report}extractor_flicker_tick_cases={count} max_abs_error={err:.8} PASS\nfixture_flicker_initial=0 gamma_explicit no_player_effects\nfull_camera_probe_positional_layers=not_integrated\n",
        Sha1::digest(&data),
        rows * 13
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timeline_wrap() {
        let t = Track {
            period: 10,
            keys: vec![(2, [1.]), (8, [0.])],
        };
        assert_eq!(t.at(2), [1.]);
        assert_eq!(t.at(8), [0.]);
        assert_eq!(t.at(0), [0.5]);
        assert_eq!(t.at(10), [0.5]);
        assert!((flicker_tick(0., [1., 0., 1., 1.]) - 0.09).abs() < 1e-7);
    }
}

const SKY_BACK: &str = "minecraft:visual/sky_color";
const FOG_BACK: &str = "minecraft:visual/fog_color";
const STAR_B: &str = "minecraft:visual/star_brightness";
const SUN_ANG: &str = "minecraft:visual/sun_angle";
const MOON_ANG: &str = "minecraft:visual/moon_angle";
const STAR_ANG: &str = "minecraft:visual/star_angle";
const SUNSET: &str = "minecraft:visual/sunrise_sunset_color";
#[derive(Clone, Copy)]
pub struct SkyAttributes {
    pub sky: [f32; 3],
    pub fog: [f32; 3],
    pub star_brightness: f32,
    pub angles: [f32; 3],
    pub sunset: [f32; 4],
}
impl SkyAttributes {
    fn flat(self) -> [f32; 14] {
        [
            self.sky[0],
            self.sky[1],
            self.sky[2],
            self.fog[0],
            self.fog[1],
            self.fog[2],
            self.star_brightness,
            self.angles[0],
            self.angles[1],
            self.angles[2],
            self.sunset[0],
            self.sunset[1],
            self.sunset[2],
            self.sunset[3],
        ]
    }
}
#[derive(Clone, Copy)]
struct Curve([f32; 3]);
impl Curve {
    fn new(p: f32, q: f32) -> Self {
        Self([3. * p - 3. * q + 1., -6. * p + 3. * q, 3. * p])
    }
    fn sample(self, t: f32) -> f32 {
        ((self.0[0] * t + self.0[1]) * t + self.0[2]) * t
    }
    fn gradient(self, t: f32) -> f32 {
        (3. * self.0[0] * t + 2. * self.0[1]) * t + self.0[2]
    }
}
struct AngleTrack {
    period: i64,
    tick: i64,
    start: f32,
    end: f32,
    x: Curve,
    y: Curve,
}
impl AngleTrack {
    fn read(v: &Value, period: i64) -> Result<Self> {
        let controls = v["ease"]["cubic_bezier"]
            .as_array()
            .ok_or("No source celestial curve")?;
        if controls.len() != 4 {
            return Err("Invalid curve".into());
        }
        let a = controls.iter().map(f32_value).collect::<Result<Vec<_>>>()?;
        let keys = v["keyframes"].as_array().ok_or("Invalid angle keyframes")?;
        if keys.len() != 2 || keys[0]["ticks"] != keys[1]["ticks"] {
            return Err("Expected one original angle wrap".into());
        }
        Ok(Self {
            period,
            tick: keys[0]["ticks"].as_i64().ok_or("No angle tick")?,
            start: f32_value(&keys[1]["value"])?,
            end: f32_value(&keys[0]["value"])?,
            x: Curve::new(a[0], a[2]),
            y: Curve::new(a[1], a[3]),
        })
    }
    fn sample(&self, tick: i64) -> f32 {
        let u = (tick - self.tick).rem_euclid(self.period) as f32 / self.period as f32;
        let mut t = u;
        let mut solved = false;
        for _ in 0..4 {
            let e = self.x.sample(t) - u;
            if e.abs() < 0.00001 {
                solved = true;
                break;
            }
            let g = self.x.gradient(t);
            if g < 0.00001 {
                break;
            }
            t -= (e / g).clamp(-0.25, 0.25);
        }
        if !solved {
            let (mut lo, mut hi) = (0., 1.);
            for _ in 0..64 {
                let e = self.x.sample(t) - u;
                if e.abs() < 0.00001 || lo >= hi {
                    break;
                }
                if e < 0. {
                    lo = t;
                } else {
                    hi = t;
                }
                let next = (lo + hi) * 0.5;
                if next == t {
                    break;
                }
                t = next;
            }
        }
        mix(self.start, self.end, self.y.sample(t))
    }
}
fn rgba(v: &Value) -> Result<[f32; 4]> {
    let s = v
        .as_str()
        .and_then(|s| s.strip_prefix('#'))
        .ok_or("Invalid source ARGB")?;
    if s.len() != 8 {
        return Err("Invalid ARGB length".into());
    }
    let n = u32::from_str_radix(s, 16).map_err(|_| "Invalid ARGB digits")?;
    Ok([
        ((n >> 16) & 255) as f32 / 255.,
        ((n >> 8) & 255) as f32 / 255.,
        (n & 255) as f32 / 255.,
        (n >> 24) as f32 / 255.,
    ])
}
pub struct SkyEnvironment {
    base: [SkyAttributes; 3],
    biome_profiles: crate::biome_visual::BiomeVisualProfiles,
    water_profiles:crate::water_biome::WaterFogProfiles,
    cloud_environment: CloudEnvironment,
    sky: Track<3>,
    fog: Track<3>,
    star: Track<1>,
    sunset: Track<4>,
    angles: [AngleTrack; 3],
}
impl SkyEnvironment {
    pub fn from_reference(r: &mut Reference) -> Result<Self> {
        let mut base = Vec::new();
        for d in DIMENSIONS {
            let json = r.base_json(&format!("data/minecraft/dimension_type/{d}.json"))?;
            let attrs = &json["attributes"];
            let color = |k| attrs.get(k).map(color_value).unwrap_or(Ok([0.; 3]));
            base.push(SkyAttributes {
                sky: color(SKY_BACK)?,
                fog: color(FOG_BACK)?,
                star_brightness: 0.,
                angles: [0.; 3],
                sunset: [0.; 4],
            });
        }
        let plains = r.base_json("data/minecraft/worldgen/biome/plains.json")?;
        if let Some(c) = plains["attributes"].get(SKY_BACK) {
            base[0].sky = color_value(c)?;
        }
        let day = r.base_json("data/minecraft/timeline/day.json")?;
        let period = day["period_ticks"].as_i64().ok_or("Missing sky period")?;
        let tracks = &day["tracks"];
        Ok(Self {
            base: base.try_into().map_err(|_| "Sky dimension count")?,
            biome_profiles: crate::biome_visual::BiomeVisualProfiles::load(r)?,
            water_profiles:crate::water_biome::WaterFogProfiles::load(r)?,
            cloud_environment: CloudEnvironment::from_reference(r)?,
            sky: Track::read(&tracks[SKY_BACK], period, color_value)?,
            fog: Track::read(&tracks[FOG_BACK], period, color_value)?,
            star: Track::read(&tracks[STAR_B], period, |v| Ok([f32_value(v)?]))?,
            sunset: Track::read(&tracks[SUNSET], period, rgba)?,
            angles: [
                AngleTrack::read(&tracks[SUN_ANG], period)?,
                AngleTrack::read(&tracks[MOON_ANG], period)?,
                AngleTrack::read(&tracks[STAR_ANG], period)?,
            ],
        })
    }
    pub fn sample(&self, dim: usize, tick: i64, rain: f32, thunder: f32) -> Result<SkyAttributes> {
        let a = *self.base.get(dim).ok_or("Unknown sky dimension")?;
        self.sample_base(dim, a, tick, rain, thunder)
    }
    /// Original static dimension+biome spatial layer before day/timeline and weather.
    pub fn sample_clouds(&self, tick: i64, rain: f32, thunder: f32) -> Result<[f32; 6]> {
        self.cloud_environment.sample(0, tick, rain, thunder)
    }
    pub fn sample_water_fog(&self,w:&crate::world::World,cache:&mut crate::water_biome::WaterFogCache,camera:[f64;3])->Result<crate::water_biome::WaterProfile>{cache.sample(w,camera,&self.water_profiles)}
    pub fn sample_world(
        &self,
        w: &crate::world::World,
        cache: &mut crate::biome_visual::BiomeVisualCache,
        camera: [f64; 3],
        tick: i64,
        rain: f32,
        thunder: f32,
    ) -> Result<SkyAttributes> {
        let b = cache.sample(w, camera, &self.biome_profiles)?;
        let mut a = self.base[0];
        a.sky = b.sky;
        a.fog = b.fog;
        self.sample_base(0, a, tick, rain, thunder)
    }
    fn sample_base(
        &self,
        dim: usize,
        mut a: SkyAttributes,
        tick: i64,
        rain: f32,
        thunder: f32,
    ) -> Result<SkyAttributes> {
        if dim != 0 {
            return Ok(a);
        }
        let sky = self.sky.at(tick);
        let fog = self.fog.at(tick);
        for i in 0..3 {
            a.sky[i] *= sky[i];
            a.fog[i] *= fog[i];
        }
        a.star_brightness = self.star.at(tick)[0];
        a.sunset = self.sunset.at(tick);
        for i in 0..3 {
            a.angles[i] = self.angles[i].sample(tick);
        }
        // Exact WeatherAttributes constants and ARGB conversion from source.
        for (amount, brightness, factor, mul) in [
            (
                rain - thunder,
                0.6,
                0.75,
                [127. / 255., 127. / 255., 153. / 255.],
            ),
            (thunder, 0.24, 0.94, [63. / 255., 63. / 255., 76. / 255.]),
        ] {
            if amount > 0. {
                let grey = (a.sky[0] * 0.3 + a.sky[1] * 0.59 + a.sky[2] * 0.11) * brightness;
                a.sky = color_mix(a.sky, color_mix(a.sky, [grey; 3], factor), amount);
                for i in 0..3 {
                    a.fog[i] = mix(a.fog[i], a.fog[i] * mul[i], amount);
                    a.sunset[i] = mix(a.sunset[i], a.sunset[i] * mul[i], amount);
                }
                a.star_brightness = mix(a.star_brightness, 0., amount);
            }
        }
        Ok(a)
    }
}
pub fn verify_sky(r: &mut Reference, dir: &Path) -> Result<String> {
    let env = SkyEnvironment::from_reference(r)?;
    let data = get(&dir.join("sky-values.bin"), 16 * 1024 * 1024)?;
    let mut reader = Reader { data: &data, at: 0 };
    let dims = u32::from_be_bytes(reader.word()?) as usize;
    let mut max_color = 0f32;
    let mut max_angle = 0f32;
    let mut rows = 0usize;
    for dim in 0..dims {
        let cases = u32::from_be_bytes(reader.word()?) as usize;
        for _ in 0..cases {
            let rain = reader.float()?;
            let thunder = reader.float()?;
            let n = u32::from_be_bytes(reader.word()?) as usize;
            for tick in 0..n {
                let got = env.sample(dim, tick as i64, rain, thunder)?.flat();
                for (i, v) in got.iter().enumerate() {
                    let e = reader.float()?;
                    let diff = (e - v).abs();
                    if (7..=9).contains(&i) {
                        max_angle = max_angle.max(diff);
                        if diff > 0.001 {
                            return Err(format!(
                                "Sky angle mismatch dim={dim} tick={tick} component={i} got={v} expected={e}"
                            ));
                        }
                    } else {
                        max_color = max_color.max(diff);
                        if diff > 0.00001 {
                            return Err(format!(
                                "Sky color mismatch dim={dim} tick={tick} component={i} rain={rain} thunder={thunder} got={v} expected={e}"
                            ));
                        }
                    }
                }
                rows += 1;
            }
        }
    }
    Ok(format!(
        "actual_source=EnvironmentAttributeSystem_AttributeTrackSampler_WeatherAttributes\nrows={rows}\nfloat_components={}\nmax_absolute_color_error={max_color:.8}\nmax_absolute_celestial_angle_error_degrees={max_angle:.8}\nsource_plains_constant_biome=true\n",
        rows * 14
    ))
}

/// Original Overworld cloud attributes, local reference JSON with exact defaults
/// from EnvironmentAttributes and WeatherAttributes, not an embedded proprietary asset.
pub struct CloudEnvironment {
    base: [[f32; 6]; 3],
    track: Track<4>,
}
impl CloudEnvironment {
    pub fn from_reference(r: &mut Reference) -> Result<Self> {
        let mut b = Vec::new();
        for name in DIMENSIONS {
            let d = r.base_json(&format!("data/minecraft/dimension_type/{name}.json"))?;
            let a = &d["attributes"];
            let c = a
                .get("minecraft:visual/cloud_color")
                .map(rgba)
                .transpose()?
                .unwrap_or([0.; 4]);
            let height = a
                .get("minecraft:visual/cloud_height")
                .map(f32_value)
                .transpose()?
                .unwrap_or(192.33);
            let fog = a
                .get("minecraft:visual/cloud_fog_end_distance")
                .map(f32_value)
                .transpose()?
                .unwrap_or(2048.);
            b.push([c[0], c[1], c[2], c[3], height, fog]);
        }
        let day = r.base_json("data/minecraft/timeline/day.json")?;
        let period = day["period_ticks"]
            .as_i64()
            .ok_or("Missing source day period")?;
        Ok(Self {
            base: b.try_into().map_err(|_| "Cloud dimension count")?,
            track: Track::read(&day["tracks"]["minecraft:visual/cloud_color"], period, rgba)?,
        })
    }
    pub fn sample(&self, dim: usize, tick: i64, rain: f32, thunder: f32) -> Result<[f32; 6]> {
        let mut a = *self.base.get(dim).ok_or("Unknown cloud dimension")?;
        if dim == 0 {
            let c = self.track.at(tick);
            for i in 0..4 {
                a[i] *= c[i]
            }
            for (amount, brightness, factor) in
                [(rain - thunder, 0.24, 0.5), (thunder, 0.095, 0.94)]
            {
                if amount > 0. {
                    let grey = (a[0] * 0.3 + a[1] * 0.59 + a[2] * 0.11) * brightness;
                    for i in 0..3 {
                        a[i] = mix(a[i], mix(a[i], grey, factor), amount)
                    }
                }
            }
        }
        Ok(a)
    }
}
#[test]
fn source_cloud_environment_json_when_supplied() {
    let Ok(q) = std::env::var("XYO_CLOUD_REFERENCE") else {
        return;
    };
    let q = std::path::PathBuf::from(q);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = Reference::open(&jar, None, &[]).unwrap();
    let env = CloudEnvironment::from_reference(&mut r).unwrap();
    let data = std::fs::read(q.join("cloud-values.bin")).unwrap();
    let mut offset = 0;
    let mut read = || {
        let n = u32::from_be_bytes(data[offset..offset + 4].try_into().unwrap());
        offset += 4;
        n
    };
    assert_eq!(read(), 3);
    let mut rows = 0;
    let mut max = 0f32;
    for d in 0..3 {
        let cases = read();
        for _ in 0..cases {
            let rain = f32::from_bits(read());
            let thunder = f32::from_bits(read());
            let n = read();
            for tick in 0..n {
                for a in env.sample(d, tick as i64, rain, thunder).unwrap() {
                    let b = f32::from_bits(read());
                    let e = (a - b).abs();
                    assert!(
                        e <= 0.000002,
                        "Cloud environment JSON {d}/{tick}/{rain}/{thunder} {a} {b}"
                    );
                    max = max.max(e)
                }
                rows += 1;
            }
        }
    }
    assert_eq!(rows, 120002);
    assert_eq!(offset, data.len());
    println!("Original cloud environment from local JSON sampled {rows} cases, max error {max}");
}

// Gameplay SKY_LIGHT_LEVEL is separate from the visual lightmap color/factor.
pub struct GameplaySkyLight{dimension:[f32;3],day:Track<1>}
impl GameplaySkyLight{
 pub fn load(r:&mut Reference)->Result<Self>{let key="minecraft:gameplay/sky_light_level";let mut dimensions=[15.;3];for(i,name)in DIMENSIONS.iter().enumerate(){let v=r.base_json(&format!("data/minecraft/dimension_type/{name}.json"))?;if let Some(a)=v["attributes"].get(key){dimensions[i]=f32_value(a)?;}}let day=r.base_json("data/minecraft/timeline/day.json")?;let period=day["period_ticks"].as_i64().ok_or("Source gameplay timeline period")?;if day["tracks"][key]["modifier"]!="multiply"{return Err("Unexpected source gameplay sky light modifier".into())}let track=Track::read(&day["tracks"][key],period,|v|Ok([f32_value(v)?]))?;Ok(Self{dimension:dimensions,day:track})}
 pub fn level(&self,dim:usize,tick:i64,rain:f32,thunder:f32)->Result<f32>{if !(0.0..=1.).contains(&rain)||!(0.0..=rain).contains(&thunder){return Err("Invalid gameplay weather".into())}let mut v=*self.dimension.get(dim).ok_or("Unknown source dimension")?;if dim==0{v*=self.day.at(tick)[0];for(amount,alpha)in[(rain-thunder,0.3125),(thunder,0.52734375)]{if amount>0.{v=mix(v,mix(v,4.,alpha),amount);}}}Ok(v)}
 pub fn darken(&self,dim:usize,tick:i64,rain:f32,thunder:f32)->Result<u8>{Ok((15.-self.level(dim,tick,rain,thunder)?)as u8)}
}
static GAMEPLAY_SKY:std::sync::OnceLock<Result<GameplaySkyLight>>=std::sync::OnceLock::new();
pub fn installed_gameplay_sky()->Result<&'static GameplaySkyLight>{GAMEPLAY_SKY.get_or_init(||{#[cfg(test)]let jar=std::env::var_os("XYO_REFERENCE_JAR").map(std::path::PathBuf::from).or_else(crate::assets::default_reference).ok_or("Source gameplay environment missing")?;#[cfg(not(test))]let jar=crate::assets::default_reference().ok_or("Source gameplay environment missing")?;let mut r=Reference::open(&jar,None,&[])?;GameplaySkyLight::load(&mut r)}).as_ref().map_err(Clone::clone)}
#[test]fn source_gameplay_sky_level_and_integer_darken_when_supplied(){let Ok(dir)=std::env::var("XYO_SAPLING_RANDOM_REFERENCE")else{return};let bytes=std::fs::read(std::path::Path::new(&dir).join("gameplay-sky-light-values.bin")).unwrap();let mut i=0;let mut read=||{let v=u32::from_be_bytes(bytes[i..i+4].try_into().unwrap());i+=4;v};assert_eq!(read(),3);let sky=installed_gameplay_sky().unwrap();let mut count=0;let mut maxerr=0f32;for dim in 0..3{let cases=read();for _ in 0..cases{let rain=f32::from_bits(read());let thunder=f32::from_bits(read());let ticks=read();for t in 0..ticks{let expected=f32::from_bits(read());let got=sky.level(dim,t as i64,rain,thunder).unwrap();let e=(got-expected).abs();maxerr=maxerr.max(e);assert!(e<0.00002,"{dim} {t} {rain} {thunder}: {got} {expected}");assert_eq!(sky.darken(dim,t as i64,rain,thunder).unwrap(),(15.-expected)as u8,"{dim} {t} {rain} {thunder}");count+=1;}}}assert_eq!(count,120002);println!("source_gameplay_sky_levels={count} max_float_error={maxerr} integer_sky_darken_exact=true");}
