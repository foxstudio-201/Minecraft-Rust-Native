use crate::registry::{self, BlockState, StateId};
use crate::world::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const SECTION_SIZE: usize = 4096;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub name: String,
    pub properties: BTreeMap<String, String>,
    pub id: StateId,
}
impl State {
    pub fn new(name: &str, properties: BTreeMap<String, String>) -> Result<Self, String> {
        if !registry::legal_id(name)
            || properties
                .iter()
                .any(|(k, v)| !registry::legal_property(k) || !registry::legal_property(v))
        {
            return Err("Invalid native palette state".into());
        }
        let id = registry::stable_id(&registry::key(name, &properties));
        Ok(Self {
            name: name.into(),
            properties,
            id,
        })
    }
    pub fn json(&self) -> Value {
        json!({"name":self.name,"properties":self.properties,"state_id":self.id.0})
    }
    pub fn parse(v: &Value) -> Result<Self, String> {
        let name = v["name"].as_str().ok_or("Missing palette name")?;
        let props = v["properties"]
            .as_object()
            .ok_or("Missing palette properties")?
            .iter()
            .map(|(k, v)| {
                Ok((
                    k.clone(),
                    v.as_str().ok_or("Invalid palette property")?.to_owned(),
                ))
            })
            .collect::<Result<BTreeMap<_, _>, String>>()?;
        let out = Self::new(name, props)?;
        if v["state_id"].as_u64() != Some(out.id.0 as u64) {
            return Err("State ID mismatch".into());
        }
        Ok(out)
    }
}
impl From<&BlockState> for State {
    fn from(s: &BlockState) -> Self {
        Self {
            name: s.name.clone(),
            properties: s.properties.clone(),
            id: s.id,
        }
    }
}
fn props(p: &[(&str, &str)]) -> BTreeMap<String, String> {
    p.iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}
