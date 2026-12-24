// Source 26.4.1 Overworld stage 9 index 2 multiface_growth feature.
use crate::{
    lichen::{self, DIRS, OPPOSITE},
    ore_feature::OreRandom,
    world::*,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone)]
pub struct LichenGen {
    biomes: BTreeSet<String>,
    hosts: BTreeSet<String>,
    count: [i32; 2],
    height: [i32; 2],
    range: i32,
    chance: f32,
}
fn json(r: &mut crate::assets::Reference, path: &str) -> Result<Value, String> {
    serde_json::from_slice(&r.read(path)?).map_err(|e| e.to_string())
}
fn at(p: Pos, f: usize) -> Pos {
    let d = DIRS[f];
    (p.0 + d.0, p.1 + d.1, p.2 + d.2)
}
fn shuffle(r: &mut impl OreRandom, dirs: &mut [usize]) {
    for i in (1..dirs.len()).rev() {
        dirs.swap(i, r.next_int(i as u32 + 1) as usize);
    }
}
fn air_or_water(id: NativeId) -> bool {
    id == AIR || fluid_state(id).is_some_and(|(k, _)| k == crate::fluid::FluidKind::Water)
}
fn set_face(b: NativeId, f: usize) -> Option<NativeId> {
    let old = lichen::profile(b);
    let mask = old.map_or(0, |p| p.mask);
    if mask & (1 << f) != 0 {
        return None;
    }
    Some(lichen::state(
        mask | 1 << f,
        b == WATER_START || old.is_some_and(|p| p.wet),
    ))
}
fn attached(b: NativeId, f: usize) -> bool {
    lichen::support_id(b, f) == Some(true)
}
impl LichenGen {
    pub fn load(
        r: &mut crate::assets::Reference,
        biomes: impl IntoIterator<Item = String>,
    ) -> Result<Self, String> {
        let p = json(r, "data/minecraft/worldgen/placed_feature/glow_lichen.json")?;
        let s = json(r, "data/minecraft/worldgen/feature/glow_lichen.json")?;
        let a = p["placement"]
            .as_array()
            .filter(|p| p.len() == 5)
            .ok_or("Lichen placement modifiers")?;
        let expected = [
            "minecraft:count",
            "minecraft:height_range",
            "minecraft:in_square",
            "minecraft:surface_relative_threshold_filter",
            "minecraft:biome",
        ];
        if expected.iter().enumerate().any(|(i, v)| a[i]["type"] != *v)
            || a[0]["count"]["type"] != "minecraft:uniform"
            || a[1]["height"]["type"] != "minecraft:uniform"
            || a[3]["heightmap"] != "OCEAN_FLOOR_WG"
            || a[3]["max_inclusive"] != -13
            || s["type"] != "minecraft:multiface_growth"
            || s["block"] != "minecraft:glow_lichen"
            || s["can_place_on_ceiling"] != true
            || s["can_place_on_wall"] != true
            || s["can_place_on_floor"].as_bool().unwrap_or(false)
        {
            return Err("Unexpected source lichen config".into());
        }
        let count = [
            a[0]["count"]["min_inclusive"].as_i64().ok_or("count")? as i32,
            a[0]["count"]["max_inclusive"].as_i64().ok_or("count")? as i32,
        ];
        let height = [
            -64 + a[1]["height"]["min_inclusive"]["above_bottom"]
                .as_i64()
                .ok_or("height")? as i32,
            a[1]["height"]["max_inclusive"]["absolute"]
                .as_i64()
                .ok_or("height")? as i32,
        ];
        let range = s["search_range"].as_i64().unwrap_or(10) as i32;
        let chance = s["chance_of_spreading"].as_f64().unwrap_or(0.5) as f32;
        if count != [104, 157] || height != [-64, 256] || range != 20 || chance != 0.5 {
            return Err("Unexpected source lichen values".into());
        }
        let hosts = s["can_be_placed_on"]
            .as_array()
            .ok_or("Lichen hosts")?
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_owned)
                    .ok_or("Lichen host".to_string())
            })
            .collect::<Result<BTreeSet<_>, _>>()?;
        if hosts.len() != 10 {
            return Err("Incomplete source host list".into());
        }
        let cat = crate::source_catalog::installed()?;
        for n in &hosts {
            if !cat.block_states().any(|(_, s)| s.name == *n) {
                return Err(format!("Unknown actual source host {n}"));
            }
        }
        let deferred = hosts
            .iter()
            .filter(|n| {
                !cat.block_states().any(|(_, s)| {
                    s.name.as_str() == n.as_str() && crate::palette::gameplay(s).is_some()
                })
            })
            .cloned()
            .collect::<Vec<_>>();
        if !deferred.is_empty() {
            return Err(format!("Unexpected unsupported source host {deferred:?}"));
        }
        let mut selected = BTreeSet::new();
        for b in biomes {
            let name = b.trim_start_matches("minecraft:");
            let v = json(r, &format!("data/minecraft/worldgen/biome/{name}.json"))?;
            let found = v["features"]
                .as_array()
                .and_then(|p| p.get(9))
                .and_then(Value::as_array)
                .is_some_and(|a| a.iter().any(|v| *v == "minecraft:glow_lichen"));
            if found {
                selected.insert(name.to_owned());
            }
        }
        Ok(Self {
            biomes: selected,
            hosts,
            count,
            height,
            range,
            chance,
        })
    }
    pub fn biome(&self, name: &str) -> bool {
        self.biomes.contains(name.trim_start_matches("minecraft:"))
    }
    fn growth(
        &self,
        p: Pos,
        dirs: &[usize],
        r: &mut impl OreRandom,
        base: &impl Fn(Pos) -> NativeId,
        writes: &mut BTreeMap<Pos, NativeId>,
        post: &mut Vec<Pos>,
    ) -> bool {
        let read =
            |p: Pos, w: &BTreeMap<Pos, NativeId>| w.get(&p).copied().unwrap_or_else(|| base(p));
        let old = read(p, writes);
        for &f in dirs {
            let anchor = read(at(p, f), writes);
            if !block_valid(anchor)
                || !self
                    .hosts
                    .contains(&crate::palette::game_state(anchor).name)
            {
                continue;
            }
            if !attached(anchor, f) {
                return false;
            }
            let Some(id) = set_face(old, f) else {
                return false;
            };
            writes.insert(p, id);
            post.push(p);
            if r.next_float() < self.chance {
                // Direction.values() = DOWN, UP, NORTH, SOUTH, WEST, EAST.
                let mut spread = [5, 4, 0, 2, 3, 1];
                shuffle(r, &mut spread);
                let existing = lichen::profile(id).unwrap().mask;
                for to in spread {
                    if to == f || to == OPPOSITE[f] || existing & (1 << to) != 0 {
                        continue;
                    }
                    for (q, face) in [(p, to), (at(p, to), f), (at(at(p, to), f), OPPOSITE[to])] {
                        let prev = read(q, writes);
                        if prev != AIR && prev != WATER_START && !lichen::is_lichen(prev) {
                            continue;
                        }
                        if !attached(read(at(q, face), writes), face) {
                            continue;
                        }
                        if let Some(v) = set_face(prev, face) {
                            writes.insert(q, v);
                            post.push(q);
                            return true;
                        }
                    }
                }
            }
            return true;
        }
        false
    }
    pub fn place(
        &self,
        origin: Key,
        r: &mut impl OreRandom,
        base: impl Fn(Pos) -> NativeId,
        mut biome: impl FnMut(Pos) -> bool,
        ocean_floor: impl Fn(NativeId) -> bool,
        writes: &mut BTreeMap<Pos, NativeId>,
        post: &mut Vec<Pos>,
    ) -> bool {
        let count = self.count[0] + r.next_int((self.count[1] - self.count[0] + 1) as u32) as i32;
        let mut success = false;
        for _ in 0..count {
            // Source modifier order is height before in-square.
            let y =
                self.height[0] + r.next_int((self.height[1] - self.height[0] + 1) as u32) as i32;
            let x = origin.0 * 16 + r.next_int(16) as i32;
            let z = origin.1 * 16 + r.next_int(16) as i32;
            let p = (x, y, z);
            let h = (-64..320)
                .rev()
                .find(|&y| {
                    ocean_floor(
                        writes
                            .get(&(x, y, z))
                            .copied()
                            .unwrap_or_else(|| base((x, y, z))),
                    )
                })
                .map_or(-64, |n| n + 1);
            if y > h - 13 || !biome(p) {
                continue;
            }
            let current = writes.get(&p).copied().unwrap_or_else(|| base(p));
            if !air_or_water(current) {
                continue;
            }
            let mut dirs = [4, 0, 1, 2, 3];
            shuffle(r, &mut dirs);
            if self.growth(p, &dirs, r, &base, writes, post) {
                success = true;
                continue;
            }
            let mut found = false;
            for f in dirs {
                let mut except = [4, 0, 1, 2, 3]
                    .into_iter()
                    .filter(|&d| d != OPPOSITE[f])
                    .collect::<Vec<_>>();
                shuffle(r, &mut except);
                // Source MutableBlockPos.setWithOffset(origin, direction) is used each search iteration.
                let q = at(p, f);
                for _ in 0..self.range {
                    let b = writes.get(&q).copied().unwrap_or_else(|| base(q));
                    if !air_or_water(b) && !lichen::is_lichen(b) {
                        break;
                    }
                    if self.growth(q, &except, r, &base, writes, post) {
                        success = true;
                        found = true;
                        break;
                    }
                }
                if found {
                    break;
                }
            }
        }
        success
    }
}
