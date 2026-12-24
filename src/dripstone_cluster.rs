//! Original 26.4.1 SpeleothemClusterFeature, Overworld stage7 index8.
use crate::{ore_feature::OreRandom, world::*};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone)]
pub struct ClusterGen {
    biomes: BTreeSet<String>,
}
pub(crate) struct Normal {
    pub(crate) cached: Option<f64>,
}
impl Normal {
    fn gaussian(&mut self, r: &mut impl OreRandom) -> f64 {
        if let Some(v) = self.cached.take() {
            return v;
        }
        loop {
            let a = 2. * r.next_double() - 1.;
            let b = 2. * r.next_double() - 1.;
            let q = a * a + b * b;
            if q >= 1. || q == 0. {
                continue;
            }
            let d = (-2. * q.ln() / q).sqrt();
            self.cached = Some(b * d);
            return a * d;
        }
    }
    pub(crate) fn sample(
        &mut self,
        r: &mut impl OreRandom,
        mean: f32,
        dev: f32,
        lo: f32,
        hi: f32,
    ) -> f32 {
        (mean + self.gaussian(r) as f32 * dev).clamp(lo, hi)
    }
}
fn read(base: &impl Fn(Pos) -> NativeId, w: &BTreeMap<Pos, NativeId>, p: Pos) -> NativeId {
    w.get(&p).copied().unwrap_or_else(|| base(p))
}
fn set(w: &mut BTreeMap<Pos, NativeId>, allow: &impl Fn(Pos) -> bool, p: Pos, b: NativeId) {
    if allow(p) {
        w.insert(p, b);
    }
}
fn y(p: Pos, v: i32) -> Pos {
    (p.0, v, p.2)
}
fn dy(p: Pos, d: i32) -> Pos {
    (p.0, p.1 + d, p.2)
}
fn water(b: NativeId) -> bool {
    fluid_state(b).is_some_and(|(k, _)| k == crate::fluid::FluidKind::Water)
}
fn anywater(b: NativeId) -> bool {
    contained_fluid(b).is_some_and(|(k, _)| k == crate::fluid::FluidKind::Water)
}
fn lava(b: NativeId) -> bool {
    fluid_state(b).is_some_and(|(k, _)| k == crate::fluid::FluidKind::Lava)
}
fn empty(b: NativeId) -> bool {
    b == AIR || water(b)
}
fn stone(b: NativeId) -> bool {
    block_valid(b)
        && matches!(
            crate::palette::game_state(b).name.as_str(),
            "minecraft:stone"
                | "minecraft:granite"
                | "minecraft:diorite"
                | "minecraft:andesite"
                | "minecraft:tuff"
                | "minecraft:deepslate"
        )
}
fn anchor(b: NativeId) -> bool {
    stone(b) || b == crate::dripstone::BLOCK
}
fn range(r: &mut impl OreRandom, a: i32, b: i32) -> i32 {
    a + r.next_int((b - a + 1) as u32) as i32
}
fn can_pool(base: &impl Fn(Pos) -> NativeId, w: &BTreeMap<Pos, NativeId>, p: Pos) -> bool {
    let b = read(base, w, p);
    if water(b)
        || b == crate::dripstone::BLOCK
        || crate::pointed::profile(b).is_some()
        || anywater(read(base, w, dy(p, 1)))
    {
        return false;
    }
    [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, -1, 0)]
        .iter()
        .all(|&(x, y, z)| {
            let b = read(base, w, (p.0 + x, p.1 + y, p.2 + z));
            stone(b) || anywater(b)
        })
}
fn layer(
    base: &impl Fn(Pos) -> NativeId,
    w: &mut BTreeMap<Pos, NativeId>,
    allow: &impl Fn(Pos) -> bool,
    mut p: Pos,
    step: i32,
    h: i32,
) {
    for _ in 0..h {
        if !stone(read(base, w, p)) {
            break;
        }
        set(w, allow, p, crate::dripstone::BLOCK);
        p.1 += step;
    }
}
fn avail(
    base: &impl Fn(Pos) -> NativeId,
    w: &BTreeMap<Pos, NativeId>,
    mut p: Pos,
    step: i32,
    h: i32,
) -> i32 {
    let mut n = 0;
    while n < h && empty(read(base, w, p)) {
        n += 1;
        p.1 += step;
    }
    n
}
fn grow(
    base: &impl Fn(Pos) -> NativeId,
    w: &mut BTreeMap<Pos, NativeId>,
    allow: &impl Fn(Pos) -> bool,
    mut p: Pos,
    step: i32,
    h: i32,
    merge: bool,
) {
    if !anchor(read(base, w, dy(p, -step))) {
        return;
    }
    for i in (1..=h).rev() {
        let thickness = if i == 2 {
            2
        } else if i == 1 {
            if merge { 0 } else { 1 }
        } else if i == h {
            4
        } else {
            3
        };
        let wet = anywater(read(base, w, p));
        set(
            w,
            allow,
            p,
            crate::pointed::id(crate::pointed::Point {
                up: step > 0,
                thickness,
                wet,
            }),
        );
        p.1 += step;
    }
}
fn height(r: &mut impl OreRandom, n: &mut Normal, x: i32, z: i32, density: f32, max: i32) -> i32 {
    if r.next_float() > density {
        return 0;
    }
    let bias = (max as f64 / 2. * (1. - ((x.abs() + z.abs()) as f64 / 8.).clamp(0., 1.))) as f32;
    n.sample(r, bias, 3., 0., max as f32) as i32
}
#[allow(clippy::too_many_arguments)]
fn column(
    r: &mut impl OreRandom,
    n: &mut Normal,
    base: &impl Fn(Pos) -> NativeId,
    w: &mut BTreeMap<Pos, NativeId>,
    allow: &impl Fn(Pos) -> bool,
    p: Pos,
    x: i32,
    z: i32,
    wet: f32,
    chance: f64,
    h: i32,
    density: f32,
) {
    if !empty(read(base, w, p)) {
        return;
    }
    let scan = |step: i32| {
        let mut q = p;
        for _ in 1..12 {
            if !empty(read(base, w, q)) {
                break;
            }
            q.1 += step;
        }
        (!empty(read(base, w, q))).then_some(q.1)
    };
    let top = scan(1);
    let floor = scan(-1);
    if top.is_none() && floor.is_none() {
        return;
    }
    let pool = r.next_float() < wet;
    let mut bottom = floor;
    if pool {
        if let Some(b) = floor {
            if can_pool(base, w, y(p, b)) {
                bottom = Some(b - 1);
                set(w, allow, y(p, b), WATER_START);
            }
        }
    }
    let down = r.next_double() < chance;
    let mut dh = 0;
    if let Some(t) = top {
        if down && !lava(read(base, w, y(p, t))) {
            let h0 = range(r, 2, 4);
            layer(base, w, allow, y(p, t), 1, h0);
            let max = bottom.map_or(h, |b| h.min(t - b));
            dh = height(r, n, x, z, density, max);
        }
    }
    let up = r.next_double() < chance;
    let mut uh = 0;
    if let Some(b) = bottom {
        if up && !lava(read(base, w, y(p, b))) {
            let h0 = range(r, 2, 4);
            layer(base, w, allow, y(p, b), -1, h0);
            uh = if top.is_some() {
                (dh + range(r, -1, 1)).max(0)
            } else {
                height(r, n, x, z, density, h)
            };
        }
    }
    if let (Some(t), Some(b)) = (top, bottom) {
        if t - dh <= b + uh {
            let lo = (t - dh).max(b + 1);
            let hi = (b + uh).min(t - 1);
            let q = range(r, lo, hi + 1);
            dh = t - q;
            uh = q - 1 - b;
        }
    }
    if let Some(t) = top {
        dh = avail(base, w, y(p, t - 1), -1, dh);
    }
    if let Some(b) = bottom {
        uh = avail(base, w, y(p, b + 1), 1, uh);
    }
    let merge = r.next_int(2) != 0
        && dh > 0
        && uh > 0
        && top.zip(bottom).is_some_and(|(t, b)| dh + uh == t - b - 1);
    if let Some(t) = top {
        grow(base, w, allow, y(p, t - 1), -1, dh, merge);
    }
    if let Some(b) = bottom {
        grow(base, w, allow, y(p, b + 1), 1, uh, merge);
    }
}
impl ClusterGen {
    pub fn direct(
        p: Pos,
        r: &mut impl OreRandom,
        n: &mut Normal,
        base: &impl Fn(Pos) -> NativeId,
        w: &mut BTreeMap<Pos, NativeId>,
        allow: &impl Fn(Pos) -> bool,
    ) -> bool {
        if !empty(read(base, w, p)) {
            return false;
        }
        let h = range(r, 3, 6);
        let wet = n.sample(r, 0.1, 0.3, 0.1, 0.9);
        let density = r.next_float() * (0.7f32 - 0.3) + 0.3;
        let rx = range(r, 2, 8);
        let rz = range(r, 2, 8);
        for x in -rx..=rx {
            for z in -rz..=rz {
                let d = (rx - x.abs()).min(rz - z.abs());
                let chance = ((0.1f32 + ((d as f32 / 3.).clamp(0., 1.)) * (1. - 0.1f32)) as f64);
                column(
                    r,
                    n,
                    base,
                    w,
                    allow,
                    (p.0 + x, p.1, p.2 + z),
                    x,
                    z,
                    wet,
                    chance,
                    h,
                    density,
                )
            }
        }
        true
    }
}
#[test]
fn source_dripstone_cluster_direct_when_supplied() {
    let Ok(d) = std::env::var("XYO_DRIPSTONE_CLUSTER_REFERENCE") else {
        return;
    };
    let text = std::fs::read_to_string(
        std::path::Path::new(&d).join("source-dripstone-cluster-direct.tsv"),
    )
    .unwrap();
    let mut lines = text.lines();
    let (mut cases, mut total) = (0, 0);
    while let Some(l) = lines.next() {
        let f = l.split('\t').collect::<Vec<_>>();
        let scene = f[1].parse::<i32>().unwrap();
        let seed = f[2].parse::<u64>().unwrap();
        let base = |(x, y, z): Pos| {
            let floor = if scene == 1 {
                -12 + x.abs() % 4
            } else if scene == 2 {
                -4
            } else {
                -16
            };
            let ceiling = if scene == 1 {
                13 - z.abs() % 5
            } else if scene == 2 {
                3
            } else {
                16
            };
            if x.abs() > 18 || z.abs() > 18 || y <= floor || y >= ceiling {
                STONE
            } else if scene == 3 && y < -7 {
                WATER_START
            } else if scene == 4 && y < -5 {
                LAVA_START
            } else {
                AIR
            }
        };
        let mut r = crate::ore_feature::DecorationRandom::new(seed);
        let mut n = Normal { cached: None };
        let mut w = BTreeMap::new();
        let placed = ClusterGen::direct((0, 0, 0), &mut r, &mut n, &base, &mut w, &|_| true);
        assert_eq!(placed, f[3] == "true", "{l}");
        let next = r.next_long() as i64;
        assert_eq!(next, f[4].parse::<i64>().unwrap(), "rng {l}");
        let count = f[5].parse::<usize>().unwrap();
        let mut expect = BTreeMap::new();
        for _ in 0..count {
            let q = lines.next().unwrap().split('\t').collect::<Vec<_>>();
            assert_eq!(q[0], "B");
            let b = if q[4] == "dripstone_block" {
                crate::dripstone::BLOCK
            } else if q[4] == "water" {
                WATER_START
            } else {
                let s = q[4];
                assert!(s.starts_with("Block{minecraft:pointed_dripstone}"));
                let t = crate::pointed::THICKNESS
                    .iter()
                    .position(|n| s.contains(&format!("thickness={n},")))
                    .unwrap();
                crate::pointed::id(crate::pointed::Point {
                    up: s.contains("vertical_direction=up"),
                    wet: s.contains("waterlogged=true"),
                    thickness: t,
                })
            };
            expect.insert(
                (
                    q[1].parse().unwrap(),
                    q[2].parse().unwrap(),
                    q[3].parse().unwrap(),
                ),
                b,
            );
        }
        let diff = w
            .iter()
            .filter(|(k, v)| expect.get(k) != Some(v))
            .take(5)
            .collect::<Vec<_>>();
        let missing = expect
            .iter()
            .filter(|(k, v)| w.get(k) != Some(v))
            .take(5)
            .collect::<Vec<_>>();
        assert!(
            w == expect,
            "cluster {scene}:{seed} actual {} expected {} diff {diff:?} missing {missing:?}",
            w.len(),
            expect.len()
        );
        cases += 1;
        total += count;
    }
    assert_eq!((cases, total), (40, 3849));
    println!("source_cluster_direct_cases={cases} changed_cells={total} exact_rng=true");
}
impl ClusterGen {
    pub fn load(
        r: &mut crate::assets::Reference,
        biomes: impl IntoIterator<Item = String>,
    ) -> Result<Self, String> {
        let json =
            |r: &mut crate::assets::Reference, p: &str| -> Result<serde_json::Value, String> {
                serde_json::from_slice(&r.read(p)?).map_err(|e| e.to_string())
            };
        let s = json(r, "data/minecraft/worldgen/feature/dripstone_cluster.json")?;
        let p = json(
            r,
            "data/minecraft/worldgen/placed_feature/dripstone_cluster.json",
        )?;
        let a = p["placement"].as_array().ok_or("Cluster placement")?;
        let kinds = [
            "minecraft:count",
            "minecraft:in_square",
            "minecraft:height_range",
            "minecraft:biome",
        ];
        if a.len() != 4
            || kinds.iter().enumerate().any(|(i, k)| a[i]["type"] != *k)
            || a[0]["count"]["min_inclusive"] != 48
            || a[0]["count"]["max_inclusive"] != 96
            || a[2]["height"]["max_inclusive"]["absolute"] != 256
            || a[2]["height"]["min_inclusive"]["above_bottom"] != 0
            || s["type"] != "minecraft:speleothem_cluster"
            || s["base_block"] != "minecraft:dripstone_block"
            || s["pointed_block"] != "minecraft:pointed_dripstone"
            || s["replaceable_blocks"] != "#minecraft:dripstone_replaceable_blocks"
            || s["floor_to_ceiling_search_range"] != 12
            || s["height"]["min_inclusive"] != 3
            || s["height"]["max_inclusive"] != 6
            || s["radius"]["min_inclusive"] != 2
            || s["radius"]["max_inclusive"] != 8
            || s["height_deviation"] != 3
            || s["max_stalagmite_stalactite_height_diff"] != 1
            || s["max_distance_from_edge_affecting_chance_of_speleothem"] != 3
            || s["max_distance_from_center_affecting_height_bias"] != 8
            || s["speleothem_block_layer_thickness"]["min_inclusive"] != 2
            || s["speleothem_block_layer_thickness"]["max_inclusive"] != 4
        {
            return Err("Source cluster configuration changed".into());
        }
        let mut found = BTreeSet::new();
        for b in biomes {
            let name = b.trim_start_matches("minecraft:");
            let v = json(r, &format!("data/minecraft/worldgen/biome/{name}.json"))?;
            if v["features"]
                .as_array()
                .and_then(|a| a.get(7))
                .and_then(|v| v.as_array())
                .is_some_and(|a| a.iter().any(|v| *v == "minecraft:dripstone_cluster"))
            {
                found.insert(name.to_owned());
            }
        }
        Ok(Self { biomes: found })
    }
    pub fn biome(&self, name: &str) -> bool {
        self.biomes.contains(name.trim_start_matches("minecraft:"))
    }
    pub(crate) fn place_shared(
        &self,
        k: Key,
        r: &mut impl OreRandom,
        normal: &mut Normal,
        base: impl Fn(Pos) -> NativeId,
        mut biome: impl FnMut(Pos) -> bool,
        w: &mut BTreeMap<Pos, NativeId>,
    ) -> bool {
        let n = 48 + r.next_int(49);
        let allow = |p: Pos| {
            (-64..320).contains(&p.1)
                && (p.0.div_euclid(16) - k.0).abs() <= 1
                && (p.2.div_euclid(16) - k.1).abs() <= 1
        };
        let mut ok = false;
        for _ in 0..n {
            let x = k.0 * 16 + r.next_int(16) as i32;
            let z = k.1 * 16 + r.next_int(16) as i32;
            let y = -64 + r.next_int(321) as i32;
            let p = (x, y, z);
            if biome(p) {
                ok |= Self::direct(p, r, normal, &base, w, &allow)
            }
        }
        ok
    }
}
