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

// Independently implemented Fancy Oak configured-feature behavior, validated by the installed source.
impl OakSpec {
    pub fn verify_fancy(r: &mut crate::assets::Reference) -> Result<(), String> {
        let v = r.base_json("data/minecraft/worldgen/feature/fancy_oak.json")?;
        if v != serde_json::json!({"type":"minecraft:tree","below_trunk_provider":"minecraft:soil_beneath_tree","decorators":[],"foliage_placer":{"type":"minecraft:fancy_foliage_placer","height":4,"offset":4,"radius":2},"foliage_provider":{"id":"minecraft:oak_leaves","properties":{"distance":"7","persistent":"false","waterlogged":"false"}},"ignore_vines":true,"minimum_size":{"type":"minecraft:two_layers_feature_size","limit":0,"min_clipped_height":4,"upper_size":0},"trunk_placer":{"type":"minecraft:fancy_trunk_placer","base_height":3,"height_rand_a":11,"height_rand_b":0},"trunk_provider":{"id":"minecraft:oak_log","properties":{"axis":"y"}}})
        {
            return Err("Unknown original fancy oak feature".into());
        }
        Ok(())
    }
    fn fancy_free(&self, b: NativeId) -> bool {
        self.valid(b) || matches!(b, LOG | LOG_X | LOG_Z)
    }
    fn fancy_line(a: Pos, b: Pos) -> Vec<Pos> {
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let dz = b.2 - a.2;
        let n = dx.abs().max(dy.abs()).max(dz.abs());
        if n == 0 {
            return vec![a];
        }
        (0..=n)
            .map(|i| {
                let at = |d: i32| (0.5f32 + i as f32 * (d as f32 / n as f32)).floor() as i32;
                (a.0 + at(dx), a.1 + at(dy), a.2 + at(dz))
            })
            .collect()
    }
    fn fancy_limb(
        &self,
        a: Pos,
        b: Pos,
        base: &impl Fn(Pos) -> NativeId,
        w: &mut BTreeMap<Pos, NativeId>,
    ) {
        for q in Self::fancy_line(a, b) {
            let old = w.get(&q).copied().unwrap_or_else(|| base(q));
            if !self.valid(old) {
                continue;
            }
            let dx = (q.0 - a.0).abs();
            let dz = (q.2 - a.2).abs();
            let id = if dx.max(dz) == 0 {
                LOG
            } else if dx >= dz {
                LOG_X
            } else {
                LOG_Z
            };
            w.insert(q, id);
        }
    }
    pub fn place_fancy(
        &self,
        p: Pos,
        r: &mut impl OreRandom,
        base: &impl Fn(Pos) -> NativeId,
        min: i32,
        max: i32,
    ) -> Option<BTreeMap<Pos, NativeId>> {
        let h = 3 + r.next_int(12) as i32 + r.next_int(1) as i32;
        if p.1 < min + 1 || p.1 + h + 1 > max {
            return None;
        }
        let mut free = h;
        for y in 0..=h + 1 {
            if !self.fancy_free(base((p.0, p.1 + y, p.2))) {
                free = y - 2;
                break;
            }
        }
        if free < h && free < 4 {
            return None;
        }
        let total = free + 2;
        let trunk = (total as f64 * 0.618).floor() as i32;
        let top = p.1 + trunk;
        let mut w = BTreeMap::new();
        let below = (p.0, p.1 - 1, p.2);
        if !self
            .below_preserve
            .contains(&crate::palette::game_state(base(below)).name)
        {
            w.insert(below, DIRT);
        }
        let mut clusters = vec![((p.0, p.1 + total - 5, p.2), top)];
        let tries = 1.min((1.382 + (total as f64 / 13.).powi(2)).floor() as i32);
        for layer in (0..=total - 5).rev() {
            if (layer as f32) < total as f32 * 0.3 {
                continue;
            }
            let half = total as f32 / 2.;
            let d = half - layer as f32;
            let shape = if d == 0. {
                half
            } else if d.abs() >= half {
                0.
            } else {
                (half * half - d * d).sqrt()
            } * 0.5;
            for _ in 0..tries {
                let radius = shape as f64 * (r.next_float() as f64 + 0.328);
                let angle = (r.next_float() * 2.) as f64 * std::f64::consts::PI;
                let x = (radius * angle.sin() + 0.5).floor() as i32;
                let z = (radius * angle.cos() + 0.5).floor() as i32;
                let q = (p.0 + x, p.1 + layer - 1, p.2 + z);
                let above = (q.0, q.1 + 5, q.2);
                if !Self::fancy_line(q, above)
                    .into_iter()
                    .all(|a| self.fancy_free(base(a)))
                {
                    continue;
                }
                let branch =
                    (q.1 as f64 - ((x * x + z * z) as f64).sqrt() * 0.381).min(top as f64) as i32;
                let a = (p.0, branch, p.2);
                if Self::fancy_line(a, q)
                    .into_iter()
                    .all(|v| self.fancy_free(base(v)))
                {
                    clusters.push((q, branch));
                }
            }
        }
        self.fancy_limb(p, (p.0, top, p.2), base, &mut w);
        for &(q, branch) in &clusters {
            let a = (p.0, branch, p.2);
            if a != q && (branch - p.1) as f64 >= total as f64 * 0.2 {
                self.fancy_limb(a, q, base, &mut w);
            }
        }
        for (q, branch) in clusters {
            if ((branch - p.1) as f64) < total as f64 * 0.2 {
                continue;
            }
            for y in (0..=4).rev() {
                let rad: i32 = if y == 0 || y == 4 { 2 } else { 3 };
                for x in -rad..=rad {
                    for z in -rad..=rad {
                        if (x.abs() as f32 + 0.5).powi(2) + (z.abs() as f32 + 0.5).powi(2)
                            > (rad * rad) as f32
                        {
                            continue;
                        }
                        let a = (q.0 + x, q.1 + y, q.2 + z);
                        let b = w.get(&a).copied().unwrap_or_else(|| base(a));
                        if self.valid(b) {
                            let wet =
                                matches!(fluid_state(b), Some((crate::fluid::FluidKind::Water, 0)));
                            w.insert(
                                a,
                                leaf::id(leaf::Leaf {
                                    distance: 7,
                                    persistent: false,
                                    wet,
                                }),
                            );
                        }
                    }
                }
            }
        }
        let mut queue = VecDeque::new();
        for (&q, &b) in &w {
            if matches!(b, LOG | LOG_X | LOG_Z) {
                queue.push_back((q, 0u8));
            }
        }
        while let Some((q, d)) = queue.pop_front() {
            if d >= 6 {
                continue;
            }
            for (dx, dy, dz) in crate::ice_placement::DIRS {
                let a = (q.0 + dx, q.1 + dy, q.2 + dz);
                if let Some(&b) = w.get(&a) {
                    if let Some(mut s) = leaf::profile(b) {
                        if s.distance > d + 1 {
                            s.distance = d + 1;
                            w.insert(a, leaf::id(s));
                            queue.push_back((a, d + 1));
                        }
                    }
                }
            }
        }
        Some(w)
    }
}
#[test]
fn source_fancy_oak_feature_fixture_when_supplied() {
    let Ok(d) = std::env::var("XYO_FANCY_OAK_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let spec = OakSpec::load(&mut r).unwrap();
    OakSpec::verify_fancy(&mut r).unwrap();
    let mut expected = BTreeMap::new();
    let mut got = BTreeMap::new();
    let mut count = 0;
    let mut writes = 0;
    let mut previous = String::new();
    for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-fancy-oak-feature.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "F" => {
                assert_eq!(got, expected, "{previous}");
                expected.clear();
                got.clear();
                let scene = v[1].parse::<i32>().unwrap();
                let seed = v[2].parse::<i64>().unwrap() as u64;
                let mut rng = crate::ore_feature::DecorationRandom::new(seed);
                let result = spec.place_fancy(
                    (0, 111, 0),
                    &mut rng,
                    &|a| fixture((a.0, a.1 - 111, a.2), scene),
                    -64,
                    320,
                );
                assert_eq!(result.is_some(), v[3].parse::<bool>().unwrap(), "{l}");
                if let Some(w) = result {
                    got = w
                        .into_iter()
                        .map(|(a, b)| ((a.0, a.1 - 111, a.2), b))
                        .filter(|(a, b)| fixture(*a, scene) != *b)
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
                        "Block{minecraft:oak_log}[axis=x]" => LOG_X,
                        "Block{minecraft:oak_log}[axis=z]" => LOG_Z,
                        "Block{minecraft:dirt}" => DIRT,
                        _ => panic!("{l}"),
                    }
                };
                expected.insert(
                    (
                        v[1].parse().unwrap(),
                        v[2].parse().unwrap(),
                        v[3].parse().unwrap(),
                    ),
                    b,
                );
                writes += 1;
            }
            _ => panic!("{l}"),
        }
    }
    assert_eq!(got, expected, "{previous}");
    assert_eq!((count, writes), (336, 40793));
    println!("source_fancy_oak_direct_runs={count} exact_source_writes={writes}");
}
// Original Fallen Oak feature: source data validation and a deterministic numerical model.
// Runtime placement is deliberately not connected until all decorator block states are playable.
impl OakSpec {
    pub fn verify_fallen(r: &mut crate::assets::Reference) -> Result<(), String> {
        let v = r.base_json("data/minecraft/worldgen/feature/fallen_oak_tree.json")?;
        if v != serde_json::json!({"type":"minecraft:fallen_tree","log_decorators":[{"type":"minecraft:attached_to_logs","block_provider":{"type":"minecraft:weighted","entries":[{"data":"minecraft:red_mushroom","weight":2},{"data":"minecraft:brown_mushroom","weight":1}]},"directions":["up"],"probability":0.1}],"log_length":{"type":"minecraft:uniform","max_inclusive":7,"min_inclusive":4},"stump_decorators":[{"type":"minecraft:trunk_vine"}],"trunk_provider":{"id":"minecraft:oak_log","properties":{"axis":"y"}}})
        {
            return Err("Unexpected fallen oak feature".into());
        }
        Ok(())
    }
    pub fn place_fallen(
        &self,
        p: Pos,
        r: &mut impl OreRandom,
        base: &impl Fn(Pos) -> NativeId,
        solid_top: &impl Fn(Pos) -> bool,
    ) -> BTreeMap<Pos, NativeId> {
        use crate::source_catalog::BLOCK_BASE as B;
        let mut w = BTreeMap::new();
        w.insert(p, LOG);
        for (dx, dz, id) in [(-1, 0, 10520), (1, 0, 10535), (0, -1, 10532), (0, 1, 10528)] {
            let a = (p.0 + dx, p.1, p.2 + dz);
            if r.next_int(3) > 0 && base(a) == AIR {
                w.insert(a, B + id);
            }
        }
        let (dx, dz) = [(0, -1), (1, 0), (0, 1), (-1, 0)][r.next_int(4) as usize];
        let count = 2 + r.next_int(4) as i32;
        let gap = 2 + r.next_int(2) as i32;
        let mut start = (p.0 + dx * gap, p.1 + 1, p.2 + dz * gap);
        let read = |a| w.get(&a).copied().unwrap_or_else(|| base(a));
        for _ in 0..6 {
            if self.valid(read(start)) && solid_top((start.0, start.1 - 1, start.2)) {
                break;
            }
            start.1 -= 1;
        }
        let mut logs = Vec::new();
        let mut ground_gap = 0;
        for i in 0..count {
            let a = (start.0 + i * dx, start.1, start.2 + i * dz);
            if !self.valid(read(a)) {
                return w;
            }
            if solid_top((a.0, a.1 - 1, a.2)) {
                ground_gap = 0
            } else {
                ground_gap += 1;
                if ground_gap > 2 {
                    return w;
                }
            }
            logs.push(a);
        }
        for &a in &logs {
            w.insert(a, if dx != 0 { LOG_X } else { LOG_Z });
        }
        // The original decorator receives a HashSet copied in bucket order, then stably sorts by Y.
        // The source feature contains at most five logs, so the initial Java bucket count stays at 16.
        logs.sort_by_key(|&(x, y, z)| {
            let h = y
                .wrapping_add(z.wrapping_mul(31))
                .wrapping_mul(31)
                .wrapping_add(x) as u32;
            (h ^ (h >> 16)) & 15
        });
        for i in (1..logs.len()).rev() {
            let j = r.next_int((i + 1) as u32) as usize;
            logs.swap(i, j);
        }
        for a in logs {
            let _dir = r.next_int(1);
            let b = (a.0, a.1 + 1, a.2);
            if r.next_float() <= 0.1 && w.get(&b).copied().unwrap_or_else(|| base(b)) == AIR {
                let raw = if r.next_int(3) < 2 { 3829 } else { 3828 };
                w.insert(b, B + raw);
            }
        }
        w
    }
}
#[test]
fn source_fallen_oak_feature_fixture_when_supplied() {
    let Ok(d) = std::env::var("XYO_FALLEN_OAK_REFERENCE") else {
        return;
    };
    use crate::source_catalog::BLOCK_BASE as B;
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let spec = OakSpec::load(&mut r).unwrap();
    OakSpec::verify_fallen(&mut r).unwrap();
    let mut expected = BTreeMap::new();
    let mut got = BTreeMap::new();
    let mut count = 0;
    let mut writes = 0;
    let mut previous = String::new();
    for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-fallen-oak-feature.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "F" => {
                assert_eq!(got, expected, "{previous}");
                expected.clear();
                got.clear();
                let scene = v[1].parse::<i32>().unwrap();
                let seed = v[2].parse::<i64>().unwrap() as u64;
                let mut rng = crate::ore_feature::DecorationRandom::new(seed);
                assert_eq!(v[3], "true");
                let base = |a: Pos| fixture((a.0 - 8, a.1 - 111, a.2 - 8), scene);
                let w = spec.place_fallen((8, 111, 8), &mut rng, &base, &|a| {
                    matches!(base(a), GRASS | STONE) || base(a) == terrain_id("podzol").unwrap()
                });
                got = w
                    .into_iter()
                    .filter(|(a, b)| base(*a) != *b)
                    .map(|(a, b)| ((a.0 - 8, a.1 - 111, a.2 - 8), b))
                    .collect();
                assert_eq!(rng.next_long() as i64, v[4].parse::<i64>().unwrap(), "{l}");
                assert_eq!(got.len(), v[5].parse::<usize>().unwrap(), "{l}");
                previous = l.to_owned();
                count += 1;
            }
            "B" => {
                let b = match v[4] {
                    "Block{minecraft:oak_log}[axis=y]" => LOG,
                    "Block{minecraft:oak_log}[axis=x]" => LOG_X,
                    "Block{minecraft:oak_log}[axis=z]" => LOG_Z,
                    "Block{minecraft:red_mushroom}" => B + 3829,
                    "Block{minecraft:brown_mushroom}" => B + 3828,
                    "Block{minecraft:vine}[east=true,north=false,south=false,up=false,west=false]" => {
                        B + 10520
                    }
                    "Block{minecraft:vine}[east=false,north=false,south=false,up=false,west=true]" => {
                        B + 10535
                    }
                    "Block{minecraft:vine}[east=false,north=false,south=true,up=false,west=false]" => {
                        B + 10532
                    }
                    "Block{minecraft:vine}[east=false,north=true,south=false,up=false,west=false]" => {
                        B + 10528
                    }
                    _ => panic!("{l}"),
                };
                expected.insert(
                    (
                        v[1].parse().unwrap(),
                        v[2].parse().unwrap(),
                        v[3].parse().unwrap(),
                    ),
                    b,
                );
                writes += 1;
            }
            _ => panic!("{l}"),
        }
    }
    assert_eq!(got, expected, "{previous}");
    assert_eq!((count, writes), (336, 2457));
    println!(
        "source_fallen_oak_direct_runs={count} source_writes={writes} source_rng_and_decorations_exact=true"
    );
}
