//! Original simple oak configured feature (no bee decorator/fancy trunk).
//! Source data and direct Java oracle are separately verified; no natural
//! tree selector is enabled by this module alone.
use crate::{oak_leaves as leaf, ore_feature::OreRandom, world::*};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
pub struct OakSpec {
    replace: BTreeSet<String>,
    below_preserve: BTreeSet<String>,
}
fn tag(
    r: &mut crate::assets::Reference,
    name: &str,
    s: &mut BTreeSet<String>,
    seen: &mut BTreeSet<String>,
) -> Result<(), String> {
    if !seen.insert(name.into()) {
        return Ok(());
    }
    let v = r.base_json(&format!("data/minecraft/tags/block/{name}.json"))?;
    for item in v["values"].as_array().ok_or("Invalid oak block tag")? {
        let text = item.as_str().ok_or("Unsupported oak tag entry")?;
        if let Some(name) = text.strip_prefix("#minecraft:") {
            tag(r, name, s, seen)?
        } else if text.starts_with("minecraft:") {
            s.insert(text.into());
        } else {
            return Err("Unsupported oak namespace".into());
        }
    }
    Ok(())
}
impl OakSpec {
    pub fn load(r: &mut crate::assets::Reference) -> Result<Self, String> {
        let oak = r.base_json("data/minecraft/worldgen/feature/oak.json")?;
        if oak
            != serde_json::json!({"type":"minecraft:tree","below_trunk_provider":"minecraft:soil_beneath_tree","decorators":[],"foliage_placer":{"type":"minecraft:blob_foliage_placer","height":3,"offset":0,"radius":2},"foliage_provider":{"id":"minecraft:oak_leaves","properties":{"distance":"7","persistent":"false","waterlogged":"false"}},"ignore_vines":true,"minimum_size":{"type":"minecraft:two_layers_feature_size"},"trunk_placer":{"type":"minecraft:straight_trunk_placer","base_height":4,"height_rand_a":2,"height_rand_b":0},"trunk_provider":{"id":"minecraft:oak_log","properties":{"axis":"y"}}})
        {
            return Err("Unknown oak configured feature".into());
        }
        let soil =
            r.base_json("data/minecraft/worldgen/block_state_provider/soil_beneath_tree.json")?;
        if soil
            != serde_json::json!({"type":"minecraft:rule_based","rules":[{"if_true":{"type":"minecraft:not","predicate":{"type":"minecraft:matching_block_tag","tag":"minecraft:cannot_replace_below_tree_trunk"}},"then":{"id":"minecraft:dirt"}}]})
        {
            return Err("Unknown source tree soil provider".into());
        }
        let mut replace = BTreeSet::new();
        let mut below_preserve = BTreeSet::new();
        tag(
            r,
            "replaceable_by_trees",
            &mut replace,
            &mut BTreeSet::new(),
        )?;
        tag(
            r,
            "cannot_replace_below_tree_trunk",
            &mut below_preserve,
            &mut BTreeSet::new(),
        )?;
        Ok(Self {
            replace,
            below_preserve,
        })
    }
    fn valid(&self, b: NativeId) -> bool {
        b == AIR || self.replace.contains(&crate::palette::game_state(b).name)
    }
    pub fn place(
        &self,
        p: Pos,
        r: &mut impl OreRandom,
        base: &impl Fn(Pos) -> NativeId,
        min: i32,
        max: i32,
    ) -> Option<BTreeMap<Pos, NativeId>> {
        let h = 4 + r.next_int(3) as i32 + r.next_int(1) as i32;
        if p.1 < min + 1 || p.1 + h + 1 > max {
            return None;
        }
        for y in 0..=h + 1 {
            let radius = if y < 1 { 0 } else { 1 };
            for x in -radius..=radius {
                for z in -radius..=radius {
                    if !self.valid(base((p.0 + x, p.1 + y, p.2 + z))) {
                        return None;
                    }
                }
            }
        }
        let mut w = BTreeMap::new();
        let below = (p.0, p.1 - 1, p.2);
        if !self
            .below_preserve
            .contains(&crate::palette::game_state(base(below)).name)
        {
            w.insert(below, DIRT);
        }
        let mut logs = Vec::new();
        for y in 0..h {
            let q = (p.0, p.1 + y, p.2);
            if self.valid(base(q)) {
                w.insert(q, LOG);
                logs.push(q);
            }
        }
        for y in (0i32..=0).rev().chain((-3i32..=-1).rev()) {
            let rad = (1 - y / 2).max(0);
            for x in -rad..=rad {
                for z in -rad..=rad {
                    if x.abs() == rad && z.abs() == rad && (r.next_int(2) == 0 || y == 0) {
                        continue;
                    }
                    let q = (p.0 + x, p.1 + h + y, p.2 + z);
                    let b = w.get(&q).copied().unwrap_or_else(|| base(q));
                    if !self.valid(b) {
                        continue;
                    }
                    let wet = matches!(fluid_state(b), Some((crate::fluid::FluidKind::Water, 0)));
                    w.insert(
                        q,
                        leaf::id(leaf::Leaf {
                            distance: 7,
                            persistent: false,
                            wet,
                        }),
                    );
                }
            }
        }
        let mut queue = VecDeque::new();
        for q in logs {
            queue.push_back((q, 0u8))
        }
        while let Some((q, dist)) = queue.pop_front() {
            if dist >= 6 {
                continue;
            }
            for (dx, dy, dz) in crate::ice_placement::DIRS {
                let n = (q.0 + dx, q.1 + dy, q.2 + dz);
                if let Some(&b) = w.get(&n) {
                    if let Some(mut s) = leaf::profile(b) {
                        if s.distance > dist + 1 {
                            s.distance = dist + 1;
                            w.insert(n, leaf::id(s));
                            queue.push_back((n, dist + 1));
                        }
                    }
                }
            }
        }
        Some(w)
    }
}
#[cfg(test)]
fn fixture(p: Pos, scene: i32) -> NativeId {
    let (x, y, z) = p;
    if y == -1 {
        return if x == 0 && z == 0 && scene == 3 {
            STONE
        } else if x == 0 && z == 0 && scene == 4 {
            terrain_id("podzol").unwrap()
        } else {
            GRASS
        };
    }
    if scene == 1 && p == (0, 3, 0) || scene == 2 && p == (2, 4, 0) {
        return STONE;
    }
    if scene == 5 && p == (0, 0, 0) {
        return WATER_START;
    }
    if scene == 6 && p == (0, 0, 0) {
        return SAPLING_STAGE0;
    }
    AIR
}
#[test]
fn source_oak_feature_fixture_when_supplied() {
    let Ok(d) = std::env::var("XYO_OAK_TREE_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let spec = OakSpec::load(&mut r).unwrap();
    let mut expected = BTreeMap::new();
    let mut got = BTreeMap::new();
    let mut count = 0;
    let mut writes = 0;
    let mut previous = String::new();
    let finish =
        |a: &BTreeMap<Pos, NativeId>, b: &BTreeMap<Pos, NativeId>, p: &str| assert_eq!(b, a, "{p}");
    for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-oak-feature.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "F" => {
                finish(&expected, &got, &previous);
                expected.clear();
                got.clear();
                let scene = v[1].parse::<i32>().unwrap();
                let seed = v[2].parse::<i64>().unwrap() as u64;
                let mut rng = crate::ore_feature::DecorationRandom::new(seed);
                let result = spec.place((0, 0, 0), &mut rng, &|p| fixture(p, scene), -64, 320);
                assert_eq!(result.is_some(), v[3].parse::<bool>().unwrap(), "{l}");
                if let Some(w) = result {
                    got = w
                        .into_iter()
                        .filter(|(p, b)| fixture(*p, scene) != *b)
                        .collect()
                }
                assert_eq!(rng.next_long() as i64, v[4].parse::<i64>().unwrap(), "{l}");
                assert_eq!(got.len(), v[5].parse::<usize>().unwrap(), "{l}");
                previous = l.to_owned();
                count += 1;
            }
            "B" => {
                let b = if let Some(s) = leaf::parse_key(v[4]) {
                    leaf::id(s)
                } else {
                    match v[4] {
                        "Block{minecraft:oak_log}[axis=y]" => LOG,
                        "Block{minecraft:dirt}" => DIRT,
                        _ => panic!("{l}"),
                    }
                };
                let p = (
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                );
                expected.insert(p, b);
                writes += 1;
            }
            _ => panic!("{l}"),
        }
    }
    finish(&expected, &got, &previous);
    assert_eq!((count, writes), (336, 14617));
    println!("source_oak_direct_runs={count} exact_source_writes={writes}");
}
