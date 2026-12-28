//! Native original ice state. Source profile fixes support/face culling; no invented opacity.
use crate::world::*;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, sync::OnceLock};
pub const BLOCK: NativeId = crate::source_catalog::BLOCK_BASE + 8597;
pub const ITEM: NativeId = crate::source_catalog::ITEM_BASE + 423;
#[derive(Clone, Copy, Debug)]
struct State {
    melt_support: bool,
    liquid: bool,
    skip: [bool; 6],
}
const SOURCE_ICE_PROFILE_ROWS: usize = 1109;
static TABLE: OnceLock<Result<BTreeMap<String, State>, String>> = OnceLock::new();
fn load() -> Result<BTreeMap<String, State>, String> {
    #[cfg(test)]
    let dir = std::env::var("XYO_JUNGLE_COCOA_PROFILE_REFERENCE").or_else(|_|std::env::var("XYO_ACACIA_PROFILE_REFERENCE")).or_else(|_|std::env::var("XYO_DRY_VEGETATION_PROFILE_REFERENCE")).or_else(|_|std::env::var("XYO_CRACKING_ICE_REFERENCE")).or_else(|_|std::env::var("XYO_CACTUS_REFERENCE").or_else(|_|std::env::var("XYO_SUGAR_CANE_REFERENCE"))).or_else(|_|std::env::var("XYO_DRIPLEAF_POWER_REFERENCE")).or_else(|_|std::env::var("XYO_BIG_DRIPLEAF_REFERENCE")).or_else(|_|std::env::var("XYO_HANGING_ROOTS_REFERENCE")).or_else(|_|std::env::var("XYO_AZALEA_LEAF_REFERENCE")).or_else(|_|std::env::var("XYO_SPORE_BLOSSOM_REFERENCE"))
        .or_else(|_| std::env::var("XYO_CAVE_VINES_REFERENCE"))
        .or_else(|_| std::env::var("XYO_PALE_MOSS_CARPET_REFERENCE"))
        .or_else(|_| std::env::var("XYO_MOSS_VEGETATION_REFERENCE"))
        .or_else(|_| std::env::var("XYO_MOSS_BLOCK_REFERENCE"))
        .or_else(|_| std::env::var("XYO_SINGLE_FLOWER_REFERENCE"))
        .or_else(|_| std::env::var("XYO_FOREST_FLOWER_REFERENCE"))
        .or_else(|_| std::env::var("XYO_SPRUCE_PINE_REFERENCE"))
        .or_else(|_| std::env::var("XYO_BIRCH_REFERENCE"))
        .or_else(|_| std::env::var("XYO_SAPLING_GROWTH_REFERENCE"))
        .or_else(|_| std::env::var("XYO_HIVE_REFERENCE"))
        .or_else(|_| std::env::var("XYO_FALLEN_OAK_REFERENCE"))
        .or_else(|_| std::env::var("XYO_FERN_REFERENCE"))
        .or_else(|_| std::env::var("XYO_TALL_GRASS_REFERENCE"))
        .or_else(|_| std::env::var("XYO_ICE_BLOCK_REFERENCE"))
        .ok()
        .map(std::path::PathBuf::from);
    #[cfg(not(test))]
    let dir: Option<std::path::PathBuf> = None;
    let path = match dir {
        Some(d) => d.join("source-ice-block-profile.tsv"),
        None => std::env::current_exe()
            .map_err(|e| e.to_string())?
            .parent()
            .ok_or("Executable path")?
            .join("source-data/ice-block-2641/source-ice-block-profile.tsv"),
    };
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    if format!("{:x}", Sha256::digest(&bytes))
        != "5483cfbf7000aa6de62f0eb62b460195bcc4c12c20254ac5243354097f727293"
    {
        return Err("Source ice profile hash".into());
    }
    let mut map = BTreeMap::new();
    for l in std::str::from_utf8(&bytes)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let f = l.split('\t').collect::<Vec<_>>();
        match f[0] {
            "I" => {
                if f.len() != 5
                    || f[1] != "0.980000019"
                    || f[2] != "0.500000000"
                    || f[3] != "1"
                    || f[4] != "minecraft:water[level=0]"
                {
                    return Err("Source ice properties".into());
                }
            }
            "S" => {
                if f.len() != 10 {
                    return Err("Source ice row".into());
                }
                let s = State {
                    melt_support: f[2] == "true",
                    liquid: f[3] == "true",
                    skip: std::array::from_fn(|i| f[4 + i] == "true"),
                };
                if map.insert(f[1].to_owned(), s).is_some() {
                    return Err("Duplicate source ice row".into());
                }
            }
            _ => return Err("Unknown source ice row".into()),
        }
    }
    if map.len() != SOURCE_ICE_PROFILE_ROWS {
        return Err("Incomplete source ice profile".into());
    }
    Ok(map)
}
fn profile(w: &World, p: Pos) -> Result<State, String> {
    let b = w.get(p.0, p.1, p.2);
    let s = crate::palette::effective_state(w, p, b);
    let key = crate::registry::key(&s.name, &s.properties);
    TABLE
        .get_or_init(load)
        .as_ref()
        .map_err(Clone::clone)?
        .get(&key)
        .copied()
        .ok_or_else(|| format!("Missing source ice state {b} {key} at {p:?}"))
}
pub fn break_result(w: &World, p: Pos) -> Result<NativeId, String> {
    let s = profile(w, (p.0, p.1 - 1, p.2))?;
    Ok(if s.melt_support || s.liquid {
        WATER_START
    } else {
        AIR
    })
}
pub fn client_skip_face(w:&World,p:Pos,f:usize)->Result<bool,String>{
    let b=w.client_render_get(p.0,p.1,p.2);let s=crate::palette::client_effective_state(w,p,b);let key=crate::registry::key(&s.name,&s.properties);let table=TABLE.get_or_init(load).as_ref().map_err(Clone::clone)?;let value=table.get(&key).ok_or_else(||format!("Missing source ice client state {b} {key} at {p:?}"))?;Ok(value.skip[[5,4,1,0,3,2][f]])
}
pub fn skip_face(w: &World, p: Pos, f: usize) -> Result<bool, String> {
    let s = profile(w, p)?;
    let map = [5, 4, 1, 0, 3, 2];
    Ok(s.skip[map[f]])
}
pub fn place(w: &mut World, p: &Player, clicked: Pos, face: Pos) -> bool {
    let replacing = crate::ice_placement::replaceable(w, clicked, ITEM, face, true);
    let q = if replacing {
        clicked
    } else {
        (clicked.0 + face.0, clicked.1 + face.1, clicked.2 + face.2)
    };
    if !replacing && !crate::ice_placement::replaceable(w, q, ITEM, face, false) {
        return false;
    }
    let old = w.get(q.0, q.1, q.2);
    if !w.set(q, BLOCK) {
        return false;
    }
    if !crate::collision::pose_fits(w, p.physical_position(), p.pose) {
        w.set(q, old);
        return false;
    }
    true
}
#[test]
fn source_ice_block_profiles_when_supplied() {
    let Ok(_) = std::env::var("XYO_ICE_BLOCK_REFERENCE") else {
        return;
    };
    let m = load().unwrap();
    assert_eq!(m.len(), SOURCE_ICE_PROFILE_ROWS);
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    let p = (0, 6, 0);
    let mut n = 0;
    for b in playable_block_ids() {
        let state = crate::palette::game_state(b);
        let key = crate::registry::key(&state.name, &state.properties);
        let s = m.get(&key).unwrap_or_else(|| panic!("Missing {b} {key}"));
        w.set((p.0, p.1 - 1, p.2), b);
        if w.get(p.0, p.1 - 1, p.2) != b {
            continue;
        }
        assert_eq!(
            break_result(&w, p).unwrap(),
            if s.melt_support || s.liquid {
                WATER_START
            } else {
                AIR
            },
            "{b}"
        );
        for f in 0..6 {
            assert_eq!(
                skip_face(&w, (p.0, p.1 - 1, p.2), f).unwrap(),
                s.skip[[5, 4, 1, 0, 3, 2][f]],
                "{b}",
            );
        }
        n += 1;
    }
    assert!(n > 290);
    assert_eq!(block_friction(BLOCK), 0.98);
    assert_eq!(crate::mining::hardness("minecraft:ice"), Some((0.5, true)));
    println!(
        "source_ice_profiles={SOURCE_ICE_PROFILE_ROWS} native_support_cases={n} friction=0.98 hardness=0.5 light_dampening=1"
    );
}
#[test]
fn source_ice_block_tools_and_break_when_supplied() {
    let Ok(d) = std::env::var("XYO_ICE_BLOCK_REFERENCE") else {
        return;
    };
    let rows =
        std::fs::read_to_string(std::path::Path::new(&d).join("source-ice-tool.tsv")).unwrap();
    let mut n = 0;
    for row in rows.lines() {
        let v = row.split('\t').collect::<Vec<_>>();
        if v[0] == "H" {
            assert_eq!(v[1], "false");
            continue;
        }
        let tool = crate::craft::item_id(v[1]).unwrap();
        let p = crate::tool::profile_for(tool, "minecraft:ice").unwrap();
        assert_eq!(p.0, v[2].parse::<f32>().unwrap());
        assert!(p.1);
        n += 1;
    }
    assert_eq!(n, 5);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut r);
    assert_eq!(loot.drops(BLOCK), Some(&[][..]));
    assert_eq!(
        loot.tool_drops_for(BLOCK, crate::lichen::SHEARS),
        Some(&[][..])
    );
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    let mut p = w.spawn();
    p.x = 0.5;
    p.y = 4.;
    p.z = 3.5;
    p.yaw = 0.;
    p.pitch = 0.;
    p.grounded = true;
    p.motion_position = None;
    p.motion_velocity = None;
    p.selected = 0;
    for i in 0..37 {
        p.set_inventory_stack(i, ItemStack::EMPTY)
    }
    p.set_inventory_stack(27, ItemStack::new(WOODEN_PICKAXE, 1));
    let pos = (0, 5, 0);
    w.set((0, 4, 0), STONE);
    w.set(pos, BLOCK);
    let mut m = crate::mining::Controller::default();
    assert!((0..60).any(|_| m.tick(&mut w, &mut p, true, &loot)));
    assert_eq!(w.get(pos.0, pos.1, pos.2), WATER_START);
    assert!(w.drops.is_empty());
    w.set((0, 4, 0), AIR);
    w.set(pos, BLOCK);
    let mut m = crate::mining::Controller::default();
    assert!((0..60).any(|_| m.tick(&mut w, &mut p, true, &loot)));
    assert_eq!(w.get(pos.0, pos.1, pos.2), AIR);
    assert!(w.drops.is_empty());
    println!(
        "source_ice_tool_cases=5 bare_harvest_allowed=true actual_break_supported_water=true unsupported_air=true no_silk_drop=true"
    );
}
pub fn random_melt(block_light: u8) -> bool {
    block_light > 11 - 1
}


