//! Original 26.4.1 GaussianSampler/SpatialAttributeInterpolator camera-biome blending.
#[derive(Clone, Copy, Debug)]
pub struct BiomeVisual {
    pub sky: [f32; 3],
    pub fog: [f32; 3],
}
pub fn gaussian_positions(camera: [f64; 3]) -> Vec<([i32; 3], f64)> {
    const K: [f64; 7] = [0., 1., 4., 6., 4., 1., 0.];
    let p = camera.map(|v| v * 0.25 - 0.5);
    let q = p.map(|v| v.floor() as i32);
    let f = std::array::from_fn::<_, 3, _>(|i| p[i] - q[i] as f64);
    let w = |axis: usize, i: usize| K[i + 1] + f[axis] * (K[i] - K[i + 1]);
    let mut out = Vec::with_capacity(216);
    for z in 0..6 {
        for x in 0..6 {
            for y in 0..6 {
                let pos = [
                    (q[0] - 2 + x as i32) * 4 + 2,
                    (q[1] - 2 + y as i32) * 4 + 2,
                    (q[2] - 2 + z as i32) * 4 + 2,
                ];
                out.push((pos, w(0, x) * w(1, y) * w(2, z)));
            }
        }
    }
    out
}
pub fn blend_biome_visual(
    camera: [f64; 3],
    mut lookup: impl FnMut([i32; 3]) -> (String, BiomeVisual),
) -> BiomeVisual {
    let mut weights: Vec<(String, BiomeVisual, f64)> = Vec::new();
    for (pos, w) in gaussian_positions(camera) {
        let (name, visual) = lookup(pos);
        if let Some(row) = weights.iter_mut().find(|r| r.0 == name) {
            row.2 += w
        } else {
            weights.push((name, visual, w));
        }
    }
    let mut out = weights[0].1;
    let mut total = weights[0].2;
    for (_, v, w) in &weights[1..] {
        total += w;
        let t = (w / total) as f32;
        for i in 0..3 {
            out.sky[i] += (v.sky[i] - out.sky[i]) * t;
            out.fog[i] += (v.fog[i] - out.fog[i]) * t;
        }
    }
    out
}
pub fn verify(path: &std::path::Path) -> Result<String, String> {
    let mut profiles = std::collections::BTreeMap::new();
    let mut identities = std::collections::BTreeSet::new();
    let mut sampled = Vec::<([i32; 3], f64, String)>::new();
    let mut camera = [0.; 3];
    let mut total = 0;
    let mut rows = 0;
    let mut max = 0f32;
    for l in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let p = l.split_whitespace().collect::<Vec<_>>();
        match p[0] {
            "D" => {}
            "B" => {
                assert!(
                    identities.insert(p[2].to_owned()),
                    "Source maps are distinct identities"
                );
                profiles.insert(
                    p[1].to_owned(),
                    BiomeVisual {
                        sky: [
                            p[3].parse().unwrap(),
                            p[4].parse().unwrap(),
                            p[5].parse().unwrap(),
                        ],
                        fog: [
                            p[6].parse().unwrap(),
                            p[7].parse().unwrap(),
                            p[8].parse().unwrap(),
                        ],
                    },
                );
            }
            "C" => {
                camera = [
                    p[2].parse().unwrap(),
                    p[3].parse().unwrap(),
                    p[4].parse().unwrap(),
                ];
                sampled.clear();
            }
            "S" => {
                let coords = [
                    p[2].parse().unwrap(),
                    p[3].parse().unwrap(),
                    p[4].parse().unwrap(),
                ];
                sampled.push((coords, p[6].parse().unwrap(), p[5].to_owned()));
                rows += 1;
            }
            "E" => {
                let positions = gaussian_positions(camera);
                assert_eq!(positions.len(), 216);
                assert_eq!(sampled.len(), 216);
                for ((pos, w), (q, v, _)) in positions.iter().zip(&sampled) {
                    assert_eq!(pos, q);
                    assert_eq!(
                        w.to_bits(),
                        v.to_bits(),
                        "Gaussian source double differs {camera:?} {pos:?}"
                    )
                }
                let mut idx = 0;
                let actual = blend_biome_visual(camera, |pos| {
                    let (q, _, name) = &sampled[idx];
                    assert_eq!(*q, pos);
                    idx += 1;
                    (name.clone(), profiles[name])
                });
                for (a, b) in actual.sky.into_iter().chain(actual.fog).zip(&p[2..]) {
                    let err = (a - b.parse::<f32>().unwrap()).abs();
                    if err > 0.000002 {
                        return Err(format!(
                            "Source biome color mismatch {l} actual {actual:?}, err {err}"
                        ));
                    }
                    max = max.max(err)
                }
                total += 1;
            }
            _ => return Err("Unknown source biome color row".into()),
        }
    }
    assert_eq!((total, rows, profiles.len()), (100, 21600, 68));
    Ok(format!(
        "source_biome_camera_cases={total}\nsource_gaussian_samples={rows}\nsource_biome_profiles={}\nsource_gaussian_bit_mismatches=0\nsource_biome_color_max_abs_error={max}\n",
        profiles.len()
    ))
}
#[test]
fn original_biome_visual_when_supplied() {
    let Ok(q) = std::env::var("XYO_BIOME_VISUAL_REFERENCE") else {
        return;
    };
    println!(
        "{}",
        verify(&std::path::PathBuf::from(q).join("source-biome-visual.tsv")).unwrap()
    );
}

