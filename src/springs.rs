// Vanilla 26.4.1 local stage8 source spring feature. Independent CPU data
// implementation; activation is deferred until exact Java oracle matches.
use crate::{
    ore_feature::{OreRandom, Pos},
    world::*,
};
use serde_json::Value;
use std::collections::BTreeMap;
pub const NAMES: [&str; 3] = ["spring_water", "spring_lava", "spring_lava_frozen"];
#[derive(Clone, Copy)]
enum Height {
    Uniform(i32, i32),
    VeryBiased(i32, i32, i32),
}
#[derive(Clone)]
struct SpringSpec {
    fluid: NativeId,
    count: u32,
    height: Height,
    valid: std::collections::BTreeSet<String>,
    requires_below: bool,
    rock_count: usize,
    hole_count: usize,
}
#[derive(Clone)]
pub struct Springs {
    specs: Vec<SpringSpec>,
    masks: BTreeMap<String, u64>,
    ocean_floor: std::collections::BTreeSet<String>,
}
fn int(v: &Value) -> Result<i32, String> {
    v.as_i64()
        .and_then(|x| i32::try_from(x).ok())
        .ok_or("Spring integer".into())
}
fn anchor(v: &Value) -> Result<i32, String> {
    if let Some(a) = v.get("absolute") {
        int(a)
    } else if let Some(a) = v.get("above_bottom") {
        Ok(-64 + int(a)?)
    } else if let Some(a) = v.get("below_top") {
        Ok(319 - int(a)?)
    } else {
        Err("Unsupported spring height anchor".into())
    }
}
fn json(r: &mut crate::assets::Reference, path: &str) -> Result<Value, String> {
    serde_json::from_slice(&r.read(path)?).map_err(|e| e.to_string())
}
fn sample_inclusive(r: &mut impl OreRandom, lo: i32, hi: i32) -> i32 {
    if lo >= hi {
        lo
    } else {
        lo + r.next_int((hi - lo + 1) as u32) as i32
    }
}
impl Height {
    fn sample(&self, r: &mut impl OreRandom) -> i32 {
        match *self {
            Self::Uniform(lo, hi) => sample_inclusive(r, lo, hi),
            Self::VeryBiased(lo, hi, inner) => {
                if hi - lo - inner + 1 <= 0 {
                    return lo;
                }
                let a = sample_inclusive(r, lo + inner, hi);
                let b = sample_inclusive(r, lo, a - 1);
                sample_inclusive(r, lo, b - 1 + inner)
            }
        }
    }
}
// OCEAN_FLOOR_WG uses BlockTags.BLOCKS_MOTION_IN_HEIGHTMAP, not non-air.
// Resolve the installed 26.4.1 tag graph directly; source includes 76 nested tags.
fn ocean_floor_profile(r: &mut crate::assets::Reference) -> Result<std::collections::BTreeSet<String>, String> {
    let mut todo = vec!["blocks_motion_in_heightmap".to_string()];
    let mut seen = std::collections::BTreeSet::new();
    let mut names = std::collections::BTreeSet::new();
    while let Some(tag) = todo.pop() {
        if !seen.insert(tag.clone()) {
            continue;
        }
        let t = json(r, &format!("data/minecraft/tags/block/{tag}.json"))?;
        for val in t["values"].as_array().ok_or("Source motion tag values")? {
            let n = val.as_str().ok_or("Unsupported source motion tag entry")?;
            if let Some(n) = n.strip_prefix("#minecraft:") {
                todo.push(n.to_owned())
            } else if n.starts_with("minecraft:") {
                names.insert(n.to_owned());
            } else {
                return Err("Invalid source tag namespace".into());
            }
        }
    }
    if (seen.len(), names.len()) != (76, 1024) {
        return Err(format!(
            "Unexpected source ocean-floor tag counts {} {}",
            seen.len(),
            names.len()
        ));
    }
    assert!(!names.contains("minecraft:powder_snow")&&names.contains("minecraft:stone")&&!names.contains("minecraft:water"));
    Ok(names)
}
impl Springs {
    pub fn load(
        r: &mut crate::assets::Reference,
        biomes: impl IntoIterator<Item = String>,
    ) -> Result<Self, String> {
        let mut specs = Vec::new();
        for name in NAMES {
            let p = json(
                r,
                &format!("data/minecraft/worldgen/placed_feature/{name}.json"),
            )?;
            let feature = p["feature"]
                .as_str()
                .and_then(|s| s.strip_prefix("minecraft:"))
                .ok_or("Source spring feature ID")?;
            let f = json(
                r,
                &format!("data/minecraft/worldgen/feature/{feature}.json"),
            )?;
            let a = p["placement"]
                .as_array()
                .filter(|v| v.len() == 4)
                .ok_or("Source spring placement modifiers")?;
            if f["type"] != "minecraft:spring_feature"
                || a[0]["type"] != "minecraft:count"
                || a[1]["type"] != "minecraft:in_square"
                || a[2]["type"] != "minecraft:height_range"
                || a[3]["type"] != "minecraft:biome"
            {
                return Err("Original spring placement changed".into());
            }
            if f["state"]["properties"]["source"] != "true"
                || f["state"]["properties"]["level"] != "8"
            {
                return Err("Unexpected source fluid state".into());
            }
            let fluid = match f["state"]["id"].as_str() {
                Some("minecraft:water") => WATER_START,
                Some("minecraft:lava") => LAVA_START,
                _ => return Err("Unexpected spring fluid".into()),
            };
            let hosts = f["valid_blocks"].as_array().ok_or("Spring valid hosts")?;
            let valid=hosts.iter().map(|v|v.as_str().map(str::to_owned).ok_or("Invalid spring host").map_err(str::to_owned)).collect::<Result<std::collections::BTreeSet<_>,String>>()?;
            for host in hosts {
                let name = host.as_str().ok_or("Invalid host id")?;
                if !(0..=MAX_STATE).any(|b| crate::palette::game_state(b).name == name) {
                    return Err(format!("Unsupported native spring host {name}"));
                }
            }
            let h = &a[2]["height"];
            let lo = anchor(&h["min_inclusive"])?;
            let hi = anchor(&h["max_inclusive"])?;
            let height = match h["type"].as_str() {
                Some("minecraft:uniform") => Height::Uniform(lo, hi),
                Some("minecraft:very_biased_to_bottom") => {
                    Height::VeryBiased(lo, hi, int(&h["inner"])?)
                }
                _ => return Err("Spring height provider".into()),
            };
            specs.push(SpringSpec {
                fluid,
                count: int(&a[0]["count"])? as u32,
                height,
                valid,
                requires_below: f["requires_block_below"].as_bool().unwrap_or(true),
                rock_count: f["rock_count"].as_u64().unwrap_or(4) as usize,
                hole_count: f["hole_count"].as_u64().unwrap_or(1) as usize,
            });
        }
        let mut masks = BTreeMap::new();
        for name in biomes {
            let n = name.trim_start_matches("minecraft:");
            let data = json(r, &format!("data/minecraft/worldgen/biome/{n}.json"))?;
            let f = data["features"][8].as_array().ok_or("Spring biome stage")?;
            let mut mask = 0;
            for (i, v) in NAMES.iter().enumerate() {
                if f.iter().any(|v2| v2 == &format!("minecraft:{v}")) {
                    mask |= 1u64 << (55 + i)
                }
            }
            masks.insert(n.to_owned(), mask);
        }
        Ok(Self {
            specs,
            masks,
            ocean_floor: ocean_floor_profile(r)?,
        })
    }
    pub fn ocean_floor(&self, b: NativeId) -> bool {
        self.ocean_floor.contains(&crate::palette::game_state(b).name)
    }
    pub fn mask(&self, biome: &str) -> Option<u64> {
        self.masks
            .get(biome.trim_start_matches("minecraft:"))
            .copied()
    }
    pub fn place(
        &self,
        index: usize,
        origin: (i32, i32),
        r: &mut impl OreRandom,
        base: impl Fn(Pos) -> NativeId,
        mut biome: impl FnMut(Pos) -> bool,
        writes: &mut BTreeMap<Pos, NativeId>,
        scheduled: &mut Vec<(Pos, NativeId, u32)>,
    ) -> bool {
        let spec = &self.specs[index];
        let read = |p: Pos, w: &BTreeMap<Pos, NativeId>| w.get(&p).copied().unwrap_or_else(|| base(p));
        let mut placed = false;
        for _ in 0..spec.count {
            let x = origin.0 * 16 + r.next_int(16) as i32;
            let z = origin.1 * 16 + r.next_int(16) as i32;
            let y = spec.height.sample(r);
            let p = (x, y, z);
            if !(-64..320).contains(&y) || !biome(p) {
                continue;
            }
            if Self::attempt(spec, p, |q| read(q, writes)) {
                writes.insert(p, spec.fluid);
                scheduled.push((p, spec.fluid, 0));
                placed = true;
            }
        }
        placed
    }
    fn attempt(spec: &SpringSpec, p: Pos, read: impl Fn(Pos) -> NativeId) -> bool {
        let (x, y, z) = p;
        let valid = |b: NativeId| spec.valid.contains(&crate::palette::game_state(b).name);
        if !valid(read((x, y + 1, z))) {
            return false;
        }
        if spec.requires_below && !valid(read((x, y - 1, z))) {
            return false;
        }
        let center = read(p);
        if center != AIR && !valid(center) {
            return false;
        }
        let neighbors = [
            (x - 1, y, z),
            (x + 1, y, z),
            (x, y, z - 1),
            (x, y, z + 1),
            (x, y - 1, z),
        ];
        let rocks = neighbors.iter().filter(|&&q| valid(read(q))).count();
        let holes = neighbors.iter().filter(|&&q| read(q) == AIR).count();
        rocks == spec.rock_count && holes == spec.hole_count
    }
}