static GAME_STATES: OnceLock<Vec<State>> = OnceLock::new();
pub fn game_state(b: NativeId) -> &'static State {
    if crate::wet_fence_stairs::is_wet(b) {
        return crate::source_catalog::installed()
            .expect("Source wet fence/stair registry")
            .source_block(b)
            .expect("Exact wet state");
    }
    if crate::dry_vegetation::is(b)
        || crate::cracking_ice::is(b)
        || crate::cactus::is(b)
        || crate::lichen::is_lichen(b)
        || b == crate::dripstone::BLOCK
        || crate::pointed::profile(b).is_some()
        || crate::snowy::STATES.contains(&b)
        || b == crate::ice_block::BLOCK
        || crate::tall_grass::is_tall(b)
        || crate::fern::is_fern(b)
        || b != LEAVES && crate::oak_leaves::is_leaf(b)
        || crate::decorators::is_decorator(b)
        || crate::hive::profile(b).is_some()
        || b == crate::oak_sapling::POPPY
        || crate::birch_tree::is_playable(b)
        || crate::spruce_tree::is_playable(b)
        || crate::acacia_tree::is_playable(b)
        || crate::jungle_tree::is_playable(b)
        || crate::cocoa::Cocoa::decode(b).is_some()
        || crate::forest_flower::is_flower(b)
        || crate::moss::is_moss(b)
        || crate::moss_veg::is_vegetation(b)
        || crate::pale_carpet::decode(b).is_some()
        || crate::cave_vines::decode(b).is_some()
        || b == crate::spore_blossom::BLOCK
        || crate::hanging_roots::is_root(b)
        || b == crate::hanging_roots::DIRT
        || crate::dripleaf_runtime::is(b)
        || b == crate::redstone_power::BLOCK
        || crate::sugar_cane::is(b)
    {
        return crate::source_catalog::installed()
            .expect("Lichen source registry")
            .source_block(b)
            .expect("Exact source state");
    }
    &GAME_STATES.get_or_init(|| {
        (0..=MAX_STATE)
            .map(|b| {
                let (name, p) = match b {
                    AIR => ("air", props(&[])),
                    GRASS => ("grass_block", props(&[("snowy", "false")])),
                    DIRT => ("dirt", props(&[])),
                    STONE => ("stone", props(&[])),
                    LOG => ("oak_log", props(&[("axis", "y")])),
                    LEAVES => (
                        "oak_leaves",
                        props(&[
                            ("distance", "7"),
                            ("persistent", "false"),
                            ("waterlogged", "false"),
                        ]),
                    ),
                    SAND => ("sand", props(&[])),
                    PLANK => ("oak_planks", props(&[])),
                    BEDROCK => ("bedrock", props(&[])),
                    SLAB_BOTTOM | SLAB_TOP | SLAB_DOUBLE | SLAB_WET_BOTTOM | SLAB_WET_TOP => (
                        "oak_slab",
                        props(&[
                            (
                                "type",
                                match b {
                                    SLAB_BOTTOM | SLAB_WET_BOTTOM => "bottom",
                                    SLAB_TOP | SLAB_WET_TOP => "top",
                                    _ => "double",
                                },
                            ),
                            ("waterlogged", if wet_slab(b) { "true" } else { "false" }),
                        ]),
                    ),
                    FENCE => (
                        "oak_fence",
                        props(&[
                            ("north", "false"),
                            ("east", "false"),
                            ("south", "false"),
                            ("west", "false"),
                            ("waterlogged", "false"),
                        ]),
                    ),
                    SHORT_GRASS => ("short_grass", props(&[])),
                    DANDELION => ("dandelion", props(&[])),
                    SAPLING_STAGE0 | SAPLING_STAGE1 => (
                        "oak_sapling",
                        props(&[("stage", if b == SAPLING_STAGE0 { "0" } else { "1" })]),
                    ),
                    LOG_X => ("oak_log", props(&[("axis", "x")])),
                    LOG_Z => ("oak_log", props(&[("axis", "z")])),
                    DEEPSLATE => ("deepslate", props(&[("axis", "y")])),
                    BASALT => ("basalt", props(&[("axis", "y")])),
                    SOUL_SOIL => ("soul_soil", props(&[])),
                    BLUE_ICE => ("blue_ice", props(&[])),
                    CRAFTING_TABLE => ("crafting_table", props(&[])),
                    COBBLED_DEEPSLATE => ("cobbled_deepslate", props(&[])),
                    COAL_ORE => ("coal_ore", props(&[])),
                    DEEPSLATE_COAL_ORE => ("deepslate_coal_ore", props(&[])),
                    IRON_ORE => ("iron_ore", props(&[])),
                    DEEPSLATE_IRON_ORE => ("deepslate_iron_ore", props(&[])),
                    RAW_IRON_BLOCK => ("raw_iron_block", props(&[])),
                    DEEPSLATE_COPPER_ORE => ("deepslate_copper_ore", props(&[])),
                    POWDER_SNOW => ("powder_snow", props(&[])),
                    b if snow_layer(b).is_some() => (
                        "snow",
                        BTreeMap::from([("layers".into(), snow_layer(b).unwrap().to_string())]),
                    ),
                    b if crystal_state(b).is_some() => {
                        let (f, wet) = crystal_state(b).unwrap();
                        (
                            "ice_crystal",
                            props(&[
                                ("facing", CRYSTAL_FACING[f]),
                                ("waterlogged", if wet { "true" } else { "false" }),
                            ]),
                        )
                    }
                    b if remaining_name(b).is_some() => (remaining_name(b).unwrap(), props(&[])),
                    b if deep_ore_name(b).is_some() => (
                        deep_ore_name(b).unwrap(),
                        if redstone_state(b) {
                            props(&[("lit", if redstone_lit(b) { "true" } else { "false" })])
                        } else {
                            props(&[])
                        },
                    ),
                    b if furnace(b) => (
                        "furnace",
                        props(&[
                            ("facing", FACING[((b - FURNACE_START) / 2) as usize]),
                            (
                                "lit",
                                if (b - FURNACE_START) % 2 == 1 {
                                    "true"
                                } else {
                                    "false"
                                },
                            ),
                        ]),
                    ),
                    b if farmland(b) => (
                        "farmland",
                        BTreeMap::from([("moisture".into(), (b - FARMLAND_START).to_string())]),
                    ),
                    b if wheat(b) => (
                        "wheat",
                        BTreeMap::from([("age".into(), (b - WHEAT_START).to_string())]),
                    ),
                    b if fluid_state(b).is_some() => {
                        let (k, l) = fluid_state(b).unwrap();
                        (
                            if k == crate::fluid::FluidKind::Water {
                                "water"
                            } else {
                                "lava"
                            },
                            BTreeMap::from([("level".into(), l.to_string())]),
                        )
                    }
                    b if terrain_extra(b).is_some() => (
                        terrain_extra(b).unwrap(),
                        if matches!(b, 132 | 134) {
                            props(&[("snowy", "false")])
                        } else {
                            props(&[])
                        },
                    ),
                    b if extra_cube(b).is_some() => (extra_cube(b).unwrap(), props(&[])),
                    _ => {
                        let (f, t) = stair_state(b).expect("Known native state");
                        (
                            "oak_stairs",
                            props(&[
                                ("facing", FACING[f]),
                                ("half", if t { "top" } else { "bottom" }),
                                ("shape", "straight"),
                                ("waterlogged", "false"),
                            ]),
                        )
                    }
                };
                State::new(&format!("minecraft:{name}"), p).unwrap()
            })
            .collect()
    })[b as usize]
}
static GAME_IDS: OnceLock<BTreeMap<StateId, NativeId>> = OnceLock::new();
pub fn gameplay(s: &State) -> Option<NativeId> {
    if let Some(b) = crate::wet_fence_stairs::state_id(s) {
        return Some(b);
    }
    if let Some(b) = crate::dry_vegetation::state_id(s) {
        return Some(b);
    }
    if let Some(b) = crate::cracking_ice::state_id(s) {
        return Some(b);
    }
    if let Some(b) = crate::cactus::state_id(s) {
        return Some(b);
    }
    if let Some(b) = crate::sugar_cane::state_id(s) {
        return Some(b);
    }
    if s.name == "minecraft:redstone_block" && s.properties.is_empty() {
        return Some(crate::redstone_power::BLOCK);
    }
    if let Some(b) =
        crate::small_dripleaf::Small::state_id(s).or_else(|| crate::big_dripleaf::Big::state_id(s))
    {
        return Some(b);
    }
    if let Some(id) = crate::hanging_roots::state_id(s) {
        return Some(id);
    }
    if let Some(id) = crate::azalea_leaf::state_id(&s.name, &s.properties) {
        return Some(id);
    }
    if s.name == "minecraft:spore_blossom" {
        return s
            .properties
            .is_empty()
            .then_some(crate::spore_blossom::BLOCK);
    }
    if matches!(
        s.name.as_str(),
        "minecraft:cave_vines" | "minecraft:cave_vines_plant"
    ) {
        return crate::source_catalog::installed()
            .ok()?
            .source_block_id(s)
            .filter(|&b| crate::cave_vines::decode(b).is_some());
    }
    if s.name == "minecraft:pale_moss_carpet" {
        return crate::source_catalog::installed()
            .ok()?
            .source_block_id(s)
            .filter(|&b| crate::pale_carpet::decode(b).is_some());
    }
    if let Some(b) = crate::moss_veg::id(&s.name) {
        return s.properties.is_empty().then_some(b);
    }
    if let Some(b) = crate::moss::id(&s.name) {
        return s.properties.is_empty().then_some(b);
    }
    if matches!(
        s.name.as_str(),
        "minecraft:jungle_log"
            | "minecraft:stripped_jungle_log"
            | "minecraft:jungle_wood"
            | "minecraft:stripped_jungle_wood"
            | "minecraft:jungle_leaves"
            | "minecraft:jungle_sapling"
            | "minecraft:cocoa"
    ) {
        return crate::source_catalog::installed()
            .ok()?
            .source_block_id(s)
            .filter(|&b| {
                crate::jungle_tree::is_playable(b) || crate::cocoa::Cocoa::decode(b).is_some()
            });
    }
    if matches!(
        s.name.as_str(),
        "minecraft:acacia_log" | "minecraft:acacia_leaves" | "minecraft:acacia_sapling"
    ) {
        return crate::source_catalog::installed()
            .ok()?
            .source_block_id(s)
            .filter(|&b| crate::acacia_tree::is_playable(b));
    }
    if matches!(
        s.name.as_str(),
        "minecraft:spruce_log" | "minecraft:spruce_leaves" | "minecraft:spruce_sapling"
    ) {
        return crate::source_catalog::installed()
            .ok()?
            .source_block_id(s)
            .filter(|&b| crate::spruce_tree::is_playable(b));
    }
    if matches!(
        s.name.as_str(),
        "minecraft:birch_log" | "minecraft:birch_leaves" | "minecraft:birch_sapling"
    ) {
        return crate::source_catalog::installed()
            .ok()?
            .source_block_id(s)
            .filter(|&b| crate::birch_tree::is_playable(b));
    }
    if s.name == "minecraft:poppy" && s.properties.is_empty() {
        return Some(crate::oak_sapling::POPPY);
    }
    if let Some(b) = crate::forest_flower::state_id(&s.name, &s.properties)
        .or_else(|| crate::decorators::state_id(&s.name, &s.properties))
        .or_else(|| crate::hive::state_id(&s.name, &s.properties))
    {
        return Some(b);
    }
    if s.name == "minecraft:oak_leaves" {
        let distance = s.properties.get("distance")?.parse::<u8>().ok()?;
        if !(1..=7).contains(&distance) || s.properties.len() != 3 {
            return None;
        }
        let persistent = s.properties.get("persistent")?.parse::<bool>().ok()?;
        let wet = s.properties.get("waterlogged")?.parse::<bool>().ok()?;
        return Some(crate::oak_leaves::id(crate::oak_leaves::Leaf {
            distance,
            persistent,
            wet,
        }));
    }
    if s.name == "minecraft:glow_lichen"
        || s.name == "minecraft:dripstone_block"
        || s.name == "minecraft:pointed_dripstone"
        || s.name == "minecraft:ice"
        || s.name == "minecraft:tall_grass"
        || s.name == "minecraft:fern"
        || s.name == "minecraft:large_fern"
        || s.name == "minecraft:oak_leaves"
        || s.properties.get("snowy").is_some_and(|v| v == "true")
    {
        return crate::source_catalog::installed()
            .ok()?
            .source_block_id(s)
            .filter(|&b| {
                crate::lichen::is_lichen(b)
                    || b == crate::dripstone::BLOCK
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || b == crate::ice_block::BLOCK
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_fern(b)
                    || crate::oak_leaves::is_leaf(b)
            });
    }
    let ids = GAME_IDS.get_or_init(|| {
        let mut out = BTreeMap::new();
        for id in 0..=MAX_STATE {
            let k = game_state(id).id;
            assert!(
                out.insert(k, id).is_none(),
                "Legacy gameplay state collision"
            );
        }
        out
    });
    ids.get(&s.id).copied().filter(|&id| game_state(id) == s)
}