pub struct BiomeVisualProfiles {
    base: BiomeVisual,
    values: std::collections::BTreeMap<String, BiomeVisual>,
}
impl BiomeVisualProfiles {
    pub fn load(r: &mut crate::assets::Reference) -> Result<Self, String> {
        let dim = r.base_json("data/minecraft/dimension_type/overworld.json")?;
        let a = &dim["attributes"];
        let base = BiomeVisual {
            sky: crate::environment::source_rgb(&a["minecraft:visual/sky_color"])?,
            fog: crate::environment::source_rgb(&a["minecraft:visual/fog_color"])?,
        };
        let mut values = std::collections::BTreeMap::new();
        for path in r.base_biome_paths() {
            let name = path
                .trim_start_matches("data/minecraft/worldgen/biome/")
                .trim_end_matches(".json");
            let data = r.base_json(&path)?;
            let attrs = &data["attributes"];
            let v = BiomeVisual {
                sky: attrs
                    .get("minecraft:visual/sky_color")
                    .map(crate::environment::source_rgb)
                    .transpose()?
                    .unwrap_or(base.sky),
                fog: attrs
                    .get("minecraft:visual/fog_color")
                    .map(crate::environment::source_rgb)
                    .transpose()?
                    .unwrap_or(base.fog),
            };
            values.insert(name.to_owned(), v);
        }
        if values.len() != 68 {
            return Err("Unexpected original biome visual profiles".into());
        }
        Ok(Self { base, values })
    }
    pub fn profile(&self, name: &str) -> Result<BiomeVisual, String> {
        self.values
            .get(name.trim_start_matches("minecraft:"))
            .copied()
            .ok_or_else(|| format!("No original biome visual {name}"))
    }
}
pub struct BiomeVisualCache {
    center: Option<[i32; 3]>,
    samples: Vec<(String, BiomeVisual)>,
    pub rebuilds: usize,
}
impl BiomeVisualCache {
    pub fn new() -> Self {
        Self {
            center: None,
            samples: Vec::new(),
            rebuilds: 0,
        }
    }
    pub fn invalidate(&mut self) {
        self.center = None;
        self.samples.clear();
    }
    pub fn sample(
        &mut self,
        w: &crate::world::World,
        camera: [f64; 3],
        profiles: &BiomeVisualProfiles,
    ) -> Result<BiomeVisual, String> {
        let center = camera.map(|x| (x * 0.25 - 0.5).floor() as i32);
        if self.center != Some(center) {
            self.samples.clear();
            for (p, _) in gaussian_positions(camera) {
                let biome = w
                    .source_biome(p[0], p[1], p[2])
                    .unwrap_or_else(|| "minecraft:plains".into());
                let visual = profiles.profile(&biome)?;
                self.samples.push((biome, visual));
            }
            self.center = Some(center);
            self.rebuilds += 1;
        }
        let mut i = 0;
        Ok(blend_biome_visual(camera, |_| {
            let v = self.samples[i].clone();
            i += 1;
            v
        }))
    }
}
#[test]
fn source_live_biome_visual_when_supplied() {
    let Ok(dir) = std::env::var("XYO_BIOME_VISUAL_REFERENCE") else {
        return;
    };
    let q = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut reference = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let profile = BiomeVisualProfiles::load(&mut reference).unwrap();
    let table = q.with_file_name("milestone-39dev-biome-reference");
    let mut terrain = crate::worldgen::SourceTerrain::open(&jar, None, &table, 2641).unwrap();
    let mut cameras = 0;
    let mut samples = 0;
    let mut camera = [0.; 3];
    let mut names = Vec::new();
    let mut max = 0f32;
    for l in std::fs::read_to_string(q.join("source-biome-visual.tsv"))
        .unwrap()
        .lines()
    {
        let p = l.split_whitespace().collect::<Vec<_>>();
        match p[0] {
            "D" => {
                let got = profile.base.sky.into_iter().chain(profile.base.fog);
                for (a, b) in got.zip(&p[1..]) {
                    assert_eq!(a.to_bits(), b.parse::<f32>().unwrap().to_bits());
                }
            }
            "B" => {
                let got = profile.profile(p[1]).unwrap();
                for (a, b) in got.sky.into_iter().chain(got.fog).zip(&p[3..]) {
                    assert_eq!(a.to_bits(), b.parse::<f32>().unwrap().to_bits());
                }
            }
            "C" => {
                camera = [
                    p[2].parse().unwrap(),
                    p[3].parse().unwrap(),
                    p[4].parse().unwrap(),
                ];
                names.clear();
            }
            "S" => {
                let x = p[2].parse().unwrap();
                let y = p[3].parse().unwrap();
                let z = p[4].parse().unwrap();
                let actual = terrain.biome(x, y, z);
                assert_eq!(
                    actual.trim_start_matches("minecraft:"),
                    p[5],
                    "Source camera sample {l}"
                );
                names.push(actual);
                samples += 1;
            }
            "E" => {
                let mut i = 0;
                let actual = blend_biome_visual(camera, |_| {
                    let name = names[i].clone();
                    i += 1;
                    let v = profile.profile(&name).unwrap();
                    (name, v)
                });
                for (a, b) in actual.sky.into_iter().chain(actual.fog).zip(&p[2..]) {
                    let e = (a - b.parse::<f32>().unwrap()).abs();
                    assert!(e <= 0.000002, "{l}");
                    max = max.max(e)
                }
                cameras += 1;
            }
            _ => panic!("Unknown source camera visual row"),
        }
    }
    assert_eq!((samples, cameras), (21600, 100));
    println!(
        "Actual native 26.4.1 source biome camera samples {samples}, cameras {cameras}, max color error {max}"
    );
}

