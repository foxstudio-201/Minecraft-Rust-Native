//! Source 26.4.1 individual pointed-dripstone feature, stage7 index9 (after cluster).
use crate::{dripstone_cluster::Normal, ore_feature::OreRandom, world::*};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone)]
pub struct PointedGen {
    biomes: BTreeSet<String>,
    solid: BTreeMap<String, bool>,
}
fn read(base: &impl Fn(Pos) -> NativeId, w: &BTreeMap<Pos, NativeId>, p: Pos) -> NativeId {
    w.get(&p).copied().unwrap_or_else(|| base(p))
}
fn add(p: Pos, d: Pos) -> Pos {
    (p.0 + d.0, p.1 + d.1, p.2 + d.2)
}
fn empty(b: NativeId) -> bool {
    b == AIR || fluid_state(b).is_some_and(|(k, _)| k == crate::fluid::FluidKind::Water)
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
    b == crate::dripstone::BLOCK || stone(b)
}
fn patch(
    base: &impl Fn(Pos) -> NativeId,
    w: &mut BTreeMap<Pos, NativeId>,
    allow: &impl Fn(Pos) -> bool,
    p: Pos,
) {
    if stone(read(base, w, p)) && allow(p) {
        w.insert(p, crate::dripstone::BLOCK);
    }
}
const DIR: [Pos; 6] = [
    (0, -1, 0),
    (0, 1, 0),
    (0, 0, -1),
    (0, 0, 1),
    (-1, 0, 0),
    (1, 0, 0),
];
fn direct_tip(
    p: Pos,
    r: &mut impl OreRandom,
    base: &impl Fn(Pos) -> NativeId,
    w: &mut BTreeMap<Pos, NativeId>,
    allow: &impl Fn(Pos) -> bool,
) -> bool {
    let above = anchor(read(base, w, add(p, (0, 1, 0))));
    let below = anchor(read(base, w, add(p, (0, -1, 0))));
    let up = match (above, below) {
        (true, true) => r.next_int(2) == 0,
        (true, false) => false,
        (false, true) => true,
        _ => return false,
    };
    let d = if up { 1 } else { -1 };
    let a = add(p, (0, -d, 0));
    patch(base, w, allow, a);
    for dir in [(0, 0, -1), (1, 0, 0), (0, 0, 1), (-1, 0, 0)] {
        if r.next_float() > 0.7 {
            continue;
        }
        let b = add(a, dir);
        patch(base, w, allow, b);
        if r.next_float() > 0.5 {
            continue;
        }
        let c = add(b, DIR[r.next_int(6) as usize]);
        patch(base, w, allow, c);
        if r.next_float() > 0.5 {
            continue;
        }
        let e = add(c, DIR[r.next_int(6) as usize]);
        patch(base, w, allow, e);
    }
    let height = if r.next_float() < 0.2 && empty(read(base, w, add(p, (0, d, 0)))) {
        2
    } else {
        1
    };
    if anchor(read(base, w, a)) {
        for i in 0..height {
            let q = add(p, (0, i * d, 0));
            let b = read(base, w, q);
            let wet = contained_fluid(b).is_some_and(|(k, _)| k == crate::fluid::FluidKind::Water);
            let thickness = if height - i == 2 { 2 } else { 1 };
            if allow(q) {
                w.insert(
                    q,
                    crate::pointed::id(crate::pointed::Point { up, thickness, wet }),
                );
            }
        }
    }
    true
}
fn load_solid() -> Result<BTreeMap<String, bool>, String> {
    #[cfg(test)]
    let dir = std::env::var("XYO_POINTED_GEN_REFERENCE")
        .ok()
        .map(std::path::PathBuf::from);
    #[cfg(not(test))]
    let dir: Option<std::path::PathBuf> = None;
    let path = match dir {
        Some(d) => d.join("source-pointed-solid.tsv"),
        None => std::env::current_exe()
            .map_err(|e| e.to_string())?
            .parent()
            .ok_or("Executable path")?
            .join("source-data/pointed-gen-2641/source-pointed-solid.tsv"),
    };
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    if format!("{:x}", Sha256::digest(&bytes))
        != "fd10667ca03ff5099a09fb17e2f793e7c955c8c1326345d533c0113e3ec336f1"
    {
        return Err("Source solid profile hash".into());
    }
    let mut map = BTreeMap::new();
    for l in std::str::from_utf8(&bytes)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let f = l.split('\t').collect::<Vec<_>>();
        if f.len() != 2 || map.insert(f[0].to_owned(), f[1] == "true").is_some() {
            return Err("Source solid profile row".into());
        }
    }
    if map.len() != 470 {
        return Err("Incomplete source solid profile".into());
    }
    Ok(map)
}
impl PointedGen {
    fn is_solid(&self, b: NativeId) -> bool {
        if !block_valid(b) {
            return false;
        }
        let s = crate::palette::game_state(b);
        let key = crate::registry::key(&s.name, &s.properties);
        self.solid.get(&key).copied().unwrap_or(false)
    }
    pub fn direct(
        &self,
        p: Pos,
        r: &mut impl OreRandom,
        base: &impl Fn(Pos) -> NativeId,
        w: &mut BTreeMap<Pos, NativeId>,
        allow: &impl Fn(Pos) -> bool,
    ) -> bool {
        let step = if r.next_int(2) == 0 { -1 } else { 1 };
        if !empty(read(base, w, p)) {
            return false;
        }
        let mut q = p;
        for _ in 0..12 {
            if self.is_solid(read(base, w, q)) {
                return direct_tip(add(q, (0, -step, 0)), r, base, w, allow);
            }
            q.1 += step;
            if !(-64..320).contains(&q.1) {
                return false;
            }
            if !empty(read(base, w, q)) {
                break;
            }
        }
        if self.is_solid(read(base, w, q)) {
            direct_tip(add(q, (0, -step, 0)), r, base, w, allow)
        } else {
            false
        }
    }
    pub fn load(
        r: &mut crate::assets::Reference,
        biomes: impl IntoIterator<Item = String>,
    ) -> Result<Self, String> {
        let json =
            |r: &mut crate::assets::Reference, p: &str| -> Result<serde_json::Value, String> {
                serde_json::from_slice(&r.read(p)?).map_err(|e| e.to_string())
            };
        let s = json(r, "data/minecraft/worldgen/feature/pointed_dripstone.json")?;
        let p = json(
            r,
            "data/minecraft/worldgen/placed_feature/pointed_dripstone.json",
        )?;
        let a = p["placement"]
            .as_array()
            .ok_or("Pointed feature modifiers")?;
        let k = [
            "minecraft:count",
            "minecraft:in_square",
            "minecraft:height_range",
            "minecraft:count",
            "minecraft:offset",
            "minecraft:biome",
        ];
        if a.len() != 6
            || k.iter().enumerate().any(|(i, v)| a[i]["type"] != *v)
            || a[0]["count"]["min_inclusive"] != 192
            || a[0]["count"]["max_inclusive"] != 256
            || a[2]["height"]["max_inclusive"]["absolute"] != 256
            || a[2]["height"]["min_inclusive"]["above_bottom"] != 0
            || a[3]["count"]["min_inclusive"] != 1
            || a[3]["count"]["max_inclusive"] != 5
            || s["type"] != "minecraft:simple_random_selector"
        {
            return Err("Source pointed generation config".into());
        }
        let opts = s["features"].as_array().ok_or("Pointed selector")?;
        if opts.len() != 2
            || opts[0]["placement"][0]["direction_of_search"] != "down"
            || opts[1]["placement"][0]["direction_of_search"] != "up"
            || opts.iter().any(|v| {
                v["placement"][0]["max_steps"] != 12
                    || v["feature"]["type"] != "minecraft:speleothem"
                    || v["feature"]["base_block"] != "minecraft:dripstone_block"
                    || v["feature"]["pointed_block"] != "minecraft:pointed_dripstone"
            })
        {
            return Err("Source selector configuration differs".into());
        }
        let mut found = BTreeSet::new();
        for b in biomes {
            let name = b.trim_start_matches("minecraft:");
            let v = json(r, &format!("data/minecraft/worldgen/biome/{name}.json"))?;
            if v["features"]
                .as_array()
                .and_then(|a| a.get(7))
                .and_then(|v| v.as_array())
                .is_some_and(|a| a.iter().any(|v| *v == "minecraft:pointed_dripstone"))
            {
                found.insert(name.to_owned());
            }
        }
        Ok(Self {
            biomes: found,
            solid: load_solid()?,
        })
    }
    pub fn biome(&self, name: &str) -> bool {
        self.biomes.contains(name.trim_start_matches("minecraft:"))
    }
    pub fn place(
        &self,
        k: Key,
        r: &mut impl OreRandom,
        normal: &mut Normal,
        base: impl Fn(Pos) -> NativeId,
        mut biome: impl FnMut(Pos) -> bool,
        w: &mut BTreeMap<Pos, NativeId>,
    ) -> bool {
        let n = 192 + r.next_int(65);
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
            let count = 1 + r.next_int(5);
            for _ in 0..count {
                let dx = normal.sample(r, 0., 3., -10., 10.) as i32;
                let dy = normal.sample(r, 0., 0.6, -2., 2.) as i32;
                let dz = normal.sample(r, 0., 3., -10., 10.) as i32;
                let p = (x + dx, y + dy, z + dz);
                if biome(p) {
                    ok |= self.direct(p, r, &base, w, &allow)
                }
            }
        }
        ok
    }
}
#[test]
fn source_pointed_worldgen_direct_when_supplied() {
    let Ok(d) = std::env::var("XYO_POINTED_GEN_REFERENCE") else {
        return;
    };
    let text = std::fs::read_to_string(
        std::path::Path::new(&d).join("source-pointed-worldgen-direct.tsv"),
    )
    .unwrap();
    let mut lines = text.lines();
    let (mut cases, mut total) = (0, 0);
    let g = PointedGen {
        biomes: BTreeSet::new(),
        solid: load_solid().unwrap(),
    };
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
        let mut w = BTreeMap::new();
        let placed = g.direct((0, 0, 0), &mut r, &base, &mut w, &|_| true);
        assert_eq!(placed, f[3] == "true", "{l}");
        assert_eq!(
            r.next_long() as i64,
            f[4].parse::<i64>().unwrap(),
            "rng {l}"
        );
        let count = f[5].parse::<usize>().unwrap();
        let mut expect = BTreeMap::new();
        for _ in 0..count {
            let q = lines.next().unwrap().split('\t').collect::<Vec<_>>();
            let b = if q[4] == "dripstone_block" {
                crate::dripstone::BLOCK
            } else {
                let s = q[4];
                let i = crate::pointed::THICKNESS
                    .iter()
                    .position(|n| s.contains(&format!("thickness={n},")))
                    .unwrap();
                crate::pointed::id(crate::pointed::Point {
                    up: s.contains("vertical_direction=up"),
                    wet: s.contains("waterlogged=true"),
                    thickness: i,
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
        assert_eq!(w, expect, "source direct {scene}:{seed}");
        cases += 1;
        total += count;
    }
    assert_eq!((cases, total), (40, 75));
    println!(
        "pointed_source_selector_cases={cases} changed_cells={total} exact_rng=true source_solid_profiles={}",
        g.solid.len()
    );
}
