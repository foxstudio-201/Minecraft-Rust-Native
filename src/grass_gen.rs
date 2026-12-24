//! Source stage9 grass patches, exact source placement modifier chain.
use crate::{ore_feature::OreRandom, world::*};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
pub const NAMES: [&str; 12] = [
    "patch_grass_meadow",
    "patch_grass_plain",
    "patch_grass_savanna",
    "patch_grass_normal",
    "patch_grass_forest",
    "patch_grass_badlands",
    "patch_tall_grass",
    "patch_tall_grass_2",
    "patch_grass_taiga",
    "patch_grass_taiga_2",
    "patch_large_fern",
    "patch_grass_jungle",
];
pub const INDICES: [i32; 12] = [38, 57, 15, 64, 62, 71, 11, 29, 61, 63, 43, 14];
pub const ORDER: [usize; 6] = [2, 0, 1, 4, 3, 5];
pub const TALL_ORDER: [usize; 8] = [6, 2, 7, 0, 1, 4, 3, 5];
pub const FERN_ORDER: [usize; 12] = [6, 11, 2, 7, 0, 10, 1, 8, 4, 9, 3, 5];
pub const LICHEN_INDEX: i32 = 0;
pub const SUPPORT_NAMES: [&str; 11] = [
    "minecraft:dirt",
    "minecraft:coarse_dirt",
    "minecraft:rooted_dirt",
    "minecraft:mud",
    "minecraft:muddy_mangrove_roots",
    "minecraft:moss_block",
    "minecraft:pale_moss_block",
    "minecraft:grass_block",
    "minecraft:podzol",
    "minecraft:mycelium",
    "minecraft:farmland",
];
pub fn supports_short_grass(b: NativeId) -> bool {
    SUPPORT_NAMES.contains(&crate::palette::game_state(b).name.as_str())
}
#[derive(Clone, Copy)]
enum Count {
    Fixed(i32),
    Noise { above: i32, below: i32, level: f64 },
}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Short,
    Tall,
    LargeFern,
    Weighted { grass: u32, fern: u32, jungle: bool },
}
struct Spec {
    count: Count,
    tries: i32,
    rarity: Option<u32>,
    kind: Kind,
}
pub struct GrassGen {
    specs: Vec<Spec>,
    support: BTreeSet<String>,
    biomes: BTreeMap<String, u16>,
    noise: crate::worldgen::SourceBiomeInfoNoise,
}
fn tag(
    refs: &mut crate::assets::Reference,
    name: &str,
    set: &mut BTreeSet<String>,
    visited: &mut BTreeSet<String>,
) -> Result<(), String> {
    if !visited.insert(name.to_owned()) {
        return Ok(());
    }
    let v = refs.base_json(&format!("data/minecraft/tags/block/{name}.json"))?;
    for x in v["values"]
        .as_array()
        .ok_or("Invalid vegetation source tag")?
    {
        let n = x.as_str().ok_or("Unexpected source vegetation tag entry")?;
        if let Some(t) = n.strip_prefix("#minecraft:") {
            tag(refs, t, set, visited)?
        } else if n.starts_with("minecraft:") {
            set.insert(n.to_owned());
        } else {
            return Err(format!("Unknown vegetation source entry {n}"));
        }
    }
    Ok(())
}
fn int(v: &Value) -> Result<i32, String> {
    v.as_i64()
        .and_then(|v| i32::try_from(v).ok())
        .ok_or("Original grass placement integer".into())
}
fn triangle(r: &mut impl OreRandom, n: i32) -> i32 {
    r.next_int((n + 1) as u32) as i32 - r.next_int((n + 1) as u32) as i32
}
impl GrassGen {
    pub fn load(r: &mut crate::assets::Reference) -> Result<Self, String> {
        let mut support = BTreeSet::new();
        tag(r, "supports_vegetation", &mut support, &mut BTreeSet::new())?;
        let mut specs = Vec::new();
        for name in NAMES {
            let v = r.base_json(&format!(
                "data/minecraft/worldgen/placed_feature/{name}.json"
            ))?;
            let (kind, feature) = match name {
                "patch_tall_grass" | "patch_tall_grass_2" => (Kind::Tall, "tall_grass"),
                "patch_large_fern" => (Kind::LargeFern, "large_fern"),
                "patch_grass_taiga" | "patch_grass_taiga_2" => (
                    Kind::Weighted {
                        grass: 1,
                        fern: 4,
                        jungle: false,
                    },
                    "taiga_grass",
                ),
                "patch_grass_jungle" => (
                    Kind::Weighted {
                        grass: 3,
                        fern: 1,
                        jungle: true,
                    },
                    "grass_jungle",
                ),
                _ => (Kind::Short, "grass"),
            };
            let tall = matches!(kind, Kind::Tall | Kind::LargeFern);
            if v["feature"] != format!("minecraft:{feature}") {
                return Err("Unexpected configured grass source".into());
            }
            let provider =
                r.base_json(&format!("data/minecraft/worldgen/feature/{feature}.json"))?;
            let expected = match kind {
                Kind::Short => serde_json::json!({"id":"minecraft:short_grass"}),
                Kind::Tall => {
                    serde_json::json!({"id":"minecraft:tall_grass","properties":{"half":"lower"}})
                }
                Kind::LargeFern => {
                    serde_json::json!({"id":"minecraft:large_fern","properties":{"half":"lower"}})
                }
                Kind::Weighted { grass, fern, .. } => {
                    serde_json::json!({"type":"minecraft:weighted","entries":[{"data":"minecraft:short_grass","weight":grass},{"data":"minecraft:fern","weight":fern}]})
                }
            };
            if provider != serde_json::json!({"type":"minecraft:simple_block","to_place":expected})
            {
                return Err(format!("Unknown original vegetation provider {feature}"));
            }
            let a = v["placement"]
                .as_array()
                .ok_or("Source grass placement list")?;
            let (mut i, count) = match a[0]["type"].as_str() {
                Some("minecraft:count") => (1, Count::Fixed(int(&a[0]["count"])?)),
                Some("minecraft:noise_threshold_count") => (
                    1,
                    Count::Noise {
                        above: int(&a[0]["above_noise"])?,
                        below: int(&a[0]["below_noise"])?,
                        level: a[0]["noise_level"]
                            .as_f64()
                            .ok_or("Grass noise threshold")?,
                    },
                ),
                Some("minecraft:in_square") | Some("minecraft:rarity_filter") => {
                    (0, Count::Fixed(1))
                }
                _ => return Err("Unknown source grass count".into()),
            };
            let rarity = if tall {
                if a[i]["type"] != "minecraft:rarity_filter" {
                    return Err("Missing tall grass rarity".into());
                }
                let chance = int(&a[i]["chance"])?;
                if chance <= 0 {
                    return Err("Invalid tall grass rarity".into());
                }
                i += 1;
                Some(chance as u32)
            } else {
                None
            };
            if a.len() != i + 6
                || a[i] != serde_json::json!({"type":"minecraft:in_square"})
                || a[i + 1]
                    != serde_json::json!({"type":"minecraft:heightmap","heightmap":if tall{"MOTION_BLOCKING"}else{"WORLD_SURFACE_WG"}})
                || a[i + 2] != serde_json::json!({"type":"minecraft:biome"})
                || a[i + 3]["type"] != "minecraft:count"
                || a[i + 4]["type"] != "minecraft:offset"
                || a[i + 5]
                    != if matches!(kind, Kind::Weighted { jungle: true, .. }) {
                        serde_json::json!({"type":"minecraft:block_predicate_filter","predicate":{"type":"minecraft:all_of","predicates":[{"type":"minecraft:matching_block_tag","tag":"minecraft:air"},{"type":"minecraft:not","predicate":{"type":"minecraft:matching_blocks","blocks":"minecraft:podzol","offset":[0,-1,0]}}]}})
                    } else {
                        serde_json::json!({"type":"minecraft:block_predicate_filter","predicate":{"type":"minecraft:matching_block_tag","tag":"minecraft:air"}})
                    }
            {
                return Err(format!("Unexpected source grass modifier chain {name}"));
            }
            for (axis, n) in [("x", 7), ("y", 3), ("z", 7)] {
                if a[i + 4][axis]
                    != serde_json::json!({"type":"minecraft:trapezoid","min":-n,"max":n,"plateau":0})
                {
                    return Err("Unexpected source grass offset".into());
                }
            }
            specs.push(Spec {
                count,
                tries: int(&a[i + 3]["count"])?,
                rarity,
                kind,
            });
        }
        let expected = SUPPORT_NAMES
            .into_iter()
            .map(str::to_owned)
            .collect::<BTreeSet<_>>();
        if support != expected {
            return Err("Source vegetation support tag changed".into());
        }
        let mut biomes = BTreeMap::new();
        for path in r.base_biome_paths() {
            let name = path
                .trim_start_matches("data/minecraft/worldgen/biome/")
                .trim_end_matches(".json")
                .to_owned();
            let v = r.base_json(&path)?;
            let mut mask = 0u16;
            if let Some(l) = v["features"].get(9).and_then(Value::as_array) {
                for i in 0..NAMES.len() {
                    if l.iter()
                        .any(|v| v.as_str() == Some(&format!("minecraft:{}", NAMES[i])))
                    {
                        mask |= 1 << i;
                    }
                }
            }
            biomes.insert(name, mask);
        }
        if biomes.len() != 68 {
            return Err("Incomplete source grass biome profiles".into());
        }
        Ok(Self {
            specs,
            support,
            biomes,
            noise: crate::worldgen::SourceBiomeInfoNoise::new(),
        })
    }
    pub fn mask(&self, name: &str) -> u16 {
        self.biomes
            .get(name.trim_start_matches("minecraft:"))
            .copied()
            .expect("Missing original grass biome mask")
    }
    pub fn biome(&self, i: usize, name: &str) -> bool {
        self.mask(name) & (1 << i) != 0
    }
    pub fn may_survive(&self, b: NativeId) -> bool {
        self.support.contains(&crate::palette::game_state(b).name)
    }
    pub fn place_tall(
        &self,
        i: usize,
        k: Key,
        r: &mut impl OreRandom,
        base: &impl Fn(Pos) -> NativeId,
        allow: &mut impl FnMut(Pos) -> bool,
        motion: &impl Fn(NativeId) -> Result<bool, String>,
        writes: &mut BTreeMap<Pos, NativeId>,
    ) -> Result<bool, String> {
        let spec = &self.specs[i];
        let (lower, upper) = match spec.kind {
            Kind::Tall => (crate::tall_grass::LOWER, crate::tall_grass::UPPER),
            Kind::LargeFern => (crate::fern::LOWER, crate::fern::UPPER),
            _ => return Err("Not a source double plant".into()),
        };
        let count = match spec.count {
            Count::Fixed(n) => n,
            Count::Noise {
                above,
                below,
                level,
            } => {
                if f64::from(
                    self.noise
                        .get(k.0 as f64 * 16. / 200., k.1 as f64 * 16. / 200.),
                ) < level
                {
                    below
                } else {
                    above
                }
            }
        };
        let mut any = false;
        let chance = spec.rarity.ok_or("Missing tall rarity")?;
        for _ in 0..count {
            if r.next_float() >= 1.0 / chance as f32 {
                continue;
            }
            let x = k.0 * 16 + r.next_int(16) as i32;
            let z = k.1 * 16 + r.next_int(16) as i32;
            let mut y = -64;
            for yy in (-64..320).rev() {
                let p = (x, yy, z);
                if motion(writes.get(&p).copied().unwrap_or_else(|| base(p)))? {
                    y = yy + 1;
                    break;
                }
            }
            if !allow((x, y, z)) {
                continue;
            }
            for _ in 0..spec.tries {
                let p = (x + triangle(r, 7), y + triangle(r, 3), z + triangle(r, 7));
                if !(-64..319).contains(&p.1) {
                    continue;
                }
                let below = (p.0, p.1 - 1, p.2);
                let above = (p.0, p.1 + 1, p.2);
                if writes.get(&p).copied().unwrap_or_else(|| base(p)) == AIR
                    && writes.get(&above).copied().unwrap_or_else(|| base(above)) == AIR
                    && self.may_survive(writes.get(&below).copied().unwrap_or_else(|| base(below)))
                {
                    writes.insert(p, lower);
                    writes.insert(above, upper);
                    any = true;
                }
            }
        }
        Ok(any)
    }
    pub fn place(
        &self,
        i: usize,
        k: Key,
        r: &mut impl OreRandom,
        base: &impl Fn(Pos) -> NativeId,
        allow: &mut impl FnMut(Pos) -> bool,
        writes: &mut BTreeMap<Pos, NativeId>,
    ) -> bool {
        let spec = &self.specs[i];
        let count = match spec.count {
            Count::Fixed(n) => n,
            Count::Noise {
                above,
                below,
                level,
            } => {
                if f64::from(
                    self.noise
                        .get(k.0 as f64 * 16. / 200., k.1 as f64 * 16. / 200.),
                ) < level
                {
                    below
                } else {
                    above
                }
            }
        };
        let mut any = false;
        for _ in 0..count {
            let x = k.0 * 16 + r.next_int(16) as i32;
            let z = k.1 * 16 + r.next_int(16) as i32;
            let mut y = -64;
            for yy in (-64..320).rev() {
                let p = (x, yy, z);
                if writes.get(&p).copied().unwrap_or_else(|| base(p)) != AIR {
                    y = yy + 1;
                    break;
                }
            }
            if !allow((x, y, z)) {
                continue;
            }
            for _ in 0..spec.tries {
                let p = (x + triangle(r, 7), y + triangle(r, 3), z + triangle(r, 7));
                if !(-64..320).contains(&p.1) {
                    continue;
                }
                let below = (p.0, p.1 - 1, p.2);
                let below = writes.get(&below).copied().unwrap_or_else(|| base(below));
                if writes.get(&p).copied().unwrap_or_else(|| base(p)) != AIR {
                    continue;
                }
                let block = match spec.kind {
                    Kind::Short => SHORT_GRASS,
                    Kind::Weighted {
                        grass,
                        fern,
                        jungle,
                    } => {
                        if jungle && crate::palette::game_state(below).name == "minecraft:podzol" {
                            continue;
                        }
                        if r.next_int(grass + fern) < grass {
                            SHORT_GRASS
                        } else {
                            crate::fern::FERN
                        }
                    }
                    _ => panic!("Not a source single plant"),
                };
                if self.may_survive(below) {
                    writes.insert(p, block);
                    any = true;
                }
            }
        }
        any
    }
}
#[cfg(test)]
fn fixture(p: Pos, scene: i32) -> NativeId {
    let (x, y, z) = p;
    let h = if scene == 1 {
        63 + (x + z).rem_euclid(4)
    } else {
        63
    };
    if y < h {
        return STONE;
    }
    if y == h {
        return if scene == 4 {
            if (x + z).rem_euclid(2) == 0 {
                terrain_id("podzol").unwrap()
            } else {
                GRASS
            }
        } else if scene == 2 {
            match (x + z).rem_euclid(5) {
                0 => DIRT,
                1 => SAND,
                2 => STONE,
                3 => FARMLAND_START,
                _ => GRASS,
            }
        } else {
            GRASS
        };
    }
    if scene == 3 && y == h + 1 && (x + z).rem_euclid(5) == 0 {
        return WATER_START;
    }
    AIR
}
#[test]
fn source_grass_placed_when_supplied() {
    let Ok(d) = std::env::var("XYO_GRASS_GENERATION_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let g = GrassGen::load(&mut r).unwrap();
    let mut expected = BTreeMap::new();
    let mut got = BTreeMap::new();
    let mut count = 0;
    let mut writes = 0;
    let mut previous = String::new();
    let finish = |expected: &BTreeMap<Pos, NativeId>, got: &BTreeMap<Pos, NativeId>, prev: &str| {
        assert_eq!(got, expected, "{prev}")
    };
    for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-grass-placed-v2.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "F" => {
                finish(&expected, &got, &previous);
                expected.clear();
                got.clear();
                let i = NAMES.iter().position(|n| *n == v[1]).unwrap();
                let scene = v[3].parse::<i32>().unwrap();
                let seed = v[4].parse::<u64>().unwrap();
                let k = (
                    v[5].parse::<i32>().unwrap().div_euclid(16),
                    v[6].parse::<i32>().unwrap().div_euclid(16),
                );
                let mut rng = crate::ore_feature::DecorationRandom::new(seed);
                assert_eq!(
                    g.place(
                        i,
                        k,
                        &mut rng,
                        &|p| fixture(p, scene),
                        &mut |_| true,
                        &mut got
                    ),
                    v[7].parse::<bool>().unwrap(),
                    "{l}"
                );
                assert_eq!(rng.next_long() as i64, v[8].parse::<i64>().unwrap(), "{l}");
                assert_eq!(got.len(), v[9].parse::<usize>().unwrap(), "{l}");
                previous = l.to_owned();
                count += 1;
            }
            "B" => {
                assert_eq!(v[4], "short_grass");
                let p = (
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                );
                assert!(expected.insert(p, SHORT_GRASS).is_none());
                writes += 1;
            }
            _ => panic!("{l}"),
        }
    }
    finish(&expected, &got, &previous);
    assert_eq!((count, writes), (192, 7031));
    println!(
        "source_grass_placed_runs={count} exact_source_writes={writes} exact_random_consumption=true source_support_names={}",
        g.support.len()
    );
}

