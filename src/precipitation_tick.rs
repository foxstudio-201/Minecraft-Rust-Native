//! ServerLevel.tickPrecipitation decisions and original per-chunk random selector.
use crate::{
    world::*,
    worldgen::{Precipitation, PrecipitationProfiles},
};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::Path};
pub const DEFAULT_MAX_SNOW: u8 = 1;
/// Java compares the float getRainLevel(1f) widened to double against 0.2d.
pub fn source_raining(rain:f32)->bool{(rain as f64)>0.2f64}
pub fn source_rain_at(raining:bool,can_see_sky:bool,motion_height:i32,y:i32,precip:Precipitation)->bool{raining&&can_see_sky&&motion_height<=y&&precip==Precipitation::Rain}
pub fn should_freeze(
    temp: f32,
    inside: bool,
    block_light: u8,
    liquid_water: bool,
    all_neighbors_water: bool,
) -> bool {
    temp < 0.15 && inside && block_light < 10 && liquid_water && !all_neighbors_water
}
pub fn should_snow(
    kind: Precipitation,
    inside: bool,
    block_light: u8,
    replaceable: bool,
    survives: bool,
) -> bool {
    kind == Precipitation::Snow && inside && block_light < 10 && replaceable && survives
}
pub fn snow_next(raining: bool, cap: u8, layers: u8, may: bool) -> u8 {
    if !raining || cap == 0 || !may {
        return layers;
    }
    if layers == 0 {
        return 1;
    }
    if layers < cap.min(8) {
        layers + 1
    } else {
        layers
    }
}
pub fn selected_columns(
    rng: &mut crate::farm::FarmRandom,
    key: Key,
    random_tick_speed: u32,
) -> Vec<Pos> {
    let mut out = Vec::new();
    for _ in 0..random_tick_speed {
        if rng.next_int(48) == 0 {
            out.push(rng.position(key.0 * 16, 0, key.1 * 16));
        }
    }
    out
}
fn read_profile(path: &Path, hash: &str) -> Result<String, String> {
    let b = std::fs::read(path).map_err(|e| e.to_string())?;
    if format!("{:x}", Sha256::digest(&b)) != hash {
        return Err(format!(
            "Original precipitation profile hash mismatch {}",
            path.display()
        ));
    }
    String::from_utf8(b).map_err(|e| e.to_string())
}
pub struct Runtime {
    climate: PrecipitationProfiles,
    motion: BTreeMap<crate::registry::StateId, bool>,
    motion_native: BTreeMap<NativeId, bool>,
    support: BTreeMap<crate::registry::StateId, bool>,
}
impl Runtime {
    pub fn load(
        reference: &mut crate::assets::Reference,
        motion: &Path,
        support: &Path,
    ) -> Result<Self, String> {
        let mut m = BTreeMap::new();
        let mut s = BTreeMap::new();
        for l in read_profile(
            motion,
            "ee85857b71e195c04758b4255dcc44d8a4b27ad789b7cd618241d1fa21c740e3",
        )?
        .lines()
        {
            let (a, b) = l.split_once('\t').ok_or("Motion profile")?;
            if m.insert(
                crate::lightblocks::parse_state(a)?.id,
                b.parse::<bool>().map_err(|e| e.to_string())?,
            )
            .is_some()
            {
                return Err("Duplicate precipitation motion".into());
            }
        }
        for l in read_profile(
            support,
            "d038eb61abcf5131ec6abb1eb8b0981d2d7ff589983e27ae1e7a265ee4b95dc9",
        )?
        .lines()
        {
            let v = l.split('\t').collect::<Vec<_>>();
            if v.len() < 4
                || s.insert(
                    crate::lightblocks::parse_state(v[0])?.id,
                    v[2].parse::<bool>().map_err(|e| e.to_string())?,
                )
                .is_some()
            {
                return Err("Invalid snow support profile".into());
            }
        }
        if m.len() != 1055 || s.len() != 1055 {
            return Err("Incomplete original precipitation profile".into());
        }
        let mut native = BTreeMap::new();
        for b in playable_block_ids() {
            native.insert(
                b,
                *m.get(&crate::palette::game_state(b).id)
                    .ok_or_else(|| format!("Missing native motion {b}"))?,
            );
        }
        Ok(Self {
            climate: PrecipitationProfiles::load(reference)?,
            motion: m,
            motion_native: native,
            support: s,
        })
    }
    #[cfg(test)]
    pub(crate) fn loaded_profile_counts(&self) -> (usize, usize) {
        (self.motion.len(), self.support.len())
    }
    pub fn installed(reference: &mut crate::assets::Reference) -> Result<Self, String> {
        let m = crate::weather::WeatherAssets::source_file()?;
        let root = m
            .parent()
            .and_then(Path::parent)
            .ok_or("Source data root")?;
        Self::load(
            reference,
            &m,
            &root.join("ice-decor-2641/source-ice-decor-shapes.tsv"),
        )
    }
    fn state(w: &World, p: Pos) -> crate::registry::StateId {
        let b = w.get(p.0, p.1, p.2);
        crate::palette::effective_state(w, p, b).id
    }
    fn water_at(w: &World, p: Pos) -> bool {
        let b = w.get(p.0, p.1, p.2);
        if fluid_state(b).is_some_and(|(k, _)| k == crate::fluid::FluidKind::Water) {
            return true;
        }
        crate::palette::effective_state(w, p, b)
            .properties
            .get("waterlogged")
            .is_some_and(|s| s == "true")
    }
    /// Original Level.isRainingAt: actual rain level, sky light, MOTION_BLOCKING
    /// height and block-position biome precipitation are separate predicates.
    pub fn motion_blocking_height(&self,w:&World,x:i32,z:i32)->Result<i32,String>{
        for y in (w.min_y()..w.max_y()).rev(){let p=(x,y,z);let b=w.get(x,y,z);let motion=if crate::wet_fence_stairs::is_fence(b)||stair_state(b).is_some(){self.motion.get(&Self::state(w,p))}else{self.motion_native.get(&b)};if *motion.ok_or_else(||format!("Missing source motion at {p:?}"))?{return Ok(y+1)}}Ok(w.min_y())
    }
    pub fn rain_at(&self,w:&World,light:&crate::lightblocks::LocalBlockLight,p:Pos)->Result<bool,String>{
        if !source_raining(w.weather.rain){return Ok(false)}
        // Actual source uses the block-position biome resolver, and reads sky
        // without generating missing runtime chunks. Native default Flat has
        // the declared plains biome, but no unsupported custom Flat biome.
        let name=w.visual_biome(p.0,p.1,p.2).or_else(||w.flat.as_ref().map(|_|"minecraft:plains".to_owned()));let Some(name)=name else{return Ok(false)};
        self.rain_at_for_biome(w,light,p,&name)
    }
    pub(crate) fn rain_at_for_biome(&self,w:&World,light:&crate::lightblocks::LocalBlockLight,p:Pos,name:&str)->Result<bool,String>{if !source_raining(w.weather.rain){return Ok(false)}let(_,precip)=self.climate.sample(name,[p.0,p.1,p.2])?;let height=self.motion_blocking_height(w,p.0,p.2)?;if height>p.1||precip!=Precipitation::Rain{return Ok(false)}
        let sky=light.sky_level(w,p).map_err(|e|e.to_string())?;Ok(source_rain_at(source_raining(w.weather.rain),sky.is_some_and(|v|v>=15),height,p.1,precip))
    }
    pub fn entity_in_rain(&self,w:&World,light:&crate::lightblocks::LocalBlockLight,feet:[f64;3],pose:PlayerPose)->Result<bool,String>{
        if !source_raining(w.weather.rain){return Ok(false)}let box_=crate::collision::Bounds::player_pose(feet[0],feet[1],feet[2],pose);let x=feet[0].floor()as i32;let z=feet[2].floor()as i32;let low=feet[1].floor()as i32;let high=box_.max[1].floor()as i32;Ok(self.rain_at(w,light,(x,low,z))?||self.rain_at(w,light,(x,high,z))?)
    }
    /// Original Entity.isInRain samples blockPosition and the top of the item
    /// AABB (.25 high), not the player eye or camera. Shared source rain predicate.
    pub fn item_in_rain(&self,w:&World,light:&crate::lightblocks::LocalBlockLight,feet:[f64;3])->Result<bool,String>{
        if !source_raining(w.weather.rain){return Ok(false)}let x=feet[0].floor()as i32;let z=feet[2].floor()as i32;let low=feet[1].floor()as i32;let high=(feet[1]+0.25).floor()as i32;Ok(self.rain_at(w,light,(x,low,z))?||self.rain_at(w,light,(x,high,z))?)
    }
    /// Only actual loaded source chunks with an exact light halo are processed.
    pub fn column(
        &self,
        w: &mut World,
        light: &crate::lightblocks::LocalBlockLight,
        x: i32,
        z: i32,
        raining: bool,
        cap: u8,
    ) -> Result<Option<(bool, bool)>, String> {
        let (mut y, mut found) = (w.min_y(), false);
        for yy in (w.min_y()..w.max_y()).rev() {
            let p = (x, yy, z);
            let b = w.get(x, yy, z);
            let motion = if crate::wet_fence_stairs::is_fence(b) || stair_state(b).is_some() {
                self.motion.get(&Self::state(w, p))
            } else {
                self.motion_native.get(&b)
            };
            if *motion.ok_or_else(|| format!("Missing source motion at {p:?}"))? {
                y = yy + 1;
                found = true;
                break;
            }
        }
        if !found {
            return Ok(Some((false, false)));
        }
        let p = (x, y, z);
        let q = (x, y - 1, z);
        let Some(name) = w.source_biome(x, y, z) else {
            return Ok(None);
        };
        let (t, _) = self.climate.sample(&name, [x, y - 1, z])?;
        let (_, kind) = self.climate.sample(&name, [x, y, z])?;
        let mut frozen = false;
        let mut snowed = false;
        let below = w.get(q.0, q.1, q.2);
        let water = fluid_state(below).is_some_and(|(k, _)| k == crate::fluid::FluidKind::Water);
        if t < 0.15 && water {
            let all = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .into_iter()
                .all(|(dx, dz)| Self::water_at(w, (x + dx, y - 1, z + dz)));
            if !all {
                let Some(level) = light.level(w, q)? else {
                    return Ok(None);
                };
                if should_freeze(t, true, level, true, all) {
                    frozen = w.set(q, crate::ice_block::BLOCK);
                }
            }
        }
        if y < w.max_y() && raining && cap > 0 && kind == Precipitation::Snow {
            let top = w.get(p.0, p.1, p.2);
            let current = snow_layer(top).unwrap_or(0);
            if top == AIR || (current > 0 && current < cap.min(8)) {
                let support = *self
                    .support
                    .get(&Self::state(w, q))
                    .ok_or_else(|| format!("Missing source snow support at {q:?}"))?;
                if support {
                    let Some(level) = light.level(w, p)? else {
                        return Ok(None);
                    };
                    let next = snow_next(
                        raining,
                        cap,
                        current,
                        should_snow(kind, true, level, true, support),
                    );
                    if next != current {
                        snowed = w.set(p, SNOW_START + NativeId::from(next - 1));
                    }
                }
            }
        }
        Ok(Some((frozen, snowed)))
    }
}
#[test]
fn source_precipitation_decisions_when_supplied() {
    let Ok(d) = std::env::var("XYO_PRECIPITATION_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let c = PrecipitationProfiles::load(&mut r).unwrap();
    let mut counts = (0, 0);
    let mut acc = 0;
    let mut frozen = 0;
    for l in std::fs::read_to_string(Path::new(&d).join("source-precipitation-v3.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        let rain = v[2].parse::<bool>().unwrap();
        match v[0] {
            "snow" => {
                let cap = v[3].parse::<u8>().unwrap();
                let n = v[4].parse::<u8>().unwrap();
                let light = v[5].parse::<u8>().unwrap();
                let y = v[6].parse::<i32>().unwrap();
                let (_, kind) = c.sample(v[1], [8, y, 8]).unwrap();
                let may = should_snow(kind, true, light, true, true);
                assert_eq!(may, v[7].parse::<bool>().unwrap(), "{l}");
                let result = snow_next(rain, cap, n, may);
                assert_eq!(result, v[8].parse::<u8>().unwrap(), "{l}");
                acc += usize::from(result != n);
                assert_eq!(v[9], "minecraft:grass_block");
                counts.0 += 1;
            }
            "freeze" => {
                let all = v[3].parse::<bool>().unwrap();
                let light = v[4].parse::<u8>().unwrap();
                let y = v[5].parse::<i32>().unwrap();
                let (t, _) = c.sample(v[1], [8, y - 1, 8]).unwrap();
                let may = should_freeze(t, true, light, true, all);
                assert_eq!(may, v[6].parse::<bool>().unwrap(), "{l}");
                assert_eq!(
                    if may {
                        "minecraft:ice"
                    } else {
                        "minecraft:water"
                    },
                    v[7],
                    "{l}"
                );
                frozen += usize::from(may);
                counts.1 += 1;
            }
            _ => panic!("Invalid source row {l}"),
        }
    }
    assert_eq!(counts, (400, 32));
    assert_eq!(DEFAULT_MAX_SNOW, 1);
    println!(
        "source_snow_accumulation_cases={} source_freeze_cases={} snow_changes={acc} freeze_changes={frozen} source_light_threshold=10",
        counts.0, counts.1
    );
}

#[test]
fn source_precipitation_selector_when_supplied() {
    let Ok(d) = std::env::var("XYO_PRECIPITATION_REFERENCE") else {
        return;
    };
    let mut rng = crate::farm::FarmRandom::new(2641);
    let mut expected = Vec::new();
    let mut actual = Vec::new();
    let (mut chunks, mut hits) = (0, 0);
    for l in std::fs::read_to_string(Path::new(&d).join("source-precipitation-selector.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "chunk" => {
                assert_eq!(expected, actual);
                expected.clear();
                actual =
                    selected_columns(&mut rng, (v[2].parse().unwrap(), v[3].parse().unwrap()), 3);
                chunks += 1;
            }
            "hit" => {
                expected.push((
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                ));
                hits += 1;
            }
            "end" => {
                assert_eq!(expected, actual);
                assert_eq!(rng.selector, v[1].parse::<i32>().unwrap());
                let step = |r: u64| r.wrapping_mul(0x5deece66d).wrapping_add(11) & ((1 << 48) - 1);
                let a = step(rng.random);
                let b = step(a);
                let n = (((a >> 16) as i32 as i64) << 32).wrapping_add((b >> 16) as i32 as i64);
                assert_eq!(n, v[2].parse::<i64>().unwrap());
            }
            _ => panic!("{l}"),
        }
    }
    assert_eq!(chunks, 960);
    assert!(hits > 0);
    println!(
        "source_precipitation_selector_chunks={chunks} source_trials={} selected_columns={hits} exact_final_rng=true",
        chunks * 3
    );
}


