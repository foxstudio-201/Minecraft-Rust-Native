// Source waterlogging and bonemeal spreading for actual GlowLichenBlock.
use crate::{
    lichen::{self, DIRS, OPPOSITE},
    world::*,
};
use std::{collections::BTreeMap, path::PathBuf};
pub const BONE_MEAL: NativeId = crate::source_catalog::ITEM_BASE + 1239;
pub fn place_water(id: NativeId, source: bool) -> Option<NativeId> {
    let p = lichen::profile(id)?;
    if source && !p.wet {
        Some(lichen::state(p.mask, true))
    } else {
        None
    }
}
pub fn pickup_water(id: NativeId, all_support: bool) -> Option<NativeId> {
    let p = lichen::profile(id)?;
    if !p.wet {
        return None;
    }
    Some(if p.mask == 0 || !all_support {
        AIR
    } else {
        lichen::state(p.mask, false)
    })
}
pub fn support_all(w: &World, p: Pos, mask: u8) -> bool {
    mask != 0
        && DIRS.iter().enumerate().all(|(f, &d)| {
            mask & (1 << f) == 0
                || lichen::support_face(w, (p.0 + d.0, p.1 + d.1, p.2 + d.2), f) == Some(true)
        })
}
fn at(p: Pos, d: usize) -> Pos {
    let v = DIRS[d];
    (p.0 + v.0, p.1 + v.1, p.2 + v.2)
}
pub struct SourceLegacy {
    state: u64,
}
impl SourceLegacy {
    pub fn new(seed: i64) -> Self {
        Self {
            state: (seed as u64 ^ 0x5deece66d) & ((1u64 << 48) - 1),
        }
    }
    fn bits(&mut self, n: u32) -> u32 {
        self.state = (self.state.wrapping_mul(0x5deece66d).wrapping_add(11)) & ((1u64 << 48) - 1);
        (self.state >> (48 - n)) as u32
    }
    fn next_int(&mut self, b: u32) -> u32 {
        assert!(b > 0);
        if b.is_power_of_two() {
            return ((b as u64 * self.bits(31) as u64) >> 31) as u32;
        }
        loop {
            let n = self.bits(31);
            let v = n % b;
            if (n.wrapping_sub(v).wrapping_add(b - 1) as i32) >= 0 {
                return v;
            }
        }
    }
    pub fn next_long(&mut self) -> u64 {
        let hi = self.bits(32) as i32 as i64;
        let lo = self.bits(32) as i32 as i64;
        (hi << 32).wrapping_add(lo) as u64
    }
}
fn shuffled(r: &mut SourceLegacy) -> [usize; 6] {
    let mut dirs = [5, 4, 0, 2, 3, 1];
    for i in (1..6).rev() {
        dirs.swap(i, r.next_int(i as u32 + 1) as usize)
    }
    dirs
}
fn spread_face(
    p: Pos,
    mask: u8,
    from: usize,
    to: usize,
    read: &impl Fn(Pos) -> NativeId,
    support: &impl Fn(Pos, usize) -> bool,
) -> Option<(Pos, NativeId)> {
    if to == from || to == OPPOSITE[from] || mask & (1 << from) == 0 || mask & (1 << to) != 0 {
        return None;
    }
    for (q, f) in [
        (p, to),
        (at(p, to), from),
        (at(at(p, to), from), OPPOSITE[to]),
    ] {
        let b = read(q);
        if b != AIR && b != WATER_START && !lichen::is_lichen(b) {
            continue;
        }
        let old = lichen::profile(b);
        let m = old.map_or(0, |x| x.mask);
        if m & (1 << f) != 0 || !support(at(q, f), f) {
            continue;
        }
        let wet = b == WATER_START || old.is_some_and(|x| x.wet);
        return Some((q, lichen::state(m | 1 << f, wet)));
    }
    None
}
pub fn valid(
    p: Pos,
    mask: u8,
    read: &impl Fn(Pos) -> NativeId,
    support: &impl Fn(Pos, usize) -> bool,
) -> bool {
    // Source anyMatch is independent of iteration order, and does not consume RNG.
    (0..6).any(|from| (0..6).any(|to| spread_face(p, mask, from, to, read, support).is_some()))
}
pub fn apply(
    p: Pos,
    mask: u8,
    r: &mut SourceLegacy,
    read: &impl Fn(Pos) -> NativeId,
    support: &impl Fn(Pos, usize) -> bool,
) -> Option<(Pos, NativeId)> {
    for from in shuffled(r) {
        if mask & (1 << from) == 0 {
            continue;
        }
        for to in shuffled(r) {
            if let Some(v) = spread_face(p, mask, from, to, read, support) {
                return Some(v);
            }
        }
    }
    None
}
pub fn fertilize(w: &mut World, p: Pos, seed: i64) -> bool {
    let Some(l) = lichen::profile(w.get(p.0, p.1, p.2)) else {
        return false;
    };
    let read = |q: Pos| w.get(q.0, q.1, q.2);
    let support = |q, f| lichen::support_face(w, q, f) == Some(true);
    if !valid(p, l.mask, &read, &support) {
        return false;
    }
    let mut r = SourceLegacy::new(seed);
    if let Some((q, b)) = apply(p, l.mask, &mut r, &read, &support) {
        return w.set(q, b);
    }
    false
}
#[test]
fn source_lichen_fluid_bonemeal_when_supplied() {
    let Ok(dir) = std::env::var("XYO_LICHEN_INTERACTIONS") else {
        return;
    };
    let txt =
        std::fs::read_to_string(PathBuf::from(dir).join("source-lichen-interactions.tsv")).unwrap();
    let mut water = 0;
    let mut buckets = 0;
    let mut bone = 0;
    for l in txt.lines() {
        let f = l.split('\t').collect::<Vec<_>>();
        let mask = f[1].parse::<u8>().unwrap();
        let wet = f[2] == "true";
        let id = lichen::state(mask, wet);
        match f[0] {
            "W" => {
                let source = f[3] == "0";
                assert_eq!(source, f[4] == "true", "{l}");
                let result = place_water(id, source);
                assert_eq!(result.is_some(), f[5] == "true", "{l}");
                assert_eq!(
                    result.unwrap_or(id) - crate::source_catalog::BLOCK_BASE,
                    f[6].parse::<NativeId>().unwrap(),
                    "{l}"
                );
                water += 1;
            }
            "B" => {
                let result = pickup_water(id, true);
                assert_eq!(result.is_some(), f[3] == "true");
                let out = result.unwrap_or(id);
                let raw = if out == AIR {
                    0
                } else {
                    out - crate::source_catalog::BLOCK_BASE
                };
                assert_eq!(raw, f[4].parse::<NativeId>().unwrap(), "{l}");
                buckets += 1;
            }
            "M" => {
                let scene = f[3].parse::<u8>().unwrap();
                let seed = f[4].parse::<i64>().unwrap();
                let mut m = BTreeMap::new();
                let p = (0, 0, 0);
                for i in 0..6 {
                    if mask & (1 << i) != 0 {
                        m.insert(at(p, i), STONE);
                    }
                }
                if scene == 1 {
                    for i in 0..6 {
                        m.insert(at(p, i), STONE);
                    }
                }
                if scene == 2 || scene == 3 {
                    for x in -1..=1 {
                        for z in -1..=1 {
                            m.insert((x, -1, z), STONE);
                        }
                    }
                }
                if scene == 3 {
                    for x in -1..=1 {
                        for z in -1..=1 {
                            m.insert((x, 0, z), WATER_START);
                        }
                    }
                }
                if scene == 4 {
                    for y in -1..=1 {
                        for z in -1..=1 {
                            m.insert((-1, y, z), STONE);
                        }
                    }
                }
                if scene == 5 {
                    for i in 0..6 {
                        if mask & (1 << i) == 0 {
                            m.insert(at(p, i), DIRT);
                        }
                    }
                }
                for i in 0..6 {
                    if mask & (1 << i) != 0 {
                        m.insert(at(p, i), STONE);
                    }
                }
                m.insert(p, id);
                let read = |p| m.get(&p).copied().unwrap_or(AIR);
                let support = |p, f| lichen::support_id(read(p), f) == Some(true);
                let ok = valid(p, mask, &read, &support);
                assert_eq!(ok, f[5] == "true", "valid {l}");
                assert_eq!(f[6], "true");
                let mut r = SourceLegacy::new(seed);
                if ok {
                    if let Some((q, b)) = apply(p, mask, &mut r, &read, &support) {
                        m.insert(q, b);
                    }
                }
                assert_eq!(
                    r.next_long(),
                    f[7].parse::<i64>().unwrap() as u64,
                    "RNG {l}"
                );
                let actual = m
                    .into_iter()
                    .filter(|(_, b)| lichen::is_lichen(*b))
                    .map(|((x, y, z), b)| {
                        format!("{x},{y},{z},{}", b - crate::source_catalog::BLOCK_BASE)
                    })
                    .collect::<Vec<_>>()
                    .join(";");
                assert_eq!(actual, f[8], "{l}");
                bone += 1;
            }
            _ => panic!("Unknown source row {l}"),
        }
    }
    assert_eq!((water, buckets, bone), (384, 128, 720));
    println!(
        "source_lichen_waterlog={water} source_lichen_bucket_pickup={buckets} source_lichen_bonemeal={bone} rng_cells_exact=true"
    );
}
#[test]
fn source_lichen_bucket_context_when_supplied() {
    let Ok(dir) = std::env::var("XYO_LICHEN_INTERACTIONS") else {
        return;
    };
    let txt =
        std::fs::read_to_string(PathBuf::from(dir).join("source-lichen-bucket-use.tsv")).unwrap();
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let mut player = w.spawn();
    player.yaw = -180.;
    player.pitch = 0.;
    let p = (0, 3, 0);
    let mut empty = 0;
    let mut ctx = 0;
    for l in txt.lines() {
        let f = l.split('\t').collect::<Vec<_>>();
        match f[0] {
            "E" => {
                let mask = f[1].parse::<u8>().unwrap();
                let wet = f[2] == "true";
                let b = lichen::state(mask, wet);
                let result = crate::fluid::bucket_empty(WATER_BUCKET, b, false);
                assert_eq!(result.is_some(), f[3] == "true", "{l}");
                assert_eq!(
                    result.unwrap() - crate::source_catalog::BLOCK_BASE,
                    f[4].parse::<NativeId>().unwrap(),
                    "{l}"
                );
                empty += 1;
            }
            "P" => {
                let face = f[1].parse::<usize>().unwrap();
                let kind = f[2].parse::<usize>().unwrap();
                let q = at(p, face);
                for x in -1..=1 {
                    for y in 2..=4 {
                        for z in -1..=1 {
                            w.set((x, y, z), AIR);
                        }
                    }
                }
                w.set(p, STONE);
                let b = [
                    AIR,
                    WATER_START,
                    WATER_START + 3,
                    LAVA_START,
                    SHORT_GRASS,
                    STONE,
                ][kind];
                w.set(q, b);
                let ok = lichen::place(&mut w, &player, p, DIRS[face]);
                assert_eq!(ok, f[3] == "true", "{l}");
                if ok {
                    assert_eq!(
                        w.get(q.0, q.1, q.2) - crate::source_catalog::BLOCK_BASE,
                        f[4].parse::<NativeId>().unwrap(),
                        "{l}"
                    );
                }
                ctx += 1;
            }
            _ => panic!("{l}"),
        }
    }
    assert_eq!((empty, ctx), (126, 36));
    println!("source_lichen_bucket_empty={empty} source_placement_context={ctx} exact=true");
}
#[test]
fn actual_lichen_buckets_and_bonemeal_when_supplied() {
    let Ok(_) = std::env::var("XYO_LICHEN_INTERACTIONS") else {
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
    let mut p = w.spawn();
    p.x = 0.5;
    p.y = 2.;
    p.z = 3.5;
    p.yaw = 0.;
    p.pitch = 0.;
    p.motion_position = None;
    p.motion_velocity = None;
    p.selected = 0;
    for i in 0..37 {
        p.set_inventory_stack(i, ItemStack::EMPTY)
    }
    let target = (0, 3, 1);
    w.set((0, 3, 0), STONE);
    w.set((1, 3, 1), STONE);
    w.set(target, lichen::state(3, false));
    p.set_inventory_stack(27, ItemStack::new(WATER_BUCKET, 1));
    assert!(w.interact_item(&mut p, true));
    assert_eq!(w.get(0, 3, 1), lichen::state(3, true));
    assert_eq!(p.hotbar[0], BUCKET);
    assert!(w.interact_item(&mut p, true));
    assert_eq!(w.get(0, 3, 1), lichen::state(3, false));
    assert_eq!(p.hotbar[0], WATER_BUCKET);
    assert!(w.interact_item(&mut p, true));
    p.set_inventory_stack(27, ItemStack::new(WATER_BUCKET, 1));
    assert!(w.interact_item(&mut p, true));
    assert_eq!(w.get(0, 3, 1), lichen::state(3, true));
    assert_eq!(p.hotbar[0], BUCKET);
    p.set_inventory_stack(27, ItemStack::new(BONE_MEAL, 2));
    assert!(w.interact_item(&mut p, true));
    assert_eq!(p.hotbar_counts[0], 1);
    let count = (-2..=2)
        .flat_map(|x| (1..=5).flat_map(move |y| (-1..=3).map(move |z| (x, y, z))))
        .filter_map(|(x, y, z)| lichen::profile(w.get(x, y, z)))
        .map(|l| l.mask.count_ones())
        .sum::<u32>();
    assert_eq!(count, 3);
    let path = std::env::temp_dir().join(format!(
        "xyocraft-lichen-water-bone-{}.xyo",
        std::process::id()
    ));
    w.save(&path, &p).unwrap();
    let (r, q) = World::restore(&path).unwrap();
    assert_eq!(q.hotbar[0], BONE_MEAL);
    assert_eq!(q.hotbar_counts[0], 1);
    assert_eq!(r.get(0, 3, 1), w.get(0, 3, 1));
    std::fs::remove_file(path).unwrap();
    println!(
        "actual_lichen_bucket_wet_dry_wet_again=true wet_full_bucket_consumed=true bonemeal_rightclick_one=true saved_wide_item=true"
    );
}
