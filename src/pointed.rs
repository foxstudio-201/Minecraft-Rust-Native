//! Source 26.4.1 PointedDripstoneBlock/SpeleothemBlock. Registry IDs stay wide.
use crate::world::*;
pub const START: NativeId = crate::source_catalog::BLOCK_BASE + 35683;
pub const END: NativeId = START + 19;
pub const ITEM: NativeId = crate::source_catalog::ITEM_BASE + 1599;
pub const THICKNESS: [&str; 5] = ["tip_merge", "tip", "frustum", "middle", "base"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub up: bool,
    pub thickness: usize,
    pub wet: bool,
}
pub fn profile(b: NativeId) -> Option<Point> {
    if !(START..=END).contains(&b) {
        return None;
    };
    let n = b - START;
    Some(Point {
        up: n % 4 < 2,
        thickness: (n / 4) as usize,
        wet: n % 2 == 0,
    })
}
pub fn id(p: Point) -> NativeId {
    assert!(p.thickness < 5);
    START + p.thickness as NativeId * 4 + if p.up { 0 } else { 2 } + if p.wet { 0 } else { 1 }
}
pub fn key(p: Point) -> String {
    format!(
        "pointed_dripstone/{}/{}",
        if p.up { "up" } else { "down" },
        THICKNESS[p.thickness]
    )
}
// BlockBehaviour.Properties offsetType(XZ) uses Mth.getSeed(x,0,z) and f32 fractions before double operations.
pub fn offset((x, _, z): Pos) -> [f64; 3] {
    let n = crate::render::block_render_seed((x, 0, z));
    let d = |i: u32| (((n >> i & 15) as f32 / 15.) as f64 - 0.5) * 0.5;
    [d(0).clamp(-0.125, 0.125), 0., d(8).clamp(-0.125, 0.125)]
}
pub fn shape(p: Point, at: Pos) -> Box3 {
    shape_offset(p, offset(at))
}
pub fn shape_offset(p: Point, d: [f64; 3]) -> Box3 {
    let half = [3., 3., 4., 5., 6.][p.thickness] / 16.;
    let (lo, hi) = if p.thickness == 1 {
        if p.up {
            (0., 11. / 16.)
        } else {
            (5. / 16., 1.)
        }
    } else {
        (0., 1.)
    };
    (
        [(0.5 - half + d[0]) as f32, lo, (0.5 - half + d[2]) as f32],
        [(0.5 + half + d[0]) as f32, hi, (0.5 + half + d[2]) as f32],
    )
}
#[derive(Clone, Copy, Debug)]
struct Neighbor {
    up: bool,
    thickness: usize,
    same: bool,
}
fn neighbor_source_raw(raw: u32) -> Option<Neighbor> {
    let (n, same) = if (35683..=35702).contains(&raw) {
        (raw - 35683, true)
    } else if (35643..=35682).contains(&raw) {
        ((raw - 35643) % 20, false)
    } else {
        return None;
    };
    Some(Neighbor {
        up: n % 4 < 2,
        thickness: (n / 4) as usize,
        same,
    })
}
fn thickness(front: Option<Neighbor>, behind: Option<Neighbor>, up: bool, merge: bool) -> usize {
    if let Some(f) = front {
        if f.up != up && f.same {
            return if merge || f.thickness == 0 { 0 } else { 1 };
        };
        if f.up == up {
            return if f.thickness <= 1 {
                2
            } else if behind.is_some_and(|b| b.up == up) {
                3
            } else {
                4
            };
        }
    }
    1
}
fn can_survive(behind: Option<Neighbor>, sturdy: bool, up: bool) -> bool {
    sturdy || behind.is_some_and(|p| p.same && p.up == up)
}
fn by_id(b: NativeId) -> Option<Neighbor> {
    profile(b).map(|p| Neighbor {
        up: p.up,
        thickness: p.thickness,
        same: true,
    })
}
fn at(w: &World, p: Pos) -> NativeId {
    w.get(p.0, p.1, p.2)
}
fn vertical(p: Pos, up: bool) -> Pos {
    (p.0, p.1 + if up { 1 } else { -1 }, p.2)
}
pub(crate) fn supported(w: &World, p: Pos, up: bool) -> bool {
    let rear = vertical(p, !up);
    can_survive(
        by_id(at(w, rear)),
        crate::ice_placement::sturdy_face(w, rear, if up { 4 } else { 5 }),
        up,
    )
}
fn calc(w: &World, p: Pos, up: bool, merge: bool) -> usize {
    thickness(
        by_id(at(w, vertical(p, up))),
        by_id(at(w, vertical(p, !up))),
        up,
        merge,
    )
}
pub fn placement(w: &World, q: Pos, prefer_up: bool, merge: bool) -> Option<NativeId> {
    let up = if supported(w, q, prefer_up) {
        prefer_up
    } else if supported(w, q, !prefer_up) {
        !prefer_up
    } else {
        return None;
    };
    Some(id(Point {
        up,
        wet: at(w, q) == WATER_START,
        thickness: calc(w, q, up, merge),
    }))
}
pub fn place(w: &mut World, p: &Player, clicked: Pos, face: Pos) -> bool {
    let replace = crate::ice_placement::replaceable(w, clicked, ITEM, face, true);
    let q = if replace {
        clicked
    } else {
        (clicked.0 + face.0, clicked.1 + face.1, clicked.2 + face.2)
    };
    if !replace && !crate::ice_placement::replaceable(w, q, ITEM, face, false) {
        return false;
    };
    let old = at(w, q);
    let Some(b) = placement(w, q, p.pitch <= 0., p.pose != PlayerPose::Crouching) else {
        return false;
    };
    if !w.set(q, b) {
        return false;
    };
    if !crate::collision::pose_fits(w, p.physical_position(), p.pose) {
        w.set(q, old);
        return false;
    };
    true
}
// A support loss must be scheduled rather than silently replaced at the wrong tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Update {
    None,
    State(NativeId),
    LostSupport { delay: u8 },
}
pub fn neighbor(w: &World, p: Pos, b: NativeId, changed: Pos) -> Update {
    let Some(mut s) = profile(b) else {
        return Update::None;
    };
    if changed.0 != p.0 || changed.2 != p.2 || changed.1 == p.1 {
        return Update::None;
    };
    if changed == vertical(p, !s.up) && !supported(w, p, s.up) {
        return Update::LostSupport {
            delay: if s.up { 1 } else { 2 },
        };
    };
    s.thickness = calc(w, p, s.up, s.thickness == 0);
    let next = id(s);
    if next != b {
        Update::State(next)
    } else {
        Update::None
    }
}
#[test]
fn source_pointed_dripstone_geometry_and_context_when_supplied() {
    let Ok(d) = std::env::var("XYO_POINTED_REFERENCE") else {
        return;
    };
    let d = std::path::PathBuf::from(d);
    let rows = std::fs::read_to_string(d.join("source-pointed-dripstone-complete.tsv")).unwrap();
    let cat = crate::source_catalog::installed().unwrap();
    let (mut states, mut offsets, mut contexts) = (0, 0, 0);
    let p = (8, 101, 8);
    for l in rows.lines() {
        let f = l.split('\t').collect::<Vec<_>>();
        match f[0] {
            "S" => {
                let raw = f[1].parse::<u32>().unwrap();
                let s = profile(crate::source_catalog::BLOCK_BASE + raw).unwrap();
                let st = cat.source_block(id(s)).unwrap();
                assert_eq!(st.name, "minecraft:pointed_dripstone");
                assert_eq!(st.properties["vertical_direction"], f[2]);
                assert_eq!(st.properties["thickness"], f[3]);
                assert_eq!(st.properties["waterlogged"], f[4]);
                assert_eq!(s.wet, f[4] == "true");
                let (lo, hi) = shape(s, p);
                for (i, v) in f[8]
                    .split(',')
                    .map(|v| v.parse::<f64>().unwrap())
                    .enumerate()
                {
                    let a = if i < 3 { lo[i] } else { hi[i - 3] };
                    assert!((a as f64 - v).abs() < 1e-7, "{l}");
                }
                assert_eq!(f[8], f[9]);
                states += 1;
            }
            "O" => {
                let p = (
                    f[1].parse().unwrap(),
                    f[2].parse().unwrap(),
                    f[3].parse().unwrap(),
                );
                let off = offset(p);
                for i in 0..3 {
                    assert!(
                        (off[i] - f[i + 4].parse::<f64>().unwrap()).abs() < 1e-12,
                        "offset {l}"
                    );
                }
                offsets += 1;
            }
            "N" => {
                let d = f[1].parse::<u32>().unwrap();
                let u = f[2].parse::<u32>().unwrap();
                let up = f[3] == "up";
                let front = neighbor_source_raw(if up { u } else { d });
                let back = neighbor_source_raw(if up { d } else { u });
                let sturdy = if up { d } else { u } == 1;
                let valid = can_survive(back, sturdy, up);
                assert_eq!(valid, f[6] == "true", "{l}");
                assert_eq!(
                    THICKNESS[thickness(front, back, up, f[4] == "true")],
                    f[5],
                    "{l}"
                );
                let reverse = can_survive(front, if up { u } else { d } == 1, !up);
                let dir = if valid {
                    f[3]
                } else if reverse {
                    if up { "down" } else { "up" }
                } else {
                    "null"
                };
                assert_eq!(dir, f[7], "{l}");
                contexts += 1;
            }
            _ => {}
        }
    }
    assert_eq!((states, offsets, contexts), (20, 396, 15376));
    println!(
        "source_pointed_states={states} offsets={offsets} vertical_contexts={contexts} mixed_icicle_source_cases=true"
    );
}

