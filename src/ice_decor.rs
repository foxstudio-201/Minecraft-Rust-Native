// Source-faithful snow_layers and ice_crystals stage7 placed features (26.4.1).
use crate::{
    ore_feature::{OreRandom, Pos},
    world::*,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
pub const NAMES: [&str; 2] = ["snow_layers", "ice_crystals"];
#[derive(Clone)]
struct Spec {
    count: (i32, i32),
    height: (i32, i32),
    subcount: i32,
    offset: i32,
    scan: i32,
    output: NativeId,
}
#[derive(Clone)]
pub struct IceDecor {
    specs: Vec<Spec>,
    masks: BTreeMap<String, u64>,
    solid: BTreeMap<NativeId,bool>,
    snow_support: BTreeMap<NativeId,bool>,
    crystal_support: BTreeMap<NativeId,bool>,
}
fn int(v: &Value) -> Result<i32, String> {
    v.as_i64()
        .and_then(|x| i32::try_from(x).ok())
        .ok_or("Ice decor int".into())
}
fn json(r: &mut crate::assets::Reference, n: &str) -> Result<Value, String> {
    serde_json::from_slice(&r.read(n)?).map_err(|e| e.to_string())
}
fn between(r: &mut impl OreRandom, l: i32, h: i32) -> i32 {
    if l >= h {
        l
    } else {
        l + r.next_int((h - l + 1) as u32) as i32
    }
}
fn triangle(r: &mut impl OreRandom, n: i32) -> i32 {
    r.next_int((n + 1) as u32) as i32 - r.next_int((n + 1) as u32) as i32
}
fn profile_path() -> Result<std::path::PathBuf, String> {
    #[cfg(test)] if let Ok(d)=std::env::var("XYO_JUNGLE_COCOA_PROFILE_REFERENCE").or_else(|_|std::env::var("XYO_ACACIA_PROFILE_REFERENCE")).or_else(|_|std::env::var("XYO_DRY_VEGETATION_PROFILE_REFERENCE")).or_else(|_|std::env::var("XYO_CRACKING_ICE_REFERENCE")).or_else(|_|std::env::var("XYO_CACTUS_REFERENCE").or_else(|_|std::env::var("XYO_SUGAR_CANE_REFERENCE"))).or_else(|_|std::env::var("XYO_DRIPLEAF_POWER_REFERENCE")).or_else(|_|std::env::var("XYO_BIG_DRIPLEAF_REFERENCE")).or_else(|_|std::env::var("XYO_HANGING_ROOTS_REFERENCE")).or_else(|_|std::env::var("XYO_AZALEA_LEAF_REFERENCE")).or_else(|_|std::env::var("XYO_SPORE_BLOSSOM_REFERENCE")).or_else(|_|std::env::var("XYO_CAVE_VINES_REFERENCE")).or_else(|_|std::env::var("XYO_PALE_MOSS_CARPET_REFERENCE")).or_else(|_|std::env::var("XYO_MOSS_VEGETATION_REFERENCE")).or_else(|_|std::env::var("XYO_MOSS_BLOCK_REFERENCE")).or_else(|_|std::env::var("XYO_SINGLE_FLOWER_REFERENCE")).or_else(|_|std::env::var("XYO_FOREST_FLOWER_REFERENCE")).or_else(|_|std::env::var("XYO_SPRUCE_PINE_REFERENCE")).or_else(|_|std::env::var("XYO_BIRCH_REFERENCE")).or_else(|_|std::env::var("XYO_SAPLING_GROWTH_REFERENCE")).or_else(|_|std::env::var("XYO_HIVE_REFERENCE")).or_else(|_|std::env::var("XYO_FALLEN_OAK_REFERENCE")).or_else(|_|std::env::var("XYO_FERN_REFERENCE")).or_else(|_|std::env::var("XYO_TALL_GRASS_REFERENCE")){return Ok(std::path::PathBuf::from(d).join("source-ice-decor-shapes.tsv"))}
    #[cfg(test)] if let Ok(d)=std::env::var("XYO_FREEZE_SURFACE_REFERENCE"){return Ok(std::path::PathBuf::from(d).join("source-ice-decor-shapes.tsv"))}
    #[cfg(test)]if let Ok(d)=std::env::var("XYO_POINTED_REFERENCE"){return Ok(std::path::PathBuf::from(d).join("source-ice-decor-shapes.tsv"))}
    #[cfg(test)]
    if let Ok(p) = std::env::var("XYO_ICE_DECOR_REFERENCE") {
        return Ok(std::path::PathBuf::from(p).join("source-ice-decor-shapes.tsv"));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(exe
        .parent()
        .ok_or("Executable path")?
        .join("source-data/ice-decor-2641/source-ice-decor-shapes.tsv"))
}
impl IceDecor {
    pub fn load(
        r: &mut crate::assets::Reference,
        biomes: impl IntoIterator<Item = String>,
    ) -> Result<Self, String> {
        let mut specs = Vec::new();
        for (i, name) in NAMES.iter().enumerate() {
            let p = json(
                r,
                &format!("data/minecraft/worldgen/placed_feature/{name}.json"),
            )?;
            let a = p["placement"]
                .as_array()
                .filter(|v| v.len() == 8)
                .ok_or("Ice decor placement length")?;
            let types = [
                "count",
                "in_square",
                "height_range",
                "count",
                "offset",
                "environment_scan",
                "offset",
                "biome",
            ];
            if a.iter()
                .zip(types)
                .any(|(v, t)| v["type"] != format!("minecraft:{t}"))
            {
                return Err("Original ice decor placement changed".into());
            }
            let ft = p["feature"]
                .as_str()
                .and_then(|s| s.strip_prefix("minecraft:"))
                .ok_or("Ice decor feature name")?;
            let f = json(r, &format!("data/minecraft/worldgen/feature/{ft}.json"))?;
            if f["type"] != "minecraft:simple_block" || f.get("schedule_tick").is_some() {
                return Err("Unexpected source simple block".into());
            }
            let output = if i == 0 {
                if f["to_place"]["id"] != "minecraft:snow"
                    || f["to_place"]["properties"]["layers"] != "1"
                {
                    return Err("Snow state changed".into());
                }
                SNOW_START
            } else {
                if f["to_place"]["id"] != "minecraft:ice_crystal"
                    || f["to_place"]["properties"]["facing"] != "up"
                    || f["to_place"]["properties"]["waterlogged"] != "false"
                {
                    return Err("Ice crystal state changed".into());
                }
                crystal_id(4, false)
            };
            let count = &a[0]["count"];
            let y = &a[2]["height"];
            let off = &a[4];
            let scan = &a[5];
            if count["type"] != "minecraft:uniform"
                || y["type"] != "minecraft:uniform"
                || scan["direction_of_search"] != "down"
                || scan["allowed_search_condition"]["type"] != "minecraft:matching_block_tag"
                || scan["allowed_search_condition"]["tag"] != "minecraft:air"
            {
                return Err("Source ice decor modifiers changed".into());
            }
            let radius = int(&off["x"]["max"])?;
            for (k, n) in [("x", radius), ("y", 0), ("z", radius)] {
                if off[k]["type"] != "minecraft:trapezoid"
                    || int(&off[k]["min"])? != -n
                    || int(&off[k]["max"])? != n
                    || int(&off[k]["plateau"])? != 0
                {
                    return Err("Ice decor offset config".into());
                }
            }
            if (int(&a[6]["x"])?, int(&a[6]["y"])?, int(&a[6]["z"])?) != (0, 1, 0) {
                return Err("Ice decor vertical offset changed".into());
            }
            if (i == 0 && scan["target_condition"]["type"] != "minecraft:solid")
                || (i == 1
                    && (scan["target_condition"]["type"] != "minecraft:matching_blocks"
                        || scan["target_condition"]["blocks"] != "minecraft:packed_ice"))
            {
                return Err("Ice decor scan target changed".into());
            }
            specs.push(Spec {
                count: (int(&count["min_inclusive"])?, int(&count["max_inclusive"])?),
                height: (
                    -64 + int(&y["min_inclusive"]["above_bottom"])?,
                    int(&y["max_inclusive"]["absolute"])?,
                ),
                subcount: int(&a[3]["count"])?,
                offset: radius,
                scan: int(&scan["max_steps"])?,
                output,
            });
        }
        let mut masks = BTreeMap::new();
        for n in biomes {
            let n = n.trim_start_matches("minecraft:");
            let b = json(r, &format!("data/minecraft/worldgen/biome/{n}.json"))?;
            let fs = b["features"][7].as_array().ok_or("Source stage7 biome")?;
            let mut mask = 0;
            for (i, v) in NAMES.iter().enumerate() {
                if fs.iter().any(|x| x == &format!("minecraft:{v}")) {
                    mask |= 1u64 << (58 + i)
                }
            }
            masks.insert(n.to_string(), mask);
        }
        let data = std::fs::read(profile_path()?).map_err(|e| e.to_string())?;
        if format!("{:x}", Sha256::digest(&data))
            != "020b0bd2978b952eeecb3e6cb4d0f256c0b5a1f33220eee28404749859e4e524"
        {
            return Err("Ice decor support source hash mismatch".into());
        }
        let mut all = BTreeMap::new();
        for l in std::str::from_utf8(&data)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let v = l.split('\t').collect::<Vec<_>>();
            if v.len() != 8 {
                return Err("Ice decor source profile row".into());
            };
            let value = [
                v[1].parse::<bool>().map_err(|e| e.to_string())?,
                v[2].parse::<bool>().map_err(|e| e.to_string())?,
                v[3].parse::<bool>().map_err(|e| e.to_string())?,
            ];
            if all.insert(v[0], value).is_some() {
                return Err("Duplicate ice decor profile".into());
            }
        }
        if all.len() != 1109 {
            return Err("Missing source ice decor profiles".into());
        }
        let mut solid = BTreeMap::new();
        let mut snow_support = BTreeMap::new();
        let mut crystal_support = BTreeMap::new();
        for b in crate::world::playable_block_ids() {
            let state = crate::palette::game_state(b);
            let key = crate::registry::key(&state.name, &state.properties);
            let row = all
                .get(key.as_str())
                .ok_or(format!("Missing source decoration support {key}"))?;
            solid.insert(b,row[0]);
            snow_support.insert(b,row[1]);
            crystal_support.insert(b,row[2]);
        }
        Ok(Self {
            specs,
            masks,
            solid,
            snow_support,
            crystal_support,
        })
    }
    pub fn mask(&self, n: &str) -> Option<u64> {
        self.masks.get(n.trim_start_matches("minecraft:")).copied()
    }
    pub fn place(
        &self,
        i: usize,
        k: (i32, i32),
        r: &mut impl OreRandom,
        base: impl Fn(Pos) -> NativeId,
        mut biome: impl FnMut(Pos) -> bool,
        writes: &mut BTreeMap<Pos, NativeId>,
    ) -> bool {
        let spec = &self.specs[i];
        let mut placed = false;
        let read = |p, w: &BTreeMap<Pos, NativeId>| w.get(&p).copied().unwrap_or_else(|| base(p));
        let target = |b: NativeId| {
            if i == 0 {
                *self.solid.get(&b).expect("Verified solid state profile")
            } else {
                b == PACKED_ICE
            }
        };
        let support = |b: NativeId| {
            if i == 0 {
                *self.snow_support.get(&b).expect("Verified snow support state profile")
            } else {
                *self.crystal_support.get(&b).expect("Verified crystal support state profile")
            }
        };
        let count = between(r, spec.count.0, spec.count.1);
        for _ in 0..count {
            let x = k.0 * 16 + r.next_int(16) as i32;
            let z = k.1 * 16 + r.next_int(16) as i32;
            let y = between(r, spec.height.0, spec.height.1);
            for _ in 0..spec.subcount {
                // Exact OffsetPlacement calls provider X,Y,Z in order, trapezoid(0,0,0) still samples.
                let (xx, yy, zz) = (
                    x + triangle(r, spec.offset),
                    y + triangle(r, 0),
                    z + triangle(r, spec.offset),
                );
                let mut p = (xx, yy, zz);
                if read(p, writes) != AIR {
                    continue;
                }
                for _ in 0..spec.scan {
                    if target(read(p, writes)) {
                        break;
                    }
                    p.1 -= 1;
                    if !(-64..320).contains(&p.1) || read(p, writes) != AIR {
                        break;
                    }
                }
                if !(-64..320).contains(&p.1) || !target(read(p, writes)) {
                    continue;
                }
                p.1 += 1;
                if !(-64..320).contains(&p.1)
                    || !biome(p)
                    || !support(read((p.0, p.1 - 1, p.2), writes))
                {
                    continue;
                }
                if (p.0.div_euclid(16) - k.0).abs() > 1 || (p.2.div_euclid(16) - k.1).abs() > 1 {
                    continue;
                }
                writes.insert(p, spec.output);
                placed = true;
            }
        }
        placed
    }
}

#[test]
fn source_ice_decor_shapes_when_supplied() {
    let Ok(d) = std::env::var("XYO_ICE_DECOR_REFERENCE") else {
        return;
    };
    let d = std::path::PathBuf::from(d);
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let pos = (0, 1, 0);
    let data = std::fs::read_to_string(d.join("source-ice-decor-shapes.tsv")).unwrap();
    let expected = |s: &str| {
        s.split(';')
            .filter(|x| !x.is_empty())
            .map(|part| {
                let v = part
                    .split(',')
                    .map(|x| x.parse::<f32>().unwrap())
                    .collect::<Vec<_>>();
                assert_eq!(v.len(), 6);
                ([v[0], v[1], v[2]], [v[3], v[4], v[5]])
            })
            .collect::<Vec<_>>()
    };
    let mut n = 0;
    for b in SNOW_START..=CRYSTAL_END {
        let state = crate::palette::game_state(b);
        let key = crate::registry::key(&state.name, &state.properties);
        let line = data
            .lines()
            .find(|l| l.starts_with(&format!("{key}\t")))
            .unwrap();
        let v = line.split('\t').collect::<Vec<_>>();
        assert!(w.set(pos, b));
        assert_eq!(
            w.boxes(pos).into_iter().flatten().collect::<Vec<_>>(),
            expected(v[4]),
            "{key} outline"
        );
        assert_eq!(
            w.collision_boxes(pos)
                .into_iter()
                .flatten()
                .collect::<Vec<_>>(),
            expected(v[5]),
            "{key} collision"
        );
        n += 1;
    }
    assert_eq!(n, 20);
    println!("source_ice_decor_shape_states=20 outline_and_collision_exact=true");
}

#[test]
fn source_ice_decor_existing_tools_when_supplied() {
    let Ok(d) = std::env::var("XYO_ICE_DECOR_REFERENCE") else {
        return;
    };
    let d = std::path::PathBuf::from(d);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut reference = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut reference);
    let text = std::fs::read_to_string(d.join("source-ice-mining.tsv")).unwrap();
    let mut rows = text.lines();
    let mut n = 0;
    let mut hard_count = 0;
    while let Some(l) = rows.next() {
        let v = l.split_whitespace().collect::<Vec<_>>();
        match v[0] {
            "H" => {
                let b = v[1].parse::<NativeId>().unwrap();
                let name = &crate::palette::game_state(b).name;
                assert_eq!(
                    crate::mining::hardness(name),
                    Some((v[2].parse::<f32>().unwrap(), !v[3].parse::<bool>().unwrap()))
                );
                hard_count += 1;
            }
            "T" => {
                let b = v[1].parse::<NativeId>().unwrap();
                let j = v[2].parse::<usize>().unwrap();
                let speed = v[3].parse::<f32>().unwrap();
                let ok = v[5].parse::<bool>().unwrap();
                let count = v[6].parse::<usize>().unwrap();
                let mut expected = Vec::new();
                for _ in 0..count {
                    let d = rows.next().unwrap().split_whitespace().collect::<Vec<_>>();
                    if d[1] == "ice_crystal" {
                        expected.push(ItemStack::new(ICE_CRYSTAL_ITEM, d[2].parse().unwrap()));
                    }
                }
                let tool = match j {
                    0 => AIR,
                    1 => WOODEN_PICKAXE,
                    2 => STONE_PICKAXE,
                    3 => IRON_PICKAXE,
                    7 => WOODEN_HOE,
                    _ => continue,
                };
                let name = &crate::palette::game_state(b).name;
                if tool != AIR {
                    assert_eq!(
                        crate::tool::profile_for(tool, name),
                        Some((speed, ok)),
                        "{l}"
                    );
                }
                let actual = if tool == AIR {
                    loot.drops(b)
                } else {
                    loot.tool_drops_for(b, tool)
                }
                .unwrap();
                assert_eq!(actual, expected.as_slice(), "{l}");
                n += 1;
            }
            "I" => {}
            _ => panic!("Unknown source ice mining row {l}"),
        }
    }
    assert_eq!((hard_count, n), (20, 100));
    let flat = crate::flat::load(&mut reference).unwrap();
    println!("{}", crate::flat::verify(&d, &flat).unwrap());
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let mut p = w.spawn();
    p.x = 0.5;
    p.y = 1.;
    p.z = 3.5;
    p.yaw = 0.;
    p.pitch = 0.;
    p.motion_position = None;
    p.selected = 0;
    for i in 0..37 {
        p.set_inventory_stack(i, ItemStack::EMPTY);
    }
    for (b, tool, drop, after) in [
        (SNOW_START + 7, AIR, false, AIR),
        (crystal_id(4, false), AIR, true, AIR),
        (crystal_id(4, true), IRON_PICKAXE, true, WATER_START),
    ] {
        let at = (0, 2, 0);
        assert!(w.set(at, b));
        p.pitch = if crystal_state(b).is_some() { -8. } else { 0. };
        p.set_inventory_stack(27, ItemStack::new(tool, 1));
        let before = w.drops.len();
        let mut c = crate::mining::Controller::default();
        for _ in 0..1000 {
            if c.tick(&mut w, &mut p, true, &loot) {
                break;
            }
        }
        assert_eq!(w.get(0, 2, 0), after);
        assert_eq!(w.drops.len(), before + usize::from(drop));
        if drop {
            assert_eq!(
                w.drops.last().unwrap().stack,
                ItemStack::new(ICE_CRYSTAL_ITEM, 1)
            );
        }
    }
    println!(
        "source_ice_existing_tool_cases={n} hardness_states={hard_count} actual_controller_cases=3 wet_crystal_preserves_water=true"
    );
}

use crate::world::NativeId;