pub fn effective_state(w: &World, p: Pos, b: NativeId) -> State {
    effective_state_query(w, p, b, false)
}
pub fn client_effective_state(w: &World, p: Pos, b: NativeId) -> State {
    effective_state_query(w, p, b, true)
}
fn effective_state_query(w: &World, p: Pos, b: NativeId, client: bool) -> State {
    let mut props = game_state(b).properties.clone();
    if let Some((f, top)) = stair_state(b) {
        props.insert(
            "shape".into(),
            SHAPES[if client {
                w.client_stair_shape(p, f, top)
            } else {
                w.stair_shape(p, f, top)
            }]
            .into(),
        );
    }
    if crate::wet_fence_stairs::is_fence(b) {
        let mask = if client {
            w.client_fence_mask(p)
        } else {
            w.fence_mask(p)
        };
        for (i, d) in FACING.iter().enumerate() {
            props.insert(
                d.to_string(),
                if mask & (1 << i) != 0 {
                    "true"
                } else {
                    "false"
                }
                .into(),
            );
        }
    }
    State::new(&game_state(b).name, props).unwrap()
}
pub fn native_projection(state: &State) -> Option<NativeId> {
    if let Some(b) = gameplay(state) {
        return Some(b);
    }
    let mut props = state.properties.clone();
    if state.name == "minecraft:oak_stairs" {
        let shape = props.get("shape")?;
        if !SHAPES.contains(&shape.as_str()) {
            return None;
        }
        props.insert("shape".into(), "straight".into());
    } else if state.name == "minecraft:oak_fence" {
        for d in FACING {
            if !["true", "false"].contains(&props.get(d)?.as_str()) {
                return None;
            }
            props.insert(d.into(), "false".into());
        }
    } else {
        return None;
    }
    gameplay(&State::new(&state.name, props).ok()?)
}