#[test]
fn original_native_biome_sky_layer_when_supplied() {
    let Ok(dir) = std::env::var("XYO_BIOME_VISUAL_REFERENCE") else {
        return;
    };
    let q = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut reference = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let sky = crate::environment::SkyEnvironment::from_reference(&mut reference).unwrap();
    let table = q.with_file_name("milestone-39dev-biome-reference");
    let terrain = crate::worldgen::SourceTerrain::open(&jar, None, &table, 2641).unwrap();
    let world = crate::world::World::new_source(terrain);
    let mut cache = BiomeVisualCache::new();
    let mut count = 0;
    let mut max = 0f32;
    for l in std::fs::read_to_string(q.join("source-biome-sky-layer.tsv"))
        .unwrap()
        .lines()
    {
        let p = l.split_whitespace().collect::<Vec<_>>();
        let camera = [
            p[1].parse().unwrap(),
            p[2].parse().unwrap(),
            p[3].parse().unwrap(),
        ];
        let tick = p[4].parse().unwrap();
        let rain = p[5].parse().unwrap();
        let thunder = p[6].parse().unwrap();
        let a = sky
            .sample_world(&world, &mut cache, camera, tick, rain, thunder)
            .unwrap();
        for (a, b) in a.sky.into_iter().chain(a.fog).zip(&p[7..]) {
            let e = (a - b.parse::<f32>().unwrap()).abs();
            assert!(
                e <= 0.000002,
                "Original combined biome+timeline+weather mismatch {l}: {a}"
            );
            max = max.max(e)
        }
        count += 1;
    }
    assert_eq!(count, 3000);
    assert_eq!(cache.rebuilds, 100);
    println!(
        "source_combined_biome_time_weather_cases={count}\nsource_combined_color_max_abs_error={max}\nactual_world_cache_rebuilds={}",
        cache.rebuilds
    );
}