#[test]
fn source_tall_grass_placed_when_supplied() {
    let Ok(d) = std::env::var("XYO_TALL_GRASS_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let g = GrassGen::load(&mut r).unwrap();
    let freeze = crate::freeze_gen::FreezeGen::load(&mut r, Vec::<String>::new()).unwrap();
    let mut expected = BTreeMap::new();
    let mut got = BTreeMap::new();
    let mut count = 0;
    let mut writes = 0;
    let mut previous = String::new();
    let finish = |expected: &BTreeMap<Pos, NativeId>, got: &BTreeMap<Pos, NativeId>, prev: &str| {
        assert_eq!(got, expected, "{prev}")
    };
    for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-tall-grass-placed.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "F" => {
                finish(&expected, &got, &previous);
                expected.clear();
                got.clear();
                let i = NAMES.iter().position(|n| *n == v[1]).unwrap();
                assert!(i >= 6);
                let scene = v[3].parse::<i32>().unwrap();
                let seed = v[4].parse::<u64>().unwrap();
                let k = (
                    v[5].parse::<i32>().unwrap().div_euclid(16),
                    v[6].parse::<i32>().unwrap().div_euclid(16),
                );
                let mut rng = crate::ore_feature::DecorationRandom::new(seed);
                assert_eq!(
                    g.place_tall(
                        i,
                        k,
                        &mut rng,
                        &|p| fixture(p, scene),
                        &mut |_| true,
                        &|b| freeze.motion_blocking(b),
                        &mut got
                    )
                    .unwrap(),
                    v[7].parse::<bool>().unwrap(),
                    "{l}"
                );
                assert_eq!(rng.next_long() as i64, v[8].parse::<i64>().unwrap(), "{l}");
                assert_eq!(got.len(), v[9].parse::<usize>().unwrap(), "{l}");
                previous = l.to_owned();
                count += 1;
            }
            "B" => {
                let b = match v[4] {
                    "Block{minecraft:tall_grass}[half=lower]" => crate::tall_grass::LOWER,
                    "Block{minecraft:tall_grass}[half=upper]" => crate::tall_grass::UPPER,
                    _ => panic!("{l}"),
                };
                let p = (
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                );
                assert!(expected.insert(p, b).is_none());
                writes += 1;
            }
            _ => panic!("{l}"),
        }
    }
    finish(&expected, &got, &previous);
    assert_eq!((count, writes), (512, 2526));
    println!(
        "source_tall_grass_placed_runs={count} exact_source_writes={writes} exact_random_consumption=true paired_states=1263"
    );
}