#[derive(Clone, Debug)]
pub struct Section {
    pub palette: Vec<State>,
    projections: Vec<Option<NativeId>>,
    bits: usize,
    words: Vec<u64>,
}
impl Section {
    pub fn new(state: &State) -> Self {
        Self {
            palette: vec![state.clone()],
            projections: vec![gameplay(state)],
            bits: 0,
            words: Vec::new(),
        }
    }
    fn index(&self, cell: usize) -> usize {
        if self.bits == 0 {
            return 0;
        }
        let per = 64 / self.bits;
        ((self.words[cell / per] >> ((cell % per) * self.bits)) & ((1 << self.bits) - 1)) as usize
    }
    fn write(&mut self, cell: usize, index: usize) {
        if self.bits == 0 {
            return;
        }
        let per = 64 / self.bits;
        let shift = (cell % per) * self.bits;
        let mask = ((1u64 << self.bits) - 1) << shift;
        self.words[cell / per] = (self.words[cell / per] & !mask) | ((index as u64) << shift);
    }
    fn grow(&mut self, bits: usize) {
        if self.bits == bits {
            return;
        }
        let prev = (0..SECTION_SIZE).map(|i| self.index(i)).collect::<Vec<_>>();
        self.bits = bits;
        self.words = vec![0; SECTION_SIZE.div_ceil(64 / bits)];
        for (i, v) in prev.into_iter().enumerate() {
            self.write(i, v);
        }
    }
    fn intern(&mut self, state: &State) -> Result<usize, String> {
        if let Some(i) = self.palette.iter().position(|s| s.id == state.id) {
            if self.palette[i] != *state {
                return Err("Native state hash collision".into());
            }
            return Ok(i);
        }
        if self.palette.len() == SECTION_SIZE {
            return Err("Section palette limit".into());
        }
        let i = self.palette.len();
        self.palette.push(state.clone());
        self.projections.push(gameplay(state));
        let bits = (usize::BITS - i.leading_zeros()) as usize;
        self.grow(bits);
        Ok(i)
    }
    pub fn set(&mut self, cell: usize, state: &State) -> Result<(), String> {
        if cell >= SECTION_SIZE {
            return Err("Invalid cell index".into());
        }
        let index = self.intern(state)?;
        self.write(cell, index);
        Ok(())
    }
    pub fn state(&self, cell: usize) -> &State {
        &self.palette[self.index(cell)]
    }
    pub fn projected(&self, cell: usize) -> Option<NativeId> {
        self.projections[self.index(cell)]
    }
    pub fn json(&self) -> Value {
        json!({"palette":self.palette.iter().map(State::json).collect::<Vec<_>>(),"bits":self.bits,"data":self.words})
    }
    pub fn parse(v: &Value) -> Result<Self, String> {
        let states = v["palette"].as_array().ok_or("Missing section palette")?;
        if states.is_empty() || states.len() > SECTION_SIZE {
            return Err("Invalid palette size".into());
        }
        let first = State::parse(&states[0])?;
        let mut out = Self::new(&first);
        for state in &states[1..] {
            let s = State::parse(state)?;
            let prior = out.palette.len();
            if out.intern(&s)? != prior {
                return Err("Duplicate palette state".into());
            }
        }
        let bits = v["bits"].as_u64().ok_or("Missing palette bits")? as usize;
        if bits != out.bits {
            return Err("Palette width mismatch".into());
        }
        let a = v["data"].as_array().ok_or("Missing packed data")?;
        if a.len() != out.words.len() {
            return Err("Palette data length mismatch".into());
        }
        for (i, v) in a.iter().enumerate() {
            out.words[i] = v.as_u64().ok_or("Invalid packed word")?;
        }
        if (0..SECTION_SIZE).any(|i| out.index(i) >= out.palette.len()) {
            return Err("Palette index range".into());
        }
        Ok(out)
    }
    pub fn packed_bytes(&self) -> usize {
        self.words.len() * 8
    }
}