/// The original camera EnvironmentAttributeProbe samples each game tick and
/// caches the first value queried. Partial frames interpolate last->current;
/// an attribute not read for an intervening tick is removed and starts fresh.
pub struct BiomeVisualProbe {
    tick: Option<i64>,
    last: Option<BiomeVisual>,
    current: Option<BiomeVisual>,
}
impl BiomeVisualProbe {
    pub fn new() -> Self {
        Self {
            tick: None,
            last: None,
            current: None,
        }
    }
    pub fn sample(
        &mut self,
        tick: i64,
        partial: f32,
        source: impl FnOnce() -> Result<BiomeVisual, String>,
    ) -> Result<BiomeVisual, String> {
        if self.tick != Some(tick) {
            let v = source()?;
            self.last = if self.tick.is_some_and(|t| t.checked_add(1) == Some(tick)) {
                self.current
            } else {
                None
            };
            self.current = Some(v);
            self.tick = Some(tick);
        }
        let b = self.current.ok_or("Source visual probe not sampled")?;
        let a = self.last.unwrap_or(b);
        Ok(BiomeVisual {
            sky: std::array::from_fn(|i| a.sky[i] + (b.sky[i] - a.sky[i]) * partial),
            fog: std::array::from_fn(|i| a.fog[i] + (b.fog[i] - a.fog[i]) * partial),
        })
    }
}
#[test]
fn source_visual_probe_schedule() {
    let mut p = BiomeVisualProbe::new();
    let a = BiomeVisual {
        sky: [0.125, 0.25, 0.75],
        fog: [0.25, 0.5, 0.75],
    };
    let b = BiomeVisual {
        sky: [0.5, 0.75, 0.25],
        fog: [0.75, 0.25, 0.5],
    };
    assert_eq!(p.sample(10, 0., || Ok(a)).unwrap().sky, a.sky);
    assert_eq!(
        p.sample(10, 0.9, || panic!("Source caches first value of same tick"))
            .unwrap()
            .sky,
        a.sky
    );
    assert_eq!(p.sample(11, 0., || Ok(b)).unwrap().sky, a.sky);
    assert_eq!(p.sample(11, 1., || panic!()).unwrap().sky, b.sky);
    assert_eq!(p.sample(13, 0., || Ok(a)).unwrap().sky, a.sky);
}
#[test]
fn original_visual_partial_lerp_when_supplied() {
    let Ok(q) = std::env::var("XYO_BIOME_VISUAL_REFERENCE") else {
        return;
    };
    let q = std::path::PathBuf::from(q);
    let mut n = 0;
    let mut max = 0f32;
    for l in std::fs::read_to_string(q.join("source-visual-partial-lerp.tsv"))
        .unwrap()
        .lines()
    {
        let p = l
            .split_whitespace()
            .map(|v| v.parse::<f32>().unwrap())
            .collect::<Vec<_>>();
        let a = BiomeVisual {
            sky: [p[1], p[2], p[3]],
            fog: [p[4], p[5], p[6]],
        };
        let b = BiomeVisual {
            sky: [p[7], p[8], p[9]],
            fog: [p[10], p[11], p[12]],
        };
        let mut probe = BiomeVisualProbe::new();
        probe.sample(1, 1., || Ok(a)).unwrap();
        let v = probe.sample(2, p[0], || Ok(b)).unwrap();
        for (a, b) in v.sky.into_iter().chain(v.fog).zip(&p[13..]) {
            let e = (a - b).abs();
            assert!(e <= 0.000002, "Source partial probe {l}");
            max = max.max(e)
        }
        n += 1;
    }
    assert_eq!(n, 15000);
    println!(
        "source_visual_partial_lerp_cases={n}\nsource_visual_partial_lerp_max_abs_error={max}"
    );
}
