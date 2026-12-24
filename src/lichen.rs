// Source 26.4.1 glow lichen state and shape foundation: actual registry identity,
// exact source outline, no collision/occlusion, multiface support and wet fallback.
use crate::{registry, source_catalog, world::*};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf, sync::OnceLock};
pub const LICHEN_ITEM: NativeId = source_catalog::ITEM_BASE + 501;
pub const SHEARS: NativeId = source_catalog::ITEM_BASE + 1279;
pub const RAW_START: NativeId = 10537;
pub const RAW_END: NativeId = 10664;
pub const DIRS: [Pos; 6] = [
    (0, 0, -1),
    (1, 0, 0),
    (0, 0, 1),
    (-1, 0, 0),
    (0, 1, 0),
    (0, -1, 0),
];
pub const OPPOSITE: [usize; 6] = [2, 3, 0, 1, 5, 4];
const PROPS: [&str; 6] = ["north", "east", "south", "west", "up", "down"];
pub fn is_lichen(id: NativeId) -> bool {
    (source_catalog::BLOCK_BASE + RAW_START..=source_catalog::BLOCK_BASE + RAW_END).contains(&id)
}
#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub mask: u8,
    pub wet: bool,
    pub id: NativeId,
    pub boxes: [Option<Box3>; 8],
    pub emission: u8,
    pub opacity: u8,
}
struct Data {
    by_mask: [Option<Profile>; 128],
    by_id: [Option<Profile>; 128],
    support: BTreeMap<String, [bool; 6]>,
}
fn profile_path() -> Result<PathBuf, String> {
    #[cfg(test)]
    if let Ok(d) = std::env::var("XYO_LICHEN_REFERENCE") {
        return Ok(PathBuf::from(d));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(exe
        .parent()
        .ok_or("Missing executable path")?
        .join("source-data/lichen-2641"))
}
fn load() -> Result<Data, String> {
    let path = profile_path()?;
    let shapes = std::fs::read(path.join("source-lichen-shapes.tsv")).map_err(|e| e.to_string())?;
    let support_path = path.clone();
    #[cfg(test)]
    let support_path = std::env::var("XYO_FALLEN_OAK_REFERENCE")
        .or_else(|_| std::env::var("XYO_FERN_REFERENCE"))
        .or_else(|_| std::env::var("XYO_TALL_GRASS_REFERENCE"))
        .or_else(|_| std::env::var("XYO_FREEZE_SURFACE_REFERENCE"))
        .or_else(|_| std::env::var("XYO_POINTED_REFERENCE"))
        .map(PathBuf::from)
        .unwrap_or(support_path);
    let support =
        std::fs::read(support_path.join("source-lichen-tools.tsv")).map_err(|e| e.to_string())?;
    if format!("{:x}", Sha256::digest(&shapes))
        != "361a87efc72f7e2bf8c7365dbee1be10a16393f3b9c4c67ce5ed48a3fcdc79b1"
        || format!("{:x}", Sha256::digest(&support))
            != "d1f59dd300d1b72c509fcb44f845dc30609d0800e2d9f87736e6e7f4c0b4c97b"
    {
        return Err("Lichen source fixture hash mismatch".into());
    }
    let cat = source_catalog::installed()?;
    let mut d = Data {
        by_mask: [None; 128],
        by_id: [None; 128],
        support: BTreeMap::new(),
    };
    for l in std::str::from_utf8(&shapes)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let f = l.split('\t').collect::<Vec<_>>();
        if f[0] != "S" {
            continue;
        }
        if f.len() != 11 {
            return Err("Source lichen shape row".into());
        }
        let mask = f[1].parse::<u8>().map_err(|e| e.to_string())?;
        let wet = f[2] == "true";
        let raw = f[3].parse::<NativeId>().map_err(|e| e.to_string())?;
        let id = source_catalog::BLOCK_BASE + raw;
        if mask > 63 || !is_lichen(id) {
            return Err("Lichen registry ID invalid".into());
        }
        let st = cat
            .source_block(id)
            .ok_or("Lichen source registry state missing")?;
        if registry::key(&st.name, &st.properties) != f[4]
            || PROPS.iter().enumerate().any(|(i, p)| {
                st.properties.get(*p).map(String::as_str)
                    != Some(if mask & (1 << i) != 0 {
                        "true"
                    } else {
                        "false"
                    })
            })
            || st.properties["waterlogged"] != f[2]
        {
            return Err("Lichen state identity mismatch".into());
        }
        let mut boxes = [None; 8];
        for (i, part) in f[7].split(';').enumerate() {
            let n = part
                .split(',')
                .map(|s| s.parse::<f32>().map_err(|e| e.to_string()))
                .collect::<Result<Vec<_>, String>>()?;
            if n.len() != 6 || i >= 8 {
                return Err("Lichen shape bounds invalid".into());
            }
            boxes[i] = Some(([n[0], n[1], n[2]], [n[3], n[4], n[5]]));
        }
        let emission = f[5].parse::<u8>().map_err(|e| e.to_string())?;
        let opacity = f[6].parse::<u8>().map_err(|e| e.to_string())?;
        if emission != if mask == 0 { 0 } else { 7 }
            || opacity != wet as u8
            || !f[8].is_empty()
            || !f[9].is_empty()
            || f[10].parse::<f32>().ok() != Some(0.2)
        {
            return Err("Lichen source profile differs".into());
        }
        let p = Profile {
            mask,
            wet,
            id,
            boxes,
            emission,
            opacity,
        };
        if d.by_mask[mask as usize * 2 + wet as usize]
            .replace(p)
            .is_some()
            || d.by_id[(raw - RAW_START) as usize].replace(p).is_some()
        {
            return Err("Duplicate lichen state".into());
        }
    }
    for l in std::str::from_utf8(&support)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let f = l.split('\t').collect::<Vec<_>>();
        if f[0] != "P" {
            continue;
        }
        if f.len() != 11 {
            return Err("Source support profile invalid".into());
        }
        if d.support
            .insert(f[1].to_owned(), std::array::from_fn(|i| f[5 + i] == "true"))
            .is_some()
        {
            return Err("Duplicate source support profile".into());
        }
    }
    if d.by_mask.iter().any(Option::is_none)
        || d.by_id.iter().any(Option::is_none)
        || d.support.len() != 510
    {
        return Err("Incomplete lichen source data".into());
    }
    Ok(d)
}
static DATA: OnceLock<Result<Data, String>> = OnceLock::new();
fn data() -> Result<&'static Data, String> {
    DATA.get_or_init(load).as_ref().map_err(Clone::clone)
}
pub fn profile(id: NativeId) -> Option<Profile> {
    if !is_lichen(id) {
        return None;
    }
    data().ok()?.by_id[(id - source_catalog::BLOCK_BASE - RAW_START) as usize]
}
pub fn state(mask: u8, wet: bool) -> NativeId {
    assert!(mask < 64);
    data().expect("Valid source lichen data").by_mask[mask as usize * 2 + wet as usize]
        .unwrap()
        .id
}
pub fn valid_source() -> Result<(), String> {
    data().map(|_| ())
}
pub fn survives(mask: u8, support: u8) -> bool {
    mask != 0 && mask & support == mask
}
pub fn update(mask: u8, wet: bool, removed_face: usize) -> NativeId {
    let next = mask & !(1 << removed_face);
    if next == 0 {
        if wet { WATER_START } else { AIR }
    } else {
        state(next, wet)
    }
}
pub fn support_face(w: &World, p: Pos, face: usize) -> Option<bool> {
    let b = w.get(p.0, p.1, p.2);
    let s = crate::palette::effective_state(w, p, b);
    let k = registry::key(&s.name, &s.properties);
    data().ok()?.support.get(&k).map(|a| a[face])
}
#[test]
fn source_lichen_shapes_and_survival_when_supplied() {
    let Ok(d) = std::env::var("XYO_LICHEN_REFERENCE") else {
        return;
    };
    assert!(valid_source().is_ok(), "{:?}", valid_source());
    let txt = std::fs::read_to_string(PathBuf::from(d).join("source-lichen-shapes.tsv")).unwrap();
    let cat = source_catalog::installed().unwrap();
    // Source AABB decomposition may differ from direct union; compare full 16^3 cell coverage.
    let mut shape = 0;
    let mut survive = 0;
    let mut upd = 0;
    for l in txt.lines() {
        let f = l.split('\t').collect::<Vec<_>>();
        let mask = f[1].parse::<u8>().unwrap();
        let wet = f[2] == "true";
        let id = state(mask, wet);
        let p = profile(id).unwrap();
        match f[0] {
            "S" => {
                assert_eq!(
                    p.id,
                    source_catalog::BLOCK_BASE + f[3].parse::<NativeId>().unwrap()
                );
                for y in 0..16 {
                    for z in 0..16 {
                        for x in 0..16 {
                            let a = [
                                (x as f32 + 0.5) / 16.,
                                (y as f32 + 0.5) / 16.,
                                (z as f32 + 0.5) / 16.,
                            ];
                            let direct = mask == 0
                                || [z == 0, x == 15, z == 15, x == 0, y == 15, y == 0]
                                    .iter()
                                    .enumerate()
                                    .any(|(i, v)| *v && mask & (1 << i) != 0);
                            let boxes = p
                                .boxes
                                .into_iter()
                                .flatten()
                                .any(|(l, h)| (0..3).all(|j| a[j] >= l[j] && a[j] < h[j]));
                            assert_eq!(direct, boxes, "mask {mask} {x},{y},{z}");
                        }
                    }
                }
                shape += 1;
            }
            "C" => {
                assert_eq!(survives(mask, f[3].parse().unwrap()), f[4] == "true", "{l}");
                survive += 1;
            }
            "U" => {
                let n = update(mask, wet, f[3].parse().unwrap());
                let s = if is_lichen(n) {
                    cat.source_block(n).unwrap()
                } else {
                    crate::palette::game_state(n)
                };
                assert_eq!(registry::key(&s.name, &s.properties), f[4], "{l}");
                upd += 1;
            }
            _ => panic!("Unexpected source row"),
        }
    }
    assert_eq!((shape, survive, upd), (128, 8192, 768));
    println!(
        "source_lichen_shapes={shape} survival={survive} support_updates={upd} exact_16_cube_union=true"
    );
}
// Neighbor callback receives direction toward the support, matching source MultifaceBlock.canAttachTo.
pub fn neighbor(w: &World, p: Pos, id: NativeId, changed: Pos) -> Option<NativeId> {
    let l = profile(id)?;
    let d = (changed.0 - p.0, changed.1 - p.1, changed.2 - p.2);
    let f = DIRS.iter().position(|&v| v == d)?;
    if l.mask == 0 || l.mask & (1 << f) != 0 && support_face(w, changed, f) == Some(false) {
        Some(update(l.mask, l.wet, f))
    } else {
        None
    }
}
// Original Direction.orderedByNearest branch order, using source Mth lookup and f32 products.
pub fn ordered_mc(yaw: f32, pitch: f32) -> [usize; 6] {
    let (sy, cy) = crate::travel::trig(-yaw);
    let (sp, cp) = crate::travel::trig(pitch);
    let (sy, cy, sp, cp) = (sy as f32, cy as f32, sp as f32, cp as f32);
    let dx = if sy > 0. { 1 } else { 3 };
    let dy = if sp < 0. { 4 } else { 5 };
    let dz = if cy > 0. { 2 } else { 0 };
    let (x, y, z) = (sy.abs(), sp.abs(), cy.abs());
    let (xc, zc) = (x * cp, z * cp);
    let (a, b, c) = if x > z {
        if y > xc {
            (dy, dx, dz)
        } else if zc > y {
            (dx, dz, dy)
        } else {
            (dx, dy, dz)
        }
    } else if y > zc {
        (dy, dz, dx)
    } else if xc > y {
        (dz, dx, dy)
    } else {
        (dz, dy, dx)
    };
    [a, b, c, OPPOSITE[c], OPPOSITE[b], OPPOSITE[a]]
}
fn order(clicked: usize, replace: bool, yaw: f32, pitch: f32) -> [usize; 6] {
    let mut d = ordered_mc(yaw, pitch);
    if !replace {
        let first = OPPOSITE[clicked];
        let i = d.iter().position(|&v| v == first).unwrap();
        d[..=i].rotate_right(1);
    }
    d
}
pub fn choose_face(mask: u8, wet: bool, support: u8, dirs: [usize; 6]) -> Option<NativeId> {
    dirs.into_iter()
        .find(|&f| mask & (1 << f) == 0 && support & (1 << f) != 0)
        .map(|f| state(mask | (1 << f), wet))
}
pub fn place(w: &mut World, p: &Player, clicked: Pos, face: Pos) -> bool {
    let Some(f) = DIRS.iter().position(|&v| v == face) else {
        return false;
    };
    let clicked_id = w.get(clicked.0, clicked.1, clicked.2);
    let replacing = profile(clicked_id).map_or_else(
        || crate::ice_placement::replaceable(w, clicked, LICHEN_ITEM, face, true),
        |l| l.mask != 63,
    );
    let q = if replacing {
        clicked
    } else {
        (clicked.0 + face.0, clicked.1 + face.1, clicked.2 + face.2)
    };
    let old = w.get(q.0, q.1, q.2);
    let before = profile(old);
    if !replacing
        && !before.is_some_and(|l| l.mask != 63)
        && !crate::ice_placement::replaceable(w, q, LICHEN_ITEM, face, false)
    {
        return false;
    }
    let mask = before.map_or(0, |p| p.mask);
    let wet = old == WATER_START || before.is_some_and(|p| p.wet);
    let mut support = 0;
    for (i, (x, y, z)) in DIRS.into_iter().enumerate() {
        if support_face(w, (q.0 + x, q.1 + y, q.2 + z), i) == Some(true) {
            support |= 1 << i
        }
    }
    // Native yaw faces north at zero; Minecraft yaw faces south at zero, positive pitch down.
    let dirs = order(f, replacing, p.yaw + 180., -p.pitch);
    choose_face(mask, wet, support, dirs).is_some_and(|id| w.set(q, id))
}
#[test]
fn source_lichen_ordered_placement_when_supplied() {
    let Ok(d) = std::env::var("XYO_LICHEN_REFERENCE") else {
        return;
    };
    let txt =
        std::fs::read_to_string(PathBuf::from(d).join("source-lichen-placement-head.tsv")).unwrap();
    let mut orientations = 0;
    let mut contexts = 0;
    for l in txt.lines() {
        let f = l.split('\t').collect::<Vec<_>>();
        let yaw = f[1].parse::<f32>().unwrap();
        let pitch = f[2].parse::<f32>().unwrap();
        if f[0] == "O" {
            let got = ordered_mc(yaw, pitch);
            let want = std::array::from_fn(|i| f[i + 3].parse::<usize>().unwrap());
            assert_eq!(got, want, "{l}");
            orientations += 1;
        } else {
            let wet = f[3] == "1";
            let mask = f[4].parse::<u8>().unwrap();
            let clicked = f[5].parse::<usize>().unwrap();
            let replacing = mask != 63;
            assert_eq!(replacing, f[6] == "true", "{l}");
            if replacing {
                let actual = choose_face(mask, wet, 63, order(clicked, true, yaw, pitch))
                    .map(|s| (s - source_catalog::BLOCK_BASE).to_string())
                    .unwrap_or("none".to_owned());
                assert_eq!(actual, f[8], "{l}");
                contexts += 1;
            }
        }
    }
    assert_eq!((orientations, contexts), (135, 1920));
    println!(
        "source_lichen_direction_orders={orientations} replace_clicked_contexts={contexts} exact=true"
    );
}
pub fn loot(mask: u8) -> &'static [ItemStack] {
    static STACKS: OnceLock<[ItemStack; 6]> = OnceLock::new();
    let counts =
        STACKS.get_or_init(|| std::array::from_fn(|i| ItemStack::new(LICHEN_ITEM, i as u8 + 1)));
    let n = mask.count_ones() as usize;
    if n == 0 { &[] } else { &counts[n - 1..n] }
}
#[test]
fn source_lichen_item_mining_when_supplied() {
    let Ok(d) = std::env::var("XYO_LICHEN_REFERENCE") else {
        return;
    };
    let txt = std::fs::read_to_string(PathBuf::from(d).join("source-lichen-tools.tsv")).unwrap();
    let mut rows = txt.lines();
    let mut mining = 0;
    let mut bar = 0;
    while let Some(l) = rows.next() {
        let f = l.split('\t').collect::<Vec<_>>();
        match f[0] {
            "P" => {}
            "T" => {
                let id = source_catalog::BLOCK_BASE + f[1].parse::<NativeId>().unwrap();
                let p = profile(id).unwrap();
                let item = match f[2] {
                    "minecraft:air" => AIR,
                    "minecraft:shears" => SHEARS,
                    "minecraft:iron_pickaxe" => IRON_PICKAXE,
                    _ => panic!("Unknown source tool"),
                };
                let count = f[6].parse::<usize>().unwrap();
                let mut want = Vec::new();
                for _ in 0..count {
                    let v = rows.next().unwrap().split('\t').collect::<Vec<_>>();
                    assert_eq!(v[0], "D");
                    let n = v[2].parse::<u8>().unwrap();
                    if n != 0 {
                        assert_eq!(v[1], "minecraft:glow_lichen");
                        want.push(ItemStack::new(LICHEN_ITEM, n))
                    }
                }
                let got = if item == SHEARS { loot(p.mask) } else { &[] };
                assert_eq!(got, want.as_slice(), "{l}");
                if item != AIR {
                    assert_eq!(
                        crate::tool::profile_for(item, "minecraft:glow_lichen"),
                        Some((f[3].parse().unwrap(), f[5] == "true"))
                    )
                }
                mining += 1;
            }
            "I" => {
                let id = match f[1] {
                    "minecraft:glow_lichen" => LICHEN_ITEM,
                    "minecraft:shears" => SHEARS,
                    _ => panic!(),
                };
                assert_eq!(max_stack(id), f[2].parse::<u8>().unwrap());
                assert_eq!(max_damage(id), f[3].parse::<u16>().unwrap());
            }
            "BAR" => {
                let dmg = f[1].parse::<u16>().unwrap();
                assert_eq!(
                    crate::tool::bar_for(SHEARS, dmg),
                    (f[2] == "true", f[3].parse().unwrap(), f[4].parse().unwrap()),
                    "{l}"
                );
                bar += 1;
            }
            _ => panic!("Unexpected source row"),
        }
    }
    assert_eq!((mining, bar), (384, 238));
    println!("source_lichen_mining_cases={mining} source_shears_bars={bar} exact=true");
}
#[test]
fn source_lichen_world_save_light_when_supplied() {
    let Ok(d) = std::env::var("XYO_LICHEN_REFERENCE") else {
        return;
    };
    let dir = PathBuf::from(d);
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
    let mut p = w.spawn();
    p.selected = 0;
    p.set_inventory_stack(27, ItemStack::new(LICHEN_ITEM, 12));
    p.set_inventory_stack(28, ItemStack::new(SHEARS, 1).with_damage(4));
    let pos = (15, 3, 8);
    let north = (15, 3, 7);
    let east = (16, 3, 8);
    w.set(north, STONE);
    w.set(east, STONE);
    let id = state(3, true);
    assert!(w.set(pos, id));
    assert_eq!(w.get(pos.0, pos.1, pos.2), id);
    assert_eq!(w.boxes(pos), profile(id).unwrap().boxes);
    assert_eq!(w.collision_boxes(pos), [None; 8]);
    assert_eq!(
        contained_fluid(id),
        Some((crate::fluid::FluidKind::Water, 0))
    );
    assert!(!w.solid_body(15.5, 3., 8.5));
    // Exact profile propagation among supported source states across loaded boundary.
    let mut light = crate::lightblocks::ProofLighting::build(
        &w,
        &dir.join("profiles"),
        [[255u8; 3]; 256],
        None,
        (0, 0),
    )
    .unwrap();
    assert_eq!(light.levels(pos).0, 7);
    assert!(w.set(east, AIR));
    assert_eq!(w.get(pos.0, pos.1, pos.2), state(1, true));
    light.update(&w, true).unwrap();
    assert_eq!(light.levels(pos).0, 7);
    let save =
        std::env::temp_dir().join(format!("xyocraft-lichen-wide-{}.xyo", std::process::id()));
    w.save(&save, &p).unwrap();
    let text = std::fs::read_to_string(&save).unwrap();
    assert!(text.starts_with("XYO_VOXEL_WORLD 79\n"));
    let (mut reopened, r) = World::restore(&save).unwrap();
    assert_eq!(r.hotbar[0], LICHEN_ITEM);
    assert_eq!(r.hotbar[1], SHEARS);
    assert_eq!(r.inventory_stack(28).damage, 4);
    assert_eq!(reopened.get(pos.0, pos.1, pos.2), state(1, true));
    assert!(reopened.set(north, AIR));
    assert_eq!(reopened.get(pos.0, pos.1, pos.2), WATER_START);
    assert!(reopened.drops.is_empty());
    std::fs::remove_file(save).unwrap();
    println!(
        "source_wide_live_state=true cross_chunk_neighbor=true source_emission=7 wet_last_face_returns_water=true save79_items=true"
    );
}

