//! Source 26.4.1 large_speleothem placement, using original Overworld feature order (stage 2, index 4).
use crate::{ore_feature::OreRandom, world::*};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone)]
pub struct LargeGen {
    biomes: BTreeSet<String>,
}
fn json(r: &mut crate::assets::Reference, p: &str) -> Result<serde_json::Value, String> {
    serde_json::from_slice(&r.read(p)?).map_err(|e| e.to_string())
}
fn water(b: NativeId) -> bool {
    fluid_state(b).is_some_and(|(k, _)| k == crate::fluid::FluidKind::Water)
}
fn lava(b: NativeId) -> bool {
    fluid_state(b).is_some_and(|(k, _)| k == crate::fluid::FluidKind::Lava)
}
fn empty(b: NativeId) -> bool {
    b == AIR || water(b)
}
fn open(b: NativeId) -> bool {
    empty(b) || lava(b)
}
fn stone(b: NativeId) -> bool {
    if !block_valid(b) {
        return false;
    }
    matches!(
        crate::palette::game_state(b).name.as_str(),
        "minecraft:stone"
            | "minecraft:granite"
            | "minecraft:diorite"
            | "minecraft:andesite"
            | "minecraft:tuff"
            | "minecraft:deepslate"
    )
}
fn host(b: NativeId) -> bool {
    b == crate::dripstone::BLOCK || stone(b) || lava(b)
}
fn read(base: &impl Fn(Pos) -> NativeId, writes: &BTreeMap<Pos, NativeId>, p: Pos) -> NativeId {
    writes.get(&p).copied().unwrap_or_else(|| base(p))
}
fn height(radius: i32, dist: f32, scale: f64, blunt: f64) -> i32 {
    let q = (dist as f64).max(blunt) / radius as f64 * 0.384;
    let v = (scale * (0.75 * q.powf(4. / 3.) - q.powf(2. / 3.) - (1. / 3.) * q.ln())).max(0.);
    (v / 0.384 * radius as f64) as i32
}
fn sincos(a: f32) -> (f32, f32) {
    let t = (a as f64).abs() * 10430.378350470453;
    let idx = (t + 0.5) as u32;
    let val = |i: u32| match i & 65535 {
        0 | 32768 => 0.,
        16384 => 1.,
        49152 => -1.,
        n => (n as f64 / 10430.378350470453).sin() as f32,
    };
    (val(idx) * if a < 0. { -1. } else { 1. }, val(idx + 16384))
}
fn rand(r: &mut impl OreRandom, a: f32, b: f32) -> f32 {
    r.next_float() * (b - a) + a
}
#[derive(Clone, Copy)]
struct Wind {
    origin: i32,
    x: f64,
    z: f64,
    max: i32,
}
impl Wind {
    fn offset(self, p: Pos) -> Pos {
        let d = (self.origin - p.1) as f64;
        (
            p.0 + (self.x * d)
                .floor()
                .clamp(-self.max as f64, self.max as f64) as i32,
            p.1,
            p.2 + (self.z * d)
                .floor()
                .clamp(-self.max as f64, self.max as f64) as i32,
        )
    }
}
#[derive(Clone, Copy)]
struct Cone {
    root: Pos,
    up: bool,
    radius: i32,
    blunt: f64,
    scale: f64,
}
impl Cone {
    fn h(self, d: f32) -> i32 {
        height(self.radius, d, self.scale, self.blunt)
    }
    fn circle(
        base: &impl Fn(Pos) -> NativeId,
        w: &BTreeMap<Pos, NativeId>,
        p: Pos,
        r: i32,
    ) -> bool {
        if open(read(base, w, p)) {
            return false;
        }
        let mut a = 0f32;
        let step = 6. / r as f32;
        while a < std::f32::consts::TAU {
            let (si, co) = sincos(a);
            let q = (
                p.0 + (co * r as f32) as i32,
                p.1,
                p.2 + (si * r as f32) as i32,
            );
            if open(read(base, w, q)) {
                return false;
            }
            a += step;
        }
        true
    }
    fn embed(
        &mut self,
        base: &impl Fn(Pos) -> NativeId,
        w: &BTreeMap<Pos, NativeId>,
        wind: Option<Wind>,
    ) -> bool {
        let offset = |p| wind.map_or(p, |v| v.offset(p));
        while self.radius > 1 {
            let mut p = self.root;
            for _ in 0..10.min(self.h(0.)) {
                if lava(read(base, w, p)) {
                    return false;
                }
                if Self::circle(base, w, offset(p), self.radius) {
                    self.root = p;
                    return true;
                }
                p.1 += if self.up { -1 } else { 1 };
            }
            self.radius /= 2;
        }
        false
    }
    fn place(
        self,
        r: &mut impl OreRandom,
        base: &impl Fn(Pos) -> NativeId,
        w: &mut BTreeMap<Pos, NativeId>,
        wind: Option<Wind>,
        surface: &impl Fn(i32, i32, &BTreeMap<Pos, NativeId>) -> i32,
        allow: &impl Fn(Pos) -> bool,
    ) {
        let offset = |p| wind.map_or(p, |v| v.offset(p));
        for x in -self.radius..=self.radius {
            for z in -self.radius..=self.radius {
                let dist = ((x * x + z * z) as f32).sqrt();
                if dist > self.radius as f32 {
                    continue;
                }
                let mut h = self.h(dist);
                if h <= 0 {
                    continue;
                }
                if (r.next_float() as f64) < 0.2 {
                    h = (h as f32 * rand(r, 0.8, 1.)) as i32;
                }
                let mut p = (self.root.0 + x, self.root.1, self.root.2 + z);
                let cutoff = if self.up {
                    surface(p.0, p.2, w)
                } else {
                    i32::MAX
                };
                let mut began = false;
                for _ in 0..h {
                    if p.1 >= cutoff {
                        break;
                    }
                    let q = offset(p);
                    let b = read(base, w, q);
                    if open(b) {
                        began = true;
                        if allow(q) {
                            w.insert(q, crate::dripstone::BLOCK);
                        }
                    } else if began && stone(b) {
                        break;
                    }
                    p.1 += if self.up { 1 } else { -1 };
                }
            }
        }
    }
}
impl LargeGen {
    pub fn load(
        r: &mut crate::assets::Reference,
        biomes: impl IntoIterator<Item = String>,
    ) -> Result<Self, String> {
        let s = json(r, "data/minecraft/worldgen/feature/large_dripstone.json")?;
        let p = json(
            r,
            "data/minecraft/worldgen/placed_feature/large_dripstone.json",
        )?;
        let a = p["placement"]
            .as_array()
            .ok_or("Large dripstone placement")?;
        let kinds = [
            "minecraft:count",
            "minecraft:in_square",
            "minecraft:height_range",
            "minecraft:biome",
        ];
        if a.len() != 4
            || kinds.iter().enumerate().any(|(i, k)| a[i]["type"] != *k)
            || a[0]["count"]["min_inclusive"] != 10
            || a[0]["count"]["max_inclusive"] != 48
            || a[2]["height"]["max_inclusive"]["absolute"] != 256
            || a[2]["height"]["min_inclusive"]["above_bottom"] != 0
            || s["type"] != "minecraft:large_speleothem"
            || s["base_block"] != "minecraft:dripstone_block"
            || s["replaceable_blocks"] != "#minecraft:dripstone_replaceable_blocks"
            || s["column_radius"]["min_inclusive"] != 3
            || s["column_radius"]["max_inclusive"] != 16
            || s["max_column_radius_to_cave_height_ratio"].as_f64() != Some(0.33)
            || s["min_radius_for_wind"] != 4
            || s["min_bluntness_for_wind"].as_f64() != Some(0.6)
        {
            return Err("Source large dripstone config changed".into());
        }
        let mut selected = BTreeSet::new();
        for b in biomes {
            let name = b.trim_start_matches("minecraft:");
            let v = json(r, &format!("data/minecraft/worldgen/biome/{name}.json"))?;
            if v["features"]
                .as_array()
                .and_then(|a| a.get(2))
                .and_then(|v| v.as_array())
                .is_some_and(|a| a.iter().any(|v| *v == "minecraft:large_dripstone"))
            {
                selected.insert(name.to_owned());
            }
        }
        Ok(Self { biomes: selected })
    }
    pub fn biome(&self, name: &str) -> bool {
        self.biomes.contains(name.trim_start_matches("minecraft:"))
    }
    pub fn direct(
        p: Pos,
        r: &mut impl OreRandom,
        base: &impl Fn(Pos) -> NativeId,
        w: &mut BTreeMap<Pos, NativeId>,
        surface: &impl Fn(i32, i32, &BTreeMap<Pos, NativeId>) -> i32,
        allow: &impl Fn(Pos) -> bool,
    ) -> bool {
        if !empty(read(base, w, p)) {
            return false;
        }
        let scan = |step: i32| {
            let mut q = p;
            for _ in 1..30 {
                if !empty(read(base, w, q)) {
                    break;
                }
                q.1 += step;
            }
            host(read(base, w, q)).then_some(q.1)
        };
        let (Some(top), Some(bottom)) = (scan(1), scan(-1)) else {
            return false;
        };
        let h = top - bottom - 1;
        if h < 4 {
            return false;
        };
        let hi = ((h as f32 * 0.33) as i32).clamp(3, 16);
        let radius = 3 + r.next_int((hi - 2) as u32) as i32;
        let mut down = Cone {
            root: (p.0, top - 1, p.2),
            up: false,
            radius,
            blunt: rand(r, 0.3, 0.9) as f64,
            scale: rand(r, 0.4, 2.) as f64,
        };
        let mut up = Cone {
            root: (p.0, bottom + 1, p.2),
            up: true,
            radius,
            blunt: rand(r, 0.4, 1.) as f64,
            scale: rand(r, 0.4, 2.) as f64,
        };
        let wind = if radius >= 4 && down.blunt >= 0.6f32 as f64 && up.blunt >= 0.6f32 as f64 {
            let v = rand(r, 0., 0.3);
            let a = rand(r, 0., std::f32::consts::PI);
            let (s, c) = sincos(a);
            Some(Wind {
                origin: p.1,
                x: (c * v) as f64,
                z: (s * v) as f64,
                max: 16 - radius,
            })
        } else {
            None
        };
        let d = down.embed(base, w, wind);
        let u = up.embed(base, w, wind);
        if d {
            down.place(r, base, w, wind, surface, allow)
        }
        if u {
            up.place(r, base, w, wind, surface, allow)
        }
        true
    }
    pub fn place(
        &self,
        k: Key,
        r: &mut impl OreRandom,
        base: impl Fn(Pos) -> NativeId,
        mut biome: impl FnMut(Pos) -> bool,
        surface: impl Fn(i32, i32, &BTreeMap<Pos, NativeId>) -> i32,
        w: &mut BTreeMap<Pos, NativeId>,
    ) -> bool {
        let count = 10 + r.next_int(39);
        let allow = |p: Pos| {
            (-64..320).contains(&p.1)
                && (p.0.div_euclid(16) - k.0).abs() <= 1
                && (p.2.div_euclid(16) - k.1).abs() <= 1
        };
        let mut ok = false;
        for _ in 0..count {
            let x = k.0 * 16 + r.next_int(16) as i32;
            let z = k.1 * 16 + r.next_int(16) as i32;
            let y = -64 + r.next_int(321) as i32;
            let p = (x, y, z);
            if biome(p) {
                ok |= Self::direct(p, r, &base, w, &surface, &allow)
            }
        }
        ok
    }
}
#[test]
fn source_large_dripstone_direct_when_supplied() {
    let Ok(d) = std::env::var("XYO_LARGE_DRIPSTONE_REFERENCE") else {
        return;
    };
    let text =
        std::fs::read_to_string(std::path::Path::new(&d).join("source-large-dripstone-direct.tsv"))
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
        let mut w = BTreeMap::new();
        let placed = LargeGen::direct((0, 0, 0), &mut r, &base, &mut w, &|_, _, _| 64, &|_| true);
        assert_eq!(placed, f[3] == "true", "{l}");
        let next = r.next_long() as i64;
        assert_eq!(next, f[4].parse::<i64>().unwrap(), "rng {l}");
        let count = f[5].parse::<usize>().unwrap();
        let mut expect = BTreeMap::new();
        for _ in 0..count {
            let q = lines.next().unwrap().split('\t').collect::<Vec<_>>();
            assert_eq!(q[0], "B");
            assert_eq!(q[4], "dripstone_block");
            expect.insert(
                (
                    q[1].parse().unwrap(),
                    q[2].parse().unwrap(),
                    q[3].parse().unwrap(),
                ),
                crate::dripstone::BLOCK,
            );
        }
        assert_eq!(w, expect, "cells {scene}:{seed}");
        cases += 1;
        total += count;
    }
    assert_eq!((cases, total), (40, 25732));
    println!("source_large_direct_cases={cases} exact_changed_cells={total} exact_rng=true");
}
