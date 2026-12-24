// Direct source blockstate placement/support for snow and ice crystal.
use crate::{registry, world::*};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, sync::OnceLock};
#[derive(Clone, Copy, Debug)]
struct Support {
    replace: bool,
    face: [bool; 6],
    snow: bool,
}
static PROFILE: OnceLock<Result<BTreeMap<String, Support>, String>> = OnceLock::new();
fn paths() -> Result<(std::path::PathBuf, std::path::PathBuf), String> {
    #[cfg(test)]
    if let Ok(d) = std::env::var("XYO_FALLEN_OAK_REFERENCE")
        .or_else(|_| std::env::var("XYO_FERN_REFERENCE"))
        .or_else(|_| std::env::var("XYO_TALL_GRASS_REFERENCE"))
        .or_else(|_| std::env::var("XYO_FREEZE_SURFACE_REFERENCE"))
    {
        let d = std::path::PathBuf::from(d);
        return Ok((
            d.join("source-placement-support.tsv"),
            d.join("source-ice-decor-shapes.tsv"),
        ));
    }
    #[cfg(test)]
    if let Ok(d) = std::env::var("XYO_POINTED_REFERENCE") {
        let d = std::path::PathBuf::from(d);
        return Ok((
            d.join("source-placement-support.tsv"),
            d.join("source-ice-decor-shapes.tsv"),
        ));
    }
    #[cfg(test)]
    if let Ok(d) = std::env::var("XYO_ICE_MINING_REFERENCE") {
        let d = std::path::PathBuf::from(d);
        return Ok((
            d.join("source-placement-support.tsv"),
            d.with_file_name("milestone-134dev-ice-decoration-reference")
                .join("source-ice-decor-shapes.tsv"),
        ));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let d = exe
        .parent()
        .ok_or("Executable profile path")?
        .join("source-data/ice-decor-2641");
    Ok((
        d.join("source-placement-support.tsv"),
        d.join("source-ice-decor-shapes.tsv"),
    ))
}
fn load() -> Result<BTreeMap<String, Support>, String> {
    let (a, b) = paths()?;
    let a = std::fs::read(a).map_err(|e| e.to_string())?;
    let b = std::fs::read(b).map_err(|e| e.to_string())?;
    if format!("{:x}", Sha256::digest(&a))
        != "1cbc86cc847daa619c71b8b7c8285d639ff4137202bdcf856059a4f415eff50a"
        || format!("{:x}", Sha256::digest(&b))
            != "ec5ea80b3b52e1798f82c9b49db14a6d823874785165baac8db475533c9f441c"
    {
        return Err("Ice placement profile hash mismatch".into());
    }
    let mut snow = BTreeMap::new();
    for l in std::str::from_utf8(&b).map_err(|e| e.to_string())?.lines() {
        let f = l.split('\t').collect::<Vec<_>>();
        snow.insert(f[0], f[2] == "true");
    }
    let mut out = BTreeMap::new();
    for l in std::str::from_utf8(&a).map_err(|e| e.to_string())?.lines() {
        let f = l.split('\t').collect::<Vec<_>>();
        if f.len() != 8 {
            return Err("Source placement profile row".into());
        }
        let face = std::array::from_fn(|i| f[2 + i] == "true");
        let support = Support {
            replace: f[1] == "true",
            face,
            snow: *snow.get(f[0]).ok_or("Missing source snow support")?,
        };
        if out.insert(f[0].to_string(), support).is_some() {
            return Err("Duplicate placement profile".into());
        }
    }
    if out.len() != 510 {
        return Err("Incomplete placement profile".into());
    }
    Ok(out)
}
fn support(w: &World, p: Pos) -> Option<Support> {
    let b = w.get(p.0, p.1, p.2);
    let state = crate::palette::effective_state(w, p, b);
    let key = registry::key(&state.name, &state.properties);
    PROFILE.get_or_init(load).as_ref().ok()?.get(&key).copied()
}
pub fn sturdy_face(w: &World, p: Pos, f: usize) -> bool {
    support(w, p).is_some_and(|v| v.face[f])
}
pub const DIRS: [Pos; 6] = [
    (0, 0, -1),
    (1, 0, 0),
    (0, 0, 1),
    (-1, 0, 0),
    (0, 1, 0),
    (0, -1, 0),
];
fn add(a: Pos, b: Pos) -> Pos {
    (a.0 + b.0, a.1 + b.1, a.2 + b.2)
}
fn sub(a: Pos, b: Pos) -> Pos {
    (a.0 - b.0, a.1 - b.1, a.2 - b.2)
}
pub(crate) fn replaceable(w: &World, p: Pos, held: NativeId, face: Pos, clicked: bool) -> bool {
    let b = w.get(p.0, p.1, p.2);
    if let Some(n) = snow_layer(b) {
        if held == SNOW_START && n < 8 {
            return !clicked || face.1 == 1;
        }
        return n == 1;
    }
    support(w, p).is_some_and(|v| v.replace)
}
pub fn survive(w: &World, p: Pos, b: NativeId) -> bool {
    if snow_layer(b).is_some() {
        return support(w, (p.0, p.1 - 1, p.2)).is_some_and(|v| v.snow);
    }
    if let Some((f, _)) = crystal_state(b) {
        return support(w, sub(p, DIRS[f])).is_some_and(|v| v.face[f]);
    }
    true
}
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    pub p: Pos,
    pub replacing: bool,
    pub can_place: bool,
    pub block: Option<NativeId>,
}
pub fn placement(w: &World, clicked: Pos, face: Pos, held: NativeId) -> Placement {
    let replacing = replaceable(w, clicked, held, face, true);
    let p = if replacing {
        clicked
    } else {
        add(clicked, face)
    };
    let can_place = replacing || replaceable(w, p, held, face, false);
    let mut result = Placement {
        p,
        replacing,
        can_place,
        block: None,
    };
    if !can_place {
        return result;
    }
    let before = w.get(p.0, p.1, p.2);
    let b = if held == SNOW_START {
        SNOW_START + snow_layer(before).unwrap_or(0).min(7) as NativeId
    } else if held == ICE_CRYSTAL_ITEM {
        let Some(f) = DIRS.iter().position(|&d| d == face) else {
            return result;
        };
        crystal_id(
            f,
            fluid_state(before).is_some_and(|(k, l)| k == crate::fluid::FluidKind::Water && l == 0),
        )
    } else {
        held
    };
    if survive(w, p, b) {
        result.block = Some(b)
    }
    result
}

