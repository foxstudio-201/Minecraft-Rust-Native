//! Source data: mushrooms and vine faces participating in original fallen oak generation.
use crate::source_catalog::{BLOCK_BASE as B, ITEM_BASE as I};
use crate::{registry, world::*};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, sync::OnceLock};
pub const BROWN: NativeId = B + 3828;
pub const RED: NativeId = B + 3829;
pub const VINE_START: NativeId = B + 10505;
pub const VINE_END: NativeId = B + 10536;
pub const BROWN_ITEM: NativeId = I + 329;
pub const RED_ITEM: NativeId = I + 330;
pub const VINE_ITEM: NativeId = I + 500;
pub fn vine(b: NativeId) -> Option<u8> {
    (VINE_START..=VINE_END)
        .contains(&b)
        .then(|| (VINE_END - b) as u8)
}
pub fn vine_id(m: u8) -> NativeId {
    VINE_END - u32::from(m & 31)
}
pub fn is_decorator(b: NativeId) -> bool {
    vine(b).is_some() || matches!(b, BROWN | RED)
}
pub fn name(b: NativeId) -> Option<(&'static str, BTreeMap<String, String>)> {
    if let Some(m) = vine(b) {
        return Some((
            "minecraft:vine",
            ["east", "north", "south", "up", "west"]
                .into_iter()
                .zip([16, 8, 4, 2, 1])
                .map(|(n, v)| (n.into(), (m & v != 0).to_string()))
                .collect(),
        ));
    }
    match b {
        BROWN => Some(("minecraft:brown_mushroom", BTreeMap::new())),
        RED => Some(("minecraft:red_mushroom", BTreeMap::new())),
        _ => None,
    }
}
pub fn state_id(n: &str, p: &BTreeMap<String, String>) -> Option<NativeId> {
    match n {
        "minecraft:vine" => {
            if p.len() != 5 {
                return None;
            }
            let mut m = 0;
            for (n, v) in ["east", "north", "south", "up", "west"]
                .into_iter()
                .zip([16, 8, 4, 2, 1])
            {
                if p.get(n)?.parse::<bool>().ok()? {
                    m |= v
                }
            }
            Some(vine_id(m))
        }
        "minecraft:brown_mushroom" if p.is_empty() => Some(BROWN),
        "minecraft:red_mushroom" if p.is_empty() => Some(RED),
        _ => None,
    }
}
pub fn model(b: NativeId) -> Option<String> {
    let (n, _) = name(b)?;
    Some(if let Some(m) = vine(b) {
        format!("vine/{m}")
    } else {
        n.strip_prefix("minecraft:")?.into()
    })
}
#[derive(Clone)]
struct Support {
    replace: bool,
    center: bool,
    face: [bool; 6],
}
struct Data {
    states: BTreeMap<String, Support>,
    boxes: BTreeMap<NativeId, [Option<Box3>; 8]>,
}
static DATA: OnceLock<Result<Data, String>> = OnceLock::new();
const HASH: &str = "6ac986a567c7e0bb6a01f7a3dca9fceb53e49a2651fc5f2073ce11003b8eb8fd";
fn file() -> Result<std::path::PathBuf, String> {
    #[cfg(test)]
    if let Ok(d) = std::env::var("XYO_FALLEN_OAK_REFERENCE") {
        return Ok(std::path::Path::new(&d).join("source-decorator-support.tsv"));
    }
    Ok(std::env::current_exe()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or("Decorator data path")?
        .join("source-data/source-decorator-support.tsv"))
}
fn load() -> Result<Data, String> {
    let bytes = std::fs::read(file()?).map_err(|e| e.to_string())?;
    if format!("{:x}", Sha256::digest(&bytes)) != HASH {
        return Err("Source decorator profile hash mismatch".into());
    }
    let mut states = BTreeMap::new();
    let mut boxes = BTreeMap::new();
    for l in std::str::from_utf8(&bytes)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "P" => {
                if v.len() != 10 {
                    return Err("Decorator support row width".into());
                }
                let p = Support {
                    replace: v[2] == "true",
                    center: v[3] == "true",
                    face: std::array::from_fn(|i| v[4 + i] == "true"),
                };
                if states.insert(v[1].into(), p).is_some() {
                    return Err("Duplicate decorator support state".into());
                }
            }
            "S" => {
                let (n, p) = parse_key(v[1]).ok_or("Invalid shape state")?;
                let id = state_id(&n, &p).ok_or("Unknown decorator shape state")?;
                let count = v[2].parse::<usize>().map_err(|_| "Invalid shape count")?;
                if count > 8 || v[3] != "0" || v.len() != 4 + count {
                    return Err("Invalid decorator shape/collision count".into());
                }
                let mut out = [None; 8];
                for (i, b) in v[4..].iter().enumerate() {
                    let b = b
                        .split(',')
                        .map(str::parse::<f32>)
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(|_| "Decorator bounds invalid")?;
                    if b.len() != 6 {
                        return Err("Wrong AABB width".into());
                    }
                    out[i] = Some(([b[0], b[1], b[2]], [b[3], b[4], b[5]]));
                }
                boxes.insert(id, out);
            }
            _ => return Err("Invalid decorator source row".into()),
        }
    }
    if states.len() != 510 || boxes.len() != 34 {
        return Err("Incomplete source decorator metadata".into());
    }
    Ok(Data { states, boxes })
}
fn parse_key(v: &str) -> Option<(String, BTreeMap<String, String>)> {
    let (s, p) = if let Some((n, p)) = v.split_once('[') {
        (n, p.strip_suffix(']')?)
    } else {
        (v, "")
    };
    let mut props = BTreeMap::new();
    if !p.is_empty() {
        for kv in p.split(',') {
            let (k, v) = kv.split_once('=')?;
            props.insert(k.into(), v.into());
        }
    }
    Some((s.into(), props))
}
fn data() -> Option<&'static Data> {
    DATA.get_or_init(load).as_ref().ok()
}
fn profile_key(v: &str) -> Option<&'static Support> {
    data()?.states.get(v)
}
fn support(w: &World, p: Pos) -> Option<&'static Support> {
    let s = crate::palette::effective_state(w, p, w.get(p.0, p.1, p.2));
    profile_key(&registry::key(&s.name, &s.properties))
}
fn source_vine(m: u8, faces: [bool; 5], above: u8) -> u8 {
    let mut out = 0;
    for (i, bit) in [16u8, 8, 4, 2, 1].into_iter().enumerate() {
        if m & bit != 0 && (faces[i] || bit != 2 && above & bit != 0) {
            out |= bit
        }
    }
    out
}
pub fn update(w: &World, p: Pos, b: NativeId, changed: Pos) -> Option<NativeId> {
    if let Some(m) = vine(b) {
        if changed == (p.0, p.1 - 1, p.2) {
            return None;
        }
        let dirs = [
            ((1, 0, 0), 5),
            ((0, 0, -1), 2),
            ((0, 0, 1), 3),
            ((0, 1, 0), 0),
            ((-1, 0, 0), 4),
        ];
        let faces = dirs.map(|((x, y, z), f)| {
            support(w, (p.0 + x, p.1 + y, p.2 + z)).is_some_and(|s| s.face[f])
        });
        let above = vine(w.get(p.0, p.1 + 1, p.2)).unwrap_or(0);
        let m2 = source_vine(m, faces, above);
        let next = if m2 == 0 { AIR } else { vine_id(m2) };
        return (next != b).then_some(next);
    }
    if matches!(b, BROWN | RED)
        && changed == (p.0, p.1 - 1, p.2)
        && !support(w, changed).is_some_and(|s| s.center)
    {
        return Some(AIR);
    }
    None
}
pub fn boxes(b: NativeId) -> Option<[Option<Box3>; 8]> {
    if !is_decorator(b) {
        return None;
    }
    data()?.boxes.get(&b).copied()
}
#[test]
fn source_decorator_profiles_and_lifecycle_when_supplied() {
    let Ok(dir) = std::env::var("XYO_FALLEN_OAK_REFERENCE") else {
        return;
    };
    let d = load().unwrap();
    assert_eq!((d.states.len(), d.boxes.len()), (510, 34));
    let key = |v: &str| v.replace("Block{", "").replace('}', "");
    let mask = |v: &str| {
        let (n, p) = parse_key(&key(v)).unwrap();
        vine(state_id(&n, &p).unwrap()).unwrap()
    };
    let mut counts = [0, 0, 0];
    for l in std::fs::read_to_string(std::path::Path::new(&dir).join("source-decorator-life.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "V" => {
                let support = d.states.get(&key(v[2])).unwrap();
                let mut faces = [false; 5];
                let f = match v[3] {
                    "east" => Some((0, 5)),
                    "north" => Some((1, 2)),
                    "south" => Some((2, 3)),
                    "up" => Some((3, 0)),
                    "west" => Some((4, 4)),
                    "down" => None,
                    _ => panic!("{l}"),
                };
                if let Some((i, n)) = f {
                    faces[i] = support.face[n]
                };
                let out = source_vine(mask(v[1]), faces, 0);
                assert_eq!(out, mask(v[4]), "{l}");
                assert_eq!(out != 0, v[5] == "true", "{l}");
                counts[0] += 1;
            }
            "A" => {
                let out = source_vine(mask(v[1]), [false; 5], mask(v[2]));
                assert_eq!(out, mask(v[3]), "{l}");
                assert_eq!(out != 0, v[4] == "true", "{l}");
                counts[1] += 1;
            }
            "M" => {
                let n = key(v[2]);
                let center = if let Some(s) = d.states.get(&n) {
                    s.center
                } else {
                    match n.as_str() {
                        "minecraft:crimson_nylium" | "minecraft:warped_nylium" => true,
                        _ => panic!("Unknown source test support {n}"),
                    }
                };
                assert_eq!(center, v[4] == "true", "{l}");
                counts[2] += 1;
            }
            _ => panic!("{l}"),
        }
    }
    assert_eq!(counts, [1344, 1024, 384]);
    println!(
        "source_decorator_support_states=510 exact_selection_shapes=34 vine_face_updates=1344 vine_top_inheritance=1024 mushroom_support_light_rows=384"
    );
}
pub fn item(b: NativeId) -> bool {
    matches!(b, VINE_ITEM | RED_ITEM | BROWN_ITEM)
}
pub fn drop(b: NativeId, shear: bool) -> ItemStack {
    if vine(b).is_some() {
        if shear {
            ItemStack::new(VINE_ITEM, 1)
        } else {
            ItemStack::EMPTY
        }
    } else {
        match b {
            RED => ItemStack::new(RED_ITEM, 1),
            BROWN => ItemStack::new(BROWN_ITEM, 1),
            _ => ItemStack::EMPTY,
        }
    }
}
pub fn place(w: &mut World, p: &Player, clicked: Pos, face: Pos, held: NativeId) -> bool {
    let f = crate::ice_placement::DIRS.iter().position(|&v| v == face);
    let Some(f) = f else { return false };
    let old = w.get(clicked.0, clicked.1, clicked.2);
    let replacing = if let Some(m) = vine(old) {
        held == VINE_ITEM && m != 31
    } else {
        support(w, clicked).is_some_and(|s| s.replace)
    };
    let q = if replacing {
        clicked
    } else {
        (clicked.0 + face.0, clicked.1 + face.1, clicked.2 + face.2)
    };
    let old = w.get(q.0, q.1, q.2);
    if !support(w, q).is_some_and(|s| s.replace)
        && !(held == VINE_ITEM && vine(old).is_some_and(|m| m != 31))
    {
        return false;
    }
    if matches!(held, RED_ITEM | BROWN_ITEM) {
        if !support(w, (q.0, q.1 - 1, q.2)).is_some_and(|s| s.center) {
            return false;
        }
        return w.set(q, if held == RED_ITEM { RED } else { BROWN });
    }
    let m = vine(old).unwrap_or(0);
    let mut order = crate::lichen::ordered_mc(p.yaw + 180., -p.pitch);
    if !replacing {
        let first = [2, 3, 0, 1, 5, 4][f];
        let i = order.iter().position(|&v| v == first).unwrap();
        order[..=i].rotate_right(1)
    }
    let above = vine(w.get(q.0, q.1 + 1, q.2)).unwrap_or(0);
    for k in order {
        let bit = [8, 16, 4, 1, 2, 0][k];
        if bit == 0 || m & bit != 0 {
            continue;
        }
        let (x, y, z) = crate::ice_placement::DIRS[k];
        let d = [2, 5, 3, 4, 1, 0][k];
        if support(w, (q.0 + x, q.1 + y, q.2 + z)).is_some_and(|s| s.face[d])
            || bit != 2 && above & bit != 0
        {
            return w.set(q, vine_id(m | bit));
        }
    }
    false
}
#[test]
fn source_decorator_tool_and_drop_when_supplied() {
    let Ok(dir) = std::env::var("XYO_FALLEN_OAK_REFERENCE") else {
        return;
    };
    let mut n = 0;
    for line in
        std::fs::read_to_string(std::path::Path::new(&dir).join("source-decorator-tool.tsv"))
            .unwrap()
            .lines()
    {
        let v = line.split('\t').collect::<Vec<_>>();
        let key = v[1].replace("Block{", "").replace('}', "");
        let (name, p) = parse_key(&key).unwrap();
        let b = state_id(&name, &p).unwrap();
        let shear = v[2] == "true";
        let hardness = crate::mining::hardness(&name).unwrap();
        assert!((hardness.0 - v[3].parse::<f32>().unwrap()).abs() < 1e-7);
        if shear {
            assert_eq!(
                crate::tool::profile_for(crate::lichen::SHEARS, &name).unwrap(),
                (v[4].parse().unwrap(), true)
            )
        }
        let stack = drop(b, shear);
        let expected = match v[6] {
            "air" => AIR,
            "minecraft:vine" => VINE_ITEM,
            "minecraft:red_mushroom" => RED_ITEM,
            "minecraft:brown_mushroom" => BROWN_ITEM,
            _ => panic!("{line}"),
        };
        assert_eq!(stack.id, expected);
        assert_eq!(stack.count, v[7].parse::<u8>().unwrap());
        assert_eq!(v[8], "true");
        n += 1;
    }
    assert_eq!(n, 68);
    println!("source_decorator_tool_loot_rows=68 source_rng_unchanged=true");
}
pub fn source_loot(r: &mut crate::assets::Reference) -> bool {
    for n in ["vine", "brown_mushroom", "red_mushroom"] {
        let expected = if n == "vine" {
            serde_json::json!({"type":"minecraft:block","pools":[{"condition":"minecraft:tool/can_shear","entries":[{"type":"minecraft:item","name":"minecraft:vine"}],"rolls":1}],"random_sequence":"minecraft:blocks/vine"})
        } else {
            serde_json::json!({"type":"minecraft:block","pools":[{"condition":{"type":"minecraft:survives_explosion"},"entries":[{"type":"minecraft:item","name":format!("minecraft:{n}")}],"rolls":1}],"random_sequence":format!("minecraft:blocks/{n}")})
        };
        if r.base_json(&format!("data/minecraft/loot_table/blocks/{n}.json"))
            .ok()
            .as_ref()
            != Some(&expected)
        {
            return false;
        }
    }
    true
}
#[test]
fn source_decorator_actual_world_and_models_when_supplied() {
    let Ok(_) = std::env::var("XYO_FALLEN_OAK_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    assert!(source_loot(&mut r));
    let loot = crate::mining::Loot::load(&mut r);
    let atlas = crate::assets::build_atlas(&mut r, false).unwrap();
    for m in 0..32u8 {
        let model = atlas.models.get(&format!("vine/{m}")).unwrap();
        assert_eq!(
            model.len(),
            2 * if m == 0 { 5 } else { m.count_ones() as usize }
        );
    }
    for n in ["red_mushroom", "brown_mushroom"] {
        assert_eq!(atlas.models.get(n).unwrap().len(), 4);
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
    p.selected = 0;
    p.x = 8.5;
    p.y = 113.;
    p.z = 8.5;
    p.yaw = 0.;
    p.pitch = -89.;
    w.set((8, 110, 8), STONE);
    p.hotbar[0] = RED_ITEM;
    p.hotbar_counts[0] = 2;
    assert!(w.interact_item(&mut p, true));
    assert_eq!(w.get(8, 111, 8), RED);
    assert_eq!(p.hotbar_counts[0], 1);
    assert_eq!(w.collision_boxes((8, 111, 8)), [None; 8]);
    assert_eq!(w.boxes((8, 111, 8)), boxes(RED).unwrap());
    w.set((8, 110, 8), AIR);
    assert_eq!(w.get(8, 111, 8), AIR);
    assert_eq!(
        w.drops
            .iter()
            .filter(|d| d.stack.id == RED_ITEM)
            .map(|d| d.stack.count as usize)
            .sum::<usize>(),
        1
    );
    w.drops.clear();
    let log = (8, 111, 8);
    let vine = (8, 111, 9);
    w.set(log, LOG);
    p.hotbar[0] = VINE_ITEM;
    p.hotbar_counts[0] = 3;
    p.x = 8.5;
    p.y = 111.5 - 1.62;
    p.z = 12.;
    p.yaw = 0.;
    p.pitch = 0.;
    p.grounded = true;
    assert!(w.interact_item(&mut p, true));
    assert_eq!(w.get(vine.0, vine.1, vine.2), vine_id(8));
    assert_eq!(p.hotbar_counts[0], 2);
    assert_eq!(w.collision_boxes(vine), [None; 8]);
    assert_eq!(w.hit(p.eye(), p.direction(), 4.5).unwrap().block, vine);
    w.set((8, 110, 9), vine_id(8));
    assert_eq!(w.get(8, 110, 9), vine_id(8));
    let path =
        std::env::temp_dir().join(format!("source-decorator-state-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    let (mut w, mut p) = World::restore(&path).unwrap();
    w.load_chunk((0, 0));
    assert_eq!(w.get(vine.0, vine.1, vine.2), vine_id(8));
    assert_eq!(w.get(8, 110, 9), vine_id(8));
    p.set_inventory_stack(27, ItemStack::new(crate::lichen::SHEARS, 1));
    let mut mining = crate::mining::Controller::default();
    assert!((0..8).any(|_| mining.tick(&mut w, &mut p, true, &loot)));
    assert_eq!(w.get(vine.0, vine.1, vine.2), AIR);
    assert_eq!(w.get(8, 110, 9), AIR);
    assert_eq!(p.inventory_stack(27).damage, 1);
    assert_eq!(
        w.drops
            .iter()
            .map(|d| {
                assert_eq!(d.stack.id, VINE_ITEM);
                d.stack.count as usize
            })
            .sum::<usize>(),
        1
    );
    std::fs::remove_file(path).unwrap();
    println!(
        "source_decorator_models=34 source_vine_faces_and_shapes=true actual_mushroom_placement_and_support_drop=true actual_vine_right_click=true vine_inherited_support_save_reopen=true shears_no_duplicate_drop=true"
    );
}
#[test]
fn source_decorator_placement_order_when_supplied() {
    let Ok(dir) = std::env::var("XYO_FALLEN_OAK_REFERENCE") else {
        return;
    };
    let names = ["north", "east", "south", "west", "up", "down"];
    let bits = [8, 16, 4, 1, 2, 0];
    let mut n = 0;
    for l in
        std::fs::read_to_string(std::path::Path::new(&dir).join("source-decorator-placement.tsv"))
            .unwrap()
            .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        assert_eq!(v[0], "P");
        let old = v[1].parse::<i32>().unwrap();
        let m = old.max(0) as u8;
        let support = v[2].parse::<u8>().unwrap();
        let yaw = v[3].parse::<f32>().unwrap();
        let pitch = v[4].parse::<f32>().unwrap();
        let face = names.iter().position(|&d| d == v[5]).unwrap();
        let replace = v[6] == "true";
        let mut order = crate::lichen::ordered_mc(yaw, pitch);
        if !replace {
            let first = [2, 3, 0, 1, 5, 4][face];
            let i = order.iter().position(|&d| d == first).unwrap();
            order[..=i].rotate_right(1)
        }
        let original = v[7]
            .strip_prefix('[')
            .unwrap()
            .strip_suffix(']')
            .unwrap()
            .split(", ")
            .collect::<Vec<_>>();
        assert_eq!(
            order.map(|d| names[d]).as_slice(),
            original.as_slice(),
            "{l}"
        );
        let next = order
            .into_iter()
            .find_map(|d| {
                let b = bits[d];
                (b != 0 && m & b == 0 && support & b != 0).then_some(i32::from(m | b))
            })
            .unwrap_or(old);
        assert_eq!(next, v[8].parse::<i32>().unwrap(), "{l}");
        n += 1;
    }
    assert_eq!(n, 2640);
    println!(
        "source_vine_place_contexts=2640 original_look_direction_order_and_face_selection_exact=true"
    );
}