#[test]
fn source_pointed_models_loot_and_rightclick_when_supplied() {
    let Ok(d) = std::env::var("XYO_POINTED_REFERENCE") else {
        return;
    };
    let d = std::path::PathBuf::from(d);
    let jar = std::env::var("XYO_REFERENCE_JAR").unwrap();
    let mut r = crate::assets::Reference::open(std::path::Path::new(&jar), None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut r);
    let atlas = crate::assets::build_atlas(&mut r, false).unwrap();
    let mut n = 0;
    let mut tools = 0;
    for up in [true, false] {
        for thickness in 0..5 {
            let p = Point {
                up,
                thickness,
                wet: false,
            };
            let m = &atlas.models[&key(p)];
            assert_eq!(m.len(), 4);
            assert!(m.iter().all(|q| q.cull_face.is_none() && q.shade == 1.));
            for wet in [true, false] {
                let b = id(Point { wet, ..p });
                assert_eq!(
                    crate::palette::native_projection(crate::palette::game_state(b)),
                    Some(b)
                );
                assert_eq!(loot.drops(b), Some(&[ItemStack::new(ITEM, 1)][..]));
                n += 1;
            }
        }
    }
    let txt = std::fs::read_to_string(d.join("source-pointed-dripstone-complete.tsv")).unwrap();
    for l in txt.lines() {
        let f = l.split('\t').collect::<Vec<_>>();
        if f[0] != "T" {
            continue;
        }
        let b = id(Point {
            up: true,
            thickness: 1,
            wet: false,
        });
        let item = if f[1] == "minecraft:air" {
            AIR
        } else {
            crate::craft::item_id(f[1]).unwrap()
        };
        if item != AIR {
            assert_eq!(
                crate::tool::profile_for(item, "minecraft:pointed_dripstone")
                    .unwrap()
                    .0,
                f[2].parse::<f32>().unwrap()
            );
            assert_eq!(
                loot.tool_drops_for(b, item),
                Some(&[ItemStack::new(ITEM, 1)][..])
            );
        }
        tools += 1;
    }
    assert_eq!(
        crate::source_catalog::installed()
            .unwrap()
            .source_item(ITEM),
        Some("minecraft:pointed_dripstone")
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
    p.x = 3.5;
    p.y = 2.;
    p.z = 4.5;
    p.yaw = 0.;
    p.pitch = -30.;
    p.motion_position = None;
    p.motion_velocity = None;
    p.selected = 0;
    for i in 0..37 {
        p.set_inventory_stack(i, ItemStack::EMPTY)
    }
    p.set_inventory_stack(27, ItemStack::new(ITEM, 3));
    w.set((3, 2, 1), STONE);
    w.set((3, 1, 2), STONE);
    let h = w
        .hit(p.eye(), p.direction(), 4.5)
        .expect("click actual stone");
    println!("clicked {:?} {:?}", h.block, h.face);
    assert!(w.interact_item(&mut p, true));
    let at = (
        h.block.0 + h.face.0,
        h.block.1 + h.face.1,
        h.block.2 + h.face.2,
    );
    let b = w.get(at.0, at.1, at.2);
    assert!(profile(b).is_some());
    assert_eq!(p.hotbar_counts[0], 2);
    assert_eq!(
        w.collision_boxes(at)[0],
        Some(shape(profile(b).unwrap(), at))
    );
    let path = std::env::temp_dir().join(format!("pointed-wide-model-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    let (w, p) = World::restore(&path).unwrap();
    assert_eq!(w.get(at.0, at.1, at.2), b);
    assert_eq!(p.hotbar[0], ITEM);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_pointed_models=10 quads=40 source_state_loot={n} source_tool_cases={tools} actual_rightclick=true save_reopen=true"
    );
}
#[test]
fn source_pointed_supportlife_when_supplied() {
    let Ok(d) = std::env::var("XYO_POINTED_REFERENCE") else {
        return;
    };
    let rows =
        std::fs::read_to_string(std::path::Path::new(&d).join("source-pointed-supportlife-v2.tsv"))
            .unwrap();
    let mut lines = rows.lines().peekable();
    let mut cases = 0;
    while let Some(l) = lines.next() {
        let f = l.split('\t').collect::<Vec<_>>();
        assert_eq!(f[0], "U");
        let up = f[1] == "up";
        let wet = f[2] == "true";
        let length = f[3].parse::<usize>().unwrap();
        let at = (8, 110, 8);
        let rear = vertical(at, !up);
        let mut w = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![STONE; 65],
            },
        );
        w.load_chunk((0, 0));
        w.set((8, 98, 8), STONE);
        w.set(rear, STONE);
        for i in 0..length {
            let q = (at.0, at.1 + (i as i32) * if up { 1 } else { -1 }, at.2);
            let t = if i == length - 1 {
                1
            } else if i == length - 2 {
                2
            } else {
                4
            };
            w.set(
                q,
                id(Point {
                    up,
                    wet,
                    thickness: t,
                }),
            );
        }
        w.set(rear, AIR);
        assert_eq!(w.falling.has_pointed_pending(at), f[4] == "true");
        let current = w.get(at.0, at.1, at.2);
        assert!(profile(current).is_some());
        if !up {
            w.advance_falling_tick();
            assert_eq!(w.get(at.0, at.1, at.2), current);
        }
        w.advance_falling_tick();
        assert_eq!(
            w.get(at.0, at.1, at.2),
            if f[5] == "89" { WATER_START } else { AIR }
        );
        assert_eq!(w.falling.bodies.len(), f[6].parse::<usize>().unwrap());
        assert_eq!(w.drops.len(), f[7].parse::<usize>().unwrap());
        for i in 0..w.falling.bodies.len() {
            let f = lines.next().unwrap().split('\t').collect::<Vec<_>>();
            assert_eq!(f[0], "F");
            assert_eq!(
                w.falling.bodies[i].b - crate::source_catalog::BLOCK_BASE,
                f[1].parse::<u32>().unwrap()
            );
            assert!((w.falling.bodies[i].y - f[2].parse::<f64>().unwrap()).abs() <= 0.041);
        }
        for _ in 0..w.drops.len() {
            let f = lines.next().unwrap().split('\t').collect::<Vec<_>>();
            assert_eq!(f[0], "D");
        }
        let summary = lines.next().unwrap().split('\t').collect::<Vec<_>>();
        assert_eq!(summary[0], "L");
        let dropped = summary[2].parse::<usize>().unwrap();
        if !up {
            for _ in 0..100 {
                w.advance_falling_tick();
            }
            assert_eq!(w.falling.bodies.len(), 0);
            assert_eq!(w.drops.len(), dropped);
            assert!(
                w.drops
                    .iter()
                    .all(|d| d.stack.id == ITEM && d.stack.count == 1)
            );
        }
        for _ in 0..dropped {
            assert!(lines.next().unwrap().starts_with("D\t"));
        }
        cases += 1;
    }
    assert_eq!(cases, 8);
    println!(
        "pointed_supportlife_source_cases={cases} source_up_delay1_down_delay2=true water_preserved=true down_falling_chain_and_loot=true"
    );
}

