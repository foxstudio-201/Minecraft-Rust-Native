// Direct source registry namespace. Legacy gameplay IDs remain separate and stable.
// Source IDs store every state; unsupported gameplay properties are never replaced with AIR.
use crate::{palette::State, registry, world::NativeId};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::Path, sync::OnceLock};
pub const BLOCK_BASE: NativeId = 0x0001_0000;
pub const ITEM_BASE: NativeId = 0x8000_0000;
pub const SOURCE_BLOCK_COUNT: usize = 37840;
pub const SOURCE_ITEM_COUNT: usize = 1686;
const HASH: &str = "c7eac9f74de811ca8f01e9a8d5b46430eb74b616e3116fd087ace19810fefbf0";
pub struct SourceCatalog {
    blocks: Vec<State>,
    block_ids: BTreeMap<registry::StateId, NativeId>,
    items: Vec<String>,
    item_ids: BTreeMap<String, NativeId>,
}
fn parse_state(k: &str) -> Result<State, String> {
    let (name, props) = if let Some((n, p)) = k.split_once('[') {
        let p = p.strip_suffix(']').ok_or("Invalid source property list")?;
        let mut map = BTreeMap::new();
        for pair in p.split(',') {
            let (key, val) = pair.split_once('=').ok_or("Invalid source property pair")?;
            if map.insert(key.to_owned(), val.to_owned()).is_some() {
                return Err("Duplicate source property".into());
            }
        }
        (n, map)
    } else {
        (k, BTreeMap::new())
    };
    let s = State::new(name, props)?;
    if registry::key(&s.name, &s.properties) != k {
        return Err("Noncanonical source state".into());
    }
    Ok(s)
}
impl SourceCatalog {
    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        if format!("{:x}", Sha256::digest(&bytes)) != HASH {
            return Err("Source 26.4.1 complete state registry hash mismatch".into());
        }
        let mut out = Self {
            blocks: Vec::new(),
            block_ids: BTreeMap::new(),
            items: Vec::new(),
            item_ids: BTreeMap::new(),
        };
        for l in std::str::from_utf8(&bytes)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let v = l.split('\t').collect::<Vec<_>>();
            if v.len() != 3 {
                return Err("Source registry row".into());
            }
            let id = v[1].parse::<NativeId>().map_err(|e| e.to_string())?;
            match v[0] {
                "B" => {
                    if id as usize != out.blocks.len() {
                        return Err("Noncontiguous source block state ID".into());
                    }
                    let state = parse_state(v[2])?;
                    if out.block_ids.insert(state.id, BLOCK_BASE + id).is_some() {
                        return Err("Source registry state ID collision".into());
                    }
                    out.blocks.push(state);
                }
                "I" => {
                    if id as usize != out.items.len() || !registry::legal_id(v[2]) {
                        return Err("Invalid source item ID".into());
                    }
                    if out
                        .item_ids
                        .insert(v[2].to_owned(), ITEM_BASE + id)
                        .is_some()
                    {
                        return Err("Duplicate source item ID".into());
                    }
                    out.items.push(v[2].to_owned());
                }
                _ => return Err("Unknown source registry category".into()),
            }
        }
        if out.blocks.len() != SOURCE_BLOCK_COUNT || out.items.len() != SOURCE_ITEM_COUNT {
            return Err("Incomplete source state/item registry".into());
        }
        Ok(out)
    }
    pub fn source_block(&self, id: NativeId) -> Option<&State> {
        self.blocks.get(id.checked_sub(BLOCK_BASE)? as usize)
    }
    pub fn source_block_id(&self, s: &State) -> Option<NativeId> {
        let id = *self.block_ids.get(&s.id)?;
        self.source_block(id).filter(|x| *x == s).map(|_| id)
    }
    pub fn source_item(&self, id: NativeId) -> Option<&str> {
        self.items
            .get(id.checked_sub(ITEM_BASE)? as usize)
            .map(String::as_str)
    }
    pub fn source_item_id(&self, name: &str) -> Option<NativeId> {
        self.item_ids.get(name).copied()
    }
    pub fn block_states(&self) -> impl Iterator<Item = (NativeId, &State)> {
        self.blocks
            .iter()
            .enumerate()
            .map(|(i, s)| (BLOCK_BASE + i as NativeId, s))
    }
    pub fn item_names(&self) -> impl Iterator<Item = (NativeId, &str)> {
        self.items
            .iter()
            .enumerate()
            .map(|(i, s)| (ITEM_BASE + i as NativeId, s.as_str()))
    }
}
static SOURCE: OnceLock<Result<SourceCatalog, String>> = OnceLock::new();
pub fn installed() -> Result<&'static SourceCatalog, String> {
    SOURCE
        .get_or_init(|| {
            #[cfg(test)]
            if let Ok(d) = std::env::var("XYO_WIDE_ID_REFERENCE") {
                return SourceCatalog::load(
                    &std::path::PathBuf::from(d).join("source-native-state-ids.tsv"),
                );
            }
            let path = std::env::current_exe()
                .map_err(|e| e.to_string())?
                .parent()
                .ok_or("Missing executable directory")?
                .join("source-data/state-registry-2641/source-native-state-ids.tsv");
            SourceCatalog::load(&path)
        })
        .as_ref()
        .map_err(Clone::clone)
}
#[test]
fn complete_source_registry_when_supplied() {
    let Ok(d) = std::env::var("XYO_WIDE_ID_REFERENCE") else {
        return;
    };
    let cat = SourceCatalog::load(&std::path::PathBuf::from(d).join("source-native-state-ids.tsv"))
        .unwrap();
    let mut n = 0;
    let mut lichen = Vec::new();
    for (id, s) in cat.block_states() {
        assert_eq!(cat.source_block_id(s), Some(id));
        assert_eq!(State::parse(&s.json()).unwrap(), *s);
        if s.name == "minecraft:glow_lichen" {
            lichen.push((id, s));
        }
        n += 1;
    }
    assert_eq!(n, SOURCE_BLOCK_COUNT);
    assert_eq!(lichen.len(), 128);
    for (id, item) in cat.item_names() {
        assert_eq!(cat.source_item_id(item), Some(id));
        assert_eq!(cat.source_item(id), Some(item));
        assert!(id >= ITEM_BASE)
    }
    // All 128 actual lichen states survive compact section pack and JSON, without false playable projection.
    let mut section = crate::palette::Section::new(crate::palette::game_state(crate::world::AIR));
    for (i, (_, s)) in lichen.iter().enumerate() {
        section.set(i + 1, s).unwrap();
    }
    let restored = crate::palette::Section::parse(&section.json()).unwrap();
    for (i, (id, s)) in lichen.iter().enumerate() {
        assert_eq!(restored.state(i + 1), *s);
        assert_eq!(cat.source_block_id(restored.state(i + 1)), Some(*id));
        assert!(*id > 255);
        assert_eq!(restored.projected(i + 1), Some(*id));
    }
    // Legacy gameplay projections remain bit-exact and retain their original numerical IDs.
    for id in 0..=crate::world::MAX_STATE {
        let s = crate::palette::game_state(id);
        assert!(
            cat.source_block_id(s).is_some(),
            "Legacy state absent from exact source {:?}",
            s
        );
    }
    assert_eq!(crate::world::STONE, 3);
    assert_eq!(crate::world::SNOWBALL, 230);
    println!(
        "source_complete_block_states={n} source_items={SOURCE_ITEM_COUNT} glow_lichen_128_packed_roundtrip=true source_aliases_disjoint=true legacy_ids_preserved=true"
    );
}
