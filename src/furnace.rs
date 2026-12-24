use crate::{assets::Reference, world::*};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmeltRecipe {
    pub output: ItemStack,
    pub ticks: u16,
    pub index: usize,
}
pub struct Recipes {
    map: BTreeMap<NativeId, SmeltRecipe>,
    accepted: BTreeSet<NativeId>,
}
impl Recipes {
    pub fn load(r: &mut Reference) -> Result<Self, String> {
        let mut map = BTreeMap::new();
        for (i, name) in [
            "copper_ingot_from_smelting_raw_copper",
            "stone",
            "copper_ingot_from_smelting_copper_ore",
            "cracked_stone_bricks",
            "deepslate",
            "charcoal",
            "coal_from_smelting_coal_ore",
            "coal_from_smelting_deepslate_coal_ore",
            "iron_ingot_from_smelting_raw_iron",
            "iron_ingot_from_smelting_iron_ore",
            "iron_ingot_from_smelting_deepslate_iron_ore",
            "copper_ingot_from_smelting_deepslate_copper_ore",
        ]
        .into_iter()
        .enumerate()
        {
            let v: Value =
                serde_json::from_slice(&r.read(&format!("data/minecraft/recipe/{name}.json"))?)
                    .map_err(|e| e.to_string())?;
            if v["type"] != "minecraft:smelting" {
                return Err("non-smelting recipe".into());
            }
            let inputs = crate::craft::ingredient(r, &v["ingredient"])?;
            if inputs.is_empty() {
                return Err("unsupported input".into());
            }
            let id = crate::craft::item_id(v["result"]["id"].as_str().ok_or("result")?)
                .ok_or("unsupported result")?;
            let recipe = SmeltRecipe {
                output: ItemStack::new(id, v["result"]["count"].as_u64().unwrap_or(1) as u8),
                ticks: v["cookingtime"].as_u64().ok_or("cook time")? as u16,
                index: i,
            };
            for input in inputs {
                map.insert(input, recipe);
            }
        }
        let mut accepted = BTreeSet::new();
        for name in r.base_recipe_paths() {
            let v: Value = serde_json::from_slice(&r.read(&name)?).map_err(|e| e.to_string())?;
            if v["type"] == "minecraft:smelting" {
                accepted.extend(crate::craft::ingredient(r, &v["ingredient"])?);
            }
        }
        Ok(Self { map, accepted })
    }
    pub fn get(&self, id: NativeId) -> Option<SmeltRecipe> {
        self.map.get(&id).copied()
    }
}
pub fn fuel(b: NativeId) -> u16 {
    match b {
        PLANK | LOG | STAIR_START | FENCE | CRAFTING_TABLE => 300,
        SLAB_BOTTOM => 150,
        STICK | OAK_SAPLING_ITEM => 100,
        WOODEN_PICKAXE | WOODEN_HOE => 200,
        LAVA_BUCKET => 20000,
        COAL | CHARCOAL => 1600,
        _ => match extra_cube(b) {
            Some("coal_block") => 16000,
            Some(n) if n.ends_with("_planks") => 300,
            _ => 0,
        },
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Furnace {
    pub slots: [ItemStack; 3],
    pub lit: u16,
    pub duration: u16,
    pub progress: u16,
    pub total: u16,
    pub used: [u32; 12],
}
impl Default for Furnace {
    fn default() -> Self {
        Self {
            slots: [ItemStack::EMPTY; 3],
            lit: 0,
            duration: 0,
            progress: 0,
            total: 200,
            used: [0; 12],
        }
    }
}
impl Furnace {
    pub fn set_slot(&mut self, index: usize, stack: ItemStack, recipes: &Recipes) {
        if index == 0 && !self.slots[0].same_item(stack) {
            self.progress = 0;
            self.total = recipes.get(stack.id).map_or(200, |r| r.ticks);
        }
        self.slots[index] = stack;
    }
    fn can_burn(&self, r: SmeltRecipe) -> bool {
        let o = self.slots[2];
        self.slots[0].count > 0
            && (o.id == AIR
                || o.same_item(r.output)
                    && o.count as u16 + r.output.count as u16 <= max_stack(o.id) as u16)
    }
    pub fn tick(&mut self, recipes: &Recipes) {
        if self.lit > 0 {
            self.lit -= 1;
        }
        let recipe = recipes.get(self.slots[0].id);
        let can = recipe.is_some_and(|r| self.can_burn(r));
        if self.lit == 0 && can && self.slots[1].count > 0 {
            let f = self.slots[1];
            let time = fuel(f.id);
            if time > 0 {
                self.lit = time;
                self.duration = time;
                self.slots[1] = if f.id == LAVA_BUCKET {
                    ItemStack::new(BUCKET, 1)
                } else {
                    f.with_count(f.count - 1)
                };
            }
        }
        if self.lit > 0 && can {
            let r = recipe.unwrap();
            self.progress += 1;
            if self.progress >= self.total {
                self.progress = 0;
                self.total = r.ticks;
                let old = self.slots[2];
                self.slots[2] = r.output.with_count(old.count + r.output.count);
                self.slots[0] = self.slots[0].with_count(self.slots[0].count - 1);
                self.used[r.index] += 1;
            }
        } else if self.lit > 0 {
            self.progress = 0;
        } else if self.progress > 0 {
            self.progress = self.progress.saturating_sub(2);
        }
    }
    pub fn encode(&self) -> String {
        let mut s = format!(
            "{} {} {} {} {} {}",
            self.lit, self.duration, self.progress, self.total, self.used[0], self.used[1]
        );
        for st in self.slots {
            s.push_str(&format!(" {} {} {}", st.id, st.count, st.damage));
        }
        for n in &self.used[2..] {
            s.push_str(&format!(" {n}"));
        }
        s
    }
    pub fn decode(v: &[&str]) -> Option<Self> {
        if !matches!(v.len(), 15 | 18 | 19 | 21 | 24 | 25) {
            return None;
        }
        let mut f = Self {
            lit: v[0].parse().ok()?,
            duration: v[1].parse().ok()?,
            progress: v[2].parse().ok()?,
            total: v[3].parse().ok()?,
            used: [
                v[4].parse().ok()?,
                v[5].parse().ok()?,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
            ],
            slots: [ItemStack::EMPTY; 3],
        };
        if f.lit > f.duration || f.progress > f.total || f.total == 0 {
            return None;
        }
        for i in 0..3 {
            let id = v[6 + 3 * i].parse::<NativeId>().ok()?;
            let count = v[7 + 3 * i].parse::<u8>().ok()?;
            let damage = v[8 + 3 * i].parse::<u16>().ok()?;
            if !item_valid(id)
                || count > max_stack(id)
                || (id == AIR) != (count == 0)
                || damage > 0 && (!tool_item(id) || damage >= max_damage(id))
            {
                return None;
            }
            f.slots[i] = ItemStack::new(id, count).with_damage(damage);
        }
        if v.len() >= 18 {
            for j in 2..(v.len() - 13) {
                f.used[j] = v[13 + j].parse().ok()?;
            }
        }
        Some(f)
    }
}
fn parse_stack(s: &str) -> Option<ItemStack> {
    let (a, b) = s.split_once(':')?;
    let id = if a == "air" {
        AIR
    } else {
        crate::craft::item_id(&format!("minecraft:{a}"))?
    };
    Some(ItemStack::new(id, b.parse().ok()?))
}
pub fn verify(recipes: &Recipes, path: &Path) -> Result<String, String> {
    let (mut cases, mut fuels) = (0, 0);
    let mut f = Furnace::default();
    for l in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = l.split_whitespace().collect::<Vec<_>>();
        match v[0] {
            "H" => {
                if v[1] != "3.50000000"
                    || v[2] != "true"
                    || v[3] != "2.00000000"
                    || v[4] != "true"
                    || v[5] != "4.00000000"
                    || v[6] != "true"
                {
                    return Err("furnace source hardness".into());
                }
            }
            "F" => {
                let id =
                    crate::craft::item_id(&format!("minecraft:{}", v[1])).ok_or("unmapped fuel")?;
                if v[2].parse::<u16>().ok() != Some(fuel(id)) {
                    return Err(format!("fuel source mismatch {l}"));
                }
                fuels += 1;
            }
            "T" => {
                let scenario = v[1].parse::<u8>().map_err(|e| e.to_string())?;
                let t = v[2].parse::<u16>().map_err(|e| e.to_string())?;
                let slots = [
                    parse_stack(v[3]).ok_or("input")?,
                    parse_stack(v[4]).ok_or("fuel")?,
                    parse_stack(v[5]).ok_or("output")?,
                ];
                if t == 0 {
                    f = Furnace::default();
                    for (i, s) in slots.into_iter().enumerate() {
                        f.set_slot(i, s, recipes);
                    }
                } else {
                    if scenario == 5 && t == 150 {
                        f.set_slot(2, ItemStack::new(STONE, 1), recipes);
                    }
                    if scenario == 5 && t == 210 {
                        f.set_slot(2, ItemStack::EMPTY, recipes);
                    }
                    f.tick(recipes);
                }
                let a = [f.lit, f.duration, f.progress, f.total];
                if f.slots != slots
                    || a.into_iter()
                        .enumerate()
                        .any(|(i, x)| v[6 + i].parse::<u16>().ok() != Some(x))
                    || (f.lit > 0) != (v[10] == "true")
                {
                    return Err(format!("furnace source mismatch {l}: {f:?}"));
                }
                cases += 1;
            }
            _ => return Err("unknown furnace source row".into()),
        }
    }
    if (cases, fuels) != (3906, 32) {
        return Err(format!("incomplete source {cases}/{fuels}"));
    }
    Ok(format!(
        "source_furnace_timeline={cases}\nsource_furnace_fuels={fuels}\nsource_furnace_mismatches=0\n"
    ))
}

pub fn verify_extra(recipes: &Recipes, path: &Path) -> Result<String, String> {
    let (mut cases, mut fuels) = (0, 0);
    let mut f = Furnace::default();
    for l in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = l.split_whitespace().collect::<Vec<_>>();
        match v[0] {
            "H" => {
                if v[1] != "3.50000000"
                    || v[2] != "true"
                    || v[3] != "2.00000000"
                    || v[4] != "true"
                    || v[5] != "4.00000000"
                    || v[6] != "true"
                {
                    return Err("furnace source hardness".into());
                }
            }
            "F" => {
                let id =
                    crate::craft::item_id(&format!("minecraft:{}", v[1])).ok_or("unmapped fuel")?;
                if v[2].parse::<u16>().ok() != Some(fuel(id)) {
                    return Err(format!("fuel source mismatch {l}"));
                }
                fuels += 1;
            }
            "T" => {
                let _scenario = v[1].parse::<u8>().map_err(|e| e.to_string())?;
                let t = v[2].parse::<u16>().map_err(|e| e.to_string())?;
                let slots = [
                    parse_stack(v[3]).ok_or("input")?,
                    parse_stack(v[4]).ok_or("fuel")?,
                    parse_stack(v[5]).ok_or("output")?,
                ];
                if t == 0 {
                    f = Furnace::default();
                    for (i, s) in slots.into_iter().enumerate() {
                        f.set_slot(i, s, recipes);
                    }
                } else {
                    f.tick(recipes);
                }
                let a = [f.lit, f.duration, f.progress, f.total];
                if f.slots != slots
                    || a.into_iter()
                        .enumerate()
                        .any(|(i, x)| v[6 + i].parse::<u16>().ok() != Some(x))
                    || (f.lit > 0) != (v[10] == "true")
                {
                    return Err(format!("furnace source mismatch {l}: {f:?}"));
                }
                cases += 1;
            }
            _ => return Err("unknown furnace source row".into()),
        }
    }
    if (cases, fuels) != (1953, 32) {
        return Err(format!("incomplete source {cases}/{fuels}"));
    }
    Ok(format!(
        "source_extra_smelting_timeline={cases}\nsource_extra_smelting_fuels={fuels}\nsource_extra_smelting_mismatches=0\n"
    ))
}