#[test]
fn source_spring_synthetic_when_supplied() {
    let Ok(d) = std::env::var("XYO_SPRINGS_REFERENCE") else {
        return;
    };
    let d = std::path::PathBuf::from(d);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut source = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let set = Springs::load(&mut source, std::iter::empty()).unwrap();
    let id = |name: &str| {
        (0..=MAX_STATE)
            .find(|&id| crate::palette::game_state(id).name == format!("minecraft:{name}"))
            .expect(name)
    };
    let at = (0, 64, 0);
    let coords = [
        (0, 65, 0),
        (0, 63, 0),
        (-1, 64, 0),
        (1, 64, 0),
        (0, 64, -1),
        (0, 64, 1),
        at,
    ];
    let mut counts = [0; 3];
    let mut positive = [0; 3];
    for l in std::fs::read_to_string(d.join("source-frozen-synthetic.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split_whitespace().collect::<Vec<_>>();
        assert_eq!(v.len(), 11, "{l}");
        let index = v[0].parse::<usize>().unwrap();
        let spec = &set.specs[index];
        counts[index] += 1;
        let cells = coords
            .into_iter()
            .zip(v[1..8].iter().map(|n| id(n)))
            .collect::<BTreeMap<_, _>>();
        let ok = Springs::attempt(spec, at, |p| *cells.get(&p).unwrap_or(&AIR));
        assert_eq!(ok, v[8].parse::<bool>().unwrap(), "{l}");
        positive[index] += usize::from(ok);
        let after = if ok { spec.fluid } else { cells[&at] };
        assert_eq!(
            crate::palette::game_state(after).name,
            format!("minecraft:{}", v[9]),
            "{l}"
        );
        let sched = if ok {
            if spec.fluid == WATER_START {
                "water:0"
            } else {
                "lava:0"
            }
        } else {
            "none"
        };
        assert_eq!(sched, v[10], "{l}");
    }
    assert_eq!(counts, [240; 3]);
    assert!(positive.iter().all(|&n| n > 0));
    println!("source_spring_synthetic_cases={counts:?} positive={positive:?}");
}

use crate::world::NativeId;