#[test]
fn source_lichen_model_and_actual_placement_when_supplied() {
    let Ok(jar) = std::env::var("XYO_REFERENCE_JAR") else {
        return;
    };
    let Ok(_) = std::env::var("XYO_LICHEN_REFERENCE") else {
        return;
    };
    let mut refjar = crate::assets::Reference::open(std::path::Path::new(&jar), None, &[]).unwrap();
    let atlas = crate::assets::build_atlas(&mut refjar, false).unwrap();
    let mut quads = 0;
    for mask in 0..64u8 {
        let v = &atlas.models[&format!("glow_lichen/{mask}")];
        let required = if mask == 0 { 63 } else { mask };
        assert_eq!(v.len(), required.count_ones() as usize * 2, "mask {mask}");
        for f in 0..6 {
            let (a, h) = match f {
                0 => (2, 0.00625),
                1 => (0, 0.99375),
                2 => (2, 0.99375),
                3 => (0, 0.00625),
                4 => (1, 0.99375),
                _ => (1, 0.00625),
            };
            let count = v
                .iter()
                .filter(|q| q.pos.iter().all(|p| (p[a] - h).abs() < 1e-6))
                .count();
            assert_eq!(
                count,
                if required & (1 << f) != 0 { 2 } else { 0 },
                "mask {mask} face {f}"
            );
        }
        for q in v {
            assert!(q.cull_face.is_none());
            assert!(q.uv.iter().all(|a| a.iter().all(|&t| t == 0. || t == 1.)))
        }
        quads += v.len();
    }
    let flat = crate::flat::load(&mut refjar).unwrap();
    for id in [LICHEN_ITEM, SHEARS] {
        let a = flat.iter().find(|v| v.id == id).unwrap();
        assert!(a.quads.len() > 2);
        assert_eq!(a.ground_scale, [0.5; 3]);
    }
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
    p.y = 2.;
    p.z = 3.5;
    p.yaw = 0.;
    p.pitch = 0.;
    p.motion_position = None;
    p.motion_velocity = None;
    p.grounded = true;
    p.selected = 0;
    for i in 0..37 {
        p.set_inventory_stack(i, ItemStack::EMPTY)
    }
    p.set_inventory_stack(27, ItemStack::new(LICHEN_ITEM, 2));
    p.set_inventory_stack(28, ItemStack::new(SHEARS, 1));
    w.set((0, 3, 0), STONE);
    w.set((1, 3, 1), STONE);
    assert!(w.interact_item(&mut p, true));
    assert_eq!(w.get(0, 3, 1), state(1, false));
    assert_eq!(p.hotbar_counts[0], 1);
    assert!(w.interact_item(&mut p, true));
    assert_eq!(w.get(0, 3, 1), state(3, false));
    assert_eq!(p.hotbar_counts[0], 0);
    p.selected = 1;
    let loot = crate::mining::Loot::load(&mut refjar);
    let mut mine = crate::mining::Controller::default();
    assert!((0..12).any(|_| mine.tick(&mut w, &mut p, true, &loot)));
    assert_eq!(w.get(0, 3, 1), AIR);
    assert_eq!(p.inventory_stack(28).damage, 1);
    assert!(
        w.drops
            .iter()
            .any(|d| d.stack.id == LICHEN_ITEM && d.stack.count == 2)
    );
    println!(
        "source_lichen_model_masks=64 source_baked_quads={quads} all_6_plane_offsets_exact=true actual_right_click_two_faces=true shears_two_drops=true"
    );
}
pub fn support_id(id: NativeId, face: usize) -> Option<bool> {
    if !block_valid(id) {
        return None;
    }
    let s = crate::palette::game_state(id);
    let k = registry::key(&s.name, &s.properties);
    data().ok()?.support.get(&k).map(|a| a[face])
}