pub fn verify_coal_smelt(recipes: &Recipes, path: &Path) -> Result<String, String> {
    let (mut cases, mut fuels) = (0, 0);
    let mut f = Furnace::default();
    for l in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = l.split_whitespace().collect::<Vec<_>>();
        match v[0] {
            "H" => {
                if v[1] != "3.50000000"
                    || v[2] != "true"
                    || v[3] != "2.00000000"
                    || v[4] != "true"
                    || v[5] != "4.00000000"
                    || v[6] != "true"
                {
                    return Err("furnace source hardness".into());
                }
            }
            "F" => {
                let id =
                    crate::craft::item_id(&format!("minecraft:{}", v[1])).ok_or("unmapped fuel")?;
                if v[2].parse::<u16>().ok() != Some(fuel(id)) {
                    return Err(format!("fuel source mismatch {l}"));
                }
                fuels += 1;
            }
            "T" => {
                let _scenario = v[1].parse::<u8>().map_err(|e| e.to_string())?;
                let t = v[2].parse::<u16>().map_err(|e| e.to_string())?;
                let slots = [
                    parse_stack(v[3]).ok_or("input")?,
                    parse_stack(v[4]).ok_or("fuel")?,
                    parse_stack(v[5]).ok_or("output")?,
                ];
                if t == 0 {
                    f = Furnace::default();
                    for (i, s) in slots.into_iter().enumerate() {
                        f.set_slot(i, s, recipes);
                    }
                } else {
                    f.tick(recipes);
                }
                let a = [f.lit, f.duration, f.progress, f.total];
                if f.slots != slots
                    || a.into_iter()
                        .enumerate()
                        .any(|(i, x)| v[6 + i].parse::<u16>().ok() != Some(x))
                    || (f.lit > 0) != (v[10] == "true")
                {
                    return Err(format!("furnace source mismatch {l}: {f:?}"));
                }
                cases += 1;
            }
            _ => return Err("unknown furnace source row".into()),
        }
    }
    if (cases, fuels) != (1302, 32) {
        return Err(format!("incomplete source {cases}/{fuels}"));
    }
    Ok(format!(
        "source_coal_smelting_timeline={cases}\nsource_coal_smelting_fuels={fuels}\nsource_coal_smelting_mismatches=0\n"
    ))
}

