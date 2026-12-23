use crate::assets::Reference;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

type Result<T> = std::result::Result<T, String>;
const LEGACY: [&str; 9] = [
    "minecraft:air",
    "minecraft:grass_block",
    "minecraft:dirt",
    "minecraft:stone",
    "minecraft:oak_log",
    "minecraft:oak_leaves",
    "minecraft:sand",
    "minecraft:oak_planks",
    "minecraft:bedrock",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct BlockId(pub(crate) u16);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct StateId(pub(crate) u32);
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BlockState {
    pub(crate) block: Option<BlockId>,
    pub(crate) name: String,
    pub(crate) properties: BTreeMap<String, String>,
    pub(crate) id: StateId,
}
#[derive(Clone, Debug, Default)]
struct PropertyHints {
    values: BTreeSet<String>,
    negated: bool,
}
#[derive(Clone, Debug, Default)]
struct BlockRecord {
    properties: BTreeMap<String, PropertyHints>,
    variants: usize,
    multipart: usize,
    model_refs: usize,
}
pub(crate) struct Registry {
    entries: BTreeMap<String, (BlockId, BlockRecord)>,
    interned: BTreeMap<StateId, String>,
}
pub(crate) fn legal_id(name: &str) -> bool {
    let Some((ns, path)) = name.split_once(':') else {
        return false;
    };
    !ns.is_empty()
        && !path.is_empty()
        && ns
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_.-".contains(&c))
        && path.split('/').all(|p| {
            !p.is_empty()
                && p != "."
                && p != ".."
                && p.bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_.-".contains(&c))
        })
}
pub(crate) fn legal_property(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_.-".contains(&c))
}
pub(crate) fn key(name: &str, props: &BTreeMap<String, String>) -> String {
    let mut s = name.to_owned();
    if !props.is_empty() {
        s.push('[');
        for (i, (k, v)) in props.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(k);
            s.push('=');
            s.push_str(v);
        }
        s.push(']');
    }
    s
}
pub(crate) fn stable_id(k: &str) -> StateId {
    let mut h = 2_166_136_261_u32;
    for b in k.bytes() {
        h = (h ^ (b as u32)).wrapping_mul(16_777_619);
    }
    StateId(h)
}
fn insert_hint(record: &mut BlockRecord, name: &str, selector: &str) -> Result<()> {
    if !legal_property(name) {
        return Err(format!("Invalid model selector property {name}"));
    }
    let h = record.properties.entry(name.to_owned()).or_default();
    for s in selector.split('|') {
        let (neg, v) = if let Some(v) = s.strip_prefix('!') {
            (true, v)
        } else {
            (false, s)
        };
        if !legal_property(v) {
            return Err(format!("Unsupported model selector value {selector}"));
        }
        h.negated |= neg;
        h.values.insert(v.to_owned());
    }
    Ok(())
}
fn condition(v: &Value, out: &mut BlockRecord) -> Result<()> {
    match v {
        Value::Object(map) => {
            for (k, v) in map {
                if k == "OR" || k == "AND" {
                    condition(v, out)?;
                } else {
                    insert_hint(out, k, v.as_str().ok_or("Unsupported condition type")?)?;
                }
            }
        }
        Value::Array(items) => {
            for i in items {
                condition(i, out)?;
            }
        }
        _ => return Err("Unsupported block model condition".into()),
    }
    Ok(())
}
fn model_count(v: &Value) -> Result<usize> {
    if let Some(arr) = v.as_array() {
        if arr.is_empty() {
            return Err("Empty model alternatives".into());
        }
        let mut c = 0;
        for x in arr {
            c += model_count(x)?;
        }
        return Ok(c);
    }
    if !v["model"].is_string() {
        return Err("Blockstate has missing model path".into());
    }
    Ok(1)
}
fn parse(v: &Value) -> Result<BlockRecord> {
    let mut rec = BlockRecord::default();
    if let Some(variants) = v["variants"].as_object() {
        rec.variants = variants.len();
        for (selector, m) in variants {
            rec.model_refs += model_count(m)?;
            for p in selector.split(',').filter(|s| !s.is_empty()) {
                let (k, v) = p.split_once('=').ok_or("Malformed variant selector")?;
                insert_hint(&mut rec, k, v)?;
            }
        }
    }
    if let Some(parts) = v["multipart"].as_array() {
        rec.multipart = parts.len();
        for p in parts {
            rec.model_refs += model_count(&p["apply"])?;
            if let Some(c) = p.get("when") {
                condition(c, &mut rec)?;
            }
        }
    }
    if rec.variants + rec.multipart == 0 {
        return Err("Blockstate has neither variants nor multipart".into());
    }
    Ok(rec)
}
impl Registry {
    pub(crate) fn build(r: &mut Reference) -> Result<Self> {
        let paths = r.base_blockstate_paths();
        let mut data = BTreeMap::new();
        for path in paths {
            let name = path
                .strip_prefix("assets/minecraft/blockstates/")
                .and_then(|s| s.strip_suffix(".json"))
                .ok_or("Invalid blockstate asset path")?;
            let id = format!("minecraft:{name}");
            if !legal_id(&id) {
                return Err(format!("Invalid resource identifier {id}"));
            }
            data.insert(
                id,
                parse(&r.base_json(&path)?).map_err(|e| format!("{path}: {e}"))?,
            );
        }
        Self::from_records(data)
    }
    fn from_records(mut data: BTreeMap<String, BlockRecord>) -> Result<Self> {
        let mut entries = BTreeMap::new();
        for (i, name) in LEGACY.iter().enumerate() {
            let record = data
                .remove(*name)
                .ok_or_else(|| format!("Missing baseline {name}"))?;
            entries.insert(name.to_string(), (BlockId(i as u16), record));
        }
        for (i, (name, rec)) in data.into_iter().enumerate() {
            let id =
                u16::try_from(i + LEGACY.len()).map_err(|_| "Block asset ID limit exceeded")?;
            entries.insert(name, (BlockId(id), rec));
        }
        Ok(Self {
            entries,
            interned: BTreeMap::new(),
        })
    }
    pub(crate) fn resolve(
        &mut self,
        name: &str,
        properties: BTreeMap<String, String>,
    ) -> Result<BlockState> {
        if !legal_id(name)
            || properties
                .iter()
                .any(|(k, v)| !legal_property(k) || !legal_property(v))
        {
            return Err("Invalid blockstate name or property".into());
        }
        let key = key(name, &properties);
        let id = stable_id(&key);
        if let Some(other) = self.interned.get(&id) {
            if other != &key {
                return Err(format!("Native state ID hash collision: {other} and {key}"));
            }
        } else {
            self.interned.insert(id, key);
        }
        Ok(BlockState {
            block: self.entries.get(name).map(|x| x.0),
            name: name.to_owned(),
            properties,
            id,
        })
    }
    pub(crate) fn report(&self) -> String {
        let variants = self
            .entries
            .values()
            .filter(|(_, r)| r.variants != 0)
            .count();
        let multipart = self
            .entries
            .values()
            .filter(|(_, r)| r.multipart != 0)
            .count();
        let selectors = self
            .entries
            .values()
            .map(|(_, r)| r.variants)
            .sum::<usize>();
        let parts = self
            .entries
            .values()
            .map(|(_, r)| r.multipart)
            .sum::<usize>();
        let model_refs = self
            .entries
            .values()
            .map(|(_, r)| r.model_refs)
            .sum::<usize>();
        let props = self
            .entries
            .values()
            .map(|(_, r)| r.properties.len())
            .sum::<usize>();
        format!(
            "indexed_blockstate_asset_names={}\nvariant_files={variants}\nmultipart_files={multipart}\nvariant_selectors={selectors}\nmultipart_entries={parts}\nmodel_references={model_refs}\nproperty_hint_pairs={props}\nlegacy_block_ids_preserved=0..8\nblock_ids_native_only=u16 deterministic sorted asset names\nstate_ids_native_only=u32 canonical key stable hash collision checked\nregistry_scope=asset blockstate selectors only; logical registry and protocol state IDs NOT inferred\n",
            self.entries.len()
        )
    }
    pub(crate) fn table(&self) -> String {
        let mut rows = self.entries.iter().collect::<Vec<_>>();
        rows.sort_by_key(|(_, v)| v.0);
        let mut out = String::from(
            "native_block_id\tblockstate_asset_name\tvariant_selectors\tmultipart_entries\tproperty_hints_not_full_schema\n",
        );
        for (name, (id, r)) in rows {
            let props = r
                .properties
                .iter()
                .map(|(k, h)| {
                    format!(
                        "{k}={}{}",
                        h.values.iter().cloned().collect::<Vec<_>>().join("|"),
                        if h.negated {
                            " (includes negated selector)"
                        } else {
                            ""
                        }
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            out.push_str(&format!(
                "{}\t{name}\t{}\t{}\t{props}\n",
                id.0, r.variants, r.multipart
            ));
        }
        out
    }
    #[cfg(test)]
    pub(crate) fn synthetic() -> Self {
        let data = LEGACY
            .iter()
            .map(|n| (n.to_string(), BlockRecord::default()))
            .collect();
        Self::from_records(data).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selectors_and_native_ids() {
        let r=parse(&serde_json::json!({"multipart":[{"when":{"OR":[{"north":"side|up"},{"west":"!none"}]},"apply":{"model":"minecraft:block/example"}}]})).unwrap();
        assert_eq!(r.multipart, 1);
        assert!(r.properties["north"].values.contains("up"));
        assert!(r.properties["west"].negated);
        let mut registry = Registry::synthetic();
        let p = BTreeMap::from([("axis".into(), "y".into())]);
        let a = registry.resolve("minecraft:oak_log", p.clone()).unwrap();
        assert_eq!(a.block, Some(BlockId(4)));
        assert_eq!(a.id, registry.resolve("minecraft:oak_log", p).unwrap().id);
        let u = registry
            .resolve(
                "example:future_block",
                BTreeMap::from([("waterlogged".into(), "true".into())]),
            )
            .unwrap();
        assert!(u.block.is_none());
        assert_eq!(u.properties["waterlogged"], "true");
    }
}
