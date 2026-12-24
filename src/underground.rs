// Local 26.4.1 stage 6 feature indices 47-54. Inputs are read from the
// entitled reference JAR; no source resources bundled with this engine.
use crate::ore_feature::{
    Anchor, DecorationRandom, Ore, OreRandom, PlacedOre, Pos, ore_spans, placed_ore_attempts,
};
use crate::world::*;
use serde_json::Value;
use std::collections::BTreeMap;
pub const NAMES: [&str; 8] = [
    "underwater_magma",
    "ore_clay",
    "ore_gold_extra",
    "disk_grass",
    "disk_sand",
    "disk_clay",
    "disk_gravel",
    "ore_emerald",
];
#[derive(Clone, Copy)]
enum Feature {
    Magma {
        count: (u32, u32),
        floor: i32,
        radius: i32,
        prob: f32,
        placement: PlacedOre,
        max_relative: i32,
    },
    Ore {
        ore: Ore,
        placement: PlacedOre,
        all_base: bool,
    },
    Disk {
        kind: usize,
        count: u32,
        half: i32,
        radius: (u32, u32),
    },
}
#[derive(Clone)]
pub struct RemainingSet {
    specs: Vec<Feature>,
    masks: BTreeMap<String, u64>,
}
fn integer(v: &Value) -> Result<i32, String> {
    v.as_i64()
        .and_then(|x| i32::try_from(x).ok())
        .ok_or("Feature integer".into())
}
fn uint(v: &Value) -> Result<u32, String> {
    v.as_u64()
        .and_then(|x| u32::try_from(x).ok())
        .ok_or("Feature count".into())
}
fn uniform(v: &Value) -> Result<(u32, u32), String> {
    if v["type"] != "minecraft:uniform" {
        return Err("Feature uniform type".into());
    }
    let a = uint(&v["min_inclusive"])?;
    let b = uint(&v["max_inclusive"])?;
    if a > b {
        return Err("Feature uniform range".into());
    }
    Ok((a, b))
}
fn anchor(v: &Value) -> Result<Anchor, String> {
    if let Some(x) = v.get("absolute") {
        Ok(Anchor::Absolute(integer(x)?))
    } else if let Some(x) = v.get("above_bottom") {
        Ok(Anchor::Bottom(integer(x)?))
    } else if let Some(x) = v.get("below_top") {
        Ok(Anchor::Top(integer(x)?))
    } else {
        Err("Unknown feature anchor".into())
    }
}
fn placed(name: &'static str, i: usize, count: u32, h: &Value) -> Result<PlacedOre, String> {
    let triangle = h["type"] == "minecraft:trapezoid";
    if !triangle && h["type"] != "minecraft:uniform" {
        return Err("Unknown source height provider".into());
    }
    Ok(PlacedOre {
        name,
        feature: i,
        count,
        min: anchor(&h["min_inclusive"])?,
        max: anchor(&h["max_inclusive"])?,
        triangle,
    })
}
fn json(r: &mut crate::assets::Reference, path: &str) -> Result<Value, String> {
    serde_json::from_slice(&r.read(path)?).map_err(|e| e.to_string())
}
impl RemainingSet {
    pub fn load(
        r: &mut crate::assets::Reference,
        biomes: impl IntoIterator<Item = String>,
    ) -> Result<Self, String> {
        let mut specs = Vec::new();
        for (i, name) in NAMES.into_iter().enumerate() {
            let p = json(
                r,
                &format!("data/minecraft/worldgen/placed_feature/{name}.json"),
            )?;
            let id = p["feature"]
                .as_str()
                .and_then(|s| s.strip_prefix("minecraft:"))
                .ok_or("Placed feature reference")?;
            let f = json(r, &format!("data/minecraft/worldgen/feature/{id}.json"))?;
            let a = p["placement"].as_array().ok_or("Feature modifiers")?;
            let typ = |j: usize, t: &str| a.get(j).is_some_and(|v| v["type"] == t);
            let feature = match i {
                0 => {
                    if f["type"] != "minecraft:underwater_magma"
                        || a.len() != 5
                        || !typ(0, "minecraft:count")
                        || !typ(1, "minecraft:in_square")
                        || !typ(2, "minecraft:height_range")
                        || !typ(3, "minecraft:surface_relative_threshold_filter")
                        || a[3]["heightmap"] != "OCEAN_FLOOR_WG"
                        || !typ(4, "minecraft:biome")
                    {
                        return Err("Underwater magma source pattern".into());
                    }
                    Feature::Magma {
                        count: uniform(&a[0]["count"])?,
                        floor: integer(&f["floor_search_range"])?,
                        radius: integer(&f["placement_radius_around_floor"])?,
                        prob: f["placement_probability_per_valid_position"]
                            .as_f64()
                            .ok_or("Magma probability")? as f32,
                        placement: placed(name, i, 0, &a[2]["height"])?,
                        max_relative: integer(&a[3]["max_inclusive"])?,
                    }
                }
                1 | 2 | 7 => {
                    if f["type"] != "minecraft:ore"
                        || a.len() != 4
                        || !typ(0, "minecraft:count")
                        || !typ(1, "minecraft:in_square")
                        || !typ(2, "minecraft:height_range")
                        || !typ(3, "minecraft:biome")
                    {
                        return Err(format!("Source ore pattern {name}"));
                    }
                    let (stone, deep, all_base) = match i {
                        1 => ("clay", "clay", true),
                        2 => ("gold_ore", "deepslate_gold_ore", false),
                        _ => ("emerald_ore", "deepslate_emerald_ore", false),
                    };
                    let target = f["targets"].as_array().ok_or("Ore targets")?;
                    if all_base {
                        if target.len() != 1
                            || target[0]["target"]["tag"] != "minecraft:base_stone_overworld"
                            || target[0]["state"] != "minecraft:clay"
                        {
                            return Err("Source clay target".into());
                        }
                    } else {
                        let ids = target
                            .iter()
                            .map(|t| t["state"].as_str().unwrap_or("?"))
                            .collect::<Vec<_>>();
                        if ids
                            != [
                                format!("minecraft:{stone}"),
                                format!("minecraft:{deep}"),
                                format!("minecraft:{stone}"),
                                format!("minecraft:{deep}"),
                            ]
                        {
                            return Err(format!("Source ore outputs {name}"));
                        }
                    }
                    Feature::Ore {
                        ore: Ore {
                            name,
                            size: uint(&f["size"])? as usize,
                            discard: f["discard_chance_on_air_exposure"]
                                .as_f64()
                                .ok_or("Ore discard")? as f32,
                            stone,
                            deep,
                        },
                        placement: placed(name, i, uint(&a[0]["count"])?, &a[2]["height"])?,
                        all_base,
                    }
                }
                3..=6 => {
                    if f["type"] != "minecraft:disk"
                        || a.last().is_none_or(|v| v["type"] != "minecraft:biome")
                    {
                        return Err("Disk source pattern".into());
                    }
                    let (count, at) = if typ(0, "minecraft:count") {
                        (uint(&a[0]["count"])?, 1)
                    } else {
                        (1, 0)
                    };
                    if !typ(at, "minecraft:in_square")
                        || !typ(at + 1, "minecraft:heightmap")
                        || a[at + 1]["heightmap"] != "OCEAN_FLOOR_WG"
                    {
                        return Err("Disk source heightmap".into());
                    }
                    if i == 3 {
                        if !typ(at + 2, "minecraft:offset")
                            || a[at + 2]["y"] != -1
                            || !typ(at + 3, "minecraft:block_predicate_filter")
                            || a[at + 3]["predicate"]["blocks"] != "minecraft:mud"
                        {
                            return Err("Grass disk predicate".into());
                        }
                    } else if !typ(at + 2, "minecraft:block_predicate_filter")
                        || a[at + 2]["predicate"]["fluids"] != "minecraft:water"
                        || a[at + 2]["predicate"]["state"]["source"] != "true"
                    {
                        return Err("Water disk predicate".into());
                    }
                    // Validate exact source rules and target names to reject data drift.
                    let expected = match i {
                        3 => ["dirt", "mud"],
                        4 | 6 => ["dirt", "grass_block"],
                        _ => ["dirt", "clay"],
                    };
                    let ids = f["target"]["blocks"].as_array().ok_or("Disk target")?;
                    if ids.len() != 2
                        || ids
                            .iter()
                            .zip(expected)
                            .any(|(a, b)| a != &format!("minecraft:{b}"))
                    {
                        return Err("Disk target drift".into());
                    }
                    let provider = &f["state_provider"];
                    match i {
                        3 => {
                            if provider["fallback"]["id"] != "minecraft:dirt"
                                || provider["rules"][0]["then"]["id"] != "minecraft:grass_block"
                            {
                                return Err("Grass disk provider".into());
                            }
                        }
                        4 => {
                            if provider["fallback"]["id"] != "minecraft:sand"
                                || provider["rules"][0]["then"]["id"] != "minecraft:sandstone"
                            {
                                return Err("Sand disk provider".into());
                            }
                        }
                        5 => {
                            if provider["id"] != "minecraft:clay" {
                                return Err("Clay disk provider".into());
                            }
                        }
                        _ => {
                            if provider["id"] != "minecraft:gravel" {
                                return Err("Gravel disk provider".into());
                            }
                        }
                    }
                    Feature::Disk {
                        kind: i,
                        count,
                        half: integer(&f["half_height"])?,
                        radius: uniform(&f["radius"])?,
                    }
                }
                _ => unreachable!(),
            };
            specs.push(feature);
        }
        let mut masks = BTreeMap::new();
        for name in biomes {
            let n = name.strip_prefix("minecraft:").unwrap_or(&name);
            let data = json(r, &format!("data/minecraft/worldgen/biome/{n}.json"))?;
            let f = data["features"][6]
                .as_array()
                .ok_or("Underground biome list")?;
            let mut mask = 0;
            for (i, v) in NAMES.iter().enumerate() {
                if f.iter().any(|x| x == &format!("minecraft:{v}")) {
                    mask |= 1u64 << (47 + i)
                }
            }
            masks.insert(n.to_owned(), mask);
        }
        Ok(Self { specs, masks })
    }
    pub fn mask(&self, name: &str) -> Option<u64> {
        self.masks
            .get(name.trim_start_matches("minecraft:"))
            .copied()
    }
    pub fn place(
        &self,
        index: usize,
        k: (i32, i32),
        r: &mut DecorationRandom,
        heights: &std::collections::HashMap<(i32, i32), i32>,
        base: impl Fn(Pos) -> NativeId,
        mut biome: impl FnMut(Pos) -> bool,
        writes: &mut BTreeMap<Pos, NativeId>,
        post: &mut Vec<Pos>,
    ) {
        let read = |p: Pos, w: &BTreeMap<Pos, NativeId>| w.get(&p).copied().unwrap_or_else(|| base(p));
        let can_write = |p: Pos| {
            (-64..320).contains(&p.1)
                && (p.0.div_euclid(16) - k.0).abs() <= 1
                && (p.2.div_euclid(16) - k.1).abs() <= 1
        };
        let is_water = |b| matches!(fluid_state(b), Some((crate::fluid::FluidKind::Water, _)));
        let h = |x, z| *heights.get(&(x, z)).unwrap_or(&-64);
        match self.specs[index - 47] {
            Feature::Magma {
                count: (a, b),
                floor,
                radius,
                prob,
                mut placement,
                max_relative,
            } => {
                placement.count = a + r.next_int(b - a + 1);
                placed_ore_attempts(placement, k.0 * 16, k.1 * 16, -64, 384, r, |p, r| {
                    if p.1 > h(p.0, p.2) + max_relative || !biome(p) || !is_water(read(p, writes)) {
                        return;
                    }
                    let Some(y) = (1..floor).find_map(|dy| {
                        let y = p.1 - dy;
                        (!is_water(read((p.0, y, p.2), writes))).then_some(y)
                    }) else {
                        return;
                    };
                    for z in p.2 - radius..=p.2 + radius {
                        for y in y - radius..=y + radius {
                            for x in p.0 - radius..=p.0 + radius {
                                if r.next_float() >= prob {
                                    continue;
                                }
                                let q = (x, y, z);
                                let b = read(q, writes);
                                // Source isVisibleFromOutside: full face occlusion below and four horizontal neighbors.
                                if b == AIR || is_water(b) || !can_write(q) {
                                    continue;
                                }
                                if [
                                    (x, y - 1, z),
                                    (x - 1, y, z),
                                    (x + 1, y, z),
                                    (x, y, z - 1),
                                    (x, y, z + 1),
                                ]
                                .into_iter()
                                .any(|p| !occludes(read(p, writes), 0, (0., 1.)))
                                {
                                    continue;
                                }
                                writes.insert(q, MAGMA_BLOCK);
                            }
                        }
                    }
                });
            }
            Feature::Ore {
                ore,
                placement,
                all_base,
            } => {
                placed_ore_attempts(placement, k.0 * 16, k.1 * 16, -64, 384, r, |p, r| {
                    if !biome(p) {
                        return;
                    }
                    for (q, n) in ore_spans(
                        ore,
                        p,
                        r,
                        (-64, 319),
                        |a, b, c, d, y| (a..=c).any(|x| (b..=d).any(|z| h(x, z) >= y)),
                        |q| match read(q, writes) {
                            AIR => 0,
                            STONE | 27 | 29 | 31 => 1,
                            DEEPSLATE => 2,
                            127 if all_base || q.1 >= 4 => 1,
                            127 => 2,
                            _ => 3,
                        },
                        can_write,
                    ) {
                        writes.insert(
                            q,
                            crate::ore_feature::blob_output(n)
                                .expect("validated remaining ore output"),
                        );
                    }
                });
            }
            Feature::Disk {
                kind,
                count,
                half,
                radius: (a, b),
            } => {
                for _ in 0..count {
                    let x = k.0 * 16 + r.next_int(16) as i32;
                    let z = k.1 * 16 + r.next_int(16) as i32;
                    let y = h(x, z) - i32::from(kind == 3);
                    let p = (x, y, z);
                    if kind == 3 {
                        if read(p, writes) != MUD {
                            continue;
                        }
                    } else if !matches!(
                        fluid_state(read(p, writes)),
                        Some((crate::fluid::FluidKind::Water, 0))
                    ) {
                        continue;
                    }
                    if !biome(p) {
                        continue;
                    }
                    let rad = (a + r.next_int(b - a + 1)) as i32;
                    for zz in z - rad..=z + rad {
                        for xx in x - rad..=x + rad {
                            if (xx - x) * (xx - x) + (zz - z) * (zz - z) > rad * rad {
                                continue;
                            }
                            let mut prev = false;
                            for yy in (y - half..=y + half).rev() {
                                let q = (xx, yy, zz);
                                let b = read(q, writes);
                                let target = match kind {
                                    3 => matches!(b, DIRT | MUD),
                                    4 | 6 => matches!(b, DIRT | GRASS),
                                    _ => matches!(b, DIRT | CLAY),
                                };
                                if !target {
                                    prev = false;
                                    continue;
                                }
                                let out = match kind {
                                    3 => {
                                        let above = read((xx, yy + 1, zz), writes);
                                        if !occludes(above, 0, (0., 1.))
                                            && !matches!(
                                                fluid_state(above),
                                                Some((crate::fluid::FluidKind::Water, 0))
                                            )
                                        {
                                            GRASS
                                        } else {
                                            DIRT
                                        }
                                    }
                                    4 => {
                                        if read((xx, yy - 1, zz), writes) == AIR {
                                            33
                                        } else {
                                            SAND
                                        }
                                    }
                                    5 => CLAY,
                                    _ => GRAVEL,
                                };
                                if can_write(q) {
                                    writes.insert(q, out);
                                }
                                if !prev {
                                    for dy in 1..=2 {
                                        let m = (xx, yy + dy, zz);
                                        if read(m, writes) == AIR {
                                            break;
                                        }
                                        if can_write(m) {
                                            post.push(m);
                                        }
                                    }
                                }
                                prev = true;
                            }
                        }
                    }
                }
            }
        }
    }
}

use crate::world::NativeId;