pub fn verify_iron_smelt(recipes: &Recipes, path: &Path) -> Result<String, String> {
    let (mut cases, mut fuels) = (0, 0);
    let mut f = Furnace::default();
    for l in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = l.split_whitespace().collect::<Vec<_>>();
        match v[0] {
            "H" => {
                if v[1] != "3.50000000"
                    || v[2] != "true"
                    || v[3] != "2.00000000"
                    || v[4] != "true"
                    || v[5] != "4.00000000"
                    || v[6] != "true"
                {
                    return Err("furnace source hardness".into());
                }
            }
            "F" => {
                let id =
                    crate::craft::item_id(&format!("minecraft:{}", v[1])).ok_or("unmapped fuel")?;
                if v[2].parse::<u16>().ok() != Some(fuel(id)) {
                    return Err(format!("fuel source mismatch {l}"));
                }
                fuels += 1;
            }
            "T" => {
                let _scenario = v[1].parse::<u8>().map_err(|e| e.to_string())?;
                let t = v[2].parse::<u16>().map_err(|e| e.to_string())?;
                let slots = [
                    parse_stack(v[3]).ok_or("input")?,
                    parse_stack(v[4]).ok_or("fuel")?,
                    parse_stack(v[5]).ok_or("output")?,
                ];
                if t == 0 {
                    f = Furnace::default();
                    for (i, s) in slots.into_iter().enumerate() {
                        f.set_slot(i, s, recipes);
                    }
                } else {
                    f.tick(recipes);
                }
                let a = [f.lit, f.duration, f.progress, f.total];
                if f.slots != slots
                    || a.into_iter()
                        .enumerate()
                        .any(|(i, x)| v[6 + i].parse::<u16>().ok() != Some(x))
                    || (f.lit > 0) != (v[10] == "true")
                {
                    return Err(format!("furnace source mismatch {l}: {f:?}"));
                }
                cases += 1;
            }
            _ => return Err("unknown furnace source row".into()),
        }
    }
    if (cases, fuels) != (1953, 32) {
        return Err(format!("incomplete source {cases}/{fuels}"));
    }
    Ok(format!(
        "source_iron_smelting_timeline={cases}\nsource_iron_smelting_fuels={fuels}\nsource_iron_smelting_mismatches=0\n"
    ))
}

