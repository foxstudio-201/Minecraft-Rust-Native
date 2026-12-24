//! Exact original oak leaf state IDs and 26.4.1 distance semantics.
//! The legacy native LEAVES maps to the existing default raw state 294.
use crate::{source_catalog, world::*};
pub const RAW_START: NativeId = 267;
pub const RAW_END: NativeId = 294;
pub const START: NativeId = source_catalog::BLOCK_BASE + RAW_START;
pub const END: NativeId = source_catalog::BLOCK_BASE + RAW_END;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leaf {
    pub distance: u8,
    pub persistent: bool,
    pub wet: bool,
}
pub fn profile(b: NativeId) -> Option<Leaf> {
    if b == LEAVES {
        return Some(Leaf {
            distance: 7,
            persistent: false,
            wet: false,
        });
    }
    if !(START..END).contains(&b) {
        return None;
    }
    let i = b - START;
    Some(Leaf {
        distance: (i / 4 + 1) as u8,
        persistent: i % 4 < 2,
        wet: i % 2 == 0,
    })
}
pub fn id(s: Leaf) -> NativeId {
    assert!((1..=7).contains(&s.distance));
    let raw = START
        + ((s.distance - 1) as NativeId) * 4
        + if s.persistent { 0 } else { 2 }
        + if s.wet { 0 } else { 1 };
    if raw == END { LEAVES } else { raw }
}
pub fn is_leaf(b: NativeId) -> bool {
    profile(b).is_some()
}
pub fn neighbor_distance(b: NativeId) -> u8 {
    if matches!(b, LOG | LOG_X | LOG_Z) {
        0
    } else {
        profile(b).map_or(7, |s| s.distance)
    }
}
pub fn source_distance(s: Leaf, neighbors: impl IntoIterator<Item = u8>) -> Leaf {
    let distance = neighbors
        .into_iter()
        .map(|n| n.saturating_add(1))
        .min()
        .unwrap_or(7)
        .min(7);
    Leaf { distance, ..s }
}
pub fn needs_tick(s: Leaf, changed_neighbor: u8) -> bool {
    s.distance != changed_neighbor.saturating_add(1)
}
pub fn decaying(s: Leaf) -> bool {
    !s.persistent && s.distance == 7
}
pub fn source_placement(wet: bool, neighbors: impl IntoIterator<Item = u8>) -> Leaf {
    source_distance(
        Leaf {
            distance: 7,
            persistent: true,
            wet,
        },
        neighbors,
    )
}
pub fn removal(s: Leaf) -> NativeId {
    if s.wet { WATER_START } else { AIR }
}
pub fn profile_key(s: Leaf) -> String {
    format!(
        "Block{{minecraft:oak_leaves}}[distance={},persistent={},waterlogged={}]",
        s.distance, s.persistent, s.wet
    )
}
pub fn parse_key(s: &str) -> Option<Leaf> {
    let x = s
        .strip_prefix("Block{minecraft:oak_leaves}[distance=")?
        .strip_suffix(']')?
        .split(',')
        .collect::<Vec<_>>();
    if x.len() != 3 {
        return None;
    }
    let s = Leaf {
        distance: x[0].parse().ok()?,
        persistent: x[1].strip_prefix("persistent=")?.parse().ok()?,
        wet: x[2].strip_prefix("waterlogged=")?.parse().ok()?,
    };
    (1..=7).contains(&s.distance).then_some(s)
}
#[test]
fn source_oak_leaf_states_when_supplied() {
    let Ok(d) = std::env::var("XYO_OAK_TREE_REFERENCE") else {
        return;
    };
    let data =
        std::fs::read_to_string(std::path::Path::new(&d).join("source-oak-leaf-life.tsv")).unwrap();
    let (mut states, mut distances, mut placements, mut removals) = (0, 0, 0, 0);
    for l in data.lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "S" => {
                let s = parse_key(v[2]).unwrap();
                let raw = v[1].parse::<NativeId>().unwrap();
                let b = id(s);
                assert_eq!(
                    if b == LEAVES {
                        RAW_END
                    } else {
                        b - source_catalog::BLOCK_BASE
                    },
                    raw
                );
                assert_eq!(profile(b), Some(s));
                assert_eq!(decaying(s), v[3].parse::<bool>().unwrap());
                assert_eq!(s.wet, v[4].contains("source=true"));
                states += 1;
            }
            "D" => {
                let s = parse_key(v[1]).unwrap();
                let other = if v[2] == "Block{minecraft:oak_log}[axis=y]"
                    || v[2] == "Block{minecraft:oak_wood}[axis=y]"
                {
                    0
                } else {
                    parse_key(v[2]).map_or(7, |n| n.distance)
                };
                assert_eq!(
                    profile_key(source_distance(s, [other, 7, 7, 7, 7, 7])),
                    v[4],
                    "{l}"
                );
                distances += 1;
            }
            "P" => {
                let n = if v[3] == "down" {
                    7
                } else if v[2] == "Block{minecraft:oak_log}[axis=y]" {
                    0
                } else {
                    parse_key(v[2]).map_or(7, |n| n.distance)
                };
                assert_eq!(
                    profile_key(source_placement(v[1].parse().unwrap(), [n, 7, 7, 7, 7, 7])),
                    v[4],
                    "{l}"
                );
                placements += 1;
            }
            "R" => {
                let s = parse_key(v[1]).unwrap();
                let expected = if decaying(s) {
                    if s.wet {
                        "Block{minecraft:water}[level=0]".into()
                    } else {
                        "Block{minecraft:air}".into()
                    }
                } else {
                    profile_key(s)
                };
                assert_eq!(expected, v[2], "{l}");
                removals += 1;
            }
            _ => panic!("{l}"),
        }
    }
    assert_eq!(
        (states, distances, placements, removals),
        (28, 1176, 36, 28)
    );
    println!(
        "source_oak_leaf_states={states} source_distance_updates={distances} source_placements={placements} source_random_decay={removals}"
    );
}

