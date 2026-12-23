use crate::world::*;
pub fn can_till(b: u8, above: u8, face_y: i32) -> bool {
    matches!(b, GRASS | DIRT) && above == AIR && face_y != -1
}
pub fn can_plant(b: u8, above: u8, face_y: i32) -> bool {
    farmland(b)
        && face_y == 1
        && (above == AIR
            || above == SHORT_GRASS
            || fluid_state(above).is_some_and(|(k, _)| k == crate::fluid::FluidKind::Water))
}

fn block(n: &str) -> Option<u8> {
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
                    FARMLAND_START + age
                } else {
                    c += 1;
                    WHEAT_START + age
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
    if (h, p, f, c, defer) != (120, 120, 8, 8, 72) {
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
pub fn wheat_roll(b: u8, rng: &mut crate::worldgen::Xoroshiro) -> Vec<ItemStack> {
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
        let items = wheat_roll(WHEAT_START + age, rng.as_mut().unwrap());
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