pub fn verify_charcoal(recipes: &Recipes, path: &Path) -> Result<String, String> {
    let (mut cases, mut fuels) = (0, 0);
    let mut f = Furnace::default();
    for l in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = l.split_whitespace().collect::<Vec<_>>();
        match v[0] {
            "H" => {
                if v[1] != "3.50000000"
                    || v[2] != "true"
                    || v[3] != "2.00000000"
                    || v[4] != "true"
                    || v[5] != "4.00000000"
                    || v[6] != "true"
                {
                    return Err("furnace source hardness".into());
                }
            }
            "F" => {
                let id =
                    crate::craft::item_id(&format!("minecraft:{}", v[1])).ok_or("unmapped fuel")?;
                if v[2].parse::<u16>().ok() != Some(fuel(id)) {
                    return Err(format!("fuel source mismatch {l}"));
                }
                fuels += 1;
            }
            "T" => {
                let _scenario = v[1].parse::<u8>().map_err(|e| e.to_string())?;
                let t = v[2].parse::<u16>().map_err(|e| e.to_string())?;
                let slots = [
                    parse_stack(v[3]).ok_or("input")?,
                    parse_stack(v[4]).ok_or("fuel")?,
                    parse_stack(v[5]).ok_or("output")?,
                ];
                if t == 0 {
                    f = Furnace::default();
                    for (i, s) in slots.into_iter().enumerate() {
                        f.set_slot(i, s, recipes);
                    }
                } else {
                    f.tick(recipes);
                }
                let a = [f.lit, f.duration, f.progress, f.total];
                if f.slots != slots
                    || a.into_iter()
                        .enumerate()
                        .any(|(i, x)| v[6 + i].parse::<u16>().ok() != Some(x))
                    || (f.lit > 0) != (v[10] == "true")
                {
                    return Err(format!("furnace source mismatch {l}: {f:?}"));
                }
                cases += 1;
            }
            _ => return Err("unknown furnace source row".into()),
        }
    }
    if (cases, fuels) != (4953, 34) {
        return Err(format!("incomplete source {cases}/{fuels}"));
    }
    Ok(format!(
        "source_charcoal_timeline={cases}\nsource_charcoal_fuels={fuels}\nsource_charcoal_mismatches=0\n"
    ))
}