#[test]
fn source_ice_placement_when_supplied() {
    let Ok(d) = std::env::var("XYO_ICE_MINING_REFERENCE") else {
        return;
    };
    let d = std::path::PathBuf::from(d);
    let data = std::fs::read_to_string(d.join("source-ice-placement.tsv")).unwrap();
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let at = (0, 101, 0);
    let mut n = 0;
    for l in data.lines() {
        let v = l.split_whitespace().collect::<Vec<_>>();
        assert_eq!(v.len(), 9);
        let i = v[1].parse::<NativeId>().unwrap();
        let f = CRYSTAL_FACING.iter().position(|&x| x == v[2]).unwrap();
        let face = DIRS[f];
        for x in -2..=2 {
            for y in -2..=2 {
                for z in -2..=2 {
                    w.set(add(at, (x, y, z)), AIR);
                }
            }
        }
        let below = (0, 100, 0);
        let mut held = SNOW_START;
        match v[0] {
            "snow_clicked" | "stone_clicked_snow" => {
                w.set(below, STONE);
                if face.1 == 0 {
                    w.set(add(below, face), STONE);
                }
                w.set(at, SNOW_START + i - 1);
                if v[0] == "stone_clicked_snow" {
                    held = STONE;
                }
            }
            "snow_adjacent" => {
                w.set(at, STONE);
                let q = add(at, face);
                w.set((q.0, q.1 - 1, q.2), STONE);
                w.set(q, SNOW_START + i - 1);
            }
            "crystal" => {
                held = ICE_CRYSTAL_ITEM;
                w.set(at, STONE);
                let b = match i {
                    0 => AIR,
                    1 => WATER_START,
                    2 => WATER_START + 3,
                    3 => LAVA_START,
                    4 => STONE,
                    _ => panic!("Unknown source fluid"),
                };
                w.set(add(at, face), b);
            }
            _ => panic!("Unknown source placement group"),
        }
        let actual = placement(&w, at, face, held);
        assert_eq!(actual.replacing, v[3] == "true", "{l}");
        assert_eq!(
            sub(actual.p, at),
            (
                v[4].parse().unwrap(),
                v[5].parse().unwrap(),
                v[6].parse().unwrap()
            ),
            "{l}"
        );
        assert_eq!(actual.can_place, v[7] == "true", "{l}");
        let expected = v[8];
        let state = actual
            .block
            .map(|b| {
                let s = crate::palette::game_state(b);
                registry::key(&s.name, &s.properties)
            })
            .unwrap_or("none".into());
        assert_eq!(state, expected, "{l}");
        n += 1;
    }
    assert_eq!(n, 166);
    println!("source_ice_placement_cases={n} exact_context_and_state=true");
}

