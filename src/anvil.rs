use crate::{
    nbt::{self, Tag},
    registry::{BlockState, Registry},
};
use flate2::{
    Compression,
    read::{GzDecoder, ZlibDecoder},
    write::{GzEncoder, ZlibEncoder},
};
use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
};
type Result<T> = std::result::Result<T, String>;
const SECTOR: usize = 4096;
const WORLD_VERSION: i32 = 5141;

#[derive(Debug)]
pub(crate) struct Section {
    pub(crate) y: i32,
    pub(crate) palette: Vec<BlockState>,
    pub(crate) indices: Vec<u16>,
}
#[derive(Debug)]
pub(crate) struct Chunk {
    pub(crate) x: i32,
    pub(crate) z: i32,
    pub(crate) version: i32,
    pub(crate) sections: Vec<Section>,
    pub(crate) light_sections: BTreeMap<i32, crate::lightdata::SectionLight>,
}
impl Section {
    pub(crate) fn get(&self, x: usize, y: usize, z: usize) -> Option<&BlockState> {
        if x > 15 || y > 15 || z > 15 {
            return None;
        }
        self.palette
            .get(*self.indices.get(y * 256 + z * 16 + x)? as usize)
    }
}
fn int(map: &BTreeMap<String, Tag>, name: &str) -> Result<i32> {
    map.get(name)
        .and_then(Tag::int)
        .ok_or_else(|| format!("Missing chunk integer {name}"))
}
fn section_states(v: &Tag, r: &mut Registry) -> Result<Option<Section>> {
    let map = v.compound().ok_or("Section is not compound")?;
    let y = int(map, "Y")?;
    if !(-128..=127).contains(&y) {
        return Err("Unsupported section Y".into());
    }
    let Some(s) = map.get("block_states") else {
        return Ok(None);
    };
    let s = s.compound().ok_or("block_states must be compound")?;
    let p = s
        .get("palette")
        .and_then(Tag::list)
        .ok_or("Missing section palette")?;
    if p.is_empty() || p.len() > 4096 {
        return Err("Invalid section palette length".into());
    }
    let mut palette = Vec::with_capacity(p.len());
    for item in p {
        let entry = item.compound().ok_or("Palette entry not compound")?;
        let name = entry
            .get("Name")
            .and_then(Tag::string)
            .ok_or("Palette entry lacks Name")?;
        let mut props = BTreeMap::new();
        if let Some(properties) = entry.get("Properties") {
            for (k, v) in properties.compound().ok_or("Properties must be compound")? {
                props.insert(
                    k.clone(),
                    v.string()
                        .ok_or("Palette property must be string")?
                        .to_owned(),
                );
            }
        }
        palette.push(r.resolve(name, props)?);
    }
    let data = s
        .get("data")
        .map(|v| v.long_array().ok_or("Section data must be long array"))
        .transpose()?;
    let bits = (usize::BITS - (palette.len() - 1).leading_zeros()).max(4) as usize;
    let per = 64 / bits;
    let mask = (1_u64 << bits) - 1;
    let mut indices = vec![0; 4096];
    if palette.len() == 1 && data.is_none() {
        return Ok(Some(Section {
            y,
            palette,
            indices,
        }));
    }
    let data = data.ok_or("Multi-value palette lacks long data")?;
    if data.len() != 4096_usize.div_ceil(per) {
        return Err(format!(
            "Padded block-state long length mismatch: {} for {bits} bits",
            data.len()
        ));
    }
    for (i, v) in indices.iter_mut().enumerate() {
        let stored = (data[i / per] as u64 >> ((i % per) * bits)) & mask;
        if stored >= palette.len() as u64 {
            return Err("Palette index out of bounds".into());
        }
        *v = stored as u16;
    }
    Ok(Some(Section {
        y,
        palette,
        indices,
    }))
}
fn decode_chunk(bytes: &[u8], r: &mut Registry) -> Result<Chunk> {
    let n = nbt::decode(bytes)?;
    let m = n.compound().ok_or("Missing chunk NBT root")?;
    let x = int(m, "xPos")?;
    let z = int(m, "zPos")?;
    let version = int(m, "DataVersion")?;
    if version != WORLD_VERSION {
        return Err(format!(
            "Expected 26.4.1 DataVersion {WORLD_VERSION}; got {version}. Conversion is not implemented."
        ));
    }
    let sections = m
        .get("sections")
        .and_then(Tag::list)
        .ok_or("Missing chunk sections")?;
    if sections.len() > 256 {
        return Err("Chunk section limit exceeded".into());
    }
    let mut result = BTreeMap::new();
    let mut light_sections = BTreeMap::new();
    let mut seen = std::collections::BTreeSet::new();
    for s in sections {
        let section = s.compound().ok_or("Invalid section")?;
        let y = int(section, "Y")?;
        if !(-128..=127).contains(&y) || !seen.insert(y) {
            return Err("Invalid or duplicate section Y".into());
        }
        let layer = |key: &str| -> Result<Option<crate::lightdata::Layer>> {
            match section.get(key) {
                None => Ok(None),
                Some(Tag::ByteArray(bytes)) => {
                    Ok(Some(crate::lightdata::Layer::from_bytes(bytes)?))
                }
                _ => Err(format!("{key} must be byte array")),
            }
        };
        let sky = layer("SkyLight")?;
        let block = layer("BlockLight")?;
        if sky.is_some() || block.is_some() {
            light_sections.insert(y, crate::lightdata::SectionLight { sky, block });
        }
        if let Some(s) = section_states(s, r)? {
            if result.insert(s.y, s).is_some() {
                return Err("Duplicate section Y".into());
            }
        }
    }
    Ok(Chunk {
        x,
        z,
        version,
        sections: result.into_values().collect(),
        light_sections,
    })
}
fn inflate(kind: u8, data: &[u8]) -> Result<Vec<u8>> {
    if kind & 128 != 0 {
        return Err("External .mcc chunks are not yet supported".into());
    }
    let mut result = Vec::new();
    match kind {
        1 => {
            GzDecoder::new(data)
                .take((nbt::MAX_BYTES + 1) as u64)
                .read_to_end(&mut result)
                .map_err(|e| e.to_string())?;
        }
        2 => {
            ZlibDecoder::new(data)
                .take((nbt::MAX_BYTES + 1) as u64)
                .read_to_end(&mut result)
                .map_err(|e| e.to_string())?;
        }
        3 => {
            result.extend_from_slice(data);
        }
        4 => return Err("LZ4 Anvil chunks are not implemented yet".into()),
        _ => return Err(format!("Unknown Anvil compression {kind}")),
    }
    if result.len() > nbt::MAX_BYTES {
        return Err("Decompressed NBT exceeds size limit".into());
    }
    Ok(result)
}
pub(crate) fn read_region(
    path: &Path,
    cx: i32,
    cz: i32,
    r: &mut Registry,
) -> Result<Option<Chunk>> {
    let expected = format!("r.{}.{}.mca", cx.div_euclid(32), cz.div_euclid(32));
    if path.file_name().and_then(|s| s.to_str()) != Some(expected.as_str()) {
        return Err("Region filename does not match chunk coordinate".into());
    }
    let mut f = File::open(path).map_err(|e| e.to_string())?;
    let file_len = f.metadata().map_err(|e| e.to_string())?.len();
    if file_len < 8192 {
        return Err("Anvil region header truncated".into());
    }
    let slot = (cx.rem_euclid(32) + cz.rem_euclid(32) * 32) as u64;
    f.seek(SeekFrom::Start(slot * 4))
        .map_err(|e| e.to_string())?;
    let mut loc = [0; 4];
    f.read_exact(&mut loc).map_err(|e| e.to_string())?;
    let start = ((loc[0] as u64) << 16 | (loc[1] as u64) << 8 | loc[2] as u64) * SECTOR as u64;
    let span = loc[3] as u64 * SECTOR as u64;
    if start == 0 && span == 0 {
        return Ok(None);
    }
    if start < 8192
        || span == 0
        || start.checked_add(span).ok_or("Region offset overflow")? > file_len
    {
        return Err("Anvil location outside region file".into());
    }
    f.seek(SeekFrom::Start(start)).map_err(|e| e.to_string())?;
    let mut h = [0; 5];
    f.read_exact(&mut h).map_err(|e| e.to_string())?;
    let len = u32::from_be_bytes(h[..4].try_into().unwrap()) as u64;
    if len < 1 || len + 4 > span {
        return Err("Chunk length exceeds Anvil location sectors".into());
    }
    let mut compressed = vec![0; (len - 1) as usize];
    f.read_exact(&mut compressed).map_err(|e| e.to_string())?;
    let bytes = inflate(h[4], &compressed)?;
    let chunk = decode_chunk(&bytes, r)?;
    if chunk.x != cx || chunk.z != cz {
        return Err("Chunk coordinates disagree with Anvil region slot".into());
    }
    Ok(Some(chunk))
}
fn str_bytes(v: &str, o: &mut Vec<u8>) {
    let b = cesu8::to_java_cesu8(v);
    o.extend_from_slice(&(b.len() as u16).to_be_bytes());
    o.extend_from_slice(&b);
}
fn name(o: &mut Vec<u8>, kind: u8, n: &str) {
    o.push(kind);
    str_bytes(n, o);
}
fn tag_str(o: &mut Vec<u8>, n: &str, v: &str) {
    name(o, 8, n);
    str_bytes(v, o);
}
fn tag_int(o: &mut Vec<u8>, n: &str, v: i32) {
    name(o, 3, n);
    o.extend_from_slice(&v.to_be_bytes());
}
fn entry(o: &mut Vec<u8>, id: &str, props: &[(&str, &str)]) {
    tag_str(o, "Name", id);
    if !props.is_empty() {
        name(o, 10, "Properties");
        for (k, v) in props {
            tag_str(o, k, v);
        }
        o.push(0);
    }
    o.push(0);
}
fn synthetic_chunk(cx: i32, cz: i32) -> Vec<u8> {
    let mut o = vec![10, 0, 0];
    tag_int(&mut o, "DataVersion", WORLD_VERSION);
    tag_int(&mut o, "xPos", cx);
    tag_int(&mut o, "zPos", cz);
    name(&mut o, 9, "sections");
    o.push(10);
    o.extend_from_slice(&3_i32.to_be_bytes());
    name(&mut o, 1, "Y");
    o.push((-4_i8) as u8);
    name(&mut o, 10, "block_states");
    name(&mut o, 9, "palette");
    o.push(10);
    o.extend_from_slice(&17_i32.to_be_bytes());
    entry(&mut o, "minecraft:air", &[]);
    entry(&mut o, "minecraft:oak_log", &[("axis", "y")]);
    entry(
        &mut o,
        "minecraft:oak_leaves",
        &[
            ("distance", "1"),
            ("persistent", "false"),
            ("waterlogged", "false"),
        ],
    );
    entry(&mut o, "example:unrendered_block", &[("mode", "synthetic")]);
    for i in 4..17 {
        let v = if i == 16 {
            "last".to_owned()
        } else {
            format!("test_{i}")
        };
        entry(&mut o, "minecraft:stone", &[("fixture", &v)]);
    }
    let bits = 5;
    let per = 64 / bits;
    let count = 4096_usize.div_ceil(per);
    let mut packed = vec![0_u64; count];
    for (i, v) in [0_usize, 1, 2, 3, 16, 12, 13, 4095].iter().enumerate() {
        packed[*v / per] |= ((if i == 7 { 16 } else { i }) as u64) << ((*v % per) * bits);
    }
    name(&mut o, 12, "data");
    o.extend_from_slice(&(count as i32).to_be_bytes());
    for l in packed {
        o.extend_from_slice(&l.to_be_bytes());
    }
    o.push(0);
    for (key, m) in [("SkyLight", 29u8), ("BlockLight", 13u8)] {
        name(&mut o, 7, key);
        o.extend_from_slice(&2048_i32.to_be_bytes());
        o.extend((0..2048).map(|i| (i as u8).wrapping_mul(m)));
    }
    o.push(0);
    name(&mut o, 1, "Y");
    o.push((-3i8) as u8);
    name(&mut o, 7, "SkyLight");
    o.extend_from_slice(&2048_i32.to_be_bytes());
    o.extend([0xff; 2048]);
    o.push(0);
    name(&mut o, 1, "Y");
    o.push(0);
    name(&mut o, 10, "block_states");
    name(&mut o, 9, "palette");
    o.push(10);
    o.extend_from_slice(&1_i32.to_be_bytes());
    entry(&mut o, "minecraft:dirt", &[]);
    o.push(0);
    o.push(0);
    o.push(0);
    o
}
fn synthetic_region(cx: i32, cz: i32, compression: u8) -> Result<Vec<u8>> {
    let n = synthetic_chunk(cx, cz);
    let payload = match compression {
        1 => {
            let mut e = GzEncoder::new(Vec::new(), Compression::default());
            e.write_all(&n).map_err(|e| e.to_string())?;
            e.finish().map_err(|e| e.to_string())?
        }
        2 => {
            let mut e = ZlibEncoder::new(Vec::new(), Compression::default());
            e.write_all(&n).map_err(|e| e.to_string())?;
            e.finish().map_err(|e| e.to_string())?
        }
        3 => n,
        _ => return Err("Unsupported fixture compression".into()),
    };
    let sectors = (payload.len() + 5).div_ceil(SECTOR);
    let mut region = vec![0; SECTOR * (2 + sectors)];
    let slot = (cx.rem_euclid(32) + cz.rem_euclid(32) * 32) as usize;
    region[slot * 4..slot * 4 + 4].copy_from_slice(&[0, 0, 2, sectors as u8]);
    region[8192..8196].copy_from_slice(&((payload.len() + 1) as u32).to_be_bytes());
    region[8196] = compression;
    region[8197..8197 + payload.len()].copy_from_slice(&payload);
    Ok(region)
}
pub(crate) fn fixture_proof(dir: &Path, r: &mut Registry) -> Result<String> {
    let cx = -1;
    let cz = 0;
    let mut summary = String::new();
    for (index, name) in [(1, "gzip"), (2, "zlib"), (3, "raw")] {
        let sub = dir.join(name);
        std::fs::create_dir_all(&sub).map_err(|e| e.to_string())?;
        let path = sub.join("r.-1.0.mca");
        let bytes = synthetic_region(cx, cz, index)?;
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| e.to_string())?;
        f.write_all(&bytes).map_err(|e| e.to_string())?;
        drop(f);
        let c = read_region(&path, cx, cz, r)?.ok_or("Fixture chunk missing")?;
        if c.x != cx || c.z != cz || c.version != WORLD_VERSION || c.sections.len() != 2 {
            return Err("Fixture chunk coordinates/version failed".into());
        }
        let lower = &c.sections[0];
        let upper = &c.sections[1];
        if lower.y != -4
            || lower.palette.len() != 17
            || lower.get(1, 0, 0).ok_or("Missing block")?.properties["axis"] != "y"
            || lower.get(2, 0, 0).ok_or("Missing block")?.properties["waterlogged"] != "false"
            || lower.get(3, 0, 0).ok_or("Missing block")?.block.is_some()
            || lower.get(15, 15, 15).ok_or("Missing block")?.properties["fixture"] != "last"
            || upper.get(15, 15, 15).ok_or("Missing block")?.name != "minecraft:dirt"
        {
            return Err("Fixture packed palette or exact properties failed".into());
        }
        if read_region(&path, -2, 0, r)?.is_some() {
            return Err("Empty region slot must return None".into());
        }
        if std::fs::read(&path).map_err(|e| e.to_string())? != bytes {
            return Err("Read-only region bytes changed".into());
        }
        let snapshot = crate::palette::snapshot_anvil(&c)?;
        let encoded = serde_json::to_vec_pretty(&snapshot).map_err(|e| e.to_string())?;
        std::fs::write(sub.join("native-section-snapshot.json"), encoded)
            .map_err(|e| e.to_string())?;
        let disk: serde_json::Value = serde_json::from_slice(
            &std::fs::read(sub.join("native-section-snapshot.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        for (src, dst) in c.sections.iter().zip(
            disk["sections"]
                .as_array()
                .ok_or("Snapshot sections missing")?,
        ) {
            let stored = crate::palette::Section::parse(&dst["storage"])?;
            if stored.palette.len() != src.palette.len() {
                return Err("Snapshot palette entries missing".into());
            }
            for i in 0..4096 {
                if stored.state(i)
                    != &crate::palette::State::from(&src.palette[src.indices[i] as usize])
                {
                    return Err("Native disk snapshot round-trip mismatch".into());
                }
            }
        }
        if c.light_sections.len() != 2
            || c.light_sections[&-4].sky.as_ref().unwrap().bytes()[1] != 29
            || c.light_sections[&-4].block.as_ref().unwrap().bytes()[1] != 13
            || c.light_sections[&-3].block.is_some()
            || c.light_sections[&-3].sky.as_ref().unwrap().get(15, 15, 15) != Some(15)
            || c.light_sections.contains_key(&0)
        {
            return Err("Source nibble light arrays or absent layers mismatch".into());
        }
        let light = disk["light_sections"]
            .as_array()
            .ok_or("Missing native snapshot light data")?;
        if light.len() != c.light_sections.len() {
            return Err("Light section count mismatch".into());
        }
        for entry in light {
            let y = entry["y"].as_i64().ok_or("Missing light section Y")? as i32;
            let decoded = crate::lightdata::SectionLight::parse(&entry["data"])?;
            if c.light_sections.get(&y) != Some(&decoded) {
                return Err("Native snapshot light bytes changed".into());
            }
        }
        summary.push_str("SkyLight/BlockLight 2048-byte nibble arrays preserved, light-only section Y=-3, absent layers remain absent.\n");
        summary.push_str("Native packed snapshot verified: 8192 exact block names/properties; unsupported states preserved and not projected into gameplay.\n");
        summary.push_str(&format!("{name}: PASS chunk=({cx},{cz}) version={} sections=-4,0 palette=17,1 4096+4096 positions; 5-bit padded long boundaries, singleton palette, unknown-name preservation, absent slot and byte-exact unchanged file\n",c.version));
    }
    Ok(summary)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palette_boundary_and_version() {
        let mut r = Registry::synthetic();
        let data = synthetic_chunk(-1, 0);
        let c = decode_chunk(&data, &mut r).unwrap();
        let s = &c.sections[0];
        assert_eq!(s.get(12, 0, 0).unwrap().properties["fixture"], "test_5");
        assert_eq!(s.get(13, 0, 0).unwrap().properties["fixture"], "test_6");
        assert_eq!(s.get(15, 15, 15).unwrap().properties["fixture"], "last");
        assert_eq!(s.get(3, 0, 0).unwrap().name, "example:unrendered_block");
        assert_eq!(
            c.sections[1].get(15, 15, 15).unwrap().name,
            "minecraft:dirt"
        );
        let mut bad = data.clone();
        bad.pop();
        assert!(decode_chunk(&bad, &mut r).is_err());
    }
    #[test]
    fn compression_roundtrip() {
        let data = synthetic_chunk(-1, 0);
        for k in [1, 2, 3] {
            let bytes = synthetic_region(-1, 0, k).unwrap();
            let len = u32::from_be_bytes(bytes[8192..8196].try_into().unwrap()) as usize;
            assert_eq!(inflate(k, &bytes[8197..8196 + len]).unwrap(), data);
        }
        assert!(inflate(4, b"").is_err());
        assert!(inflate(130, b"").is_err());
    }
}