#[cfg(test)]
#[test]
fn source_furnace_if_supplied() {
    if let (Ok(p), Ok(jar)) = (
        std::env::var("XYO_FURNACE_REFERENCE"),
        std::env::var("XYO_REFERENCE_JAR"),
    ) {
        let mut r = Reference::open(Path::new(&jar), None, &[]).unwrap();
        let recipes = Recipes::load(&mut r).unwrap();
        println!(
            "{}",
            verify(&recipes, &Path::new(&p).join("source-furnace.tsv")).unwrap()
        );
    }
}

pub fn slot_pos(i: usize) -> Option<(i32, i32)> {
    match i {
        0 => Some((56, 17)),
        1 => Some((56, 53)),
        2 => Some((116, 35)),
        3..=29 => Some((
            8 + 18 * ((i - 3) % 9) as i32,
            84 + 18 * ((i - 3) / 9) as i32,
        )),
        30..=38 => Some((8 + 18 * (i - 30) as i32, 142)),
        _ => None,
    }
}
pub fn progress_pixels(f: &Furnace) -> (i32, i32) {
    let flame = if f.lit == 0 {
        0
    } else {
        ((f.lit as f32 / (if f.duration == 0 { 200 } else { f.duration }) as f32).clamp(0., 1.)
            * 13.)
            .ceil() as i32
            + 1
    };
    let burn = if f.total == 0 {
        0
    } else {
        ((f.progress as f32 / f.total as f32).clamp(0., 1.) * 24.).ceil() as i32
    };
    (flame, burn)
}
impl Furnace {
    pub fn click(&mut self, p: &mut Player, i: usize, right: bool, recipes: &Recipes) {
        if i >= 3 {
            if i < 39 {
                p.inventory_pickup(i - 3, right);
            }
            return;
        }
        let a = self.slots[i];
        let b = p.carried;
        let (mut new, mut cursor) = pickup_stack(a, b, right);
        if i == 2 && b.id != AIR {
            if !a.same_item(b) {
                return;
            }
            if a.count > max_stack(b.id).saturating_sub(b.count) {
                return;
            }
            let n = a.count;
            new = a.with_count(a.count - n);
            cursor = b.with_count(b.count + n);
        }
        if i == 1 && b.id != AIR {
            if fuel(b.id) == 0 && b.id != BUCKET {
                return;
            }
            if b.id == BUCKET {
                if a.id == BUCKET {
                    return;
                }
                if a.id == AIR {
                    new = b.with_count(1);
                    cursor = b.with_count(b.count - 1);
                } else if b.count != 1 {
                    return;
                }
            }
        }
        self.set_slot(i, new, recipes);
        p.carried = cursor;
    }
}

