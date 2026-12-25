use crate::world::*;
pub fn can_till(b: NativeId, above: NativeId, face_y: i32) -> bool {
    matches!(crate::snowy::dry(b), GRASS | DIRT | 130) && above == AIR && face_y != -1
}
pub fn can_plant(b: NativeId, above: NativeId, face_y: i32) -> bool {
    farmland(b)
        && face_y == 1
        && (above == AIR
            || above == SHORT_GRASS
            || fluid_state(above).is_some_and(|(k, _)| k == crate::fluid::FluidKind::Water))
}

fn block(n: &str) -> Option<NativeId> {
    match n {
        "air" => Some(AIR),
        "farmland" => Some(FARMLAND_START),
        "water" => Some(WATER_START),
        _ => crate::craft::item_id(&format!("minecraft:{n}")),
    }
}
pub fn verify(path: &std::path::Path) -> Result<String, String> {
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let (mut h, mut p, mut f, mut c, mut defer) = (0, 0, 0, 0, 0);
    for l in std::fs::read_to_string(path.join("source-farm.tsv"))
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = l.split_whitespace().collect::<Vec<_>>();
        match v[0] {
            "H" | "P" => {
                let Some(b) = block(v[1]) else {
                    defer += 1;
                    continue;
                };
                let a = block(v[2]).ok_or("unknown above")?;
                let y = match v[3] {
                    "up" => 1,
                    "down" => -1,
                    _ => 0,
                };
                let got = if v[0] == "H" {
                    h += 1;
                    can_till(b, a, y)
                } else {
                    p += 1;
                    can_plant(b, a, y)
                };
                if v[0] == "H" && got && v[5] != if b == 130 { "dirt" } else { "farmland" } {
                    return Err(format!("farm target mismatch {l}"));
                }
                if got != (v[4] == "true")
                    || v[6]
                        != if v[0] == "H" {
                            if got { "1" } else { "0" }
                        } else {
                            if got { "3" } else { "4" }
                        }
                {
                    return Err(format!("farm use mismatch {l}"));
                }
            }
            "F" | "W" => {
                let age = v[1].parse::<u8>().map_err(|e| e.to_string())?;
                let b = if v[0] == "F" {
                    f += 1;
                    FARMLAND_START + age as NativeId
                } else {
                    c += 1;
                    WHEAT_START + age as NativeId
                };
                w.set((0, 1, 0), b);
                let (lo, hi) = w.boxes((0, 1, 0))[0].ok_or("no box")?;
                for (i, a) in lo.into_iter().chain(hi).enumerate() {
                    if v[2 + i].parse::<f32>().ok() != Some(a) {
                        return Err(format!("farm shape mismatch {l}"));
                    }
                }
                if v[0] == "W" && (!plant(b) || v[8] != "true") {
                    return Err("crop collision mismatch".into());
                }
            }
            _ => return Err("unknown farm row".into()),
        }
    }
    if (h, p, f, c, defer) != (144, 120, 8, 8, 48) {
        return Err(format!("farm source count {h}/{p}/{f}/{c}/{defer}"));
    }
    let (mut m, mut bars, mut wears) = (0, 0, 0);
    for l in std::fs::read_to_string(path.join("source-hoe.tsv"))
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = l.split_whitespace().collect::<Vec<_>>();
        match v[0] {
            "H" => {
                if v[1] != "1" || v[2] != "59" {
                    return Err("hoe components".into());
                }
            }
            "M" => {
                let name = v[1];
                let speed = v[4].parse::<f32>().map_err(|e| e.to_string())?;
                let correct = v[5] == "true";
                let want = if v[6] == "Infinity" {
                    f32::INFINITY
                } else {
                    v[6].parse::<f32>().map_err(|e| e.to_string())?
                };
                if crate::tool::profile_for(WOODEN_HOE, name) != Some((speed, correct))
                    || crate::tool::progress_for(WOODEN_HOE, name, v[2] == "true", v[3] == "true")
                        != Some(want)
                {
                    return Err(format!("hoe profile mismatch {l}"));
                }
                m += 1;
            }
            "B" => {
                let d = v[1].parse::<u16>().map_err(|e| e.to_string())?;
                let want = (
                    v[2] == "true",
                    v[3].parse::<u8>().map_err(|e| e.to_string())?,
                    v[4].parse::<u32>().map_err(|e| e.to_string())?,
                );
                if crate::tool::bar_for(WOODEN_HOE, d) != want {
                    return Err(format!("hoe bar mismatch {l}"));
                }
                bars += 1;
            }
            "U" => {
                let d = v[1].parse::<u16>().map_err(|e| e.to_string())?;
                let got =
                    crate::tool::after_mining(ItemStack::new(WOODEN_HOE, 1).with_damage(d), 1.5);
                if v[2].parse::<u8>().ok() != Some(got.count)
                    || v[3].parse::<u16>().ok() != Some(got.damage)
                {
                    return Err(format!("hoe wear mismatch {l}"));
                }
                wears += 1;
            }
            _ => {}
        }
    }
    if (m, bars, wears) != (212, 59, 59) {
        return Err("incomplete hoe oracle".into());
    }
    Ok(format!(
        "source_supported_till={h}\nsource_seed_use={p}\nsource_farmland_shapes={f}\nsource_crop_shapes={c}\nsource_not_yet_supported_soils={defer}\nsource_hoe_speed={m}\nsource_hoe_bar={bars}\nsource_hoe_wear={wears}\nsource_farm_mismatches=0\n"
    ))
}

