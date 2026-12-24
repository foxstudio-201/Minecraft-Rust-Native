//! Source stage10 freeze_top_layer, after previous source features, before INITIALIZE_LIGHT.
use crate::{world::*, worldgen::PrecipitationProfiles};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};
pub struct FreezeGen {
    biomes: BTreeSet<String>,
    climate: PrecipitationProfiles,
    motion: BTreeMap<String, bool>,
    snow: BTreeMap<String, bool>,
}
fn source(path: PathBuf, hash: &str) -> Result<String, String> {
    let b = std::fs::read(path).map_err(|e| e.to_string())?;
    if format!("{:x}", Sha256::digest(&b)) != hash {
        return Err("Freeze source profile hash".into());
    }
    String::from_utf8(b).map_err(|e| e.to_string())
}
fn key(b: NativeId) -> String {
    let s = crate::palette::game_state(b);
    crate::registry::key(&s.name, &s.properties)
        .trim_start_matches("minecraft:")
        .to_owned()
}
impl FreezeGen {
    pub fn load(
        r: &mut crate::assets::Reference,
        names: impl IntoIterator<Item = String>,
    ) -> Result<Self, String> {
        let feature =
            r.base_json("data/minecraft/worldgen/placed_feature/freeze_top_layer.json")?;
        if feature["feature"] != "minecraft:freeze_top_layer"
            || feature["placement"] != serde_json::json!([{"type":"minecraft:biome"}])
        {
            return Err("Original freeze placement changed".into());
        }
        let mut biomes = BTreeSet::new();
        for name in names {
            let short = name.trim_start_matches("minecraft:");
            let j = r.base_json(&format!("data/minecraft/worldgen/biome/{short}.json"))?;
            if j["features"][10].as_array().is_some_and(|l| {
                l.iter()
                    .any(|s| s.as_str() == Some("minecraft:freeze_top_layer"))
            }) {
                biomes.insert(name);
            }
        }
        #[cfg(test)]
        let d = std::env::var("XYO_FALLEN_OAK_REFERENCE")
            .or_else(|_| std::env::var("XYO_FERN_REFERENCE"))
            .or_else(|_| std::env::var("XYO_TALL_GRASS_REFERENCE"))
            .or_else(|_| std::env::var("XYO_FREEZE_SURFACE_REFERENCE"))
            .ok()
            .map(PathBuf::from);
        #[cfg(not(test))]
        let d: Option<PathBuf> = None;
        let (motion_path, snow_path) = match d {
            Some(d) => (
                d.join("profiles/source-weather-height-states.tsv"),
                d.join("source-ice-decor-shapes.tsv"),
            ),
            None => {
                let exe = std::env::current_exe().map_err(|e| e.to_string())?;
                let d = exe.parent().ok_or("Executable path")?.join("source-data");
                (
                    d.join("weather-2641/source-weather-height-states.tsv"),
                    d.join("ice-decor-2641/source-ice-decor-shapes.tsv"),
                )
            }
        };
        let a = source(
            motion_path,
            "063077d30d17117fddbc9238071ffd51f894698b964858b08712bcd4c13779c7",
        )?;
        let b = source(
            snow_path,
            "ec5ea80b3b52e1798f82c9b49db14a6d823874785165baac8db475533c9f441c",
        )?;
        let mut motion = BTreeMap::new();
        let mut snow = BTreeMap::new();
        for l in a.lines() {
            let f = l.split('\t').collect::<Vec<_>>();
            if f.len() != 2
                || motion
                    .insert(
                        f[0].trim_start_matches("minecraft:").to_owned(),
                        f[1] == "true",
                    )
                    .is_some()
            {
                return Err("Source motion row".into());
            }
        }
        for l in b.lines() {
            let f = l.split('\t').collect::<Vec<_>>();
            if f.len() < 4
                || snow
                    .insert(
                        f[0].trim_start_matches("minecraft:").to_owned(),
                        f[2] == "true",
                    )
                    .is_some()
            {
                return Err("Source snow row".into());
            }
        }
        if motion.len() != 510 || snow.len() != 510 {
            return Err("Source freeze profiles incomplete".into());
        }
        Ok(Self {
            biomes,
            climate: PrecipitationProfiles::load(r)?,
            motion,
            snow,
        })
    }
    pub fn biome(&self, name: &str) -> bool {
        self.biomes.contains(name)
    }
    pub fn motion_blocking(&self, b: NativeId) -> Result<bool, String> {
        let state = key(b);
        self.motion
            .get(&state)
            .copied()
            .ok_or_else(|| format!("Missing source MOTION_BLOCKING {b} {state}"))
    }
    pub fn place(
        &self,
        k: (i32, i32),
        base: impl Fn(Pos) -> NativeId,
        mut biome: impl FnMut(Pos) -> String,
        writes: &mut BTreeMap<Pos, NativeId>,
    ) -> Result<bool, String> {
        if !self.biome(&biome((k.0 * 16, -64, k.1 * 16))) {
            return Ok(false);
        }
        for x in k.0 * 16..k.0 * 16 + 16 {
            for z in k.1 * 16..k.1 * 16 + 16 {
                let get = |p: Pos| writes.get(&p).copied().unwrap_or_else(|| base(p));
                let mut y = -64;
                for yy in (-64..320).rev() {
                    let b = get((x, yy, z));
                    let state = key(b);
                    if *self.motion.get(&state).ok_or_else(|| {
                        format!("Missing source MOTION_BLOCKING {b} {state} at {x},{yy},{z}")
                    })? {
                        y = yy + 1;
                        break;
                    }
                }
                let p = (x, y, z);
                let name = biome(p);
                let before_below = if y <= -64 { AIR } else { get((x, y - 1, z)) };
                let before_top = if y >= 320 { AIR } else { get(p) };
                let result = crate::freeze_surface::column(
                    &self.climate,
                    &name,
                    [x, y, z],
                    &key(before_below),
                    &key(before_top),
                    0,
                    0,
                    &self.snow,
                )?;
                for (p, s) in result.writes {
                    let id = match s.as_str() {
                        "ice" => crate::ice_block::BLOCK,
                        "snow[layers=1]" => SNOW_START,
                        "grass_block[snowy=true]" => crate::snowy::GRASS_SNOWY,
                        "podzol[snowy=true]" => crate::snowy::PODZOL_SNOWY,
                        "mycelium[snowy=true]" => crate::snowy::MYCELIUM_SNOWY,
                        _ => return Err(format!("Unknown source freeze result {s} at {p:?}")),
                    };
                    writes.insert((p[0], p[1], p[2]), id);
                }
            }
        }
        Ok(true)
    }
}