pub fn verify_menu(recipes: &Recipes, path: &Path) -> Result<String, String> {
    let mut actor = World::new(2641).spawn();
    let mut f = Furnace::default();
    let (mut layouts, mut clicks, mut pixels) = (0, 0, 0);
    for line in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = line.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| v[i].parse::<u16>().unwrap();
        match v[0] {
            "L" => {
                if slot_pos(n(1) as usize) != Some((n(2) as i32, n(3) as i32)) {
                    return Err(format!("furnace layout {line}"));
                }
                layouts += 1;
            }
            "C" => {
                let i = n(1) as usize;
                f.slots[i] = parse_stack(v[3]).ok_or("input")?;
                actor.carried = parse_stack(v[4]).ok_or("cursor")?;
                f.click(&mut actor, i, n(2) != 0, recipes);
                if f.slots[i] != parse_stack(v[5]).ok_or("output")?
                    || actor.carried != parse_stack(v[6]).ok_or("output cursor")?
                {
                    return Err(format!(
                        "furnace click {line}, got {:?} {:?}",
                        f.slots[i], actor.carried
                    ));
                }
                clicks += 1;
            }
            "P" => {
                f.lit = n(1);
                f.duration = n(2);
                f.progress = n(3);
                f.total = n(4);
                if progress_pixels(&f) != (n(5) as i32, n(6) as i32) {
                    return Err(format!("furnace pixels {line}"));
                }
                pixels += 1;
            }
            _ => return Err("unknown furnace menu fixture".into()),
        }
    }
    if (layouts, clicks, pixels) != (39, 1024, 1024) {
        return Err("furnace menu count".into());
    }
    Ok(format!(
        "source_furnace_menu_layout={layouts}\nsource_furnace_menu_clicks={clicks}\nsource_furnace_progress_pixels={pixels}\nsource_furnace_menu_mismatches=0\n"
    ))
}
#[test]
fn source_furnace_menu_if_supplied() {
    if let (Ok(path), Ok(jar)) = (
        std::env::var("XYO_FURNACE_REFERENCE"),
        std::env::var("XYO_REFERENCE_JAR"),
    ) {
        let mut r = Reference::open(std::path::Path::new(&jar), None, &[]).unwrap();
        let recipes = Recipes::load(&mut r).unwrap();
        println!(
            "{}",
            verify_menu(&recipes, &Path::new(&path).join("source-menu.tsv")).unwrap()
        );
    }
}