/// Source wheat loot: immature one seed, mature wheat then base seed + 3 Bernoulli trials.
pub fn wheat_roll(b: NativeId, rng: &mut crate::worldgen::Xoroshiro) -> Vec<ItemStack> {
    if b != WHEAT_END {
        return vec![ItemStack::new(WHEAT_SEEDS, 1)];
    }
    let n = 1 + (0..3).filter(|_| rng.next_float() < 0.5714286).count() as u8;
    vec![
        ItemStack::new(WHEAT_ITEM, 1),
        ItemStack::new(WHEAT_SEEDS, n),
    ]
}
pub fn wheat_schema(r: &mut crate::assets::Reference) -> Option<bool> {
    use serde_json::Value;
    let v: Value =
        serde_json::from_slice(&r.read("data/minecraft/loot_table/blocks/wheat.json").ok()?)
            .ok()?;
    let p = v["pools"].as_array()?;
    if p.len() != 2
        || v["random_sequence"] != "minecraft:blocks/wheat"
        || p.iter()
            .any(|p| p["rolls"] != 1 || p["entries"].as_array().is_none_or(|e| e.len() != 1))
    {
        return Some(false);
    }
    let a = &p[0]["entries"][0];
    let b = &p[1]["entries"][0];
    let m = &b["modifier"];
    Some(
        a["type"] == "minecraft:alternatives"
            && a["children"].as_array()?.len() == 2
            && a["children"][0]["name"] == "minecraft:wheat"
            && a["children"][0]["condition"]["state"]["age"] == "7"
            && a["children"][1]["name"] == "minecraft:wheat_seeds"
            && p[1]["condition"] == a["children"][0]["condition"]
            && b["name"] == "minecraft:wheat_seeds"
            && m["type"] == "minecraft:apply_bonus"
            && m["enchantment"] == "minecraft:fortune"
            && m["formula"] == "minecraft:binomial_with_bonus_count"
            && m["parameters"]["extra"] == 3
            && m["parameters"]["probability"] == 0.5714286
            && v["modifier"]["type"] == "minecraft:explosion_decay",
    )
}
pub fn verify_wheat(
    r: &mut crate::assets::Reference,
    path: &std::path::Path,
) -> Result<String, String> {
    if wheat_schema(r) != Some(true) {
        return Err("unsupported wheat schema".into());
    }
    verify_wheat_cases(path)
}
pub fn verify_wheat_cases(path: &std::path::Path) -> Result<String, String> {
    let mut prev = None;
    let mut rng = None;
    let (mut total, mut ripe) = (0, 0);
    for l in std::fs::read_to_string(path.join("source-wheat.tsv"))
        .map_err(|e| e.to_string())?
        .lines()
    {
        let p = l.split_whitespace().collect::<Vec<_>>();
        let seed = p[0].parse::<i64>().map_err(|e| e.to_string())?;
        if prev != Some(seed) {
            prev = Some(seed);
            rng = Some(crate::worldgen::Xoroshiro::keyed_sequence(
                seed as u64,
                "minecraft:blocks/wheat",
            ));
        }
        let age = p[2].parse::<u8>().map_err(|e| e.to_string())?;
        let items = wheat_roll(WHEAT_START + age as NativeId, rng.as_mut().unwrap());
        for (k, id) in [WHEAT_ITEM, WHEAT_SEEDS].into_iter().enumerate() {
            let n = items
                .iter()
                .find(|a| a.id == id)
                .map(|a| a.count)
                .unwrap_or(0);
            if p[3 + k].parse::<u8>().ok() != Some(n) || p[3 + k] != p[5 + k] {
                return Err(format!("wheat oracle mismatch {l}"));
            }
        }
        total += 1;
        ripe += usize::from(age == 7);
    }
    if (total, ripe) != (3072, 384) {
        return Err("missing wheat source".into());
    }
    Ok(format!(
        "source_wheat_cases={total}\nsource_mature_cases={ripe}\nsource_wheat_mismatches=0\n"
    ))
}