pub fn place_water(b: NativeId, source_water: bool) -> Option<NativeId> {
    let mut s = profile(b)?;
    if !source_water || s.wet {
        return None;
    };
    s.wet = true;
    Some(id(s))
}
pub fn pickup_water(b: NativeId, supported: bool) -> Option<NativeId> {
    let mut s = profile(b)?;
    if !s.wet {
        return None;
    };
    s.wet = false;
    Some(if supported { id(s) } else { AIR })
}
#[test]
fn source_pointed_water_when_supplied() {
    let Ok(d) = std::env::var("XYO_POINTED_REFERENCE") else {
        return;
    };
    let text =
        std::fs::read_to_string(std::path::Path::new(&d).join("source-pointed-water.tsv")).unwrap();
    let (mut w, mut b) = (0, 0);
    for l in text.lines() {
        let f = l.split('\t').collect::<Vec<_>>();
        let id = crate::source_catalog::BLOCK_BASE + f[1].parse::<u32>().unwrap();
        let support = f[2] == "true";
        match f[0] {
            "W" => {
                let source = f[3] == "0";
                assert_eq!(source, f[4] == "true");
                let actual = place_water(id, source);
                assert_eq!(actual.is_some(), f[5] == "true");
                assert_eq!(
                    actual.unwrap_or(id) - crate::source_catalog::BLOCK_BASE,
                    f[6].parse::<u32>().unwrap()
                );
                w += 1;
            }
            "B" => {
                let actual = pickup_water(id, support);
                assert_eq!(actual.is_some(), f[3] == "true");
                let value = actual.unwrap_or(id);
                assert_eq!(
                    if value == AIR {
                        0
                    } else {
                        value - crate::source_catalog::BLOCK_BASE
                    },
                    f[4].parse::<u32>().unwrap()
                );
                b += 1;
            }
            _ => panic!("{l}"),
        }
    }
    assert_eq!((w, b), (120, 40));
    println!(
        "source_pointed_water_cases={w} bucket_pickup_cases={b} unsupported_dry_removal_exact=true"
    );
}