impl Furnace {
    fn menu_stack(&self, p: &Player, i: usize) -> ItemStack {
        if i < 3 {
            self.slots[i]
        } else {
            p.inventory_stack(i - 3)
        }
    }
    fn put_menu(&mut self, p: &mut Player, i: usize, s: ItemStack, r: &Recipes) {
        if i < 3 {
            self.set_slot(i, s, r);
        } else {
            p.set_inventory_stack(i - 3, s);
        }
    }
    fn allowed(i: usize, b: ItemStack) -> bool {
        b.id == AIR || i != 2 && (i != 1 || fuel(b.id) > 0 || b.id == BUCKET)
    }
    fn limit(i: usize, b: ItemStack) -> u8 {
        if i == 1 && b.id == BUCKET {
            1
        } else {
            max_stack(b.id)
        }
    }
    pub fn quick_move(&mut self, p: &mut Player, i: usize, r: &Recipes) {
        if i >= 39 {
            return;
        }
        let mut b = self.menu_stack(p, i);
        if b.id == AIR {
            return;
        }
        let dest: Vec<usize> = match i {
            2 => (3..39).rev().collect(),
            0 | 1 => (3..39).collect(),
            _ if r.accepted.contains(&b.id) => vec![0],
            _ if fuel(b.id) > 0 => vec![1],
            3..=29 => (30..39).collect(),
            _ => (3..30).collect(),
        };
        for &j in &dest {
            let a = self.menu_stack(p, j);
            if a.same_item(b) && a.id != AIR {
                let n = b.count.min(Self::limit(j, b).saturating_sub(a.count));
                if n > 0 {
                    self.put_menu(p, j, a.with_count(a.count + n), r);
                    b = b.with_count(b.count - n);
                    if b.id == AIR {
                        break;
                    }
                }
            }
        }
        if b.id != AIR {
            for &j in &dest {
                if self.menu_stack(p, j).id == AIR && Self::allowed(j, b) {
                    let n = b.count.min(Self::limit(j, b));
                    self.put_menu(p, j, b.with_count(n), r);
                    b = b.with_count(b.count - n);
                    break;
                }
            }
        }
        self.put_menu(p, i, b, r);
    }
    pub fn swap(&mut self, p: &mut Player, i: usize, button: usize, r: &Recipes) -> ItemStack {
        if i >= 39 || button > 8 && button != 40 {
            return ItemStack::EMPTY;
        }
        let j = if button == 40 { 36 } else { 27 + button };
        if i >= 3 && i - 3 == j {
            return ItemStack::EMPTY;
        }
        let a = self.menu_stack(p, i);
        let b = p.inventory_stack(j);
        if b.id == AIR {
            self.put_menu(p, i, ItemStack::EMPTY, r);
            p.set_inventory_stack(j, a);
        } else if Self::allowed(i, b) {
            let limit = Self::limit(i, b);
            if a.id == AIR {
                let n = b.count.min(limit);
                self.put_menu(p, i, b.with_count(n), r);
                p.set_inventory_stack(j, b.with_count(b.count - n));
            } else if b.count <= limit {
                self.put_menu(p, i, b, r);
                p.set_inventory_stack(j, a);
            } else {
                self.put_menu(p, i, b.with_count(limit), r);
                p.set_inventory_stack(j, b.with_count(b.count - limit));
                // Source Inventory.add fills existing stacks and then first vacant inventory slot. No remainder in supported fixture.
                let mut rem = a;
                for k in std::iter::once(27 + p.selected)
                    .chain(std::iter::once(36))
                    .chain(27..36)
                    .chain(0..27)
                {
                    let x = p.inventory_stack(k);
                    if x.same_item(rem) {
                        let n = rem.count.min(max_stack(rem.id).saturating_sub(x.count));
                        p.set_inventory_stack(k, x.with_count(x.count + n));
                        rem = rem.with_count(rem.count - n);
                        if rem.id == AIR {
                            break;
                        }
                    }
                }
                if rem.id != AIR {
                    for k in (27..36).chain(0..27) {
                        if p.inventory_stack(k).id == AIR {
                            p.set_inventory_stack(k, rem);
                            rem = ItemStack::EMPTY;
                            break;
                        }
                    }
                }
                return rem;
            }
        }
        ItemStack::EMPTY
    }
}
pub fn verify_actions(r: &Recipes, path: &Path) -> Result<String, String> {
    let mut p = World::new(2641).spawn();
    let mut f = Furnace::default();
    let (mut quick, mut swaps) = (0, 0);
    for line in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = line.split_whitespace().collect::<Vec<_>>();
        let i = v[2].parse::<usize>().map_err(|e| e.to_string())?;
        let b = v[3].parse::<usize>().map_err(|e| e.to_string())?;
        for j in 0..39 {
            f.put_menu(
                &mut p,
                j,
                parse_stack(v[4 + j]).ok_or("source action input")?,
                r,
            );
        }
        p.set_inventory_stack(36, parse_stack(v[43]).ok_or("offhand")?);
        if v[1] == "true" {
            f.quick_move(&mut p, i, r);
            quick += 1;
        } else {
            f.swap(&mut p, i, b, r);
            swaps += 1;
        }
        for j in 0..40 {
            let got = if j == 39 {
                p.inventory_stack(36)
            } else {
                f.menu_stack(&p, j)
            };
            let want = parse_stack(v[44 + j]).ok_or("source action output")?;
            if got != want {
                return Err(format!(
                    "source furnace action {} {} slot={j} got={got:?} want={want:?}; {line}",
                    v[1], i
                ));
            }
        }
    }
    if (quick, swaps) != (1024, 512) {
        return Err("action count".into());
    }
    Ok(format!(
        "source_furnace_quick_moves={quick}\nsource_furnace_swaps={swaps}\nsource_furnace_action_mismatches=0\n"
    ))
}
#[test]
fn source_furnace_actions_if_supplied() {
    if let (Ok(path), Ok(jar)) = (
        std::env::var("XYO_FURNACE_REFERENCE"),
        std::env::var("XYO_REFERENCE_JAR"),
    ) {
        let mut r = Reference::open(Path::new(&jar), None, &[]).unwrap();
        let recipes = Recipes::load(&mut r).unwrap();
        println!(
            "{}",
            verify_actions(&recipes, &Path::new(&path).join("source-actions.tsv")).unwrap()
        );
    }
}

#[test]
fn source_furnace_extra_if_supplied() {
    if let (Ok(path), Ok(jar)) = (
        std::env::var("XYO_FURNACE_REFERENCE"),
        std::env::var("XYO_REFERENCE_JAR"),
    ) {
        let mut r = Reference::open(Path::new(&jar), None, &[]).unwrap();
        let recipes = Recipes::load(&mut r).unwrap();
        println!(
            "{}",
            verify_extra(&recipes, &Path::new(&path).join("source-extra.tsv")).unwrap()
        );
    }
}

#[test]
fn source_charcoal_if_supplied() {
    if let (Ok(path), Ok(jar)) = (
        std::env::var("XYO_CHARCOAL_REFERENCE"),
        std::env::var("XYO_REFERENCE_JAR"),
    ) {
        let mut r = Reference::open(Path::new(&jar), None, &[]).unwrap();
        let recipes = Recipes::load(&mut r).unwrap();
        println!(
            "{}",
            verify_charcoal(&recipes, &Path::new(&path).join("source-charcoal.tsv")).unwrap()
        );
    }
}

use crate::world::NativeId;