/// Level.getBlockRandomPos LCG; source arithmetic is signed Java 32-bit wrapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FarmRandom {
    pub selector: i32,
    pub random: u64,
}
impl FarmRandom {
    pub fn new(seed: u64) -> Self {
        Self {
            selector: seed as i32,
            random: (seed ^ 0x5deece66d) & ((1u64 << 48) - 1),
        }
    }
    pub fn position(&mut self, x: i32, y: i32, z: i32) -> Pos {
        self.selector = self.selector.wrapping_mul(3).wrapping_add(1013904223);
        let v = self.selector >> 2;
        (x + (v & 15), y + ((v >> 16) & 15), z + ((v >> 8) & 15))
    }
    fn bits(&mut self) -> u32 {
        self.random = self.random.wrapping_mul(0x5deece66d).wrapping_add(11) & ((1u64 << 48) - 1);
        (self.random >> 17) as u32
    }
    pub fn next_int(&mut self, b: u32) -> u32 {
        if b.is_power_of_two() {
            return ((b as u64 * self.bits() as u64) >> 31) as u32;
        }
        loop {
            let n = self.bits();
            let v = n % b;
            if (n.wrapping_sub(v).wrapping_add(b - 1) as i32) >= 0 {
                return v;
            }
        }
    }
}
pub fn growth_speed(soil: u16, wet: u16, crop: u16) -> f32 {
    let mut f = 1.;
    for i in 0..9 {
        let mut v = if soil & (1 << i) != 0 {
            if wet & (1 << i) != 0 { 3. } else { 1. }
        } else {
            0.
        };
        if i != 4 {
            v /= 4.;
        }
        f += v;
    }
    let lr = crop & ((1 << 1) | (1 << 7)) != 0;
    let fb = crop & ((1 << 3) | (1 << 5)) != 0;
    let diag = crop & ((1 << 0) | (1 << 2) | (1 << 6) | (1 << 8)) != 0;
    if (lr && fb) || diag {
        f /= 2.;
    }
    f
}
pub fn growth_age(age: u8, light: u8, speed: f32, rng: &mut FarmRandom) -> u8 {
    if age < 7 && light >= 9 && rng.next_int((25. / speed) as u32 + 1) == 0 {
        age + 1
    } else {
        age
    }
}
pub fn hydrated_state(b: NativeId, water: bool, rain: bool, maintain: bool) -> NativeId {
    let m = b - FARMLAND_START;
    if water || rain {
        FARMLAND_END
    } else if m > 0 {
        b - 1
    } else if maintain {
        b
    } else {
        DIRT
    }
}
pub fn cell_tick(w: &World, p: Pos, rng: &mut FarmRandom) -> Option<NativeId> {
    let b = w.get(p.0, p.1, p.2);
    if redstone_lit(b) {
        return Some(redstone_unlit(b));
    }
    if farmland(b) {
        let water = (-4..=4).any(|dx| {
            (-4..=4).any(|dz| {
                (0..=1).any(|dy| {
                    contained_fluid(w.get(p.0 + dx, p.1 + dy, p.2 + dz))
                        .is_some_and(|(k, _)| k == crate::fluid::FluidKind::Water)
                })
            })
        });
        return Some(hydrated_state(
            b,
            water,
            false,
            wheat(w.get(p.0, p.1 + 1, p.2)),
        ));
    }
    if wheat(b) {
        if b == WHEAT_END {
            return Some(b);
        } // Covered lighting isn't implemented in live gameplay yet; defer rather than pretend.
        if (p.1 + 1..w.max_y()).any(|y| w.get(p.0, y, p.2) != AIR) {
            return None;
        }
        let (mut soil, mut wet, mut crop) = (0u16, 0u16, 0u16);
        let mut i = 0;
        for dx in -1..=1 {
            for dz in -1..=1 {
                let s = w.get(p.0 + dx, p.1 - 1, p.2 + dz);
                if farmland(s) {
                    soil |= 1 << i;
                    if s > FARMLAND_START {
                        wet |= 1 << i;
                    }
                }
                if wheat(w.get(p.0 + dx, p.1, p.2 + dz)) {
                    crop |= 1 << i;
                }
                i += 1;
            }
        }
        return Some(
            WHEAT_START + growth_age((b-WHEAT_START)as u8,15,growth_speed(soil,wet,crop),rng) as NativeId,
        );
    }
    None
}
pub fn verify_growth(path: &std::path::Path) -> Result<String, String> {
    let (mut r, mut g, mut f, mut t) = (0, 0, 0, 0);
    let mut rng = FarmRandom::new(0);
    for l in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = l.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| v[i].parse::<i32>().map_err(|e| e.to_string());
        match v[0] {
            "R" => {
                if n(2)? == 0 {
                    rng.selector = n(1)?;
                }
                let p = rng.position(-32, 80, 48);
                if p != (n(3)?, n(4)?, n(5)?) || rng.selector != n(6)? {
                    return Err(format!("random position mismatch {l}"));
                }
                r += 1;
            }
            "G" => {
                let want = v[4].parse::<f32>().map_err(|e| e.to_string())?;
                if growth_speed(n(1)? as u16, n(2)? as u16, n(3)? as u16) != want {
                    return Err(format!("growth speed mismatch {l}"));
                }
                g += 1;
            }
            "F" => {
                let b = hydrated_state(
                    FARMLAND_START + n(1)? as NativeId,
                    matches!(n(2)?, 1 | 2),
                    false,
                    n(3)? != 0,
                );
                let want = if v[4] == "dirt" {
                    DIRT
                } else {
                    FARMLAND_START + n(5)? as NativeId
                };
                if b != want {
                    return Err(format!("moisture mismatch {l}"));
                }
                f += 1;
            }
            "T" => {
                let mut rng = FarmRandom::new(n(1)? as u64);
                let speed = v[5].parse::<f32>().map_err(|e| e.to_string())?;
                if growth_age(n(2)? as u8, n(3)? as u8, speed, &mut rng) != n(4)? as u8 {
                    return Err(format!("crop tick mismatch {l}"));
                }
                t += 1;
            }
            _ => return Err("unknown growth row".into()),
        }
    }
    if (r, g, f, t) != (1536, 512, 64, 512) {
        return Err("missing growth source".into());
    }
    Ok(format!(
        "source_random_positions={r}\nsource_growth_speed={g}\nsource_moisture_ticks={f}\nsource_crop_ticks={t}\nsource_growth_mismatches=0\n"
    ))
}

#[cfg(test)]
#[test]
fn source_growth_if_supplied() {
    if let Ok(p) = std::env::var("XYO_GROWTH_REFERENCE") {
        println!("{}", verify_growth(std::path::Path::new(&p)).unwrap());
    }
}

use crate::world::NativeId;

impl crate::ore_feature::OreRandom for FarmRandom {
 fn next_int(&mut self,b:u32)->u32{FarmRandom::next_int(self,b)}
 fn next_float(&mut self)->f32{self.source_bits(24)as f32*(1./16777216.)}
 fn next_double(&mut self)->f64{(((self.source_bits(26)as u64)<<27)+self.source_bits(27)as u64)as f64*(1./9007199254740992.)}
 fn next_long(&mut self)->u64{let hi=self.source_bits(32)as i32 as i64;let lo=self.source_bits(32)as i32 as i64;(hi<<32).wrapping_add(lo)as u64}
}
impl FarmRandom{fn source_bits(&mut self,n:u32)->u32{self.random=self.random.wrapping_mul(0x5deece66d).wrapping_add(11)&((1u64<<48)-1);(self.random>>(48-n))as u32}}