pub fn snapshot_anvil(chunk: &crate::anvil::Chunk) -> Result<Value, String> {
    let mut sections = Vec::new();
    for s in &chunk.sections {
        let mut native = Section::new(&State::from(&s.palette[0]));
        for state in &s.palette {
            native.intern(&State::from(state))?;
        }
        for (i, state) in s.indices.iter().enumerate() {
            native.set(i, &State::from(&s.palette[*state as usize]))?;
        }
        let data = native.json();
        let decoded = Section::parse(&data)?;
        for i in 0..SECTION_SIZE {
            if decoded.state(i) != &State::from(&s.palette[s.indices[i] as usize]) {
                return Err("Native snapshot state mismatch".into());
            }
        }
        sections.push(json!({"y":s.y,"storage":data,"unsupported_projection_cells":(0..SECTION_SIZE).filter(|&i|decoded.projected(i).is_none()).count()}));
    }
    Ok(
        json!({"native_snapshot_version":1,"source_data_version":chunk.version,"chunk":[chunk.x,chunk.z],"sections":sections,"light_sections":chunk.light_sections.iter().map(|(y,data)|json!({"y":y,"data":data.json()})).collect::<Vec<_>>(),"playable_import":false}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packed_palette_growth_and_unknown_roundtrip() {
        let mut s = Section::new(game_state(AIR));
        for i in 0..256 {
            let q =
                State::new("example:future", props(&[("value", &format!("state_{i}"))])).unwrap();
            s.set(i * 13, &q).unwrap();
        }
        let bytes = s.json();
        let r = Section::parse(&bytes).unwrap();
        for i in 0..SECTION_SIZE {
            assert_eq!(r.state(i), s.state(i));
            assert_eq!(r.projected(i), s.projected(i));
        }
        assert!(r.projected(13).is_none());
        assert!(r.packed_bytes() < SECTION_SIZE * 4);
        let mut bad = bytes;
        bad["data"][0] = json!(u64::MAX);
        assert!(Section::parse(&bad).is_err());
    }
}

use crate::world::NativeId;

#[test]
fn wide_palette_1025_order_and_widths_when_supplied() {
    let Ok(_) = std::env::var("XYO_WIDE_ID_REFERENCE") else {
        return;
    };
    let cat = crate::source_catalog::installed().unwrap();
    let air = game_state(AIR);
    let mut states = cat
        .block_states()
        .filter(|(_, s)| {
            *s != air && s.name != "minecraft:glow_lichen" && s.name != "minecraft:dripstone_block"
        })
        .take(1024)
        .map(|(_, s)| s)
        .collect::<Vec<_>>();
    states.extend(
        cat.block_states()
            .filter(|(_, s)| {
                s.name == "minecraft:glow_lichen" || s.name == "minecraft:dripstone_block"
            })
            .map(|(_, s)| s),
    );
    assert_eq!(states.len(), 1153);
    let mut a = Section::new(air);
    let mut transitions = std::collections::BTreeSet::new();
    transitions.insert(a.bits);
    for (i, s) in states.iter().enumerate() {
        let expected = cat.source_block_id(s).unwrap();
        assert!(expected > 255);
        a.set(i + 1, s).unwrap();
        assert_eq!(a.state(i + 1), *s);
        assert_eq!(cat.source_block_id(a.state(i + 1)), Some(expected));
        let n = i + 1;
        assert_eq!(a.bits, (usize::BITS - n.leading_zeros()) as usize);
        transitions.insert(a.bits);
    }
    let a = Section::parse(&a.json()).unwrap();
    let mut b = Section::new(air);
    for (i, s) in states.iter().enumerate().rev() {
        b.set(i + 1, s).unwrap();
    }
    let b = Section::parse(&b.json()).unwrap();
    for i in 0..SECTION_SIZE {
        assert_eq!(a.state(i), b.state(i));
        assert_eq!(a.projected(i), b.projected(i));
    }
    assert_eq!(transitions, (0..=11).collect());
    assert_eq!(a.bits, 11);
    for (i, s) in states.iter().enumerate() {
        if s.name == "minecraft:glow_lichen" || s.name == "minecraft:dripstone_block" {
            assert_eq!(a.projected(i + 1), cat.source_block_id(s));
        }
    }
    let unsupported = states
        .iter()
        .find(|s| native_projection(s).is_none())
        .unwrap();
    assert!(a.palette.iter().any(|s| s == *unsupported));
    println!(
        "wide_palette_distinct_states={} bit_widths=0..11 reverse_intern_order_semantic_equal=true unsupported_preserved_not_air=true wide_playable_projection_exact=true",
        states.len() + 1
    );
}