// Source leaf updates are normal scheduled block ticks with delay 1.
// Queue preserves insertion order and deduplicates identical block/position.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Queue {
    pub tick: u64,
    pub seq: u64,
    pending: std::collections::BTreeMap<(u64, u64), Pos>,
    positions: std::collections::BTreeSet<Pos>,
    pub tracked: std::collections::BTreeSet<Pos>,
}
impl Queue {
    pub fn schedule(&mut self, p: Pos) {
        if self.positions.insert(p) {
            let key = (self.tick + 1, self.seq);
            self.seq += 1;
            assert!(self.pending.insert(key, p).is_none());
        }
    }
    pub fn begin_tick(&mut self, loaded: impl Fn(Pos) -> bool) -> Vec<Pos> {
        self.tick += 1;
        let ready = self
            .pending
            .iter()
            .filter(|((due, _), p)| *due <= self.tick && loaded(**p))
            .map(|(&k, &p)| (k, p))
            .collect::<Vec<_>>();
        for (k, p) in &ready {
            self.pending.remove(k);
            self.positions.remove(p);
        }
        ready.into_iter().map(|(_, p)| p).collect()
    }
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
    pub fn active(&self) -> bool {
        self.seq != 0 || !self.tracked.is_empty()
    }
    pub fn track(&mut self, p: Pos, b: NativeId) {
        if profile(b).is_some_and(|v| !v.persistent) {
            self.tracked.insert(p);
        } else {
            self.tracked.remove(&p);
        }
    }
    pub fn encode(&self) -> String {
        let mut s = format!(
            "leaf_clock {} {} {} {}\n",
            self.tick,
            self.seq,
            self.pending.len(),
            self.tracked.len()
        );
        for (&(due, order), &(x, y, z)) in &self.pending {
            s.push_str(&format!("leaf_tick {x} {y} {z} {due} {order}\n"));
        }
        for &(x, y, z) in &self.tracked {
            s.push_str(&format!("leaf_random {x} {y} {z}\n"));
        }
        s
    }
    pub fn insert_loaded(&mut self, p: Pos, due: u64, order: u64) -> bool {
        if self.positions.contains(&p)
            || self.pending.contains_key(&(due, order))
            || order >= self.seq
        {
            return false;
        }
        self.positions.insert(p);
        self.pending.insert((due, order), p);
        true
    }
}
#[test]
fn leaf_queue_preserves_delay_order_and_dedup() {
    let mut q = Queue::default();
    q.schedule((2, 1, 0));
    q.schedule((1, 1, 0));
    q.schedule((2, 1, 0));
    assert_eq!(q.begin_tick(|_| true), vec![(2, 1, 0), (1, 1, 0)]);
    q.schedule((2, 1, 0));
    assert_eq!(q.begin_tick(|_| false), vec![]);
    q.schedule((1, 1, 0));
    assert_eq!(q.begin_tick(|_| true), vec![(2, 1, 0), (1, 1, 0)]);
    assert!(q.is_empty());
}

pub fn place(w: &mut World, clicked: Pos, face: Pos) -> bool {
    let replacing = crate::ice_placement::replaceable(w, clicked, LEAVES, face, true);
    let p = if replacing {
        clicked
    } else {
        (clicked.0 + face.0, clicked.1 + face.1, clicked.2 + face.2)
    };
    if !crate::ice_placement::replaceable(w, p, LEAVES, face, false) {
        return false;
    }
    let wet = matches!(
        fluid_state(w.get(p.0, p.1, p.2)),
        Some((crate::fluid::FluidKind::Water, 0))
    );
    let s = source_placement(
        wet,
        crate::ice_placement::DIRS
            .map(|(x, y, z)| neighbor_distance(w.get(p.0 + x, p.1 + y, p.2 + z))),
    );
    w.set(p, id(s))
}
pub fn with_water(b: NativeId, wet: bool) -> Option<NativeId> {
    let mut s = profile(b)?;
    s.wet = wet;
    Some(id(s))
}