#[test]
fn source_fern_placed_when_supplied() {
    let Ok(d) = std::env::var("XYO_FERN_GENERATION_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let g = GrassGen::load(&mut r).unwrap();
    let freeze = crate::freeze_gen::FreezeGen::load(&mut r, Vec::<String>::new()).unwrap();
    let mut expected = BTreeMap::new();
    let mut got = BTreeMap::new();
    let mut count = 0;
    let mut writes = 0;
    let mut previous = String::new();
    let finish = |expected: &BTreeMap<Pos, NativeId>, got: &BTreeMap<Pos, NativeId>, prev: &str| {
        assert_eq!(got, expected, "{prev}")
    };
    for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-fern-placed.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "F" => {
                finish(&expected, &got, &previous);
                expected.clear();
                got.clear();
                let i = NAMES.iter().position(|n| *n == v[1]).unwrap();
                assert!(i >= 8);
                let scene = v[3].parse::<i32>().unwrap();
                let seed = v[4].parse::<u64>().unwrap();
                let k = (
                    v[5].parse::<i32>().unwrap().div_euclid(16),
                    v[6].parse::<i32>().unwrap().div_euclid(16),
                );
                let mut rng = crate::ore_feature::DecorationRandom::new(seed);
                assert_eq!(
                    if i == 10 {
                        g.place_tall(
                            i,
                            k,
                            &mut rng,
                            &|p| fixture(p, scene),
                            &mut |_| true,
                            &|b| freeze.motion_blocking(b),
                            &mut got,
                        )
                        .unwrap()
                    } else {
                        g.place(
                            i,
                            k,
                            &mut rng,
                            &|p| fixture(p, scene),
                            &mut |_| true,
                            &mut got,
                        )
                    },
                    v[7].parse::<bool>().unwrap(),
                    "{l}"
                );
                assert_eq!(rng.next_long() as i64, v[8].parse::<i64>().unwrap(), "{l}");
                assert_eq!(got.len(), v[9].parse::<usize>().unwrap(), "{l}");
                previous = l.to_owned();
                count += 1;
            }
            "B" => {
                let b = match v[4] {
                    "Block{minecraft:large_fern}[half=lower]" => crate::fern::LOWER,
                    "Block{minecraft:large_fern}[half=upper]" => crate::fern::UPPER,
                    "Block{minecraft:fern}" => crate::fern::FERN,
                    "Block{minecraft:short_grass}" => SHORT_GRASS,
                    _ => panic!("{l}"),
                };
                let p = (
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                );
                assert!(expected.insert(p, b).is_none());
                writes += 1;
            }
            _ => panic!("{l}"),
        }
    }
    finish(&expected, &got, &previous);
    assert_eq!((count, writes), (1280, 52468));
    println!(
        "source_tall_grass_placed_runs={count} exact_source_writes={writes} exact_random_consumption=true large_fern_pairs=674"
    );
}
