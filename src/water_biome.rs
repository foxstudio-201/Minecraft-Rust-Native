use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug)]
pub struct WaterProfile {
    pub color: [f32; 3],
    pub start: f32,
    pub end: f32,
}
pub const DEFAULT: WaterProfile = WaterProfile {
    color: [5. / 255., 5. / 255., 51. / 255.],
    start: -8.,
    end: 96.,
};
fn mix(a: WaterProfile, b: WaterProfile, t: f32) -> WaterProfile {
    WaterProfile {
        color: std::array::from_fn(|i| a.color[i] + (b.color[i] - a.color[i]) * t),
        start: a.start + (b.start - a.start) * t,
        end: a.end + (b.end - a.end) * t,
    }
}
pub fn blend(samples: impl IntoIterator<Item = (String, WaterProfile, f64)>) -> WaterProfile {
    let mut weights: Vec<(String, WaterProfile, f64)> = Vec::new();
    for (n, p, w) in samples {
        if let Some(row) = weights.iter_mut().find(|r| r.0 == n) {
            row.2 += w
        } else {
            weights.push((n, p, w));
        }
    }
    let mut result = weights[0].1;
    let mut total = weights[0].2;
    for (_, p, w) in &weights[1..] {
        total += w;
        result = mix(result, *p, (w / total) as f32)
    }
    result
}
pub struct Probe {
    last: Option<WaterProfile>,
    current: Option<WaterProfile>,
    tick: Option<i64>,
}
impl Probe {
    pub fn new() -> Self {
        Self {
            last: None,
            current: None,
            tick: None,
        }
    }
    pub fn sample(
        &mut self,
        tick: i64,
        partial: f32,
        read: impl FnOnce() -> Result<WaterProfile, String>,
    ) -> Result<WaterProfile, String> {
        if self.tick != Some(tick) {
            let v = read()?;
            self.last = Some(
                if self.tick.is_some_and(|t| t.checked_add(1) == Some(tick)) {
                    self.current.unwrap_or(v)
                } else {
                    v
                },
            );
            self.current = Some(v);
            self.tick = Some(tick)
        }
        Ok(mix(self.last.unwrap(), self.current.unwrap(), partial))
    }
}
#[test]
fn source_water_biome_profiles_and_blend_when_supplied() {
    let Ok(q) = std::env::var("XYO_FLUID_FOG_DIRECTORY") else {
        return;
    };
    let q = std::path::PathBuf::from(q);
    use sha2::{Sha256,Digest};for(name,hash)in [("source-fluid-fog.tsv","83046969A2E087872073FC067BC0A886F9543CF0733800623EDD8EA61E9892BA"),("source-water-biome-fog.tsv","B20DABE645663A178234BF5E95B6D0C5909B916417859FACF29CDC9AB78243C4")]{assert_eq!(format!("{:X}",Sha256::digest(std::fs::read(q.join(name)).unwrap())),hash);}
    let mut profiles = BTreeMap::new();
    for l in std::fs::read_to_string(q.join("source-fluid-fog.tsv"))
        .unwrap()
        .lines()
    {
        let a = l.split_whitespace().collect::<Vec<_>>();
        if a[0] == "B" {
            profiles.insert(
                a[1].to_owned(),
                WaterProfile {
                    color: std::array::from_fn(|i| a[2 + i].parse().unwrap()),
                    start: a[5].parse().unwrap(),
                    end: a[6].parse().unwrap(),
                },
            );
        }
    }
    assert_eq!(profiles.len(), 68);
    let mut samples = Vec::new();
    let mut cameras = 0;
    let mut count = 0;
    let mut max = 0f32;
    for l in std::fs::read_to_string(q.join("source-water-biome-fog.tsv"))
        .unwrap()
        .lines()
    {
        let a = l.split_whitespace().collect::<Vec<_>>();
        match a[0] {
            "S" => {
                samples.push((
                    a[5].to_owned(),
                    profiles[a[5]],
                    a[6].parse::<f64>().unwrap(),
                ));
                count += 1
            }
            "E" => {
                assert_eq!(samples.len(), 216);
                let actual = blend(samples.drain(..));
                for (x, b) in actual
                    .color
                    .into_iter()
                    .chain([actual.start, actual.end])
                    .zip(&a[2..])
                {
                    let e = (x - b.parse::<f32>().unwrap()).abs();
                    max = max.max(e);
                    assert!(e < 0.00001, "{l} actual {actual:?} err={e}")
                }
                cameras += 1
            }
            _ => {}
        }
    }
    assert_eq!((cameras, count), (100, 21600));
    println!(
        "source_water_biome_profiles={}\nsource_water_biome_cameras={cameras}\nsource_water_biome_samples={count}\nsource_water_biome_max_abs_error={max}",
        profiles.len()
    );
}
pub struct WaterFogProfiles {
    values: BTreeMap<String, WaterProfile>,
}
impl WaterFogProfiles {
    pub fn load(r: &mut crate::assets::Reference) -> Result<Self, String> {
        let mut values = BTreeMap::new();
        for path in r.base_biome_paths() {
            let name = path
                .trim_start_matches("data/minecraft/worldgen/biome/")
                .trim_end_matches(".json");
            let j = r.base_json(&path)?;
            let a = &j["attributes"];
            let color = a
                .get("minecraft:visual/water_fog_color")
                .map(crate::environment::source_rgb)
                .transpose()?
                .unwrap_or(DEFAULT.color);
            let number = |key: &str, b: f32| -> Result<f32, String> {
                let Some(v) = a.get(key) else { return Ok(b) };
                if let Some(n) = v.as_f64() {
                    return Ok(n as f32);
                }
                if v["modifier"].as_str() == Some("multiply") {
                    return Ok(b * v["argument"]
                        .as_f64()
                        .ok_or("Water fog multiply argument")?
                        as f32);
                }
                Err(format!(
                    "Unsupported original water fog modifier {key}: {v}"
                ))
            };
            values.insert(
                name.to_owned(),
                WaterProfile {
                    color,
                    start: number("minecraft:visual/water_fog_start_distance", DEFAULT.start)?,
                    end: number("minecraft:visual/water_fog_end_distance", DEFAULT.end)?,
                },
            );
        }
        if values.len() != 68 {
            return Err("Original 26.4.1 water fog biome profile count".into());
        }
        Ok(Self { values })
    }
    pub fn profile(&self, name: &str) -> Result<WaterProfile, String> {
        self.values
            .get(name.trim_start_matches("minecraft:"))
            .copied()
            .ok_or_else(|| format!("Unknown water fog biome {name}"))
    }
}
pub struct WaterFogCache {
    center: Option<[i32; 3]>,
    samples: Vec<(String, WaterProfile)>,
}
impl WaterFogCache {
    pub fn new() -> Self {
        Self {
            center: None,
            samples: Vec::new(),
        }
    }
    pub fn sample(
        &mut self,
        w: &crate::world::World,
        camera: [f64; 3],
        profiles: &WaterFogProfiles,
    ) -> Result<WaterProfile, String> {
        let center = camera.map(|x| (x * 0.25 - 0.5).floor() as i32);
        let samples = crate::biome_visual::gaussian_positions(camera);
        if self.center != Some(center) {
            self.samples.clear();
            for (p, _) in &samples {
                let n = w
                    .source_biome(p[0], p[1], p[2])
                    .unwrap_or_else(|| "minecraft:plains".into());
                let v = profiles.profile(&n)?;
                self.samples.push((n, v));
            }
            self.center = Some(center);
        }
        Ok(blend(
            samples
                .into_iter()
                .zip(&self.samples)
                .map(|((_, w), (n, p))| (n.clone(), *p, w)),
        ))
    }
}
#[test]
fn source_runtime_water_profiles_when_supplied() {
    let Ok(dir) = std::env::var("XYO_FLUID_FOG_DIRECTORY") else {
        return;
    };
    let q = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let p = WaterFogProfiles::load(&mut r).unwrap();
    let mut n = 0;
    for l in std::fs::read_to_string(q.join("source-fluid-fog.tsv"))
        .unwrap()
        .lines()
    {
        let a = l.split_whitespace().collect::<Vec<_>>();
        if a[0] == "B" {
            let v = p.profile(a[1]).unwrap();
            for (x, s) in v.color.into_iter().chain([v.start, v.end]).zip(&a[2..]) {
                assert_eq!(x.to_bits(), s.parse::<f32>().unwrap().to_bits(), "{l}");
            }
            n += 1
        }
    }
    assert_eq!(n, 68)
}