#[test]
fn source_ice_shovel_mining_when_supplied() {
    use crate::world::*;
    let Ok(d) = std::env::var("XYO_ICE_MINING_REFERENCE") else {
        return;
    };
    let d = std::path::PathBuf::from(d);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut reference = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut reference);
    let txt = std::fs::read_to_string(d.join("source-ice-mining.tsv")).unwrap();
    let tools = [
        AIR,
        WOODEN_PICKAXE,
        STONE_PICKAXE,
        IRON_PICKAXE,
        WOODEN_SHOVEL,
        STONE_SHOVEL,
        IRON_SHOVEL,
        WOODEN_HOE,
        GOLDEN_SHOVEL,
        DIAMOND_SHOVEL,
        NETHERITE_SHOVEL,
    ];
    let item = |s: &str| match s {
        "snow" => SNOW_START,
        "snowball" => SNOWBALL,
        "ice_crystal" => ICE_CRYSTAL_ITEM,
        "wooden_shovel" => WOODEN_SHOVEL,
        "stone_shovel" => STONE_SHOVEL,
        "iron_shovel" => IRON_SHOVEL,
        "golden_shovel" => GOLDEN_SHOVEL,
        "diamond_shovel" => DIAMOND_SHOVEL,
        "netherite_shovel" => NETHERITE_SHOVEL,
        _ => panic!("Unexpected item {s}"),
    };
    let mut rows = txt.lines();
    let mut n = 0;
    let mut i = 0;
    while let Some(l) = rows.next() {
        let v = l.split_whitespace().collect::<Vec<_>>();
        match v[0] {
            "H" => {}
            "T" => {
                let b = v[1].parse::<NativeId>().unwrap();
                let t = tools[v[2].parse::<usize>().unwrap()];
                let expected = (v[3].parse::<f32>().unwrap(), v[5] == "true");
                let c = v[6].parse::<usize>().unwrap();
                let mut drops = Vec::new();
                for _ in 0..c {
                    let f = rows.next().unwrap().split_whitespace().collect::<Vec<_>>();
                    drops.push(ItemStack::new(item(f[1]), f[2].parse().unwrap()));
                }
                if t != AIR {
                    assert_eq!(
                        crate::tool::profile_for(t, &crate::palette::game_state(b).name),
                        Some(expected),
                        "{l}"
                    )
                }
                let actual = if t == AIR {
                    loot.drops(b)
                } else {
                    loot.tool_drops_for(b, t)
                };
                assert_eq!(actual.unwrap(), drops.as_slice(), "{l}");
                n += 1;
            }
            "I" => {
                let t = item(v[1]);
                assert_eq!(max_stack(t), v[2].parse::<u8>().unwrap(), "{l}");
                assert_eq!(max_damage(t), v[3].parse::<u16>().unwrap(), "{l}");
                i += 1;
            }
            _ => panic!("Unexpected {l}"),
        }
    }
    assert_eq!((n, i), (220, 9));
    let mut bars = 0;
    for l in std::fs::read_to_string(d.join("source-shovel-bars.tsv"))
        .unwrap()
        .lines()
    {
        let f = l.split_whitespace().collect::<Vec<_>>();
        let t = f[0].parse::<NativeId>().unwrap();
        let damage = f[2].parse::<u16>().unwrap();
        assert_eq!(max_damage(t), f[1].parse::<u16>().unwrap());
        assert_eq!(
            crate::tool::bar_for(t, damage),
            (f[3] == "true", f[4].parse().unwrap(), f[5].parse().unwrap()),
            "{l}"
        );
        bars += 1;
    }
    assert_eq!(bars, 4064);
    let mut profiles = 0;
    for l in std::fs::read_to_string(d.join("source-shovel-profiles.tsv"))
        .unwrap()
        .lines()
    {
        let f = l.split_whitespace().collect::<Vec<_>>();
        let Some((_, correct)) = crate::mining::hardness(f[0]) else {
            continue;
        };
        for t in 0..6 {
            assert_eq!(
                crate::tool::profile_for(WOODEN_SHOVEL + t, f[0]),
                Some((
                    f[1 + 2 * t as usize].parse().unwrap(),
                    correct || f[2 + 2 * t as usize] == "true"
                )),
                "{l}"
            );
            profiles += 1
        }
    }
    let flat = crate::flat::load(&mut reference).unwrap();
    println!("{}", crate::flat::verify(&d, &flat).unwrap());
    println!("source_ice_shovel_cases={n} items={i} bars={bars} known_name_profiles={profiles}");
}
#[test]
fn source_ice_actual_shovel_placement_when_supplied() {
    use crate::world::*;
    let Ok(d) = std::env::var("XYO_ICE_MINING_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut reference = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut reference);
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
    p.y = 2.;
    p.z = 3.5;
    p.yaw = 0.;
    p.pitch = -40.;
    p.motion_position = None;
    p.selected = 0;
    for i in 0..37 {
        p.set_inventory_stack(i, ItemStack::EMPTY)
    }
    w.set((0, 0, 0), STONE);
    let aim = |p: &mut Player, q: [f32; 3]| {
        let e = p.eye();
        let v = [q[0] - e[0], q[1] - e[1], q[2] - e[2]];
        p.yaw = v[0].atan2(-v[2]).to_degrees();
        p.pitch = v[1].atan2((v[0] * v[0] + v[2] * v[2]).sqrt()).to_degrees();
    };
    p.set_inventory_stack(27, ItemStack::new(SNOW_START, 8));
    for n in 0..8 {
        aim(&mut p, [0.5, 1. + n as f32 / 8. - 0.001, 0.5]);
        assert!(w.interact_item(&mut p, true), "snow layer {n}");
        assert_eq!(w.get(0, 1, 0), SNOW_START + n);
        assert_eq!(p.hotbar_counts[0], (7 - n) as u8);
    }
    w.set((2, 0, 0), STONE);
    p.set_inventory_stack(27, ItemStack::new(ICE_CRYSTAL_ITEM, 2));
    aim(&mut p, [2.5, 0.999, 0.5]);
    assert!(w.interact_item(&mut p, true));
    assert_eq!(w.get(2, 1, 0), crystal_id(4, false));
    assert_eq!(p.hotbar_counts[0], 1);
    p.set_inventory_stack(27, ItemStack::new(IRON_SHOVEL, 1));
    aim(&mut p, [0.5, 1.5, 0.5]);
    let mut c = crate::mining::Controller::default();
    for _ in 0..200 {
        if c.tick(&mut w, &mut p, true, &loot) {
            break;
        }
    }
    assert_eq!(w.get(0, 1, 0), AIR);
    assert_eq!(p.inventory_stack(27).damage, 1);
    assert_eq!(w.drops.last().unwrap().stack, ItemStack::new(SNOWBALL, 8));
    let path = std::path::PathBuf::from(d).join("native-ice-shovel-placement-test.xyo");
    w.save(&path, &p).unwrap();
    let (w2, p2) = World::restore(&path).unwrap();
    assert_eq!(w2.get(2, 1, 0), crystal_id(4, false));
    assert_eq!(p2.inventory_stack(27).damage, 1);
    assert!(
        w2.drops
            .iter()
            .any(|d| d.stack == ItemStack::new(SNOWBALL, 8))
    );
    println!(
        "source_ice_native_actual_layers=8 native_crystal_placement=true shovel_durability=true saved_item_drops=true"
    );
}
pub fn update_neighbor(w: &World, p: Pos, b: NativeId, changed: Pos) -> Option<NativeId> {
    // Minecraft SnowLayerBlock.updateShape checks canSurvive on ANY neighbor update.
    if snow_layer(b).is_some() {
        let s = support(w, (p.0, p.1 - 1, p.2))?;
        return (!s.snow).then_some(AIR);
    }
    // AbstractCrystalClusterBlock.updateShape checks support only opposite FACING.
    if let Some((f, wet)) = crystal_state(b) {
        let base = sub(p, DIRS[f]);
        if changed != base {
            return None;
        }
        let s = support(w, base)?;
        return (!s.face[f]).then_some(if wet { WATER_START } else { AIR });
    }
    None
}
#[test]
fn source_ice_neighbor_when_supplied() {
    use crate::world::*;
    let Ok(d) = std::env::var("XYO_ICE_NEIGHBOR_REFERENCE") else {
        return;
    };
    let txt = std::fs::read_to_string(std::path::PathBuf::from(d).join("source-ice-neighbor.tsv"))
        .unwrap();
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let p = (0, 101, 0);
    let mut n = 0;
    let mut deferred = 0;
    let native = |k: &str| -> Option<NativeId> {
        (0..=MAX_STATE).find(|&b| {
            let s = crate::palette::game_state(b);
            registry::key(&s.name, &s.properties) == k
        })
    };
    for l in txt.lines() {
        let f = l.split('\t').collect::<Vec<_>>();
        assert_eq!(f.len(), 7);
        let Some(changed) = native(f[3]) else {
            assert_eq!(f[3], "minecraft:ice");
            deferred += 1;
            continue;
        };
        let b = native(f[0]).unwrap();
        let face = DIRS[CRYSTAL_FACING.iter().position(|&x| x == f[1]).unwrap()];
        let base = sub(p, face);
        let q = if f[2] == "true" { base } else { add(p, face) };
        for x in -2..=2 {
            for y in -2..=2 {
                for z in -2..=2 {
                    w.set(add(p, (x, y, z)), AIR);
                }
            }
        }
        w.set(base, STONE);
        w.set(p, b);
        if q != base {
            w.set(q, STONE);
        }
        let before = w.drops.len();
        w.set(q, changed);
        let actual = w.get(p.0, p.1, p.2);
        assert_eq!(actual, native(f[4]).unwrap(), "{l}");
        assert_eq!(
            w.drops.len() - before,
            f[5].parse::<usize>().unwrap(),
            "{l}"
        );
        assert_eq!(f[6], "{}");
        n += 1;
    }
    assert_eq!((n, deferred), (120, 40));
    println!(
        "source_ice_neighbor_actual_cases={n} unsupported_ice={deferred} wet_restore_source_water=true"
    );
}

use crate::world::NativeId;
#[test]
fn source_ice_neighbor_cross_chunk_light_when_supplied() {
    let Ok(d) = std::env::var("XYO_ICE_NEIGHBOR_REFERENCE") else {
        return;
    };
    let Ok(profiles) = std::env::var("XYO_RUNTIME_LIGHT_PROFILES") else {
        return;
    };
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    w.load_chunk((0, 1));
    w.load_chunk((1, 1));
    let mut saved = Vec::new();
    let mut n = 0;
    for (f, face) in DIRS.iter().copied().enumerate() {
        for wet in [false, true] {
            let support = (
                if f == 3 { 16 } else { 15 },
                5 + f as i32 * 3,
                if wet { 10 } else { 4 },
            );
            let target = add(support, face);
            assert!(w.set(support, STONE));
            if wet {
                assert!(w.set(target, WATER_START));
            }
            let placed = placement(&w, support, face, ICE_CRYSTAL_ITEM);
            assert_eq!(placed.p, target);
            assert_eq!(placed.block, Some(crystal_id(f, wet)));
            assert!(w.set(target, placed.block.unwrap()));
            assert!(w.set(support, AIR));
            assert_eq!(
                w.get(target.0, target.1, target.2),
                if wet { WATER_START } else { AIR }
            );
            assert!(!w.set(support, AIR));
            assert!(w.drops.is_empty());
            saved.push((target, if wet { WATER_START } else { AIR }));
            n += 1;
        }
    }
    for face in DIRS {
        assert!(
            placement(&w, (40, 20, 40), face, ICE_CRYSTAL_ITEM)
                .block
                .is_none()
        );
    }
    // Actual source emission profile 4 and incremental propagation across chunk x=15/16.
    let support = (15, 2, 0);
    let crystal = (16, 2, 0);
    w.set(support, STONE);
    assert!(w.set(crystal, crystal_id(1, false)));
    let dir = std::path::PathBuf::from(profiles);
    let mut lights =
        crate::lightblocks::ProofLighting::build(&w, &dir, [[0; 3]; 256], Some(&dir), (0, 0))
            .unwrap();
    assert_eq!(lights.levels(crystal).0, 4);
    assert_eq!(lights.levels((17, 2, 0)).0, 3);
    assert!(w.set(support, AIR));
    lights.update(&w, true).unwrap();
    assert_eq!(lights.levels(crystal).0, 0);
    assert_eq!(lights.levels((17, 2, 0)).0, 0);
    assert!(w.drops.is_empty());
    let path = std::path::PathBuf::from(d).join("native-cross-chunk-ice-support-isolated.xyo");
    w.save(&path, &w.spawn()).unwrap();
    let (w2, _) = World::restore(&path).unwrap();
    for (p, b) in saved {
        assert_eq!(w2.get(p.0, p.1, p.2), b)
    }
    assert_eq!(w2.get(crystal.0, crystal.1, crystal.2), AIR);
    assert!(w2.drops.is_empty());
    println!(
        "source_ice_support_faces=12 rejected=6 cross_chunk=true source_emission_4_native_light_reset=true no_drop_duplicate=true save_reopen=true"
    );
}
