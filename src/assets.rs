use serde_json::Value;
use sha1::{Digest, Sha1};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{Cursor, Read},
    path::{Path, PathBuf},
};
use zip::ZipArchive;
const REF_SHA: &str = "c51ee711a01fe08367403248f57ab6be85b372ac";
const INDEX_SHA: &str = "0ce67b61b37acccf33b9851b92095c2b8343f9a9";
const BLOCKS: [&str; 8] = [
    "grass_block",
    "dirt",
    "stone",
    "oak_log",
    "oak_leaves",
    "sand",
    "oak_planks",
    "bedrock",
];
const FACES: [&str; 6] = ["east", "west", "up", "down", "south", "north"];
type Result<T> = std::result::Result<T, String>;

pub(crate) fn default_reference() -> Option<PathBuf> {
    let relative = Path::new("XyoLauncher/shared/versions/26.4.1/26.4.1.jar");
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|p| p.join(relative));
    let user = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .map(|p| p.join("AppData/Local").join(relative));
    local.into_iter().chain(user).find(|p| p.is_file())
}
fn safe(name: &str) -> bool {
    !name.is_empty()
        && name
            .split('/')
            .all(|x| !x.is_empty() && x != "." && x != ".." && !x.contains(['\\', ':', '\0']))
}
fn digest(path: &Path) -> Result<String> {
    let mut f = File::open(path).map_err(|e| e.to_string())?;
    let mut h = Sha1::new();
    let mut b = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut b).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&b[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}
enum Source {
    Archive(ZipArchive<File>),
    Directory(PathBuf),
}
impl Source {
    fn open(path: &Path) -> Result<Self> {
        if path.is_dir() {
            Ok(Self::Directory(
                path.canonicalize().map_err(|e| e.to_string())?,
            ))
        } else {
            Ok(Self::Archive(
                ZipArchive::new(File::open(path).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?,
            ))
        }
    }
    fn read(&mut self, name: &str) -> Result<Option<Vec<u8>>> {
        if !safe(name) {
            return Err(format!("Invalid asset path: {name}"));
        }
        match self {
            Self::Archive(z) => {
                let mut f = match z.by_name(name) {
                    Ok(f) => f,
                    Err(zip::result::ZipError::FileNotFound) => return Ok(None),
                    Err(e) => return Err(e.to_string()),
                };
                if f.size() > 64 * 1024 * 1024 {
                    return Err("Asset exceeds 64 MiB limit".into());
                }
                let mut b = Vec::with_capacity(f.size() as usize);
                f.read_to_end(&mut b).map_err(|e| e.to_string())?;
                Ok(Some(b))
            }
            Self::Directory(root) => {
                let file = root.join(name);
                if !file.is_file() {
                    return Ok(None);
                }
                let canonical = file.canonicalize().map_err(|e| e.to_string())?;
                if !canonical.starts_with(root.as_path()) {
                    return Err("Resource pack path escapes its root".into());
                }
                if fs::metadata(&canonical).map_err(|e| e.to_string())?.len() > 64 * 1024 * 1024 {
                    return Err("Asset exceeds 64 MiB limit".into());
                }
                Ok(Some(fs::read(canonical).map_err(|e| e.to_string())?))
            }
        }
    }
    fn names(&self) -> BTreeSet<String> {
        match self {
            Self::Archive(z) => z
                .file_names()
                .filter(|n| !n.ends_with('/'))
                .map(str::to_owned)
                .collect(),
            Self::Directory(root) => {
                fn visit(root: &Path, dir: &Path, out: &mut BTreeSet<String>) {
                    if let Ok(entries) = fs::read_dir(dir) {
                        for item in entries.flatten() {
                            if let Ok(t) = item.file_type() {
                                if t.is_dir() {
                                    visit(root, &item.path(), out);
                                } else if t.is_file() {
                                    if let Ok(rel) = item.path().strip_prefix(root) {
                                        out.insert(rel.to_string_lossy().replace('\\', "/"));
                                    }
                                }
                            }
                        }
                    }
                }
                let mut names = BTreeSet::new();
                visit(root, root, &mut names);
                names
            }
        }
    }
}
#[derive(Clone)]
struct PackInfo {
    names: BTreeSet<String>,
    overlays: Vec<String>,
}
pub(crate) struct Reference {
    base: Source,
    names: BTreeSet<String>,
    packs: Vec<(Source, PackInfo)>,
    index: BTreeMap<String, (String, u64)>,
    objects: PathBuf,
    version: Value,
}
fn json(b: &[u8]) -> Result<Value> {
    serde_json::from_slice(b).map_err(|e| e.to_string())
}
fn num_format(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_array()?.first()?.as_u64())
}
fn overlay_compatible(e: &Value) -> bool {
    let current = 104;
    if let (Some(a), Some(b)) = (
        e.get("min_format").and_then(num_format),
        e.get("max_format").and_then(num_format),
    ) {
        return (a..=b).contains(&current);
    }
    if let Some(v) = e.get("formats") {
        if let Some(n) = v.as_u64() {
            return n == current;
        }
        if let Some(a) = v.as_array() {
            if a.len() == 2 {
                return (a[0].as_u64().unwrap_or(105)..=a[1].as_u64().unwrap_or(0))
                    .contains(&current);
            }
        }
        if let (Some(a), Some(b)) = (
            v.get("min_inclusive").and_then(num_format),
            v.get("max_inclusive").and_then(num_format),
        ) {
            return (a..=b).contains(&current);
        }
    }
    false
}
impl Reference {
    pub(crate) fn open(jar: &Path, assets: Option<&Path>, packs: &[PathBuf]) -> Result<Self> {
        if fs::metadata(jar).map_err(|e| e.to_string())?.len() != 42_629_497
            || digest(jar)? != REF_SHA
        {
            return Err(
                "Reference JAR is not the verified official Minecraft 26.4.1 client".into(),
            );
        }
        let mut base = Source::open(jar)?;
        let names = base.names();
        let version = json(&base.read("version.json")?.ok_or("version.json missing")?)?;
        if version["id"] != "26.4.1"
            || version["world_version"] != 5141
            || version["protocol_version"] != 779
        {
            return Err("Reference version metadata mismatch".into());
        }
        let assets = assets
            .map(Path::to_path_buf)
            .or_else(|| Some(jar.parent()?.parent()?.parent()?.join("assets")))
            .ok_or("No Xyo assets root")?;
        let index_path = assets.join("indexes/36.json");
        if digest(&index_path)? != INDEX_SHA {
            return Err("Minecraft 26.4.1 asset index 36 failed SHA-1 verification".into());
        }
        let idx = json(&fs::read(index_path).map_err(|e| e.to_string())?)?;
        let mut index = BTreeMap::new();
        for (k, v) in idx["objects"]
            .as_object()
            .ok_or("Missing indexed object map")?
        {
            let h = v["hash"].as_str().ok_or("Missing object hash")?.to_owned();
            if h.len() != 40 || !h.bytes().all(|c| c.is_ascii_hexdigit()) || !safe(k) {
                return Err("Invalid asset index entry".into());
            }
            index.insert(
                k.clone(),
                (h, v["size"].as_u64().ok_or("Missing resource size")?),
            );
        }
        let mut sources = Vec::new();
        for p in packs {
            let mut src = Source::open(p)?;
            let pack = json(
                &src.read("pack.mcmeta")?
                    .ok_or("Resource pack missing pack.mcmeta")?,
            )?;
            if !pack["pack"].is_object() {
                return Err("Invalid resource pack metadata".into());
            }
            let mut overlays = Vec::new();
            if let Some(list) = pack["overlays"]["entries"].as_array() {
                for e in list {
                    if overlay_compatible(e) {
                        let dir = e["directory"]
                            .as_str()
                            .ok_or("Missing resource pack overlay directory")?;
                        if !safe(dir) {
                            return Err("Unsafe resource pack overlay directory".into());
                        }
                        overlays.push(dir.to_owned());
                    }
                }
            }
            let names = src.names();
            sources.push((src, PackInfo { names, overlays }));
        }
        Ok(Self {
            base,
            names,
            packs: sources,
            index,
            objects: assets.join("objects"),
            version,
        })
    }
    pub(crate) fn base_biome_paths(&self) -> Vec<String> {
        self.names
            .iter()
            .filter(|n| n.starts_with("data/minecraft/worldgen/biome/") && n.ends_with(".json"))
            .cloned()
            .collect()
    }
    pub(crate) fn base_recipe_paths(&self) -> Vec<String> {
        self.names
            .iter()
            .filter(|n| n.starts_with("data/minecraft/recipe/") && n.ends_with(".json"))
            .cloned()
            .collect()
    }
    pub(crate) fn read(&mut self, name: &str) -> Result<Vec<u8>> {
        if !name.starts_with("assets/") && !name.starts_with("data/") {
            return Err("Reference resource path must use assets/ or data/".into());
        }
        if !safe(name) {
            return Err("Unsafe reference resource".into());
        }
        for (src, p) in self.packs.iter_mut().rev() {
            for d in p.overlays.iter().rev() {
                let key = format!("{d}/{name}");
                if p.names.contains(&key) {
                    if let Some(b) = src.read(&key)? {
                        return Ok(b);
                    }
                }
            }
            if p.names.contains(name) {
                if let Some(b) = src.read(name)? {
                    return Ok(b);
                }
            }
        }
        self.read_base_resource(name)
    }
    fn read_base_resource(&mut self, name: &str) -> Result<Vec<u8>> {
        // The indexed external assets layer in 26.4.1 supersedes in-JAR placeholders
        // such as the 1x1 title panoramas. Resource-pack override above remains first.
        if let Some(key) = name.strip_prefix("assets/") {
            if let Some((h, len)) = self.index.get(key) {
                let path = self.objects.join(&h[..2]).join(h);
                if fs::metadata(&path)
                    .map_err(|e| format!("Asset {key}: {e}"))?
                    .len()
                    != *len
                    || *len > 64 * 1024 * 1024
                {
                    return Err(format!("Asset size mismatch: {key}"));
                }
                if digest(&path)? != *h {
                    return Err(format!("Asset hash mismatch: {key}"));
                }
                return fs::read(path).map_err(|e| e.to_string());
            }
        }
        if let Some(b) = self.base.read(name)? {
            return Ok(b);
        }
        Err(format!("Missing resource: {name}"))
    }
    // Original FallbackResourceManager texture metadata lookup, scoped to ordinary
    // priority/overlay stacks (global Java resource-pack regex filters are separate).
    /// Original sound definitions are a resource stack, not a single
    /// highest-priority JSON: later packs may append or replace an event.
    pub(crate) fn source_sound_definition_layers(&mut self) -> Result<Vec<Vec<u8>>> {
        let name = "assets/minecraft/sounds.json";
        let mut out = vec![self.read_base_resource(name)?];
        for (src, p) in self.packs.iter_mut() {
            let mut selected = None;
            for dir in p.overlays.iter().rev() {
                let key = format!("{dir}/{name}");
                if p.names.contains(&key) {
                    if let Some(b) = src.read(&key)? {
                        selected = Some(b);
                        break;
                    }
                }
            }
            if selected.is_none() && p.names.contains(name) {
                selected = src.read(name)?;
            }
            if let Some(b) = selected {
                out.push(b);
            }
        }
        Ok(out)
    }
    pub(crate) fn selected_texture_pair(
        &mut self,
        name: &str,
    ) -> Result<(Vec<u8>, Option<Vec<u8>>)> {
        if !name.starts_with("assets/") || !safe(name) {
            return Err("Unsafe source texture resource".into());
        }
        let metadata_name = format!("{name}.mcmeta");
        let mut metadata = None;
        for (src, p) in self.packs.iter_mut().rev() {
            let find = |src: &mut Source, key: &str| -> Result<Option<Vec<u8>>> {
                for d in p.overlays.iter().rev() {
                    let k = format!("{d}/{key}");
                    if p.names.contains(&k) {
                        if let Some(b) = src.read(&k)? {
                            return Ok(Some(b));
                        }
                    }
                }
                if p.names.contains(key) {
                    return src.read(key);
                }
                Ok(None)
            };
            if metadata.is_none() {
                metadata = find(src, &metadata_name)?;
            }
            if let Some(image) = find(src, name)? {
                return Ok((image, metadata));
            }
        }
        let image = self.read_base_resource(name)?;
        if metadata.is_none() {
            metadata = match self.read_base_resource(&metadata_name) {
                Ok(b) => Some(b),
                Err(e) if e.starts_with("Missing resource:") => None,
                Err(e) => return Err(e),
            };
        }
        Ok((image, metadata))
    }
    pub(crate) fn json(&mut self, name: &str) -> Result<Value> {
        json(&self.read(name)?)
    }
    pub(crate) fn base_blockstate_paths(&self) -> Vec<String> {
        self.names
            .iter()
            .filter(|n| n.starts_with("assets/minecraft/blockstates/") && n.ends_with(".json"))
            .cloned()
            .collect()
    }
    pub(crate) fn base_json(&mut self, path: &str) -> Result<Value> {
        json(
            &self
                .base
                .read(path)?
                .ok_or_else(|| format!("Missing base asset {path}"))?,
        )
    }
    pub(crate) fn inventory(&mut self) -> Result<String> {
        let count = |prefix: &str, suffix: &str| {
            self.names
                .iter()
                .filter(|n| n.starts_with(prefix) && n.ends_with(suffix))
                .count()
        };
        let (states, models, blocks, gui, entity, items, item_models) = (
            count("assets/minecraft/blockstates/", ".json"),
            count("assets/minecraft/models/block/", ".json"),
            count("assets/minecraft/textures/block/", ".png"),
            count("assets/minecraft/textures/gui/", ".png"),
            count("assets/minecraft/textures/entity/", ".png"),
            count("assets/minecraft/items/", ".json"),
            count("assets/minecraft/models/item/", ".json"),
        );
        let objects = self.index.len();
        let ogg = self
            .index
            .keys()
            .filter(|n| n.starts_with("minecraft/sounds/") && n.ends_with(".ogg"))
            .count();
        let events = self.json("assets/minecraft/sounds.json")?;
        let event_count = events
            .as_object()
            .ok_or("Invalid sounds definitions")?
            .len();
        let first = self
            .index
            .keys()
            .find(|n| n.ends_with(".ogg") && n.starts_with("minecraft/sounds/"))
            .ok_or("No sound objects")?
            .clone();
        let audio = self.read(&format!("assets/{first}"))?;
        if !audio.starts_with(b"OggS") {
            return Err("Indexed OGG lookup failed".into());
        }
        let sample = self.read("assets/minecraft/textures/gui/book.png")?;
        if !sample.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err("GUI path lookup failed".into());
        }
        let packs = self.packs.len();
        Ok(format!(
            "reference_version=26.4.1\nworld_version={}\nprotocol_version={}\nresource_pack_format=104.0\nbase_blockstate_json={states}\nbase_block_model_json={models}\nbase_block_texture_png={blocks}\nbase_gui_texture_png={gui}\nbase_entity_texture_png={entity}\nbase_item_definition_json={items}\nbase_item_model_json={item_models}\nasset_index_objects={objects}\nsound_ogg_indexed={ogg}\nsound_event_definitions={event_count}\nverified_gui_png_lookup=PASS\nverified_sound_ogg_lookup=PASS ({first}, {} bytes)\nresource_pack_layers={packs}\n",
            self.version["world_version"],
            self.version["protocol_version"],
            audio.len()
        ))
    }
}
fn path(id: &str, kind: &str, suffix: &str) -> Result<String> {
    let (namespace, id) = id.split_once(':').unwrap_or(("minecraft", id));
    if !safe(namespace) || namespace.contains('/') || !safe(id) {
        return Err(format!("Invalid model/texture identifier {id}"));
    }
    Ok(format!("assets/{namespace}/{kind}/{id}.{suffix}"))
}
#[derive(Clone, Default)]
struct Definition {
    ambient_occlusion: Option<bool>,
    textures: BTreeMap<String, String>,
    elements: Vec<Value>,
}
fn model(r: &mut Reference, id: &str, depth: usize) -> Result<Definition> {
    if depth > 24 {
        return Err("Model parent chain too deep".into());
    }
    let v = r.json(&path(id, "models", "json")?)?;
    let mut result = match v["parent"].as_str() {
        Some(p) => model(r, p, depth + 1)?,
        None => Definition::default(),
    };
    if let Some(ao) = v["ambientocclusion"].as_bool() {
        result.ambient_occlusion = Some(ao);
    }
    if let Some(m) = v["textures"].as_object() {
        for (k, v) in m {
            result.textures.insert(
                k.clone(),
                v.as_str().ok_or("Invalid texture variable")?.to_owned(),
            );
        }
    }
    if let Some(e) = v["elements"].as_array() {
        result.elements = e.to_vec();
    }
    Ok(result)
}
fn texture_ref(id: &str, vars: &BTreeMap<String, String>) -> Result<String> {
    let mut value = id.to_owned();
    for _ in 0..32 {
        if let Some(k) = value.strip_prefix('#') {
            value = vars
                .get(k)
                .ok_or_else(|| format!("Missing texture variable #{k}"))?
                .clone();
        } else {
            return path(&value, "textures", "png");
        }
    }
    Err("Texture variable cycle".into())
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Layer {
    path: String,
    tint: [u8; 3],
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Face {
    pub(crate) ambient_occlusion: bool,
    pub(crate) tile: usize,
    pub(crate) uv: [f32; 4],
    pub(crate) rotation: u16,
}
impl Default for Face {
    fn default() -> Self {
        Self {
            ambient_occlusion: false,
            tile: 0,
            uv: [0., 0., 16., 16.],
            rotation: 0,
        }
    }
}
pub(crate) struct AnimationTile {
    pub tile: usize,
    pub size: usize,
    pub source: std::sync::Arc<crate::fluid::Animation>,
    pub tint: [u8; 3],
}
impl AnimationTile {
    pub fn rgba(&self, tick: u64) -> Vec<u8> {
        let img = Image {
            width: self.source.width as usize,
            height: self.source.height as usize,
            rgba: self.source.interpolated_rgba(tick),
        };
        let mut out = Vec::with_capacity(self.size * self.size * 4);
        for y in 0..self.size {
            for x in 0..self.size {
                let mut s = sample(&img, x, y, self.size);
                for i in 0..3 {
                    s[i] = ((s[i] as f32 * self.tint[i] as f32 / 255.).round()) as u8
                }
                out.extend_from_slice(&s);
            }
        }
        out
    }
}
/// Java 26.4.1 Stitcher default padding: (1<<mipLevel)<<clamp(anisotropyBit-1,0,4).
/// Default filtering NONE, four mip levels => 16 edge-replicated texels each side.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PaddedMipLayout {
    pub width: usize,
    pub height: usize,
    size: usize,
    cols: usize,
    stride: usize,
}
impl PaddedMipLayout {
    pub fn source_padding(mip: u32, aniso_bit: i32) -> usize {
        (1usize << mip) << ((aniso_bit - 1).clamp(0, 4) as usize)
    }
    pub fn new(n: usize, size: usize) -> Self {
        assert!(n > 0 && size.is_power_of_two() && size >= 16);
        let cols = (n as f64).sqrt().ceil() as usize;
        let stride = size + 2 * Self::source_padding(4, 0);
        let rows = n.div_ceil(cols);
        Self {
            width: (cols * stride).next_power_of_two(),
            height: (rows * stride).next_power_of_two(),
            size,
            cols,
            stride,
        }
    }
    pub fn uv(self, tile: usize, uv: [f32; 2]) -> [f32; 2] {
        assert!(self.cols > 0);
        let x = (tile % self.cols) * self.stride + Self::source_padding(4, 0);
        let y = (tile / self.cols) * self.stride + Self::source_padding(4, 0);
        [
            (x as f32 + self.size as f32 * uv[0]) / self.width as f32,
            (y as f32 + self.size as f32 * uv[1]) / self.height as f32,
        ]
    }
    fn fill(self, atlas: &mut [u8], level: usize, tile: usize, src: &[u8], src_size: usize) {
        let pad = Self::source_padding(4, 0) >> level;
        let size = self.size >> level;
        let stride = self.stride >> level;
        let w = self.width >> level;
        let h = self.height >> level;
        assert_eq!(atlas.len(), w * h * 4);
        let ox = (tile % self.cols) * stride;
        let oy = (tile / self.cols) * stride;
        assert_eq!(src.len(), src_size * src_size * 4);
        for y in 0..stride {
            for x in 0..stride {
                let cx = x.saturating_sub(pad).min(size - 1) * src_size / size;
                let cy = y.saturating_sub(pad).min(size - 1) * src_size / size;
                let a = (cy * src_size + cx) * 4;
                let b = ((oy + y) * w + ox + x) * 4;
                atlas[b..b + 4].copy_from_slice(&src[a..a + 4]);
            }
        }
    }
    fn validate(
        self,
        atlas: &[u8],
        level: usize,
        tile: usize,
        src: &[u8],
        src_size: usize,
    ) -> usize {
        let pad = Self::source_padding(4, 0) >> level;
        let size = self.size >> level;
        let stride = self.stride >> level;
        let w = self.width >> level;
        let ox = (tile % self.cols) * stride;
        let oy = (tile / self.cols) * stride;
        for y in 0..stride {
            for x in 0..stride {
                let cx = x.saturating_sub(pad).min(size - 1) * src_size / size;
                let cy = y.saturating_sub(pad).min(size - 1) * src_size / size;
                let a = (cy * src_size + cx) * 4;
                let b = ((oy + y) * w + ox + x) * 4;
                assert_eq!(
                    &atlas[b..b + 4],
                    &src[a..a + 4],
                    "source sprite gutter tile {tile} level {level} local {x},{y}"
                );
            }
        }
        stride * stride - size * size
    }
}
pub(crate) struct Atlas {
    pub(crate) leaf_colors: crate::leaf_visual::Colors,
    pub(crate) grass_colors: Option<crate::grass_visual::Colors>,
    pub(crate) leaf_mips: Vec<Vec<u8>>,
    pub(crate) leaf_mip_tiles: Vec<bool>,
    pub(crate) mip_layout: PaddedMipLayout,
    pub(crate) animated: Vec<AnimationTile>,
    pub(crate) image: Vec<u8>,
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) faces: [[Face; 6]; 9],
    pub(crate) summary: String,
    pub(crate) hud: Option<HudAssets>,
    pub(crate) models: BTreeMap<String, Vec<ModelQuad>>,
    pub(crate) weights: BTreeMap<String, Vec<u32>>,
}
pub(crate) struct Image {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) rgba: Vec<u8>,
}
pub(crate) struct HudAssets {
    pub(crate) hotbar: Image,
    pub(crate) offhand_left: Image,
    pub(crate) selection: Image,
    pub(crate) crosshair: Image,
    pub(crate) creative: Image,
    pub(crate) survival: Image,
    pub(crate) table_gui: Image,
    pub(crate) furnace_gui: Image,
    pub(crate) furnace_lit: Image,
    pub(crate) furnace_burn: Image,
    pub(crate) equip_empty: [Image; 5],
    pub(crate) recipe_button: Image,
    pub(crate) scroller: Image,
    pub(crate) highlight: Image,
    pub(crate) plant_icons: [Image; 2],
    pub(crate) bucket_icons: [Image; 3],
    pub(crate) heart_icons: [Image; 3],
    pub(crate) frozen_hearts: [Image; 2],
    pub(crate) powder_outline: Image,
    pub(crate) food_icons: [Image; 3],
    pub(crate) edible_icons: [Image; 3],
    pub(crate) stick_icon: Image,
    pub(crate) wooden_pickaxe_icon: Image,
    pub(crate) stone_pickaxe_icon: Image,
    pub(crate) air_icons: [Image; 3],
}
#[derive(Clone, Debug)]
pub(crate) struct ModelQuad {
    pub(crate) ambient_occlusion: bool,
    pub(crate) pos: [[f32; 3]; 4],
    pub(crate) uv: [[f32; 2]; 4],
    pub(crate) tile: usize,
    pub(crate) shade: f32,
    pub(crate) tint_index: Option<u32>,
    pub(crate) cull_face: Option<usize>,
}

pub(crate) fn png(data: Vec<u8>) -> Result<Image> {
    let mut d = png::Decoder::new(Cursor::new(data));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().map_err(|e| e.to_string())?;
    let info = r.info();
    if info.width == 0 || info.height == 0 || info.width > 4096 || info.height > 4096 {
        return Err("Unsupported texture dimensions".into());
    }
    let mut out = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut out).map_err(|e| e.to_string())?;
    let data = &out[..info.buffer_size()];
    let mut rgba = Vec::with_capacity(info.width as usize * info.height as usize * 4);
    match info.color_type {
        png::ColorType::Rgba => rgba.extend_from_slice(data),
        png::ColorType::Rgb => {
            for p in data.chunks_exact(3) {
                rgba.extend_from_slice(&[p[0], p[1], p[2], 255]);
            }
        }
        png::ColorType::Grayscale => {
            for c in data {
                rgba.extend_from_slice(&[*c, *c, *c, 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for p in data.chunks_exact(2) {
                rgba.extend_from_slice(&[p[0], p[0], p[0], p[1]]);
            }
        }
        _ => return Err("Unsupported PNG color type".into()),
    }
    Ok(Image {
        width: info.width as usize,
        height: info.height as usize,
        rgba,
    })
}
fn sample(image: &Image, x: usize, y: usize, n: usize) -> [u8; 4] {
    let x = x * image.width / n;
    let y = y * image.height / n;
    let i = (y * image.width + x) * 4;
    image.rgba[i..i + 4].try_into().unwrap()
}
pub(crate) fn tint_map(r: &mut Reference, path: &str, t: f64, h: f64) -> Result<[u8; 3]> {
    let i = png(r.read(path)?)?;
    let x = ((1.0 - t.clamp(0., 1.)) * (i.width - 1) as f64) as usize;
    let y = ((1.0 - (h.clamp(0., 1.) * t.clamp(0., 1.))) * (i.height - 1) as f64) as usize;
    let k = (y * i.width + x) * 4;
    Ok(i.rgba[k..k + 3].try_into().unwrap())
}
fn face_uv(v: &Value) -> Result<[f32; 4]> {
    if let Some(a) = v["uv"].as_array() {
        if a.len() != 4 {
            return Err("Invalid UV rectangle".into());
        }
        let mut u = [0.; 4];
        for (i, n) in a.iter().enumerate() {
            u[i] = n.as_f64().ok_or("Invalid UV coordinate")? as f32;
            if !(0.0..=16.0).contains(&u[i]) {
                return Err("UV outside supported cube".into());
            }
        }
        Ok(u)
    } else {
        Ok([0., 0., 16., 16.])
    }
}
fn full_cube(v: &Value) -> bool {
    v["from"] == serde_json::json!([0, 0, 0])
        && v["to"] == serde_json::json!([16, 16, 16])
        && v.get("rotation").is_none()
}
const CUBE_CORNERS: [[[f32; 3]; 4]; 6] = [
    [[1., 0., 0.], [1., 0., 1.], [1., 1., 1.], [1., 1., 0.]],
    [[0., 0., 1.], [0., 0., 0.], [0., 1., 0.], [0., 1., 1.]],
    [[0., 1., 0.], [1., 1., 0.], [1., 1., 1.], [0., 1., 1.]],
    [[0., 0., 1.], [1., 0., 1.], [1., 0., 0.], [0., 0., 0.]],
    [[1., 0., 1.], [0., 0., 1.], [0., 1., 1.], [1., 1., 1.]],
    [[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]],
];
const DIRS: [[f32; 3]; 6] = [
    [1., 0., 0.],
    [-1., 0., 0.],
    [0., 1., 0.],
    [0., -1., 0.],
    [0., 0., 1.],
    [0., 0., -1.],
];
fn face_xy(face: usize, p: [f32; 3]) -> [f32; 2] {
    let [x, y, z] = p;
    match face {
        0 => [1. - z, 1. - y],
        1 => [z, 1. - y],
        2 => [x, z],
        3 => [x, 1. - z],
        4 => [x, 1. - y],
        _ => [1. - x, 1. - y],
    }
}
fn v3(v: &Value) -> Result<[f32; 3]> {
    let a = v.as_array().ok_or("Model vector missing")?;
    if a.len() != 3 {
        return Err("Model vector must have three components".into());
    }
    let mut out = [0.; 3];
    for (i, v) in a.iter().enumerate() {
        out[i] = v.as_f64().ok_or("Invalid model vector")? as f32;
        if !out[i].is_finite() {
            return Err("Non-finite model vector".into());
        }
    }
    Ok(out)
}
fn rot(p: [f32; 3], axis: usize, angle: f32) -> [f32; 3] {
    let (s, c) = angle.to_radians().sin_cos();
    let [x, y, z] = p;
    match axis {
        0 => [x, y * c - z * s, y * s + z * c],
        1 => [x * c + z * s, y, -x * s + z * c],
        _ => [x * c - y * s, x * s + y * c, z],
    }
}
fn around(p: [f32; 3], origin: [f32; 3], axis: usize, angle: f32, rescale: bool) -> [f32; 3] {
    let mut r = rot(
        [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]],
        axis,
        angle,
    );
    if rescale {
        let f = 1.0 / angle.to_radians().cos().abs().max(0.01);
        for (a, v) in r.iter_mut().enumerate() {
            if a != axis {
                *v *= f;
            }
        }
    }
    [r[0] + origin[0], r[1] + origin[1], r[2] + origin[2]]
}
fn state_dir(d: usize, x: f32, y: f32) -> usize {
    let v = rot(rot(DIRS[d], 0, -x), 1, -y);
    DIRS.iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| {
            let dot = |d: &[f32; 3]| d[0] * v[0] + d[1] * v[1] + d[2] * v[2];
            dot(a).total_cmp(&dot(b))
        })
        .unwrap()
        .0
}
fn select_model<'a>(v: &'a Value) -> Result<&'a Value> {
    if let Some(a) = v.as_array() {
        a.first().ok_or("Empty model alternatives".into())
    } else {
        Ok(v)
    }
}
fn selector_matches(selector: &str, props: &BTreeMap<String, String>) -> bool {
    selector.split(',').filter(|s| !s.is_empty()).all(|s| {
        let Some((k, v)) = s.split_once('=') else {
            return false;
        };
        props.get(k).is_some_and(|a| a == v)
    })
}
fn condition_matches(v: &Value, props: &BTreeMap<String, String>) -> bool {
    if let Some(map) = v.as_object() {
        return map.iter().all(|(name, s)| {
            if name == "OR" {
                return s
                    .as_array()
                    .is_some_and(|a| a.iter().any(|x| condition_matches(x, props)));
            }
            if name == "AND" {
                return s
                    .as_array()
                    .is_some_and(|a| a.iter().all(|x| condition_matches(x, props)));
            }
            let Some(value) = props.get(name) else {
                return false;
            };
            s.as_str().is_some_and(|q| {
                q.split('|').any(|k| {
                    if let Some(k) = k.strip_prefix('!') {
                        value != k
                    } else {
                        value == k
                    }
                })
            })
        });
    }
    false
}
fn variants<'a>(state: &'a Value, props: &BTreeMap<String, String>) -> Result<Vec<&'a Value>> {
    let mut out = Vec::new();
    if let Some(m) = state["variants"].as_object() {
        let mut found = m
            .iter()
            .filter(|(selector, _)| selector_matches(selector, props));
        let (_, v) = found.next().ok_or("No matching model variant")?;
        if found.next().is_some() {
            return Err("Multiple matching model variants".into());
        }
        out.push(select_model(v)?);
    }
    if let Some(parts) = state["multipart"].as_array() {
        for v in parts {
            if v.get("when").is_none_or(|w| condition_matches(w, props)) {
                out.push(select_model(&v["apply"])?);
            }
        }
    }
    if out.is_empty() {
        return Err("No matching model parts".into());
    }
    Ok(out)
}
fn tile_for(layer: Layer, keys: &mut Vec<Vec<Layer>>) -> usize {
    let layers = vec![layer];
    if let Some(i) = keys.iter().position(|l| l == &layers) {
        i
    } else {
        keys.push(layers);
        keys.len() - 1
    }
}
fn bake_variant(
    r: &mut Reference,
    v: &Value,
    tile_keys: &mut Vec<Vec<Layer>>,
    grass: [u8; 3],
) -> Result<Vec<ModelQuad>> {
    let id = v["model"].as_str().ok_or("Missing model variant")?;
    let x = v["x"].as_i64().unwrap_or(0) as f32;
    let y = v["y"].as_i64().unwrap_or(0) as f32;
    if x % 90. != 0. || y % 90. != 0. {
        return Err("Unsupported model state rotation".into());
    }
    let lock = v["uvlock"].as_bool().unwrap_or(false);
    let m = model(r, id, 0)?;
    let mut out = Vec::new();
    for element in &m.elements {
        let from = v3(&element["from"])?.map(|v| v / 16.0);
        let to = v3(&element["to"])?.map(|v| v / 16.0);
        if (0..3).any(|i| from[i] > to[i]) {
            return Err("Reversed model bounds".into());
        }
        let element_rotation = if let Some(rot) = element.get("rotation") {
            let origin = v3(&rot["origin"])?.map(|x| x / 16.);
            let axis = match rot["axis"].as_str() {
                Some("x") => 0,
                Some("y") => 1,
                Some("z") => 2,
                _ => return Err("Unsupported element axis".into()),
            };
            let angle = rot["angle"]
                .as_f64()
                .ok_or("Missing element rotation angle")? as f32;
            Some((
                origin,
                axis,
                angle,
                rot["rescale"].as_bool().unwrap_or(false),
            ))
        } else {
            None
        };
        for (f, face) in FACES.iter().enumerate() {
            let item = &element["faces"][face];
            if item.is_null() {
                continue;
            }
            let uvrect = face_uv(item)?;
            let rotation = item["rotation"].as_u64().unwrap_or(0) as usize;
            if ![0, 90, 180, 270].contains(&rotation) {
                return Err("Unsupported model face UV rotation".into());
            }
            let mut pos = [[0.; 3]; 4];
            let mut original_xy = [[0.; 2]; 4];
            for (i, c) in CUBE_CORNERS[f].iter().enumerate() {
                let mut p = [
                    from[0] + (to[0] - from[0]) * c[0],
                    from[1] + (to[1] - from[1]) * c[1],
                    from[2] + (to[2] - from[2]) * c[2],
                ];
                original_xy[i] = face_xy(f, *c);
                if let Some((origin, axis, angle, rescale)) = element_rotation {
                    p = around(p, origin, axis, angle, rescale);
                }
                p = around(p, [0.5; 3], 0, -x, false);
                p = around(p, [0.5; 3], 1, -y, false);
                pos[i] = p;
            }
            let dest_face = state_dir(f, x, y);
            let xy = if lock {
                let mut dest = pos.map(|v| face_xy(dest_face, v));
                let min = [
                    dest.iter().map(|v| v[0]).fold(f32::INFINITY, f32::min),
                    dest.iter().map(|v| v[1]).fold(f32::INFINITY, f32::min),
                ];
                let max = [
                    dest.iter().map(|v| v[0]).fold(f32::NEG_INFINITY, f32::max),
                    dest.iter().map(|v| v[1]).fold(f32::NEG_INFINITY, f32::max),
                ];
                for a in &mut dest {
                    for j in 0..2 {
                        a[j] = if max[j] - min[j] > 1e-6 {
                            (a[j] - min[j]) / (max[j] - min[j])
                        } else {
                            0.
                        };
                    }
                }
                dest
            } else {
                original_xy
            };
            let mut us = [[0.; 2]; 4];
            for (i, [mut u, mut v]) in xy.into_iter().enumerate() {
                for _ in 0..rotation / 90 {
                    (u, v) = (v, 1. - u); // Original FaceBakery quadrant rotates UV vertex index, not position.
                }
                us[i] = [
                    (uvrect[0] + u * (uvrect[2] - uvrect[0])) / 16.,
                    (uvrect[1] + v * (uvrect[3] - uvrect[1])) / 16.,
                ];
            }
            let path = texture_ref(
                item["texture"].as_str().ok_or("Face missing texture")?,
                &m.textures,
            )?;
            let tint = if item.get("tintindex").is_some() {
                grass
            } else {
                [255; 3]
            };
            let tile = tile_for(Layer { path, tint }, tile_keys);
            let shade_dir = element["shade_direction_override"]
                .as_str()
                .and_then(|n| FACES.iter().position(|f| *f == n))
                .map(|f| state_dir(f, x, y))
                .unwrap_or(dest_face);
            let shade = if element["shade"].as_bool() == Some(false) {
                1.0
            } else {
                crate::lightdata::flat_factor(shade_dir)
            };
            let cull_face = item["cullface"]
                .as_str()
                .and_then(|n| FACES.iter().position(|d| *d == n))
                .map(|d| state_dir(d, x, y));
            out.push(ModelQuad {
                ambient_occlusion: m.ambient_occlusion.unwrap_or(true),
                pos,
                uv: us,
                tile,
                shade,
                tint_index: item["tintindex"].as_u64().map(|v| v as u32),
                cull_face,
            });
        }
    }
    Ok(out)
}
fn props(p: &[(&str, &str)]) -> BTreeMap<String, String> {
    p.iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}
fn build_model_examples(
    r: &mut Reference,
    tile_keys: &mut Vec<Vec<Layer>>,
    grass: [u8; 3],
    foliage: [u8; 3],
    report: &mut String,
) -> Result<BTreeMap<String, Vec<ModelQuad>>> {
    let mut cases: Vec<(String, &str, BTreeMap<String, String>)> = Vec::new();
    for kind in ["bottom", "top", "double"] {
        cases.push((
            format!("oak_slab/{kind}"),
            "oak_slab",
            props(&[("type", kind)]),
        ));
    }
    for facing in ["north", "east", "south", "west"] {
        for half in ["bottom", "top"] {
            for shape in [
                "straight",
                "inner_left",
                "inner_right",
                "outer_left",
                "outer_right",
            ] {
                cases.push((
                    format!("oak_stairs/{facing}/{half}/{shape}"),
                    "oak_stairs",
                    props(&[("facing", facing), ("half", half), ("shape", shape)]),
                ));
            }
        }
    }
    cases.push(("short_grass".into(), "short_grass", BTreeMap::new()));
    cases.push(("fern".into(), "fern", BTreeMap::new()));
    cases.push((
        "large_fern/lower".into(),
        "large_fern",
        props(&[("half", "lower")]),
    ));
    cases.push((
        "large_fern/upper".into(),
        "large_fern",
        props(&[("half", "upper")]),
    ));
    cases.push((
        "tall_grass/lower".into(),
        "tall_grass",
        props(&[("half", "lower")]),
    ));
    cases.push((
        "tall_grass/upper".into(),
        "tall_grass",
        props(&[("half", "upper")]),
    ));
    cases.push(("dandelion".into(), "dandelion", BTreeMap::new()));
    cases.push((
        "birch_sapling".into(),
        "birch_sapling",
        props(&[("stage", "0")]),
    ));
    cases.push((
        "spruce_sapling".into(),
        "spruce_sapling",
        props(&[("stage", "0")]),
    ));
    cases.push((
        "acacia_sapling".into(),
        "acacia_sapling",
        props(&[("stage", "0")]),
    ));
    cases.push((
        "jungle_sapling".into(),
        "jungle_sapling",
        props(&[("stage", "0")]),
    ));
    cases.push(("poppy".into(), "poppy", BTreeMap::new()));
    for n in ["lilac", "rose_bush", "peony"] {
        for h in ["upper", "lower"] {
            cases.push((format!("{n}/{h}"), n, props(&[("half", h)])));
        }
    }
    cases.push((
        "lily_of_the_valley".into(),
        "lily_of_the_valley",
        BTreeMap::new(),
    ));
    for n in [
        "allium",
        "azure_bluet",
        "red_tulip",
        "orange_tulip",
        "white_tulip",
        "pink_tulip",
        "oxeye_daisy",
        "cornflower",
    ] {
        cases.push((n.into(), n, BTreeMap::new()));
    }
    cases.push((
        "oak_sapling".into(),
        "oak_sapling",
        props(&[("stage", "0")]),
    ));
    for f in crate::world::FACING {
        for lit in ["false", "true"] {
            cases.push((
                format!("furnace/{f}/{lit}"),
                "furnace",
                props(&[("facing", f), ("lit", lit)]),
            ));
        }
    }
    for age in 0..8 {
        cases.push((
            format!("wheat/{age}"),
            "wheat",
            BTreeMap::from([("age".into(), age.to_string())]),
        ));
        cases.push((
            format!("farmland/{age}"),
            "farmland",
            BTreeMap::from([("moisture".into(), age.to_string())]),
        ));
    }
    for m in 0_u8..16 {
        let p = ["north", "east", "south", "west"]
            .iter()
            .enumerate()
            .map(|(i, d)| {
                (
                    d.to_string(),
                    if m & (1 << i) != 0 { "true" } else { "false" }.into(),
                )
            })
            .collect();
        cases.push((format!("oak_fence/{m}"), "oak_fence", p));
    }
    for layers in 1..=8 {
        cases.push((
            format!("snow/{layers}"),
            "snow",
            BTreeMap::from([("layers".into(), layers.to_string())]),
        ));
    }
    for f in crate::world::CRYSTAL_FACING {
        cases.push((
            format!("ice_crystal/{f}"),
            "ice_crystal",
            props(&[("facing", f), ("waterlogged", "false")]),
        ));
    }
    for mask in 0..64u8 {
        let p = BTreeMap::from_iter(
            ["north", "east", "south", "west", "up", "down"]
                .into_iter()
                .enumerate()
                .map(|(i, n)| (n.to_owned(), (mask & (1 << i) != 0).to_string()))
                .chain(std::iter::once(("waterlogged".into(), "false".into()))),
        );
        cases.push((format!("glow_lichen/{mask}"), "glow_lichen", p));
    }
    for (i, n) in crate::pointed::THICKNESS.into_iter().enumerate() {
        for up in [true, false] {
            let state = crate::pointed::Point {
                up,
                thickness: i,
                wet: false,
            };
            cases.push((
                crate::pointed::key(state),
                "pointed_dripstone",
                props(&[
                    ("vertical_direction", if up { "up" } else { "down" }),
                    ("thickness", n),
                    ("waterlogged", "false"),
                ]),
            ));
        }
    }
    for mask in 0..32u8 {
        let id = crate::decorators::vine_id(mask);
        let (_, p) = crate::decorators::name(id).unwrap();
        cases.push((format!("vine/{mask}"), "vine", p));
    }
    for n in ["red_mushroom", "brown_mushroom"] {
        cases.push((n.into(), n, BTreeMap::new()));
    }
    for b in crate::hive::START..=crate::hive::END {
        let state = crate::hive::profile(b).unwrap();
        let (n, p) = crate::hive::name(state);
        cases.push((
            crate::hive::model(b).unwrap(),
            n.strip_prefix("minecraft:").unwrap(),
            p,
        ));
    }
    for b in crate::pale_carpet::START..=crate::pale_carpet::END {
        let s = crate::palette::game_state(b);
        cases.push((
            crate::pale_carpet::model_key(b).unwrap(),
            "pale_moss_carpet",
            s.properties.clone(),
        ));
    }
    for b in [
        crate::cave_vines::START,
        crate::cave_vines::START + 1,
        crate::cave_vines::END - 1,
        crate::cave_vines::END,
    ] {
        let s = crate::palette::game_state(b);
        let name = if crate::cave_vines::decode(b).unwrap().age.is_some() {
            "cave_vines"
        } else {
            "cave_vines_plant"
        };
        cases.push((
            crate::cave_vines::model_key(b).unwrap(),
            name,
            s.properties.clone(),
        ));
    }
    let mut models = BTreeMap::new();
    let hive_source = std::env::var("XYO_SOURCE_HIVE_MODELS")
        .ok()
        .map(|p| std::fs::read_to_string(p))
        .transpose()
        .map_err(|e| e.to_string())?;
    let mut hive_count = 0;
    for (key, name, p) in cases {
        let state = r.json(&format!("assets/minecraft/blockstates/{name}.json"))?;
        let mut mesh = Vec::new();
        for v in variants(&state, &p)? {
            mesh.extend(bake_variant(
                r,
                v,
                tile_keys,
                if name == "vine" { [255; 3] } else { grass },
            )?);
        }
        if mesh.is_empty() {
            return Err(format!("No faces in source model {key}"));
        }
        if matches!(name, "bee_nest" | "beehive") && r.packs.is_empty() {
            if let Some(rows) = hive_source.as_ref() {
                let selector = format!("facing={},honey_level={}", p["facing"], p["honey_level"]);
                let expected = rows
                    .lines()
                    .find_map(|row| {
                        let f = row.split('\t').collect::<Vec<_>>();
                        if f.len() == 5 && f[0] == "state" && f[1] == name && f[2] == selector {
                            Some(f[4])
                        } else {
                            None
                        }
                    })
                    .ok_or_else(|| format!("Missing original hive state row {name} {selector}"))?;
                let faces: Value = serde_json::from_str(expected).map_err(|e| e.to_string())?;
                let mut seen = std::collections::BTreeSet::new();
                if mesh.len() != 6 {
                    return Err(format!("Original hive six faces missing {key}"));
                }
                for q in &mesh {
                    let Some(f) = q.cull_face else {
                        return Err(format!("Original hive cull face missing {key}"));
                    };
                    let face = FACES[f];
                    if !seen.insert(f)
                        || !q.ambient_occlusion
                        || q.tint_index.is_some()
                        || q.pos.iter().any(|v| {
                            v.iter()
                                .any(|&x| x.abs() > 0.0001 && (x - 1.).abs() > 0.0001)
                        })
                        || q.uv.iter().any(|v| {
                            v.iter()
                                .any(|&x| x.abs() > 0.0001 && (x - 1.).abs() > 0.0001)
                        })
                    {
                        return Err(format!(
                            "Original hive face/UV/AO geometry differs {key} {face}"
                        ));
                    }
                    let n = faces[face]
                        .as_str()
                        .and_then(|p| p.strip_prefix("minecraft:block/"))
                        .ok_or("Original hive face texture missing")?;
                    let path = format!("assets/minecraft/textures/block/{n}.png");
                    if tile_keys[q.tile].len() != 1
                        || tile_keys[q.tile][0].path != path
                        || tile_keys[q.tile][0].tint != [255; 3]
                    {
                        return Err(format!(
                            "Original hive face texture differs {key} {face}: expected {path}"
                        ));
                    }
                    report.push_str(&format!("source_hive_model_face={key}/{face} raw_texture={path} source_uv_corners=true ambient_occlusion=true\n"));
                }
                if seen.len() != 6 {
                    return Err("Missing source hive face".into());
                }
                hive_count += 1;
            }
        }
        if matches!(name, "vine" | "red_mushroom" | "brown_mushroom") && r.packs.is_empty() {
            let expected = if name == "vine" {
                let m = key.strip_prefix("vine/").unwrap().parse::<u8>().unwrap();
                if m == 0 {
                    10
                } else {
                    m.count_ones() as usize * 2
                }
            } else {
                4
            };
            let path = format!("assets/minecraft/textures/block/{name}.png");
            if mesh.len() != expected
                || mesh.iter().any(|q| {
                    q.ambient_occlusion
                        || q.cull_face.is_some()
                        || q.tint_index != (if name == "vine" { Some(0) } else { None })
                        || tile_keys[q.tile].len() != 1
                        || tile_keys[q.tile][0].path != path
                        || tile_keys[q.tile][0].tint != [255; 3]
                        || q.uv.iter().any(|v| v.iter().any(|&a| a != 0. && a != 1.))
                })
            {
                return Err(format!(
                    "Source decorator model mesh/UV/tint/culling differs: {key}"
                ));
            }
            report.push_str(&format!("source_decorator_visual={key} quads={expected} raw_texture={path} original_tint_index={} source_uv_corners=true ambient_occlusion=false\n",name=="vine"));
        }
        let min = mesh
            .iter()
            .flat_map(|q| q.pos.iter())
            .map(|p| p[1])
            .fold(f32::INFINITY, f32::min);
        let max = mesh
            .iter()
            .flat_map(|q| q.pos.iter())
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        report.push_str(&format!(
            "shape_model={key} quads={} y_min={min:.4} y_max={max:.4} cullface_quads={}\n",
            mesh.len(),
            mesh.iter().filter(|q| q.cull_face.is_some()).count()
        ));
        models.insert(key, mesh);
    }
    if hive_source.is_some() && r.packs.is_empty() {
        assert_eq!(hive_count, 48);
        eprintln!(
            "source_hive_model_java_match_states={hive_count} faces={}",
            hive_count * 6
        );
    }
    for (f, facing) in crate::world::FACING.iter().enumerate() {
        for top in [false, true] {
            for (shape, name) in crate::world::SHAPES.iter().enumerate() {
                let key = format!(
                    "oak_stairs/{facing}/{}/{name}",
                    if top { "top" } else { "bottom" }
                );
                let mesh = &models[&key];
                let mut mask = 0u8;
                for x in 0..2 {
                    for z in 0..2 {
                        let cx = x as f32 * 0.5 + 0.25;
                        let cz = z as f32 * 0.5 + 0.25;
                        let mut lo = 1.0f32;
                        let mut hi = 0.0f32;
                        for q in mesh {
                            let y = q.pos[0][1];
                            if q.pos.iter().any(|p| (p[1] - y).abs() > 1e-4) {
                                continue;
                            }
                            let a = q
                                .pos
                                .iter()
                                .fold([1.0f32, 1.0], |a, p| [a[0].min(p[0]), a[1].min(p[2])]);
                            let b = q
                                .pos
                                .iter()
                                .fold([0.0f32, 0.0], |a, p| [a[0].max(p[0]), a[1].max(p[2])]);
                            if cx > a[0] && cx < b[0] && cz > a[1] && cz < b[1] {
                                lo = lo.min(y);
                                hi = hi.max(y);
                            }
                        }
                        for y in 0..2 {
                            let cy = y as f32 * 0.5 + 0.25;
                            if cy > lo && cy < hi {
                                mask |= 1 << (x + 2 * z + 4 * y);
                            }
                        }
                    }
                }
                let expected = crate::world::stair_mask(f, top, shape);
                if mask != expected {
                    return Err(format!(
                        "Source stairs shape mismatch {key}: {mask:08b} != {expected:08b}"
                    ));
                }
            }
        }
    }
    report.push_str("stair_source_model_occupancy_40=PASS\n");
    let slab = &models["oak_slab/bottom"];
    if (slab
        .iter()
        .flat_map(|q| q.pos.iter())
        .map(|p| p[1])
        .fold(f32::NEG_INFINITY, f32::max)
        - 0.5)
        .abs()
        > 1e-4
    {
        return Err("Default bottom slab height mismatch".into());
    }
    let top = &models["oak_slab/top"];
    if (top
        .iter()
        .flat_map(|q| q.pos.iter())
        .map(|p| p[1])
        .fold(f32::INFINITY, f32::min)
        - 0.5)
        .abs()
        > 1e-4
    {
        return Err("Default top slab lower bound mismatch".into());
    }
    if models["oak_fence/15"].len() <= models["oak_fence/0"].len() {
        return Err("Fence multipart condition did not add supported bars".into());
    }
    report.push_str(&format!(
        "representative_shape_models={} native_gameplay=full_cubes_oak_slabs_oak_stairs_fence_plants\n",
        models.len()
    ));
    Ok(models)
}

pub(crate) fn validated_cube(mesh: &[ModelQuad]) -> Result<()> {
    if mesh.len() != 6 {
        return Err("Expected six full cube faces".into());
    }
    let mut mask = 0;
    for q in mesh {
        let f = q.cull_face.ok_or("Full cube face lacks cullface")?;
        if mask & (1 << f) != 0 {
            return Err("Duplicate cube face".into());
        }
        mask |= 1 << f;
        let axis = [0, 0, 1, 1, 2, 2][f];
        let plane = if f % 2 == 0 { 1. } else { 0. };
        if q.pos.iter().any(|p| (p[axis] - plane).abs() > 1e-4) {
            return Err("Invalid cube face boundary".into());
        }
        for i in 0..3 {
            if i != axis {
                let lo = q.pos.iter().map(|p| p[i]).fold(f32::INFINITY, f32::min);
                let hi = q.pos.iter().map(|p| p[i]).fold(f32::NEG_INFINITY, f32::max);
                if lo.abs() > 1e-4 || (hi - 1.).abs() > 1e-4 {
                    return Err("Partial cube is not implemented by this block family".into());
                }
            }
        }
    }
    if mask != 63 {
        return Err("Cube face mask incomplete".into());
    }
    Ok(())
}
/// Original authored variants used by the actual world atlas loader. These
/// partial plant meshes must never pass through the six-face cube validator.
fn dripleaf_source_variant(b: NativeId) -> Option<(&'static str, u16, usize, usize)> {
    let angle = |f: u8| [0, 180, 270, 90][f as usize];
    if let Some(d) = crate::big_dripleaf::Big::decode(b) {
        let (model, faces, culls) = match d.tilt {
            None => ("big_dripleaf_stem", 4, 0),
            Some(crate::big_dripleaf::Tilt::None | crate::big_dripleaf::Tilt::Unstable) => {
                ("big_dripleaf", 12, 3)
            }
            Some(crate::big_dripleaf::Tilt::Partial) => ("big_dripleaf_partial_tilt", 12, 2),
            Some(crate::big_dripleaf::Tilt::Full) => ("big_dripleaf_full_tilt", 12, 2),
        };
        return Some((model, angle(d.facing), faces, culls));
    }
    crate::small_dripleaf::Small::decode(b).map(|d| {
        if d.upper {
            ("small_dripleaf_top", angle(d.facing), 22, 0)
        } else {
            ("small_dripleaf_bottom", angle(d.facing), 4, 0)
        }
    })
}
fn source_cube(
    r: &mut Reference,
    b: NativeId,
    tiles: &mut Vec<Vec<Layer>>,
    grass: [u8; 3],
) -> Result<Vec<(u32, Vec<ModelQuad>)>> {
    let state = crate::palette::game_state(b);
    let name = state
        .name
        .strip_prefix("minecraft:")
        .ok_or("Unexpected cube namespace")?;
    let data = r.json(&format!("assets/minecraft/blockstates/{name}.json"))?;
    if data.get("multipart").is_some() {
        return Err(format!("Generic cube {name} multipart unsupported"));
    }
    let variants = data["variants"]
        .as_object()
        .ok_or("Missing cube variants")?;
    let mut matches = variants
        .iter()
        .filter(|(k, _)| selector_matches(k, &state.properties));
    let (_, v) = matches.next().ok_or("Missing cube variant")?;
    if matches.next().is_some() {
        return Err("Multiple cube variant matches".into());
    }
    let list: Vec<&Value> = v
        .as_array()
        .map(|a| a.iter().collect())
        .unwrap_or_else(|| vec![v]);
    if list.is_empty() {
        return Err("Empty cube weighted variants".into());
    }
    if name == "rooted_dirt" {
        let turns = list
            .iter()
            .map(|v| v["y"].as_i64().unwrap_or(0))
            .collect::<Vec<_>>();
        if turns != [0, 90, 180, 270] || list.iter().any(|v| v["weight"].as_u64().unwrap_or(1) != 1)
        {
            return Err("Original rooted dirt four equal weighted Y rotations mismatch".into());
        }
    }
    let mut out = Vec::new();
    for v in list {
        let w = v["weight"].as_u64().unwrap_or(1);
        if w == 0 || w > i32::MAX as u64 {
            return Err("Invalid source cube model weight".into());
        }
        let mesh = bake_variant(r, v, tiles, grass)?;
        if name == "cactus" {
            if v["model"].as_str() != Some("minecraft:block/cactus")
                || v["x"].as_u64().unwrap_or(0) != 0
                || v["y"].as_u64().unwrap_or(0) != 0
                || v["uvlock"].as_bool().unwrap_or(false)
                || w != 1
                || mesh.len() != 6
                || mesh.iter().filter(|q| q.cull_face.is_some()).count() != 2
                || mesh.iter().any(|q| {
                    q.tint_index.is_some() || q.cull_face.is_some_and(|f| f != 2 && f != 3)
                })
            {
                return Err("Original cactus full caps and inset four side planes mismatch".into());
            }
        } else if name == "cactus_flower" {
            if v["model"].as_str() != Some("minecraft:block/cactus_flower")
                || v["x"].as_u64().unwrap_or(0) != 0
                || v["y"].as_u64().unwrap_or(0) != 0
                || v["uvlock"].as_bool().unwrap_or(false)
                || w != 1
                || mesh.len() != 4
                || mesh
                    .iter()
                    .any(|q| q.cull_face.is_some() || q.tint_index.is_some() || q.ambient_occlusion)
            {
                return Err("Original cactus flower untinted four-cross model mismatch".into());
            }
        } else if crate::dry_vegetation::is(b) {
            // Original all three blockstates resolve one untinted cross (four authored
            // faces, upward shade, no cullface or ambient occlusion), not a full cube.
            let authored = format!("minecraft:block/{name}");
            if !matches!(name, "dead_bush" | "short_dry_grass" | "tall_dry_grass")
                || v["model"].as_str() != Some(authored.as_str())
                || v["x"].as_u64().unwrap_or(0) != 0
                || v["y"].as_u64().unwrap_or(0) != 0
                || v["uvlock"].as_bool().unwrap_or(false)
                || w != 1
                || mesh.len() != 4
                || mesh
                    .iter()
                    .any(|q| q.cull_face.is_some() || q.tint_index.is_some() || q.ambient_occlusion)
            {
                return Err(format!(
                    "Original dry vegetation authored untinted four-cross model mismatch {name}"
                ));
            }
        } else if let Some(cocoa) = crate::cocoa::Cocoa::decode(b) {
            // The original pod has six body faces plus two authored stalk faces.
            let authored=format!("minecraft:block/cocoa_stage{}",cocoa.age);
            let angle=match cocoa.facing {crate::cocoa::Dir::South=>0,crate::cocoa::Dir::West=>90,crate::cocoa::Dir::North=>180,crate::cocoa::Dir::East=>270,_=>unreachable!()};
            if name!="cocoa" || v["model"].as_str()!=Some(authored.as_str())
                || v["x"].as_u64().unwrap_or(0)!=0 || v["y"].as_u64().unwrap_or(0)!=angle
                || v["uvlock"].as_bool().unwrap_or(false) || w!=1 || mesh.len()!=8
                || mesh.iter().any(|q|q.cull_face.is_some()||q.tint_index.is_some()||q.ambient_occlusion) {
                return Err(format!("Original cocoa authored six body and two stalk faces mismatch {authored} {angle}"));
            }
        } else if let Some((model, angle, faces, culls)) = dripleaf_source_variant(b) {
            let authored = format!("minecraft:block/{model}");
            if v["model"].as_str() != Some(authored.as_str())
                || v["y"].as_u64().unwrap_or(0) != angle as u64
                || v["x"].as_u64().unwrap_or(0) != 0
                || v["uvlock"].as_bool().unwrap_or(false)
                || w != 1
                || mesh.len() != faces
                || mesh.iter().filter(|q| q.cull_face.is_some()).count() != culls
                || mesh.iter().any(|q| q.tint_index.is_some())
            {
                return Err(format!(
                    "Original dripleaf authored partial geometry mismatch {name} {model} {angle}"
                ));
            }
        } else if name == "sugar_cane" {
            if v["model"].as_str() != Some("minecraft:block/sugar_cane")
                || v["y"].as_u64().unwrap_or(0) != 0
                || v["x"].as_u64().unwrap_or(0) != 0
                || v["uvlock"].as_bool().unwrap_or(false)
                || w != 1
                || mesh.len() != 4
                || mesh.iter().any(|q| {
                    q.tint_index != Some(0) || q.cull_face.is_some() || q.ambient_occlusion
                })
            {
                return Err(
                    "Original sugar cane tinted nonculling four-cross geometry mismatch".into(),
                );
            }
        } else if name == "powder_snow" {
            // Source model has six thin two-sided walls, not one opaque full cube.
            if mesh.len() != 12
                || (0..6).any(|f| mesh.iter().filter(|q| q.cull_face == Some(f)).count() != 2)
            {
                return Err("Unexpected powder snow source shell".into());
            }
        } else if name == "hanging_roots" {
            if mesh.len() != 4
                || mesh
                    .iter()
                    .any(|q| q.cull_face.is_some() || q.tint_index.is_some() || q.ambient_occlusion)
            {
                return Err("Original hanging roots crossed four-quad model mismatch".into());
            }
        } else if name == "spore_blossom" {
            if mesh.len() != 10 || mesh.iter().any(|q| q.cull_face.is_some()) {
                return Err("Original spore blossom 10-quad nonculling model geometry".into());
            }
        } else if name == "moss_carpet" {
            if mesh.len() != 6
                || mesh
                    .iter()
                    .any(|q| q.pos.iter().any(|p| p[1] < 0. || p[1] > 0.0625))
            {
                return Err("Original moss carpet model geometry".into());
            }
        } else if matches!(name, "azalea" | "flowering_azalea") {
            if mesh.len() != 14 || mesh.iter().filter(|q| q.cull_face.is_some()).count() != 5 {
                return Err("Original azalea 14-quad model geometry".into());
            }
        } else {
            validated_cube(&mesh).map_err(|e| format!("{name}: {e}"))?;
        }
        out.push((w as u32, mesh));
    }
    if out.iter().map(|(w, _)| *w as u64).sum::<u64>() > i32::MAX as u64 {
        return Err("Source cube total weight overflow".into());
    }
    Ok(out)
}
pub(crate) fn build_atlas(r: &mut Reference, include_shape_proof: bool) -> Result<Atlas> {
    if crate::hanging_roots::installed_profile_count()? != 37840 {
        return Err("Original hanging roots support unavailable at atlas startup".into());
    }
    let biome = r.json("data/minecraft/worldgen/biome/plains.json")?;
    let t = biome["temperature"].as_f64().unwrap_or(0.8);
    let h = biome["downfall"].as_f64().unwrap_or(0.4);
    let grass = tint_map(r, "assets/minecraft/textures/colormap/grass.png", t, h)?;
    let foliage = tint_map(r, "assets/minecraft/textures/colormap/foliage.png", t, h)?;
    let item_foliage = [72u8, 181, 24];
    let mut faces = [[Face::default(); 6]; 9];
    let mut tile_keys: Vec<Vec<Layer>> = Vec::new();
    let mut report = String::new();
    for (i, block) in BLOCKS.iter().enumerate() {
        let state = r.json(&format!("assets/minecraft/blockstates/{block}.json"))?;
        let selector = match *block {
            "grass_block" => "snowy=false",
            "oak_log" => "axis=y",
            _ => "",
        };
        let v = &state["variants"][selector];
        let variant = if let Some(a) = v.as_array() {
            a.first().ok_or("Empty blockstate variants")?
        } else {
            v
        };
        let id = variant["model"]
            .as_str()
            .ok_or_else(|| format!("Unsupported default blockstate {block}"))?;
        if variant["x"].as_i64().unwrap_or(0) != 0 || variant["y"].as_i64().unwrap_or(0) != 0 {
            return Err("Default model rotation not yet supported".into());
        }
        let m = model(r, id, 0)?;
        if m.elements.is_empty() || !m.elements.iter().all(full_cube) {
            return Err(format!("Model {id} is not a supported full cube"));
        }
        for (f, face) in FACES.iter().enumerate() {
            let mut layers = Vec::new();
            let mut base_uv = None;
            let mut rot = 0_u16;
            for elem in &m.elements {
                let v = &elem["faces"][face];
                if v.is_null() {
                    continue;
                }
                let uv = face_uv(v)?;
                let rotation = v["rotation"].as_u64().unwrap_or(0) as u16;
                if ![0, 90, 180, 270].contains(&rotation) {
                    return Err("Unsupported face rotation".into());
                }
                if let Some(prev) = base_uv {
                    if prev != uv || rot != rotation {
                        return Err(
                            "Overlay UV differs from base; more complete geometry required".into(),
                        );
                    }
                } else {
                    base_uv = Some(uv);
                    rot = rotation;
                }
                let tex = texture_ref(
                    v["texture"].as_str().ok_or("Missing face texture")?,
                    &m.textures,
                )?;
                let tint = if v.get("tintindex").is_some() {
                    if *block == "oak_leaves" {
                        item_foliage
                    } else {
                        grass
                    }
                } else {
                    [255; 3]
                };
                layers.push(Layer { path: tex, tint });
            }
            if layers.is_empty() {
                return Err(format!("Model {id} lacks face {face}"));
            }
            let tile = match tile_keys.iter().position(|l| l == &layers) {
                Some(x) => x,
                None => {
                    tile_keys.push(layers.clone());
                    tile_keys.len() - 1
                }
            };
            faces[i + 1][f] = Face {
                ambient_occlusion: m.ambient_occlusion.unwrap_or(true),
                tile,
                uv: base_uv.unwrap(),
                rotation: rot,
            };
            report.push_str(&format!("block={block} state={selector:?} model={id} face={face} uv={:?} rotation={rot} layers={}\n",faces[i+1][f].uv,layers.iter().map(|l|format!("{} tint={:?}",l.path,l.tint)).collect::<Vec<_>>().join(" + ")));
        }
    }
    let mut models = build_model_examples(r, &mut tile_keys, grass, foliage, &mut report)?;
    let mut weights = BTreeMap::new();
    let leaf_colors = crate::leaf_visual::Colors::load(r)?;
    let grass_colors = Some(crate::grass_visual::Colors::load(r)?);
    for b in crate::world::playable_block_ids().filter(|&b| crate::oak_leaves::is_leaf(b)) {
        let key = format!("leaf/{b}");
        let state = crate::palette::game_state(b);
        let variants = source_cube(r, b, &mut tile_keys, [255; 3])?;
        if r.packs.is_empty() {
            use sha2::{Digest, Sha256};
            let (expected, opaque) = match state.name.as_str() {
                "minecraft:oak_leaves" => (
                    "576b9aa6e28e2bf4f017b2940914200e0d190677f16de4fd2942477f39184320",
                    172,
                ),
                "minecraft:birch_leaves" => (
                    "62f406606290a55bff590aa3664e48a535c0350e57292041d73ba4783c2b7141",
                    144,
                ),
                "minecraft:spruce_leaves" => (
                    "0f8bd311b8d310bbce764b595cc826cd9f152703df964d98aef59cb136849bdc",
                    160,
                ),
                "minecraft:acacia_leaves" => (
                    "3e9ca11316b9a2e2c1f71cc2ff2b9c09058fbf3676abf111b4ebba3e3d32f2b5",
                    148,
                ),
                "minecraft:jungle_leaves" => (
                    "99a39b2ee9b128010eb29ad6ffa9028830e664470900dc658dfb206378afb3df",
                    178,
                ),
                "minecraft:azalea_leaves" => (
                    "1992078b629cdd1f06fe981f0999750a7ef599e4d4d1e759284b0d86989fe52d",
                    197,
                ),
                "minecraft:flowering_azalea_leaves" => (
                    "d0a4252c3568fc6f176f6071ea43b9dcec237f9cb0da5530062357219c4e1a61",
                    205,
                ),
                _ => return Err(format!("No source visual oracle for {}", state.name)),
            };
            let name = state.name.strip_prefix("minecraft:").unwrap();
            let path = format!("assets/minecraft/textures/block/{name}.png");
            let img = png(r.read(&path)?)?;
            let hash = format!("{:x}", Sha256::digest(&img.rgba));
            if hash != expected
                || img.rgba.chunks_exact(4).filter(|p| p[3] == 255).count() != opaque
            {
                return Err(format!("Source leaf RGBA mismatch: {name} {hash}"));
            }
            for (_, mesh) in &variants {
                if mesh.len() != 6
                    || mesh.iter().any(|q| {
                        q.tint_index
                            != if crate::azalea_leaf::species(b).is_some() {
                                None
                            } else {
                                Some(0)
                            }
                            || q.cull_face.is_none()
                            || tile_keys[q.tile].len() != 1
                            || tile_keys[q.tile][0].path != path
                            || tile_keys[q.tile][0].tint != [255; 3]
                            || q.uv.iter().any(|uv| uv.iter().any(|&c| c != 0. && c != 1.))
                    })
                {
                    return Err(format!("Source leaf model/UV/cutout mismatch: {name}"));
                }
            }
        }
        report.push_str(&format!(
            "source_leaf_visual={key} state={:?} model_source=blockstate_json alternatives={}\n",
            state,
            variants.len()
        ));
        if variants.len() > 1 {
            weights.insert(key.clone(), variants.iter().map(|(w, _)| *w).collect());
            for (i, (_, mesh)) in variants.iter().enumerate() {
                models.insert(format!("{key}/weighted/{i}"), mesh.clone());
            }
        }
        models.insert(key, variants.into_iter().next().unwrap().1);
    }
    for b in (crate::world::LOG_X..=crate::world::MAX_BLOCK)
        .chain([
            crate::world::BASALT,
            crate::world::SOUL_SOIL,
            crate::world::BLUE_ICE,
            crate::world::CRAFTING_TABLE,
            crate::world::COBBLED_DEEPSLATE,
            crate::world::COAL_ORE,
            crate::world::DEEPSLATE_COAL_ORE,
            crate::world::IRON_ORE,
            crate::world::DEEPSLATE_IRON_ORE,
            crate::world::RAW_IRON_BLOCK,
        ])
        .chain(crate::world::TERRAIN_START..=crate::world::TERRAIN_END)
        .chain([
            crate::world::DEEPSLATE_COPPER_ORE,
            crate::world::POWDER_SNOW,
        ])
        .chain(crate::world::GOLD_ORE..=crate::world::DEEPSLATE_LAPIS_ORE)
        .chain(crate::world::CLAY..=crate::world::DEEPSLATE_EMERALD_ORE)
        .chain([crate::dripstone::BLOCK])
        .chain(crate::snowy::STATES)
        .chain([crate::ice_block::BLOCK])
        .chain(crate::cracking_ice::FROSTED..=crate::cracking_ice::END)
        .chain(crate::birch_tree::LOG_X..=crate::birch_tree::LOG_Z)
        .chain([crate::birch_tree::LEAF_END])
        .chain(crate::spruce_tree::LOG_X..=crate::spruce_tree::LOG_Z)
        .chain([crate::spruce_tree::LEAF_END])
        .chain(crate::acacia_tree::LOG_X..=crate::acacia_tree::LOG_Z)
        .chain([crate::acacia_tree::LEAF_END])
        .chain(crate::jungle_tree::log_ids())
        .chain([crate::jungle_tree::LEAF_END])
        .chain(crate::cocoa::START..=crate::cocoa::END)
        .chain([crate::azalea_leaf::END, crate::azalea_leaf::FLOWER_END])
        .chain(crate::moss::BLOCKS)
        .chain(crate::moss_veg::BLOCKS)
        .chain([
            crate::spore_blossom::BLOCK,
            crate::hanging_roots::DRY,
            crate::hanging_roots::DIRT,
        ])
        .chain(crate::big_dripleaf::HEAD..=crate::small_dripleaf::END)
        .chain([
            crate::redstone_power::BLOCK,
            crate::sugar_cane::START,
            crate::cactus::START,
            crate::cactus::FLOWER,
        ])
        .chain(crate::dry_vegetation::BLOCKS)
    {
        let key = crate::world::generic_cube_key(b).ok_or("Missing cube key")?;
        let variants = source_cube(
            r,
            b,
            &mut tile_keys,
            if crate::sugar_cane::is(b) || crate::azalea_leaf::species(b).is_some() {
                [255; 3]
            } else if crate::jungle_tree::profile(b).is_some()
                || crate::acacia_tree::profile(b).is_some()
            {
                [72, 181, 24]
            } else if crate::spruce_tree::leaf_profile(b).is_some() {
                [97, 153, 97]
            } else if crate::birch_tree::leaf_profile(b).is_some() {
                [128, 167, 85]
            } else {
                grass
            },
        )?;
        report.push_str(&format!(
            "generic_cube={key} alternatives={} model_source=blockstate_json\n",
            variants.len()
        ));
        if variants.len() > 1 {
            weights.insert(key.clone(), variants.iter().map(|(w, _)| *w).collect());
            for (i, (_, mesh)) in variants.iter().enumerate() {
                models.insert(format!("{key}/weighted/{i}"), mesh.clone());
            }
        }
        models.insert(key, variants.into_iter().next().unwrap().1);
    }
    report.push_str(&format!(
        "generic_cube_validated_states={}\n",
        crate::world::MAX_BLOCK - crate::world::LOG_X + 1 + 3
    ));
    let fence_item = r.json("assets/minecraft/items/oak_fence.json")?;
    models.insert(
        "item/fence".into(),
        bake_variant(r, &fence_item["model"], &mut tile_keys, grass)?,
    );
    let _ = include_shape_proof;
    let mut images = BTreeMap::new();
    let mut animated = BTreeMap::<String, std::sync::Arc<crate::fluid::Animation>>::new();
    let mut size = 16;
    for layers in &tile_keys {
        for l in layers {
            if !images.contains_key(&l.path) {
                let mut p = png(r.read(&l.path)?)?;
                // Resourcepack precedence is handled by Reference for both PNG
                // and optional metadata; source image must have square atlas frames.
                let has_animation = r
                    .read(&format!("{}.mcmeta", l.path))
                    .ok()
                    .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                    .is_some_and(|m| m["animation"].is_object());
                if has_animation {
                    let animation =
                        std::sync::Arc::new(crate::fluid::Animation::load_path(r, &l.path, true)?);
                    p = Image {
                        width: animation.width as usize,
                        height: animation.height as usize,
                        rgba: animation.interpolated_rgba(0),
                    };
                    animated.insert(l.path.clone(), animation);
                }
                if p.width != p.height || p.width > 256 {
                    return Err(format!(
                        "Non-square or >256px atlas frame unsupported: {}",
                        l.path
                    ));
                }
                size = size.max(p.width);
                images.insert(l.path.clone(), p);
            }
        }
    }
    let mut animated_tiles = Vec::new();
    for (tile, layers) in tile_keys.iter().enumerate() {
        if layers.iter().any(|l| animated.contains_key(&l.path)) {
            if layers.len() != 1 {
                return Err("Animated layered atlas tile pending source composite".into());
            }
            let l = &layers[0];
            let source = animated.get(&l.path).unwrap().clone();
            animated_tiles.push(AnimationTile {
                tile,
                size,
                source,
                tint: l.tint,
            });
        }
    }
    report.push_str(&format!(
        "source_animated_atlas_tiles={}\n",
        animated_tiles.len()
    ));
    let width = tile_keys.len() * size;
    let mut rgba = vec![0; width * size * 4];
    for (tile, layers) in tile_keys.iter().enumerate() {
        for y in 0..size {
            for x in 0..size {
                let i = (y * width + tile * size + x) * 4;
                let mut dest = [0.0_f32; 4];
                for l in layers {
                    let src = sample(&images[&l.path], x, y, size);
                    let a = src[3] as f32 / 255.0;
                    let mut c = [0.0_f32; 3];
                    for k in 0..3 {
                        c[k] = (src[k] as f32 * l.tint[k] as f32 / 255.0) / 255.0;
                    }
                    let alpha = a + dest[3] * (1.0 - a);
                    if alpha > 0.0 {
                        for k in 0..3 {
                            dest[k] = (c[k] * a + dest[k] * dest[3] * (1.0 - a)) / alpha;
                        }
                    }
                    dest[3] = alpha;
                }
                for k in 0..4 {
                    rgba[i + k] = (dest[k] * 255.0).round() as u8;
                }
            }
        }
    }
    let mut leaf_mips = Vec::new();
    let mut leaf_mip_tiles = vec![false; tile_keys.len()];
    let mut mip_layout = PaddedMipLayout::default();
    let mut verified_gutter_texels = 0usize;
    // Vanilla source mip atlas for all eligible static, single-layer untinted
    // terrain sprites. Layered/baked-tint, animated, and translucent
    // paths retain their prior rendering until their source pipelines are audited.
    if size.is_power_of_two() && size >= 16 {
        mip_layout = PaddedMipLayout::new(tile_keys.len(), size);
        for level in 0..=4 {
            leaf_mips.push(vec![
                0;
                (mip_layout.width >> level)
                    * (mip_layout.height >> level)
                    * 4
            ]);
        }
        let expected = std::env::var("XYO_LEAF_MIP_REFERENCE")
            .ok()
            .map(|p| std::fs::read_to_string(p))
            .transpose()
            .map_err(|e| e.to_string())?;
        let decorator_expected = std::env::var("XYO_DECORATOR_MIP_REFERENCE")
            .ok()
            .map(|p| std::fs::read_to_string(p))
            .transpose()
            .map_err(|e| e.to_string())?;
        let all_expected = std::env::var("XYO_ALL_CUTOUT_MIP_REFERENCE")
            .ok()
            .map(|p| std::fs::read_to_string(p))
            .transpose()
            .map_err(|e| e.to_string())?;
        use crate::leaf_mipmap::{Strategy, source_mips};
        use sha2::{Digest, Sha256};
        let mean_expected = std::env::var("XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE")
            .ok()
            .map(|p| std::fs::read_to_string(p))
            .transpose()
            .map_err(|e| e.to_string())?;
        let cactus_bias_expected = std::env::var("XYO_CACTUS_BIASED_MIP_REFERENCE")
            .ok()
            .map(|p| std::fs::read_to_string(p))
            .transpose()
            .map_err(|e| e.to_string())?;
        if let Some(rows) = &cactus_bias_expected {
            if format!("{:X}", Sha256::digest(rows.as_bytes()))
                != "8F76DE4066CE3935BD196F079F2057B24BBA60D587D4E11C17624A713D48D5A6"
            {
                return Err("Original cactus biased mip oracle hash mismatch".into());
            }
        }
        let mut cactus_bias_count = 0usize;
        let mut count = 0;
        let mut mean_count = 0;
        for (tile, layers) in tile_keys.iter().enumerate() {
            if layers.len() != 1
                || layers[0].tint != [255; 3]
                || animated.contains_key(&layers[0].path)
            {
                continue;
            }
            let path = &layers[0].path;
            if !path.starts_with("assets/minecraft/textures/block/") {
                continue;
            }
            let img = &images[path];
            let meta = r
                .read(&format!("{path}.mcmeta"))
                .ok()
                .and_then(|raw| serde_json::from_slice::<Value>(&raw).ok());
            let strategy = meta
                .as_ref()
                .and_then(|j| j["texture"]["mipmap_strategy"].as_str());
            let Some(strategy) = Strategy::parse(strategy) else {
                report.push_str(&format!(
                    "source_cutout_mip_pending={path} unsupported metadata\n"
                ));
                continue;
            };
            let strategy = strategy.resolved(&img.rgba);
            let bias = meta
                .as_ref()
                .and_then(|j| j["texture"]["alpha_cutoff_bias"].as_f64())
                .unwrap_or(0.) as f32;
            // Original Java cactus top/side AUTO→CUTOUT have authored alpha
            // bias .1 after coverage scale each mip; not a shader cutoff change.
            let cactus_bias = matches!(
                path.as_str(),
                "assets/minecraft/textures/block/cactus_side.png"
                    | "assets/minecraft/textures/block/cactus_top.png"
            ) && strategy == Strategy::Cutout
                && bias.to_bits() == 0.1f32.to_bits();
            let mean = strategy == Strategy::Mean && img.rgba.chunks_exact(4).all(|p| p[3] == 255);
            if !mean
                && !matches!(
                    strategy,
                    Strategy::Cutout | Strategy::StrictCutout | Strategy::DarkCutout
                )
                || !img.width.is_power_of_two()
                || img.width != img.height
                || img.width < 16
                || (img.rgba.chunks_exact(4).any(|p| p[3] != 0 && p[3] != 255)
                    && !(strategy == Strategy::DarkCutout && path.ends_with("_leaves.png")))
                || (bias != 0. && !cactus_bias)
            {
                continue;
            }
            let mip = source_mips(&img.rgba, img.width, img.height, 4, strategy, bias);
            let name = path
                .strip_prefix("assets/minecraft/textures/block/")
                .and_then(|p| p.strip_suffix(".png"));
            for (level, src) in mip.iter().enumerate() {
                if r.packs.is_empty() {
                    if cactus_bias {
                        if let Some(rows) = &cactus_bias_expected {
                            let id = name.ok_or("Source cactus texture name absent")?;
                            let want = rows
                                .lines()
                                .find_map(|line| {
                                    let f = line.split('\t').collect::<Vec<_>>();
                                    (f.len() == 8
                                        && f[0] == "L"
                                        && f[1] == id
                                        && f[2] == "0"
                                        && f[3] == level.to_string())
                                    .then(|| f[6])
                                })
                                .ok_or("Missing exact original cactus biased mip row")?;
                            let actual = format!("{:x}", Sha256::digest(src));
                            if actual != want {
                                return Err(format!(
                                    "Original cactus biased mip mismatch {path} {level}: {actual} {want}"
                                ));
                            }
                        }
                    } else if let Some(rows) = if mean {
                        mean_expected.as_ref()
                    } else {
                        all_expected.as_ref()
                    } {
                        let want = rows
                            .lines()
                            .find_map(|row| {
                                let f = row.split('\t').collect::<Vec<_>>();
                                if f.len() >= 5 && f[0] == path && f[1] == level.to_string() {
                                    Some(f[4])
                                } else {
                                    None
                                }
                            })
                            .ok_or_else(|| {
                                format!("Missing broad Java source mip {path} level {level}")
                            })?;
                        let actual = format!("{:x}", Sha256::digest(src));
                        if actual != want {
                            return Err(format!(
                                "Broad source mip mismatch {path} level {level}: {actual} {want}"
                            ));
                        }
                    }
                    let row = if let Some(species) = name.and_then(|p| p.strip_suffix("_leaves")) {
                        expected.as_ref().map(|rows| (rows, species))
                    } else if matches!(name, Some("vine" | "red_mushroom" | "brown_mushroom")) {
                        decorator_expected
                            .as_ref()
                            .map(|rows| (rows, name.unwrap()))
                    } else {
                        None
                    };
                    if let Some((rows, species)) = row {
                        let want = rows
                            .lines()
                            .find_map(|row| {
                                let f = row.split('\t').collect::<Vec<_>>();
                                if f.len() == 6 && f[0] == species && f[1] == level.to_string() {
                                    Some(f[4])
                                } else {
                                    None
                                }
                            })
                            .ok_or("Missing Java source mip row")?;
                        let actual = format!("{:x}", Sha256::digest(src));
                        if actual != want {
                            return Err(format!(
                                "Source mip mismatch {path} level {level}: {actual} {want}"
                            ));
                        }
                    }
                }
                let src_size = img.width >> level;
                mip_layout.fill(&mut leaf_mips[level], level, tile, src, src_size);
                verified_gutter_texels +=
                    mip_layout.validate(&leaf_mips[level], level, tile, src, src_size);
                report.push_str(&format!(
                    "source_cutout_mip={path} strategy={strategy:?} level={level} sha256={:x}\n",
                    Sha256::digest(src)
                ));
            }
            if cactus_bias {
                cactus_bias_count += 1;
                report.push_str(&format!("source_cactus_biased_cutout_atlas_tile={path} bias=0.1 source_generated_levels=5\n"));
            }
            leaf_mip_tiles[tile] = true;
            if mean {
                mean_count += 1
            } else {
                count += 1;
            }
        }
        if cactus_bias_expected.is_some() && r.packs.is_empty() {
            if cactus_bias_count != 2 {
                return Err(format!(
                    "Original two cactus biased atlas tiles expected, got {cactus_bias_count}"
                ));
            }
            eprintln!(
                "source_cactus_biased_cutout_java_match_tiles={cactus_bias_count} levels={}",
                cactus_bias_count * 5
            );
        }
        report.push_str(&format!(
            "source_static_single_layer_opaque_mean_atlas_tiles={mean_count}\n"
        ));
        if mean_expected.is_some() && r.packs.is_empty() {
            eprintln!(
                "source_static_opaque_mean_java_match_tiles={mean_count} levels={}",
                mean_count * 5
            );
        }
        report.push_str(&format!(
            "source_static_single_layer_cutout_atlas_tiles={count}\n"
        ));
        if all_expected.is_some() && r.packs.is_empty() {
            eprintln!(
                "source_static_cutout_mip_java_match_tiles={count} levels={}",
                count * 5
            );
        }
    }
    if !leaf_mips.is_empty() {
        assert!(verified_gutter_texels > 0);
        let evidence = format!(
            "source_stitcher_padding=16,8,4,2,1 atlas={}x{} edge_clamped_verified_texels={verified_gutter_texels} exact_content_uv=true",
            mip_layout.width, mip_layout.height
        );
        report.push_str(&evidence);
        report.push('\n');
        eprintln!("{evidence}");
    }
    report.insert_str(0,&format!("supported_blocks=41\nsupported_default_faces=48\nresolved_texture_paths={}\natlas_tiles={}\natlas_resolution={}x{}\nplains_tint_grass={grass:?}\nplains_tint_foliage={foliage:?}\nitem_default_foliage_tint={item_foliage:?}\n",images.len(),tile_keys.len(),width,size));
    let hud = HudAssets {
        table_gui:png(r.read("assets/minecraft/textures/gui/container/crafting_table.png")?)?,
 furnace_gui:png(r.read("assets/minecraft/textures/gui/container/furnace.png")?)?,
 furnace_lit:png(r.read("assets/minecraft/textures/gui/sprites/container/furnace/lit_progress.png")?)?,
 furnace_burn:png(r.read("assets/minecraft/textures/gui/sprites/container/furnace/burn_progress.png")?)?,
        stick_icon:png(r.read("assets/minecraft/textures/item/stick.png")?)?,
        wooden_pickaxe_icon:png(r.read("assets/minecraft/textures/item/wooden_pickaxe.png")?)?,
        stone_pickaxe_icon:png(r.read("assets/minecraft/textures/item/stone_pickaxe.png")?)?,
        offhand_left:png(r.read("assets/minecraft/textures/gui/sprites/hud/hotbar_offhand_left.png")?)?,
        survival:png(r.read("assets/minecraft/textures/gui/container/inventory.png")?)?,
        equip_empty:[png(r.read("assets/minecraft/textures/gui/sprites/container/slot/helmet.png")?)?,png(r.read("assets/minecraft/textures/gui/sprites/container/slot/chestplate.png")?)?,png(r.read("assets/minecraft/textures/gui/sprites/container/slot/leggings.png")?)?,png(r.read("assets/minecraft/textures/gui/sprites/container/slot/boots.png")?)?,png(r.read("assets/minecraft/textures/gui/sprites/container/slot/shield.png")?)?],
        recipe_button:png(r.read("assets/minecraft/textures/gui/sprites/recipe_book/button.png")?)?,
        edible_icons:[png(r.read("assets/minecraft/textures/item/apple.png")?)?,png(r.read("assets/minecraft/textures/item/bread.png")?)?,png(r.read("assets/minecraft/textures/item/cooked_beef.png")?)?],
        air_icons:[png(r.read("assets/minecraft/textures/gui/sprites/hud/air.png")?)?,png(r.read("assets/minecraft/textures/gui/sprites/hud/air_bursting.png")?)?,png(r.read("assets/minecraft/textures/gui/sprites/hud/air_empty.png")?)?],
        frozen_hearts:[png(r.read("assets/minecraft/textures/gui/sprites/hud/heart/frozen_full.png")?)?,png(r.read("assets/minecraft/textures/gui/sprites/hud/heart/frozen_half.png")?)?],
        powder_outline:png(r.read("assets/minecraft/textures/misc/powder_snow_outline.png")?)?,
        heart_icons:[png(r.read("assets/minecraft/textures/gui/sprites/hud/heart/container.png")?)?,png(r.read("assets/minecraft/textures/gui/sprites/hud/heart/full.png")?)?,png(r.read("assets/minecraft/textures/gui/sprites/hud/heart/half.png")?)?],
        food_icons:[png(r.read("assets/minecraft/textures/gui/sprites/hud/food_empty.png")?)?,png(r.read("assets/minecraft/textures/gui/sprites/hud/food_full.png")?)?,png(r.read("assets/minecraft/textures/gui/sprites/hud/food_half.png")?)?],
        hotbar: png(r.read("assets/minecraft/textures/gui/sprites/hud/hotbar.png")?)?,
        selection: png(r.read("assets/minecraft/textures/gui/sprites/hud/hotbar_selection.png")?)?,
        crosshair: png(r.read("assets/minecraft/textures/gui/sprites/hud/crosshair.png")?)?,
        creative:png(r.read("assets/minecraft/textures/gui/container/creative_inventory/tab_items.png")?)?,
        scroller:png(r.read("assets/minecraft/textures/gui/sprites/container/creative_inventory/scroller_disabled.png")?)?,
        highlight:png(r.read("assets/minecraft/textures/gui/sprites/container/slot_highlight_back.png")?)?,
        bucket_icons:[png(r.read("assets/minecraft/textures/item/bucket.png")?)?,png(r.read("assets/minecraft/textures/item/water_bucket.png")?)?,png(r.read("assets/minecraft/textures/item/lava_bucket.png")?)?],
        plant_icons:{let mut a=png(r.read("assets/minecraft/textures/block/short_grass.png")?)?;let tint=tint_map(r,"assets/minecraft/textures/colormap/grass.png",0.5,1.0)?;for px in a.rgba.chunks_exact_mut(4){for i in 0..3{px[i]=(px[i] as u16*tint[i] as u16/255) as u8;}}[a,png(r.read("assets/minecraft/textures/block/dandelion.png")?)?]},
    };
    report.push_str(&format!("hud_hotbar_source=assets/minecraft/textures/gui/sprites/hud/hotbar.png {}x{}\nhud_selection_source=assets/minecraft/textures/gui/sprites/hud/hotbar_selection.png {}x{}\nhud_crosshair_source=assets/minecraft/textures/gui/sprites/hud/crosshair.png {}x{}\nhotbar_slots=9\n",hud.hotbar.width,hud.hotbar.height,hud.selection.width,hud.selection.height,hud.crosshair.width,hud.crosshair.height));
    Ok(Atlas {
        leaf_colors,
        grass_colors,
        leaf_mips,
        leaf_mip_tiles,
        mip_layout,
        animated: animated_tiles,
        image: rgba,
        width: width as i32,
        height: size as i32,
        faces,
        summary: report,
        hud: Some(hud),
        models,
        weights,
    })
}
pub(crate) fn uv_local(face: usize, position: [f32; 3], f: Face) -> [f32; 2] {
    let [x, y, z] = position;
    let (mut u, mut v) = match face {
        0 => (1.0 - z, 1.0 - y),
        1 => (z, 1.0 - y),
        2 => (x, z),
        3 => (x, 1.0 - z),
        4 => (x, 1.0 - y),
        _ => (1.0 - x, 1.0 - y),
    };
    for _ in 0..f.rotation / 90 {
        (u, v) = (1.0 - v, u);
    }
    let u = (f.uv[0] + u * (f.uv[2] - f.uv[0])) / 16.0;
    let v = (f.uv[1] + v * (f.uv[3] - f.uv[1])) / 16.0;
    [u, v]
}
pub(crate) fn uv(face: usize, position: [f32; 3], f: Face, tiles: usize) -> [f32; 2] {
    let [u, v] = uv_local(face, position, f);
    [
        (f.tile as f32 + u.clamp(0.001, 0.999)) / tiles as f32,
        v.clamp(0.001, 0.999),
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_rotation_and_multipart() {
        assert_eq!(state_dir(5, 0., 90.), 0);
        assert_eq!(state_dir(2, 180., 0.), 3);
        let state = serde_json::json!({"multipart":[{"apply":{"model":"post"}},{"when":{"north":"true"},"apply":{"model":"side"}},{"when":{"OR":[{"east":"true"},{"west":"true"}]},"apply":{"model":"other"}}]});
        let p = props(&[("north", "true"), ("east", "false"), ("west", "true")]);
        assert_eq!(variants(&state, &p).unwrap().len(), 3);
        let p = props(&[("north", "false"), ("east", "false"), ("west", "false")]);
        assert_eq!(variants(&state, &p).unwrap().len(), 1);
        let v = around([0.5, 0.0, 0.0], [0.5; 3], 1, -90., false);
        assert!((v[0] - 1.).abs() < 1e-5);
    }

    #[test]
    fn uv_axes() {
        let face = Face::default();
        assert!(uv(0, [1., 1., 0.], face, 1)[0] > uv(0, [1., 1., 1.], face, 1)[0]);
        assert!(uv(4, [0., 1., 1.], face, 1)[1] < uv(4, [0., 0., 1.], face, 1)[1]);
        assert!(uv(2, [0., 1., 0.], face, 1)[1] < uv(2, [0., 1., 1.], face, 1)[1]);
    }
    #[test]
    fn resolver_rules() {
        let vars = BTreeMap::from([
            ("a".into(), "#b".into()),
            ("b".into(), "minecraft:block/stone".into()),
        ]);
        assert_eq!(
            texture_ref("#a", &vars).unwrap(),
            "assets/minecraft/textures/block/stone.png"
        );
        assert!(texture_ref("#missing", &vars).is_err());
        assert!(path("minecraft:../x", "models", "json").is_err());
    }
}

#[test]
fn original_magma_atlas_animation_when_supplied() {
    let Ok(jar) = std::env::var("XYO_REFERENCE_JAR") else {
        return;
    };
    let mut r = Reference::open(std::path::Path::new(&jar), None, &[]).unwrap();
    let a = crate::fluid::Animation::load_path(
        &mut r,
        "assets/minecraft/textures/block/magma.png",
        true,
    )
    .unwrap();
    assert_eq!(
        (a.width, a.height, a.cycle(), a.pixels.len(), a.interpolate),
        (16, 16, 24, 3, true)
    );
    assert_eq!(a.sequence, vec![(0, 8), (1, 8), (2, 8)]);
    let raw = png(r.read("assets/minecraft/textures/block/magma.png").unwrap()).unwrap();
    assert_eq!((raw.width, raw.height), (16, 48));
    for frame in 0..3 {
        assert_eq!(
            a.interpolated_rgba((frame * 8) as u64),
            raw.rgba[frame * 1024..(frame + 1) * 1024]
        );
    }
    for frame in 0..3 {
        for sub in 0..8 {
            let native = a.interpolated_rgba((frame * 8 + sub) as u64);
            let t = sub as f32 / 8.;
            for i in 0..1024 {
                let aa = raw.rgba[frame * 1024 + i];
                let bb = raw.rgba[((frame + 1) % 3) * 1024 + i];
                assert_eq!(
                    native[i],
                    (aa as f32 * (1. - t) + bb as f32 * t).round() as u8
                );
            }
        }
    }
    assert_eq!(a.interpolated_rgba(24), a.interpolated_rgba(0));
    println!(
        "source_magma_texture_frames=3 duration=8 tick_cycle=24 rgba_component_samples=24576 source_interpolation=true"
    );
}

use crate::world::NativeId;

#[test]
fn source_snowy_cube_models_when_supplied() {
    let Ok(_) = std::env::var("XYO_FREEZE_SURFACE_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = Reference::open(&jar, None, &[]).unwrap();
    for b in crate::snowy::STATES {
        let name = crate::palette::game_state(b)
            .name
            .strip_prefix("minecraft:")
            .unwrap();
        let json = r
            .json(&format!("assets/minecraft/blockstates/{name}.json"))
            .unwrap();
        assert!(json["variants"]["snowy=true"].is_object());
        let mut tiles = Vec::new();
        let meshes = source_cube(&mut r, b, &mut tiles, [82, 174, 48]).unwrap();
        assert_eq!(meshes.len(), 1);
        assert_eq!(meshes[0].1.len(), 6);
        assert!(
            tiles.iter().flatten().any(|l| l.path.contains("snow")),
            "{name}: source snowy face missing"
        );
        println!("source_snowy_model={name} quads=6 original_snow_texture=true");
    }
}
#[test]
fn source_ice_block_model_alpha_when_supplied() {
    let Ok(_) = std::env::var("XYO_ICE_BLOCK_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = Reference::open(&jar, None, &[]).unwrap();
    let mut tiles = Vec::new();
    let meshes = source_cube(&mut r, crate::ice_block::BLOCK, &mut tiles, [82, 174, 48]).unwrap();
    assert_eq!(meshes.len(), 1);
    assert_eq!(meshes[0].1.len(), 6);
    assert_eq!(tiles.len(), 1);
    let path = &tiles[0][0].path;
    assert_eq!(path, "assets/minecraft/textures/block/ice.png");
    let image = png(r.read(path).unwrap()).unwrap();
    assert_eq!((image.width, image.height), (16, 16));
    assert!(image.rgba.chunks_exact(4).all(|p| p[3] == 190));
    println!("source_ice_cube_faces=6 original_alpha=190/255 all_256_texels=true");
}

#[test]
fn source_moss_vegetation_models_when_supplied() {
    let Ok(_) = std::env::var("XYO_MOSS_VEGETATION_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = Reference::open(&jar, None, &[]).unwrap();
    for b in crate::moss_veg::BLOCKS {
        let name = crate::moss_veg::name(b).unwrap();
        let item = r
            .base_json(&format!("assets/minecraft/items/{name}.json"))
            .unwrap();
        assert_eq!(item["model"]["type"], "minecraft:model");
        assert_eq!(item["model"]["model"], format!("minecraft:block/{name}"));
        let mut tiles = Vec::new();
        let m = source_cube(&mut r, b, &mut tiles, [255; 3]).unwrap();
        assert_eq!(m.len(), 1);
        let expected = if b == crate::moss_veg::CARPET { 6 } else { 14 };
        assert_eq!(m[0].1.len(), expected);
        for layer in tiles.iter().flatten() {
            assert_eq!(layer.tint, [255; 3]);
            assert!(layer.path.starts_with("assets/minecraft/textures/block/"));
        }
        println!(
            "source_moss_vegetation_model={name} actual_quads={expected} original_item_model=true"
        );
    }
}

#[test]
fn source_pale_carpet_models_when_supplied() {
    let Ok(_) = std::env::var("XYO_PALE_MOSS_CARPET_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = Reference::open(&jar, None, &[]).unwrap();
    let data = r
        .base_json("assets/minecraft/blockstates/pale_moss_carpet.json")
        .unwrap();
    let item = r
        .base_json("assets/minecraft/items/pale_moss_carpet.json")
        .unwrap();
    assert_eq!(item["model"]["model"], "minecraft:block/pale_moss_carpet");
    let mut tiles = Vec::new();
    let mut n = 0;
    for b in crate::pale_carpet::START..=crate::pale_carpet::END {
        let s = crate::pale_carpet::decode(b).unwrap();
        let p = &crate::palette::game_state(b).properties;
        let mut mesh = Vec::new();
        for v in variants(&data, p).unwrap() {
            mesh.extend(bake_variant(&mut r, v, &mut tiles, [255; 3]).unwrap())
        }
        let side = s.sides.iter().filter(|&&x| x != 0).count();
        let expected = if s.bottom {
            6 + 2 * side
        } else if side == 0 {
            14
        } else {
            2 * side
        };
        assert_eq!(mesh.len(), expected, "{p:?}");
        n += mesh.len();
    }
    assert_eq!(n, 1364);
    assert_eq!(tiles.len(), 3);
    for t in tiles.iter().flatten() {
        assert_eq!(t.tint, [255; 3]);
        assert!(t.path.contains("pale_moss_carpet"));
    }
    println!(
        "source_pale_carpet_models=162 actual_source_quads={n} source_textures=3 original_item_model=true"
    );
}

#[test]
fn source_cave_vines_models_when_supplied() {
    let Ok(_) = std::env::var("XYO_CAVE_VINES_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = Reference::open(&jar, None, &[]).unwrap();
    let mut tiles = Vec::new();
    let mut models = 0;
    for b in [
        crate::cave_vines::START,
        crate::cave_vines::START + 1,
        crate::cave_vines::END - 1,
        crate::cave_vines::END,
    ] {
        let s = crate::cave_vines::decode(b).unwrap();
        let name = if s.age.is_some() {
            "cave_vines"
        } else {
            "cave_vines_plant"
        };
        let data = r
            .base_json(&format!("assets/minecraft/blockstates/{name}.json"))
            .unwrap();
        let state = crate::palette::game_state(b);
        let mut mesh = Vec::new();
        for v in variants(&data, &state.properties).unwrap() {
            mesh.extend(bake_variant(&mut r, v, &mut tiles, [255; 3]).unwrap())
        }
        assert_eq!(mesh.len(), 4);
        let expected = format!(
            "assets/minecraft/textures/block/{name}{}.png",
            if s.berries { "_lit" } else { "" }
        );
        assert!(tiles.iter().flatten().any(|l| l.path == expected));
        models += 1;
    }
    assert_eq!(models, 4);
    let item = r
        .base_json("assets/minecraft/items/glow_berries.json")
        .unwrap();
    assert_eq!(item["model"]["model"], "minecraft:item/glow_berries");
    println!("source_cave_vines_models=4 cross_faces=16 glow_berries_original_model=true");
}

#[test]
fn source_spore_blossom_model_when_supplied() {
    let Ok(_) = std::env::var("XYO_SPORE_BLOSSOM_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = Reference::open(&jar, None, &[]).unwrap();
    assert_eq!(
        r.base_json("assets/minecraft/items/spore_blossom.json")
            .unwrap()["model"]["model"],
        "minecraft:block/spore_blossom"
    );
    let mut tiles = Vec::new();
    let m = source_cube(&mut r, crate::spore_blossom::BLOCK, &mut tiles, [255; 3]).unwrap();
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].1.len(), 10);
    assert!(tiles.iter().flatten().all(|l| l.tint == [255; 3]
        && (l.path.ends_with("/spore_blossom.png")
            || l.path.ends_with("/spore_blossom_base.png"))));
    println!("source_spore_model_quad_count=10 source_item_same_model=true");
}

#[test]
fn source_atlas_padding_when_supplied() {
    use std::fs;
    let Ok(p) = std::env::var("XYO_SOURCE_ATLAS_PADDING_REFERENCE") else {
        return;
    };
    let mut n = 0;
    for l in fs::read_to_string(p).unwrap().lines().skip(1) {
        let v = l.split('\t').collect::<Vec<_>>();
        let mip = v[0].parse::<u32>().unwrap();
        let aniso = v[1].parse::<i32>().unwrap();
        let a = v[2].parse::<usize>().unwrap();
        let b = v[3].parse::<usize>().unwrap();
        let w = v[5].parse::<usize>().unwrap();
        let h = v[6].parse::<usize>().unwrap();
        let x = v[7].parse::<usize>().unwrap();
        let y = v[8].parse::<usize>().unwrap();
        let pad = PaddedMipLayout::source_padding(mip, aniso);
        assert_eq!(pad, v[9].parse::<usize>().unwrap());
        let expected = [
            (x + pad) as f32 / a as f32,
            (x + pad + w) as f32 / a as f32,
            (y + pad) as f32 / b as f32,
            (y + pad + h) as f32 / b as f32,
        ];
        for i in 0..4 {
            assert!((expected[i] - v[10 + i].parse::<f32>().unwrap()).abs() <= f32::EPSILON);
        }
        n += 1;
    }
    assert_eq!(n, 90);
    let layout = PaddedMipLayout::new(3, 16);
    let mut gutters = 0;
    for level in 0..=4 {
        let s = 16 >> level;
        let mut a = vec![0; (layout.width >> level) * (layout.height >> level) * 4];
        let tiles = (0..3)
            .map(|i| {
                (0..s * s)
                    .flat_map(|k| [i * 100 + k % 13, k % 251, 255 - i * 70, 255].map(|x| x as u8))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        for i in 0..3 {
            layout.fill(&mut a, level, i, &tiles[i], s);
        }
        for i in 0..3 {
            gutters += layout.validate(&a, level, i, &tiles[i], s);
        }
    }
    assert_eq!(gutters, 8184);
    println!(
        "source_atlas_stitcher_rows={n} source_padding_levels=16,8,4,2,1 synthetic_gutter_texels={gutters} exact_texels_and_uv=true"
    );
}

/// Source FaceBakery.calculateFacing chooses first strictly maximal positive directional dot.
/// Native quad vertex winding is clockwise; reverse the cross product to match the source outward normal.
pub(crate) fn decal_face(pos: [[f32; 3]; 4]) -> usize {
    let a = std::array::from_fn::<_, 3, _>(|i| pos[1][i] - pos[0][i]);
    let b = std::array::from_fn::<_, 3, _>(|i| pos[2][i] - pos[0][i]);
    let n = [
        b[1] * a[2] - b[2] * a[1],
        b[2] * a[0] - b[0] * a[2],
        b[0] * a[1] - b[1] * a[0],
    ];
    let mut best = 0.;
    let mut face = 2;
    for f in [3, 2, 5, 4, 1, 0] {
        let d = DIRS[f];
        let dot = n[0] * d[0] + n[1] * d[1] + n[2] * d[2];
        if dot > best {
            best = dot;
            face = f;
        }
    }
    face
}

#[test]
fn source_noncube_crack_geometry_when_supplied() {
    let Ok(dir) = std::env::var("XYO_SOURCE_CRACK_GEOMETRY_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut rf = Reference::open(&jar, None, &[]).unwrap();
    let mut keys = Vec::new();
    let mut report = String::new();
    let mut models =
        build_model_examples(&mut rf, &mut keys, [255; 3], [255; 3], &mut report).unwrap();
    let slabs = rf
        .base_json("assets/minecraft/blockstates/stone_slab.json")
        .unwrap();
    for kind in ["bottom", "top", "double"] {
        let value = &slabs["variants"][format!("type={kind}")];
        assert!(!value.is_null());
        let baked =
            bake_variant(&mut rf, select_model(value).unwrap(), &mut keys, [255; 3]).unwrap();
        models.insert(format!("stone_slab/{kind}"), baked);
    }
    let file = std::path::Path::new(&dir).join("source-crack-geometry.tsv");
    let text = std::fs::read_to_string(file).unwrap();
    let rows = text
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let mut i = 0;
    let mut states = 0;
    let mut quads = 0;
    let mut vertices = 0;
    let mut max_pos = 0f32;
    let mut max_uv = 0f32;
    while i < rows.len() {
        let s = &rows[i];
        assert_eq!(s[0], "S");
        let kind = s[1];
        let props = s[3]
            .split(',')
            .filter_map(|p| p.split_once('='))
            .collect::<BTreeMap<_, _>>();
        let key = match kind {
            "pointed_dripstone" => format!(
                "pointed_dripstone/{}/{}",
                props["vertical_direction"], props["thickness"]
            ),
            "oak_slab" => format!("oak_slab/{}", props["type"]),
            "stone_slab" => format!("stone_slab/{}", props["type"]),
            "oak_stairs" => format!(
                "oak_stairs/{}/{}/{}",
                props["facing"], props["half"], props["shape"]
            ),
            "short_grass" => "short_grass".into(),
            "tall_grass" | "large_fern" => format!("{kind}/{}", props["half"]),
            _ => panic!("source {kind}"),
        };
        let mesh = models.get(&key).expect("Source model loaded");
        let mut used = vec![false; mesh.len()];
        i += 1;
        states += 1;
        while i < rows.len() && rows[i][0] == "Q" {
            let q = &rows[i];
            let normal = FACES.iter().position(|&f| f == q[4]).unwrap();
            let cull = if q[5] == "null" {
                None
            } else {
                assert_eq!(
                    q[3], q[5],
                    "Source authored cull matches authored face in these axis-aligned models"
                );
                Some(normal)
            };
            i += 1;
            let v = &rows[i..i + 4];
            assert!(
                v.iter()
                    .all(|r| r[0] == "V" && r[1] == q[1] && r[2] == q[2])
            );
            let pos = v
                .iter()
                .map(|r| std::array::from_fn::<_, 3, _>(|k| r[4 + k].parse::<f32>().unwrap()))
                .collect::<Vec<_>>();
            let match_pos = |a: [f32; 3], b: [f32; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 3e-6);
            let candidate = mesh.iter().enumerate().find(|(j, m)| {
                !used[*j]
                    && m.cull_face == cull
                    && decal_face(m.pos) == normal
                    && pos.iter().all(|&a| m.pos.iter().any(|&b| match_pos(a, b)))
            });
            let Some((j, m)) = candidate else {
                let same = mesh
                    .iter()
                    .enumerate()
                    .filter(|(j, m)| {
                        !used[*j]
                            && m.cull_face == cull
                            && pos.iter().all(|&a| m.pos.iter().any(|&b| match_pos(a, b)))
                    })
                    .map(|(j, m)| (j, decal_face(m.pos)))
                    .collect::<Vec<_>>();
                panic!(
                    "Original baked direction/geometry mismatch state={s:?} quad={q:?} same-position candidates={same:?}"
                )
            };
            used[j] = true;
            for (idx, &a) in pos.iter().enumerate() {
                let b = *m.pos.iter().find(|&&p| match_pos(a, p)).unwrap();
                for k in 0..3 {
                    max_pos = max_pos.max((a[k] - b[k]).abs());
                }
                let n = DIRS[normal].map(|x| x as i32);
                let uv = crate::mining::crack_uv(n, b);
                for k in 0..2 {
                    let want = v[idx][13 + k].parse::<f32>().unwrap();
                    max_uv = max_uv.max((uv[k] - want).abs());
                    assert!(
                        (uv[k] - want).abs() < 4e-6,
                        "source UV {key} {q:?} {:?}",
                        v[idx]
                    );
                }
                vertices += 1;
            }
            quads += 1;
            i += 4;
        }
        assert!(
            used.into_iter().all(|b| b),
            "Missing original model faces {key}"
        );
    }
    assert_eq!((states, quads, vertices), (222, 2288, 9152));
    println!(
        "source_crack_geometry_states222_quads2288_vertices9152_original_face_uv_exact=true max_pos={max_pos} max_uv={max_uv}"
    );
}

fn bake_ground_definition_variant(
    m: Definition,
    v: &Value,
    tile_keys: &mut Vec<Vec<Layer>>,
    grass: [u8; 3],
    source_implicit_uv: bool,
) -> Result<Vec<ModelQuad>> {
    let x = v["x"].as_i64().unwrap_or(0) as f32;
    let y = v["y"].as_i64().unwrap_or(0) as f32;
    if x % 90. != 0. || y % 90. != 0. {
        return Err("Unsupported model state rotation".into());
    }
    let lock = v["uvlock"].as_bool().unwrap_or(false);
    let mut out = Vec::new();
    for element in &m.elements {
        let from = v3(&element["from"])?.map(|v| v / 16.0);
        let to = v3(&element["to"])?.map(|v| v / 16.0);
        if (0..3).any(|i| from[i] > to[i]) {
            return Err("Reversed model bounds".into());
        }
        let element_rotation = if let Some(rot) = element.get("rotation") {
            let origin = v3(&rot["origin"])?.map(|x| x / 16.);
            let axis = match rot["axis"].as_str() {
                Some("x") => 0,
                Some("y") => 1,
                Some("z") => 2,
                _ => return Err("Unsupported element axis".into()),
            };
            let angle = rot["angle"]
                .as_f64()
                .ok_or("Missing element rotation angle")? as f32;
            Some((
                origin,
                axis,
                angle,
                rot["rescale"].as_bool().unwrap_or(false),
            ))
        } else {
            None
        };
        for (f, face) in FACES.iter().enumerate() {
            let item = &element["faces"][face];
            if item.is_null() {
                continue;
            }
            let uvrect = if source_implicit_uv && item["uv"].is_null() {
                ground_source_default_uv(*face, from.map(|x| x * 16.), to.map(|x| x * 16.))?
            } else {
                face_uv(item)?
            };
            let rotation = item["rotation"].as_u64().unwrap_or(0) as usize;
            if ![0, 90, 180, 270].contains(&rotation) {
                return Err("Unsupported model face UV rotation".into());
            }
            let mut pos = [[0.; 3]; 4];
            let mut original_xy = [[0.; 2]; 4];
            for (i, c) in CUBE_CORNERS[f].iter().enumerate() {
                let mut p = [
                    from[0] + (to[0] - from[0]) * c[0],
                    from[1] + (to[1] - from[1]) * c[1],
                    from[2] + (to[2] - from[2]) * c[2],
                ];
                original_xy[i] = face_xy(f, *c);
                if let Some((origin, axis, angle, rescale)) = element_rotation {
                    p = around(p, origin, axis, angle, rescale);
                }
                p = around(p, [0.5; 3], 0, -x, false);
                p = around(p, [0.5; 3], 1, -y, false);
                pos[i] = p;
            }
            let dest_face = state_dir(f, x, y);
            let xy = if lock {
                let mut dest = pos.map(|v| face_xy(dest_face, v));
                let min = [
                    dest.iter().map(|v| v[0]).fold(f32::INFINITY, f32::min),
                    dest.iter().map(|v| v[1]).fold(f32::INFINITY, f32::min),
                ];
                let max = [
                    dest.iter().map(|v| v[0]).fold(f32::NEG_INFINITY, f32::max),
                    dest.iter().map(|v| v[1]).fold(f32::NEG_INFINITY, f32::max),
                ];
                for a in &mut dest {
                    for j in 0..2 {
                        a[j] = if max[j] - min[j] > 1e-6 {
                            (a[j] - min[j]) / (max[j] - min[j])
                        } else {
                            0.
                        };
                    }
                }
                dest
            } else {
                original_xy
            };
            let mut us = [[0.; 2]; 4];
            for (i, [mut u, mut v]) in xy.into_iter().enumerate() {
                for _ in 0..rotation / 90 {
                    (u, v) = (v, 1. - u); // Source FaceBakery exact quadrant.
                }
                us[i] = [
                    (uvrect[0] + u * (uvrect[2] - uvrect[0])) / 16.,
                    (uvrect[1] + v * (uvrect[3] - uvrect[1])) / 16.,
                ];
            }
            let path = texture_ref(
                item["texture"].as_str().ok_or("Face missing texture")?,
                &m.textures,
            )?;
            let tint = if item.get("tintindex").is_some() {
                grass
            } else {
                [255; 3]
            };
            let tile = tile_for(Layer { path, tint }, tile_keys);
            let shade_dir = element["shade_direction_override"]
                .as_str()
                .and_then(|n| FACES.iter().position(|f| *f == n))
                .map(|f| state_dir(f, x, y))
                .unwrap_or(dest_face);
            let shade = if element["shade"].as_bool() == Some(false) {
                1.0
            } else {
                crate::lightdata::flat_factor(shade_dir)
            };
            let cull_face = item["cullface"]
                .as_str()
                .and_then(|n| FACES.iter().position(|d| *d == n))
                .map(|d| state_dir(d, x, y));
            out.push(ModelQuad {
                ambient_occlusion: m.ambient_occlusion.unwrap_or(true),
                pos,
                uv: us,
                tile,
                shade,
                tint_index: item["tintindex"].as_u64().map(|v| v as u32),
                cull_face,
            });
        }
    }
    Ok(out)
}
/// Exact original FaceBakery.defaultFaceUV, held cuboid path only. Existing world path unchanged.
fn ground_source_default_uv(face: &str, a: [f32; 3], b: [f32; 3]) -> Result<[f32; 4]> {
    let [x0, y0, z0] = a;
    let [x1, y1, z1] = b;
    Ok(match face {
        "down" => [x0, 16. - z1, x1, 16. - z0],
        "up" => [x0, z0, x1, z1],
        "north" => [16. - x1, 16. - y1, 16. - x0, 16. - y0],
        "south" => [x0, 16. - y1, x1, 16. - y0],
        "west" => [z0, 16. - y1, z1, 16. - y0],
        "east" => [16. - z1, 16. - y1, 16. - z0, 16. - y0],
        _ => return Err("Source face direction missing".into()),
    })
}

fn ground_region_alpha(image: &Image, uv: [[f32; 2]; 4]) -> (bool, bool) {
    let minx = uv.iter().map(|v| v[0]).fold(f32::INFINITY, f32::min);
    let maxx = uv.iter().map(|v| v[0]).fold(f32::NEG_INFINITY, f32::max);
    let miny = uv.iter().map(|v| v[1]).fold(f32::INFINITY, f32::min);
    let maxy = uv.iter().map(|v| v[1]).fold(f32::NEG_INFINITY, f32::max);
    let x0 = (minx * image.width as f32)
        .floor()
        .clamp(0., image.width as f32) as usize;
    let x1 = (maxx * image.width as f32)
        .ceil()
        .clamp(0., image.width as f32) as usize;
    let y0 = (miny * image.height as f32)
        .floor()
        .clamp(0., image.height as f32) as usize;
    let y1 = (maxy * image.height as f32)
        .ceil()
        .clamp(0., image.height as f32) as usize;
    let mut out = (false, false);
    for y in y0..y1 {
        for x in x0..x1 {
            let a = image.rgba[(y * image.width + x) * 4 + 3];
            out.0 |= a == 0;
            out.1 |= a > 0 && a < 255;
        }
    }
    out
}
pub(crate) fn ground_tint(r: &mut Reference, v: &Value) -> Result<Option<[u8; 3]>> {
    let Some(ts) = v["tints"].as_array() else {
        return Ok(Some([255; 3]));
    };
    if ts.is_empty() {
        return Ok(Some([255; 3]));
    }
    if ts.len() != 1 {
        return Ok(None);
    };
    match ts[0]["type"].as_str() {
        Some("minecraft:constant") => {
            let v = ts[0]["value"]
                .as_i64()
                .ok_or("Source constant tint missing")? as u32;
            Ok(Some([(v >> 16) as u8, (v >> 8) as u8, v as u8]))
        }
        Some("minecraft:grass") => {
            let t = ts[0]["temperature"]
                .as_f64()
                .ok_or("Source grass tint temperature missing")? as f32;
            let h = ts[0]["downfall"]
                .as_f64()
                .ok_or("Source grass tint downfall missing")? as f32;
            Ok(Some(tint_map(
                r,
                "assets/minecraft/textures/colormap/grass.png",
                t as f64,
                h as f64,
            )?))
        }
        _ => Ok(None),
    }
}
fn ground_alpha_with_animation(
    image: &Image,
    anim: Option<&crate::fluid::Animation>,
    uv: [[f32; 2]; 4],
) -> (bool, bool) {
    if let Some(a) = anim {
        a.sequence.iter().fold((false, false), |out, (f, _)| {
            let im = Image {
                width: a.width as usize,
                height: a.height as usize,
                rgba: a.pixels[*f].clone(),
            };
            let x = ground_region_alpha(&im, uv);
            (out.0 || x.0, out.1 || x.1)
        })
    } else {
        ground_region_alpha(image, uv)
    }
}

pub(crate) struct GroundTexture {
    pub path: String,
    pub image: Image,
    pub animation: Option<std::sync::Arc<crate::fluid::Animation>>,
}
pub(crate) struct GroundItemAsset {
    pub id: crate::world::NativeId,
    pub name: String,
    pub quads: Vec<ModelQuad>,
    pub textures: Vec<GroundTexture>,
    pub tints: Vec<[u8; 3]>,
    pub alpha: Vec<(bool, bool)>,
    pub transform: crate::item_transform::Transform,
    pub held: [crate::item_transform::Transform; 2],
    pub gui: crate::item_transform::Transform,
    pub bounds: ([f32; 3], [f32; 3]),
    pub seed: u64,
    pub generated: bool,
}
fn ground_generated_layer(r: &mut Reference, id: &str) -> Result<Option<String>> {
    let mut cur = id.to_owned();
    let mut vars = BTreeMap::<String, String>::new();
    for _ in 0..32 {
        let local = cur.strip_prefix("minecraft:").unwrap_or(&cur);
        if local == "builtin/generated" {
            if vars.keys().any(|k| k.starts_with("layer") && k != "layer0") {
                return Err("Ground generated multilayer requires explicit source geometry".into());
            }
            return Ok(Some(texture_ref("#layer0", &vars)?));
        }
        if local.starts_with("builtin/") {
            return Ok(None);
        }
        let m = r.json(&path(&cur, "models", "json")?)?;
        if let Some(t) = m["textures"].as_object() {
            for (k, v) in t {
                vars.entry(k.clone())
                    .or_insert_with(|| v.as_str().unwrap_or("").to_owned());
            }
        }
        if let Some(p) = m["parent"].as_str() {
            cur = p.to_owned()
        } else {
            return Ok(None);
        }
    }
    Err("Ground source model parent cycle".into())
}
fn ground_texture(r: &mut Reference, p: &str) -> Result<GroundTexture> {
    let animated = match r.read(&format!("{p}.mcmeta")) {
        Ok(b) => serde_json::from_slice::<Value>(&b)
            .map_err(|e| e.to_string())?
            .get("animation")
            .is_some(),
        Err(e) if e.starts_with("Missing resource:") => false,
        Err(e) => return Err(e),
    };
    let (image, animation) = if animated {
        let a = std::sync::Arc::new(crate::fluid::Animation::load_path(r, p, true)?);
        let im = Image {
            width: a.width as usize,
            height: a.height as usize,
            rgba: a.interpolated_rgba(0),
        };
        (im, Some(a))
    } else {
        (png(r.read(p)?)?, None)
    };
    Ok(GroundTexture {
        path: p.into(),
        image,
        animation,
    })
}
pub(crate) fn load_ground_catalog(
    r: &mut Reference,
) -> Result<BTreeMap<crate::world::NativeId, GroundItemAsset>> {
    use crate::world::*;
    let mut names = BTreeMap::<NativeId, Vec<String>>::new();
    let paths = r
        .names
        .iter()
        .filter(|n| n.starts_with("assets/minecraft/items/") && n.ends_with(".json"))
        .cloned()
        .collect::<Vec<_>>();
    for p in paths {
        let n = p
            .strip_prefix("assets/minecraft/items/")
            .unwrap()
            .strip_suffix(".json")
            .unwrap();
        if let Some(id) = crate::craft::item_id(&format!("minecraft:{n}")) {
            if CATALOG.contains(&id) {
                names.entry(id).or_default().push(n.into());
            }
        }
    }
    let cat = crate::source_catalog::installed()?;
    for &id in &CATALOG {
        if !names.contains_key(&id) {
            if let Some(n) = cat
                .source_item(id)
                .or_else(|| cat.source_block(id).map(|s| s.name.as_str()))
            {
                if cat.source_item_id(n).is_some() {
                    if let Some(n) = n.strip_prefix("minecraft:") {
                        names.insert(id, vec![n.into()]);
                    }
                }
            }
        }
    }
    let mut out = BTreeMap::new();
    for &id in &CATALOG {
        let candidates = names
            .get(&id)
            .ok_or_else(|| format!("Missing exact source ground item {id}"))?;
        if candidates.len() != 1 {
            return Err(format!("Ambiguous source ground item {id}: {candidates:?}"));
        }
        let name = &candidates[0];
        let item = r.json(&format!("assets/minecraft/items/{name}.json"))?;
        let v = &item["model"];
        if v["type"].as_str() != Some("minecraft:model") {
            return Err(format!("Unsupported source ground dispatch {name}"));
        }
        let tint =
            ground_tint(r, v)?.ok_or_else(|| format!("Unsupported source ground tint {name}"))?;
        let model_id = v["model"].as_str().ok_or("Missing source ground model")?;
        let source_id = cat
            .source_item_id(&format!("minecraft:{name}"))
            .ok_or("Missing original registry item")?;
        let seed = (source_id - crate::source_catalog::ITEM_BASE) as u64;
        let (quads, textures, tints, generated) =
            if let Some(layer) = ground_generated_layer(r, model_id)? {
                let tex = ground_texture(r, &layer)?;
                if tex.animation.is_some() {
                    return Err(format!(
                        "Animated generated ground model {name} needs union source edges"
                    ));
                }
                let edges = crate::ground_generated::edges(&tex.image);
                let mesh = crate::ground_generated::quads(&tex.image, &edges);
                let quads = mesh
                    .into_iter()
                    .map(|mut q| {
                        q.v.reverse();
                        ModelQuad {
                            ambient_occlusion: false,
                            pos: q.v.map(|v| [v[0], v[1], v[2]]),
                            uv: q.v.map(|v| [v[3], v[4]]),
                            tile: 0,
                            shade: 1.,
                            tint_index: Some(0),
                            cull_face: None,
                        }
                    })
                    .collect::<Vec<_>>();
                let tints = vec![tint; quads.len()];
                (quads, vec![tex], tints, true)
            } else {
                let m = model(r, model_id, 0)?;
                if m.elements.iter().any(|e| {
                    e["light_emission"].as_u64().unwrap_or(0) != 0
                        || e["faces"].as_object().is_some_and(|f| {
                            f.values()
                                .any(|v| v["tintindex"].as_i64().unwrap_or(-1) > 0)
                        })
                }) {
                    return Err(format!("Unsupported source ground emission/tint {name}"));
                }
                let mut tiles = Vec::new();
                let q = bake_ground_definition_variant(m, v, &mut tiles, [255; 3], true)?;
                let mut tex = Vec::new();
                for layers in tiles {
                    if layers.len() != 1 {
                        return Err(format!("Unexpected ground multilayer {name}"));
                    }
                    tex.push(ground_texture(r, &layers[0].path)?);
                }
                let colors = q
                    .iter()
                    .map(|q| {
                        if q.tint_index == Some(0) {
                            tint
                        } else {
                            [255; 3]
                        }
                    })
                    .collect();
                (q, tex, colors, false)
            };
        if quads.is_empty() {
            return Err(format!("Empty ground model {name}"));
        }
        let alpha = quads
            .iter()
            .map(|q| {
                ground_alpha_with_animation(
                    &textures[q.tile].image,
                    textures[q.tile].animation.as_deref(),
                    q.uv,
                )
            })
            .collect();
        let transform = crate::item_transform::Transform::load(r, model_id, "ground")?;
        let held = [
            crate::item_transform::Transform::load(r, model_id, "thirdperson_righthand")?,
            crate::item_transform::Transform::load(r, model_id, "thirdperson_lefthand")?,
        ];
        let gui = crate::item_transform::Transform::load(r, model_id, "gui")?;
        let bounds = crate::ground_item_geometry::bounds(&quads, transform);
        out.insert(
            id,
            GroundItemAsset {
                id,
                name: name.clone(),
                quads,
                textures,
                tints,
                alpha,
                transform,
                held,
                gui,
                bounds,
                seed,
                generated,
            },
        );
    }
    if out.len() != CATALOG.len() {
        return Err("Ground item catalog incomplete".into());
    }
    Ok(out)
}

#[test]
fn source_hanging_roots_cross_and_rooted_dirt_weighted_models_when_supplied() {
    if std::env::var_os("XYO_HANGING_ROOTS_REFERENCE").is_none() {
        return;
    }
    use crate::hanging_roots as roots;
    use sha2::{Digest, Sha256};
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = Reference::open(&jar, None, &[]).unwrap();
    let mut tiles = Vec::new();
    let dry = source_cube(&mut r, roots::DRY, &mut tiles, [255; 3]).unwrap();
    let wet = source_cube(&mut r, roots::WET, &mut tiles, [255; 3]).unwrap();
    assert_eq!(dry.len(), 1);
    assert_eq!(wet.len(), 1);
    assert_eq!((dry[0].0, wet[0].0), (1, 1));
    assert_eq!((dry[0].1.len(), wet[0].1.len()), (4, 4));
    for (a, b) in dry[0].1.iter().zip(&wet[0].1) {
        assert_eq!(a.pos, b.pos);
        assert_eq!(a.uv, b.uv);
        assert_eq!(a.tile, b.tile);
        assert_eq!(a.cull_face, None);
        assert_eq!(a.tint_index, None);
        assert!(!a.ambient_occlusion);
        assert_eq!(a.shade, 1.);
        assert!(a.uv.iter().flatten().all(|&u| u == 0. || u == 1.));
        assert_eq!(tiles[a.tile].len(), 1);
        assert_eq!(
            tiles[a.tile][0].path,
            "assets/minecraft/textures/block/hanging_roots.png"
        );
    }
    let dirt = source_cube(&mut r, roots::DIRT, &mut tiles, [255; 3]).unwrap();
    assert_eq!(dirt.iter().map(|v| v.0).collect::<Vec<_>>(), vec![1; 4]);
    for (_, mesh) in &dirt {
        assert_eq!(mesh.len(), 6);
        assert!(mesh.iter().all(|q| q.cull_face.is_some()
            && q.tint_index.is_none()
            && tiles[q.tile].len() == 1
            && tiles[q.tile][0].path == "assets/minecraft/textures/block/rooted_dirt.png"));
    }
    for (name, sha, opaque) in [
        (
            "hanging_roots",
            "bfe8bb1612ead1b08f8bfdf7733cd209a2d53feda208e773942e9fc451b277b3",
            75,
        ),
        (
            "rooted_dirt",
            "cde6726cb342dbbc372e840de1f373f1e0b62910d86f2236dfc3782fc123dde3",
            256,
        ),
    ] {
        let img = png(r
            .read(&format!("assets/minecraft/textures/block/{name}.png"))
            .unwrap())
        .unwrap();
        assert_eq!((img.width, img.height), (16, 16));
        assert_eq!(format!("{:x}", Sha256::digest(&img.rgba)), sha);
        assert_eq!(
            img.rgba.chunks_exact(4).filter(|v| v[3] == 255).count(),
            opaque
        );
    }
    let source = r
        .base_json("assets/minecraft/items/hanging_roots.json")
        .unwrap();
    let model = source["model"]["model"].as_str().unwrap();
    assert_eq!(
        ground_generated_layer(&mut r, model).unwrap(),
        Some("assets/minecraft/textures/block/hanging_roots.png".into())
    );
    let source = r
        .base_json("assets/minecraft/items/rooted_dirt.json")
        .unwrap();
    assert_eq!(source["model"]["model"], "minecraft:block/rooted_dirt");
    println!(
        "source_hanging_roots_dry_wet_cross8_quads_untinted_non_culling_up_shade=true source_rooted_dirt_four_equal_weighted_24_quads=true original_texture_alpha_hash_and_item_model_exact=true"
    );
}

#[test]
fn source_gui_item_projection_when_supplied() {
    let Ok(dir) = std::env::var("XYO_GUI_ITEM_PROJECTION_REFERENCE") else {
        return;
    };
    let mut r = Reference::open(
        &std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),
        None,
        &[],
    )
    .unwrap();
    use crate::gui_item_geometry as gui;
    let models = load_ground_catalog(&mut r).unwrap();
    #[derive(Default)]
    struct Q {
        normal: [f32; 3],
        shade: f32,
        verts: Vec<[f32; 5]>,
    }
    let mut grouped =
        std::collections::BTreeMap::<String, std::collections::BTreeMap<usize, Q>>::new();
    let mut total = 0;
    let mut max = 0f32;
    let raw =
        std::fs::read(std::path::Path::new(&dir).join("source-gui-item-projection.tsv")).unwrap();
    use sha2::{Digest, Sha256};
    assert_eq!(
        format!("{:X}", Sha256::digest(&raw)),
        "D902D01F7C190E06781F84274860FD2F4C155C6A6962C0E3F71365B4117FD786"
    );
    let red = std::fs::read(
        std::path::Path::new(&dir)
            .with_file_name("visual-source-leaf-audit")
            .join("source-redstone-gui-projection.tsv"),
    )
    .unwrap();
    assert_eq!(
        format!("{:X}", Sha256::digest(&red)),
        "CB6658C476E94793A979E9485F4A75EA8FC79BD43E02FB1C094F188EE2413E60"
    );
    for l in std::str::from_utf8(&raw)
        .unwrap()
        .lines()
        .chain(std::str::from_utf8(&red).unwrap().lines())
    {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "L" => {
                let got = gui::light_vectors();
                for i in 0..6 {
                    let delta = (got[i / 3][i % 3] - v[i + 1].parse::<f32>().unwrap()).abs();
                    max = max.max(delta);
                    assert!(delta < 0.000002, "{l} actual {got:?}");
                }
            }
            "Q" => {
                let q = grouped
                    .entry(v[1].to_owned())
                    .or_default()
                    .entry(v[2].parse().unwrap())
                    .or_default();
                q.normal = std::array::from_fn(|i| v[i + 4].parse().unwrap());
                q.shade = v[7].parse().unwrap();
            }
            "V" => {
                grouped
                    .entry(v[1].to_owned())
                    .or_default()
                    .entry(v[2].parse().unwrap())
                    .or_default()
                    .verts
                    .push(std::array::from_fn(|i| v[4 + i].parse().unwrap()));
                total += 1;
            }
            _ => panic!("{l}"),
        }
    }
    let mut count = 0;
    for (name, expected) in &grouped {
        let id = crate::craft::item_id(&format!("minecraft:{name}")).unwrap();
        let m = &models[&id];
        let projected = m
            .quads
            .iter()
            .map(|q| gui::project(q, m.gui))
            .collect::<Vec<_>>();
        assert_eq!(projected.len(), expected.len());
        let mut used = std::collections::BTreeSet::new();
        for (j, q) in expected {
            let mut best = f32::INFINITY;
            let mut near = 0;
            let mut hit = None;
            for (i, p) in projected.iter().enumerate() {
                if used.contains(&i)
                    || (0..3).any(|n| (p.normal[n] - q.normal[n]).abs() >= 0.000002)
                {
                    continue;
                }
                let v: Vec<[f32; 5]> = (0..4)
                    .map(|n| {
                        [
                            p.pos[n][0],
                            p.pos[n][1],
                            p.pos[n][2],
                            p.uv[n][0],
                            p.uv[n][1],
                        ]
                    })
                    .collect();
                for rev in [false, true] {
                    for offset in 0..4 {
                        let mut d = 0f32;
                        for k in 0..4 {
                            let b = if rev {
                                (offset + 4 - k) % 4
                            } else {
                                (offset + k) % 4
                            };
                            for n in 0..5 {
                                d = d.max((q.verts[k][n] - v[b][n]).abs());
                            }
                        }
                        if d < best {
                            best = d;
                            near = i;
                        }
                        if d < 0.00001 {
                            hit = Some((i, d));
                            break;
                        }
                    }
                    if hit.is_some() {
                        break;
                    }
                }
                if hit.is_some() {
                    break;
                }
            }
            let Some((i, d)) = hit else {
                panic!("GUI source projection mismatch {name}/{j} nearest={near} max_error={best}")
            };
            used.insert(i);
            max = max.max(d);
            let p = projected[i];
            for n in 0..3 {
                assert!(
                    (p.normal[n] - q.normal[n]).abs() < 0.000002,
                    "GUI normal {name}/{j} got {:?} expected {:?}",
                    p.normal,
                    q.normal
                )
            }
            assert!(
                (p.shade - q.shade).abs() < 0.000002,
                "GUI shade {name}/{j} got {} expected {}",
                p.shade,
                q.shade
            );
            count += 1;
        }
    }
    assert_eq!((grouped.len(), count, total), (3, 40, 160));
    println!(
        "source_gui_item_projection models={} exact_quads={} projected_vertices={} source_lighting_and_normals_exact=true max_error={max}",
        grouped.len(),
        count,
        total
    );
}

#[test]
fn source_cracking_ice_gui_projection_when_supplied() {
    let Ok(dir) = std::env::var("XYO_BRITTLE_GUI_SOURCE_FILE") else {
        return;
    };
    let mut r = Reference::open(
        &std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),
        None,
        &[],
    )
    .unwrap();
    use crate::gui_item_geometry as gui;
    let models = load_ground_catalog(&mut r).unwrap();
    #[derive(Default)]
    struct Q {
        normal: [f32; 3],
        shade: f32,
        verts: Vec<[f32; 5]>,
    }
    let mut grouped =
        std::collections::BTreeMap::<String, std::collections::BTreeMap<usize, Q>>::new();
    let mut total = 0;
    let mut max = 0f32;
    let raw = std::fs::read(&dir).unwrap();
    use sha2::{Digest, Sha256};
    assert_eq!(
        format!("{:X}", Sha256::digest(&raw)),
        "C8E6D3DF3D6994D0ABA4701211C09B729BA9786618A5200C52FBD862FC09C112"
    );
    for l in std::str::from_utf8(&raw).unwrap().lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "L" => {
                let got = gui::light_vectors();
                for i in 0..6 {
                    let delta = (got[i / 3][i % 3] - v[i + 1].parse::<f32>().unwrap()).abs();
                    max = max.max(delta);
                    assert!(delta < 0.000002, "{l} actual {got:?}");
                }
            }
            "Q" => {
                let q = grouped
                    .entry(v[1].to_owned())
                    .or_default()
                    .entry(v[2].parse().unwrap())
                    .or_default();
                q.normal = std::array::from_fn(|i| v[i + 4].parse().unwrap());
                q.shade = v[7].parse().unwrap();
            }
            "V" => {
                grouped
                    .entry(v[1].to_owned())
                    .or_default()
                    .entry(v[2].parse().unwrap())
                    .or_default()
                    .verts
                    .push(std::array::from_fn(|i| v[4 + i].parse().unwrap()));
                total += 1;
            }
            _ => panic!("{l}"),
        }
    }
    let mut count = 0;
    for (name, expected) in &grouped {
        let id = crate::craft::item_id(&format!("minecraft:{name}")).unwrap();
        let m = &models[&id];
        let projected = m
            .quads
            .iter()
            .map(|q| gui::project(q, m.gui))
            .collect::<Vec<_>>();
        assert_eq!(projected.len(), expected.len());
        let mut used = std::collections::BTreeSet::new();
        for (j, q) in expected {
            let mut best = f32::INFINITY;
            let mut near = 0;
            let mut hit = None;
            for (i, p) in projected.iter().enumerate() {
                if used.contains(&i)
                    || (0..3).any(|n| (p.normal[n] - q.normal[n]).abs() >= 0.000002)
                {
                    continue;
                }
                let v: Vec<[f32; 5]> = (0..4)
                    .map(|n| {
                        [
                            p.pos[n][0],
                            p.pos[n][1],
                            p.pos[n][2],
                            p.uv[n][0],
                            p.uv[n][1],
                        ]
                    })
                    .collect();
                for rev in [false, true] {
                    for offset in 0..4 {
                        let mut d = 0f32;
                        for k in 0..4 {
                            let b = if rev {
                                (offset + 4 - k) % 4
                            } else {
                                (offset + k) % 4
                            };
                            for n in 0..5 {
                                d = d.max((q.verts[k][n] - v[b][n]).abs());
                            }
                        }
                        if d < best {
                            best = d;
                            near = i;
                        }
                        if d < 0.00001 {
                            hit = Some((i, d));
                            break;
                        }
                    }
                    if hit.is_some() {
                        break;
                    }
                }
                if hit.is_some() {
                    break;
                }
            }
            let Some((i, d)) = hit else {
                panic!("GUI source projection mismatch {name}/{j} nearest={near} max_error={best}")
            };
            used.insert(i);
            max = max.max(d);
            let p = projected[i];
            for n in 0..3 {
                assert!(
                    (p.normal[n] - q.normal[n]).abs() < 0.000002,
                    "GUI normal {name}/{j} got {:?} expected {:?}",
                    p.normal,
                    q.normal
                )
            }
            assert!(
                (p.shade - q.shade).abs() < 0.000002,
                "GUI shade {name}/{j} got {} expected {}",
                p.shade,
                q.shade
            );
            count += 1;
        }
    }
    assert_eq!((grouped.len(), count, total), (1, 6, 24));
    println!(
        "source_cracking_ice_gui_projection models={} exact_quads={} projected_vertices={} source_lighting_and_normals_exact=true max_error={max}",
        grouped.len(),
        count,
        total
    );
}

#[test]
fn source_dripleaf_model_geometry_when_supplied() {
    let Ok(dir) = std::env::var("XYO_DRIPLEAF_MODEL_GEOMETRY_REFERENCE") else {
        return;
    };
    let mut r = Reference::open(
        &std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),
        None,
        &[],
    )
    .unwrap();
    #[derive(Default)]
    struct Q {
        texture: String,
        verts: Vec<[f32; 5]>,
    }
    let mut groups =
        std::collections::BTreeMap::<(String, u16), std::collections::BTreeMap<usize, Q>>::new();
    let mut total = 0;
    for l in std::fs::read_to_string(
        std::path::Path::new(&dir).join("source-dripleaf-model-geometry.tsv"),
    )
    .unwrap()
    .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        let group = groups
            .entry((v[1].to_owned(), v[2].parse().unwrap()))
            .or_default();
        match v[0] {
            "Q" => {
                let id = v[6].strip_prefix("minecraft:").unwrap_or(v[6]);
                assert_eq!(v[7], "-1");
                assert_eq!(v[9], "0");
                group.entry(v[3].parse().unwrap()).or_default().texture =
                    format!("assets/minecraft/textures/{id}.png");
            }
            "V" => {
                let n = v[3].parse().unwrap();
                let a = std::array::from_fn(|i| v[5 + i].parse::<f32>().unwrap());
                group.entry(n).or_default().verts.push(a);
                total += 1;
            }
            "M" => assert_eq!(group.len(), v[3].parse::<usize>().unwrap()),
            _ => panic!("{l}"),
        }
    }
    let mut count = 0;
    let mut max = 0f32;
    for ((model, angle), expected) in &groups {
        let mut tiles = Vec::new();
        let mesh = bake_variant(
            &mut r,
            &serde_json::json!({"model":format!("minecraft:block/{model}"),"y":angle}),
            &mut tiles,
            [255; 3],
        )
        .unwrap();
        assert_eq!(mesh.len(), expected.len(), "{model} {angle}");
        let mut used = std::collections::BTreeSet::new();
        for (j, source) in expected {
            assert_eq!(source.verts.len(), 4);
            let mut matched = None;
            let mut best = f32::INFINITY;
            let mut bestidx = 0;
            for (i, q) in mesh.iter().enumerate() {
                if used.contains(&i)
                    || tiles[q.tile].len() != 1
                    || tiles[q.tile][0].path != source.texture
                {
                    continue;
                }
                assert_eq!(tiles[q.tile][0].tint, [255; 3]);
                let v: Vec<[f32; 5]> = (0..4)
                    .map(|i| {
                        [
                            q.pos[i][0],
                            q.pos[i][1],
                            q.pos[i][2],
                            q.uv[i][0],
                            q.uv[i][1],
                        ]
                    })
                    .collect();
                for reverse in [false, true] {
                    for offset in 0..4 {
                        let mut d = 0f32;
                        for k in 0..4 {
                            let b = if reverse {
                                (offset + 4 - k) % 4
                            } else {
                                (offset + k) % 4
                            };
                            for n in 0..5 {
                                d = d.max((source.verts[k][n] - v[b][n]).abs());
                            }
                        }
                        if d < best {
                            best = d;
                            bestidx = i;
                        }
                        if d < 0.000002 {
                            matched = Some((i, d));
                            break;
                        }
                    }
                    if matched.is_some() {
                        break;
                    }
                }
                if matched.is_some() {
                    break;
                }
            }
            let Some((i, d)) = matched else {
                panic!(
                    "source geometry mismatch {model} angle={angle} quad={j} tex={} closest={bestidx} max_error={best} expected={:?} native pos={:?} uv={:?}",
                    source.texture, source.verts, mesh[bestidx].pos, mesh[bestidx].uv
                )
            };
            used.insert(i);
            max = max.max(d);
            count += 1;
        }
    }
    // Bind all 56 actual raw state routes through the precise production loader,
    // not only direct bake_variant. Compare each routed mesh against the same
    // original Java FaceBakery source quads matched by texture/UV/geometry.
    let (mut state_count, mut route_quads) = (0usize, 0usize);
    for b in crate::big_dripleaf::HEAD..=crate::small_dripleaf::END {
        let (model, angle, faces, culls) =
            dripleaf_source_variant(b).expect("source route for all dripleaf raw states");
        let expected = &groups[&(model.to_owned(), angle)];
        let mut tiles = Vec::new();
        let routed = source_cube(&mut r, b, &mut tiles, [255; 3])
            .expect("actual atlas source partial route");
        assert_eq!(routed.len(), 1);
        let (weight, mesh) = &routed[0];
        assert_eq!(*weight, 1);
        assert_eq!(mesh.len(), faces);
        assert_eq!(mesh.len(), expected.len());
        assert_eq!(mesh.iter().filter(|q| q.cull_face.is_some()).count(), culls);
        let mut used = std::collections::BTreeSet::new();
        for (j, source) in expected {
            let mut matched = None;
            for (i, q) in mesh.iter().enumerate() {
                if used.contains(&i)
                    || tiles[q.tile].len() != 1
                    || tiles[q.tile][0].path != source.texture
                {
                    continue;
                }
                assert_eq!(tiles[q.tile][0].tint, [255; 3]);
                let verts: Vec<[f32; 5]> = (0..4)
                    .map(|k| {
                        [
                            q.pos[k][0],
                            q.pos[k][1],
                            q.pos[k][2],
                            q.uv[k][0],
                            q.uv[k][1],
                        ]
                    })
                    .collect();
                for reverse in [false, true] {
                    for offset in 0..4 {
                        let mut d = 0f32;
                        for k in 0..4 {
                            let n = if reverse {
                                (offset + 4 - k) % 4
                            } else {
                                (offset + k) % 4
                            };
                            for c in 0..5 {
                                d = d.max((source.verts[k][c] - verts[n][c]).abs());
                            }
                        }
                        if d < 0.000002 {
                            matched = Some(i);
                            break;
                        }
                    }
                    if matched.is_some() {
                        break;
                    }
                }
                if matched.is_some() {
                    break;
                }
            }
            let i = matched.unwrap_or_else(|| {
                panic!("Actual atlas partial route {b} {model} {angle} quad {j}")
            });
            assert!(used.insert(i));
            route_quads += 1;
        }
        state_count += 1;
    }
    assert_eq!((state_count, route_quads), (56, 624));
    println!("source_dripleaf_production_atlas56_states624_quads_actual_route_exact=true");
    assert_eq!((groups.len(), count, total), (24, 264, 1056));
    println!(
        "source_dripleaf_actual_FaceBakery={} model variants exact paired positions+textureUV={} vertex_count={} max_error={max}",
        groups.len(),
        count,
        total
    );
}

#[test]
fn source_sugar_cane_model_geometry_when_supplied() {
    let Ok(dir) = std::env::var("XYO_SUGAR_CANE_MODEL_GEOMETRY_REFERENCE") else {
        return;
    };
    let mut r = Reference::open(
        &std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),
        None,
        &[],
    )
    .unwrap();
    #[derive(Default)]
    struct Q {
        texture: String,
        verts: Vec<[f32; 5]>,
    }
    let mut groups =
        std::collections::BTreeMap::<(String, u16), std::collections::BTreeMap<usize, Q>>::new();
    let mut total = 0;
    for l in std::fs::read_to_string(std::path::Path::new(&dir).join("source-sugar-cane-model.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        let group = groups
            .entry((v[1].to_owned(), v[2].parse().unwrap()))
            .or_default();
        match v[0] {
            "Q" => {
                let id = v[6].strip_prefix("minecraft:").unwrap_or(v[6]);
                assert_eq!(v[7], "0");
                assert_eq!(v[8], "up");
                assert_eq!(v[9], "0");
                group.entry(v[3].parse().unwrap()).or_default().texture =
                    format!("assets/minecraft/textures/{id}.png");
            }
            "V" => {
                let n = v[3].parse().unwrap();
                let a = std::array::from_fn(|i| v[5 + i].parse::<f32>().unwrap());
                group.entry(n).or_default().verts.push(a);
                total += 1;
            }
            "M" => assert_eq!(group.len(), v[3].parse::<usize>().unwrap()),
            _ => panic!("{l}"),
        }
    }
    let mut count = 0;
    let mut max = 0f32;
    for ((model, angle), expected) in &groups {
        let mut tiles = Vec::new();
        let mesh = bake_variant(
            &mut r,
            &serde_json::json!({"model":format!("minecraft:block/{model}"),"y":angle}),
            &mut tiles,
            [255; 3],
        )
        .unwrap();
        assert_eq!(mesh.len(), expected.len(), "{model} {angle}");
        let mut used = std::collections::BTreeSet::new();
        for (j, source) in expected {
            assert_eq!(source.verts.len(), 4);
            let mut matched = None;
            let mut best = f32::INFINITY;
            let mut bestidx = 0;
            for (i, q) in mesh.iter().enumerate() {
                if used.contains(&i)
                    || tiles[q.tile].len() != 1
                    || tiles[q.tile][0].path != source.texture
                {
                    continue;
                }
                assert_eq!(tiles[q.tile][0].tint, [255; 3]);
                assert_eq!(q.tint_index, Some(0));
                assert!(q.cull_face.is_none());
                assert!(!q.ambient_occlusion);
                let v: Vec<[f32; 5]> = (0..4)
                    .map(|i| {
                        [
                            q.pos[i][0],
                            q.pos[i][1],
                            q.pos[i][2],
                            q.uv[i][0],
                            q.uv[i][1],
                        ]
                    })
                    .collect();
                for reverse in [false, true] {
                    for offset in 0..4 {
                        let mut d = 0f32;
                        for k in 0..4 {
                            let b = if reverse {
                                (offset + 4 - k) % 4
                            } else {
                                (offset + k) % 4
                            };
                            for n in 0..5 {
                                d = d.max((source.verts[k][n] - v[b][n]).abs());
                            }
                        }
                        if d < best {
                            best = d;
                            bestidx = i;
                        }
                        if d < 0.000002 {
                            matched = Some((i, d));
                            break;
                        }
                    }
                    if matched.is_some() {
                        break;
                    }
                }
                if matched.is_some() {
                    break;
                }
            }
            let Some((i, d)) = matched else {
                panic!(
                    "source geometry mismatch {model} angle={angle} quad={j} tex={} closest={bestidx} max_error={best} expected={:?} native pos={:?} uv={:?}",
                    source.texture, source.verts, mesh[bestidx].pos, mesh[bestidx].uv
                )
            };
            used.insert(i);
            max = max.max(d);
            count += 1;
        }
    }
    let expected = &groups[&("sugar_cane".to_owned(), 0)];
    let mut route_quads = 0usize;
    for b in crate::sugar_cane::START..=crate::sugar_cane::END {
        let mut tiles = Vec::new();
        let routed =
            source_cube(&mut r, b, &mut tiles, [255; 3]).expect("Actual source cane atlas path");
        assert_eq!(routed.len(), 1);
        assert_eq!(routed[0].0, 1);
        let mesh = &routed[0].1;
        assert_eq!(mesh.len(), 4);
        let mut used = std::collections::BTreeSet::new();
        for (j, source) in expected {
            let mut matched = None;
            for (i, q) in mesh.iter().enumerate() {
                if used.contains(&i)
                    || tiles[q.tile].len() != 1
                    || tiles[q.tile][0].path != source.texture
                {
                    continue;
                }
                assert_eq!(tiles[q.tile][0].tint, [255; 3]);
                assert_eq!(q.tint_index, Some(0));
                assert!(q.cull_face.is_none());
                assert!(!q.ambient_occlusion);
                let verts: Vec<[f32; 5]> = (0..4)
                    .map(|k| {
                        [
                            q.pos[k][0],
                            q.pos[k][1],
                            q.pos[k][2],
                            q.uv[k][0],
                            q.uv[k][1],
                        ]
                    })
                    .collect();
                for reverse in [false, true] {
                    for offset in 0..4 {
                        let mut d = 0f32;
                        for k in 0..4 {
                            let n = if reverse {
                                (offset + 4 - k) % 4
                            } else {
                                (offset + k) % 4
                            };
                            for c in 0..5 {
                                d = d.max((source.verts[k][c] - verts[n][c]).abs());
                            }
                        }
                        if d < 0.000002 {
                            matched = Some(i);
                            break;
                        }
                    }
                    if matched.is_some() {
                        break;
                    }
                }
                if matched.is_some() {
                    break;
                }
            }
            let i =
                matched.unwrap_or_else(|| panic!("Actual source cane atlas state {b} quad {j}"));
            assert!(used.insert(i));
            route_quads += 1;
        }
    }
    assert_eq!(route_quads, 64);
    println!("source_sugar_cane_production_atlas16_states64_quads_actual_route_exact=true");
    assert_eq!((groups.len(), count, total), (1, 4, 16));
    println!(
        "source_sugar_cane_actual_FaceBakery={} model variants exact paired positions+textureUV={} vertex_count={} max_error={max}",
        groups.len(),
        count,
        total
    );
}

#[test]
fn source_cactus_world_geometry_when_supplied() {
    use sha2::{Digest, Sha256};
    let Ok(dir) = std::env::var("XYO_CACTUS_MODEL_GEOMETRY_REFERENCE") else {
        return;
    };
    let raw = std::fs::read(std::path::Path::new(&dir).join("source-cactus-model.tsv")).unwrap();
    assert_eq!(
        format!("{:X}", Sha256::digest(&raw)),
        "0CBF5A27B615DD33310B9157BC59700BF7338CFC4FF049BFC22FA2267821B575"
    );
    let mut r = Reference::open(
        &std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),
        None,
        &[],
    )
    .unwrap();
    #[derive(Default)]
    struct Q {
        texture: String,
        verts: Vec<[f32; 5]>,
    }
    let mut groups =
        std::collections::BTreeMap::<String, std::collections::BTreeMap<usize, Q>>::new();
    let mut total = 0;
    for l in std::str::from_utf8(&raw).unwrap().lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        assert_eq!(v[2], "0");
        let group = groups.entry(v[1].to_owned()).or_default();
        match v[0] {
            "Q" => {
                assert_eq!(v[7], "-1");
                assert_eq!(v[9], "0");
                let id = v[6].strip_prefix("minecraft:").unwrap_or(v[6]);
                group.entry(v[3].parse().unwrap()).or_default().texture =
                    format!("assets/minecraft/textures/{id}.png");
            }
            "V" => {
                let n = v[3].parse().unwrap();
                let a = std::array::from_fn(|i| v[5 + i].parse::<f32>().unwrap());
                group.entry(n).or_default().verts.push(a);
                total += 1;
            }
            "M" => assert_eq!(group.len(), v[3].parse::<usize>().unwrap()),
            _ => panic!("{l}"),
        }
    }
    let mut route_quads = 0usize;
    let mut max = 0f32;
    for b in crate::cactus::START..=crate::cactus::FLOWER {
        let is_flower = b == crate::cactus::FLOWER;
        let expected = &groups[if is_flower { "cactus_flower" } else { "cactus" }];
        let mut tiles = Vec::new();
        let routed =
            source_cube(&mut r, b, &mut tiles, [255; 3]).expect("Actual source cactus atlas path");
        assert_eq!(routed.len(), 1);
        assert_eq!(routed[0].0, 1);
        let mesh = &routed[0].1;
        assert_eq!(mesh.len(), if is_flower { 4 } else { 6 });
        assert_eq!(
            mesh.iter().filter(|q| q.cull_face.is_some()).count(),
            if is_flower { 0 } else { 2 }
        );
        let mut used = std::collections::BTreeSet::new();
        for (j, source) in expected {
            let mut matched = None;
            assert_eq!(source.verts.len(), 4);
            for (i, q) in mesh.iter().enumerate() {
                if used.contains(&i)
                    || tiles[q.tile].len() != 1
                    || tiles[q.tile][0].path != source.texture
                {
                    continue;
                }
                assert_eq!(tiles[q.tile][0].tint, [255; 3]);
                assert!(q.tint_index.is_none());
                if is_flower {
                    assert!(q.cull_face.is_none());
                    assert!(!q.ambient_occlusion)
                }
                let verts: Vec<[f32; 5]> = (0..4)
                    .map(|k| {
                        [
                            q.pos[k][0],
                            q.pos[k][1],
                            q.pos[k][2],
                            q.uv[k][0],
                            q.uv[k][1],
                        ]
                    })
                    .collect();
                for reverse in [false, true] {
                    for offset in 0..4 {
                        let mut d = 0f32;
                        for k in 0..4 {
                            let n = if reverse {
                                (offset + 4 - k) % 4
                            } else {
                                (offset + k) % 4
                            };
                            for c in 0..5 {
                                d = d.max((source.verts[k][c] - verts[n][c]).abs());
                            }
                        }
                        if d < 0.000002 {
                            matched = Some((i, d));
                            break;
                        }
                    }
                    if matched.is_some() {
                        break;
                    }
                }
                if matched.is_some() {
                    break;
                }
            }
            let (i, d) =
                matched.unwrap_or_else(|| panic!("Actual source cactus atlas state {b} quad {j}"));
            assert!(used.insert(i));
            route_quads += 1;
            max = max.max(d);
        }
    }
    assert_eq!((groups.len(), total, route_quads), (2, 40, 100));
    println!(
        "source_cactus_production_atlas17_states100_quads_actual_source_FaceBakery_exact_max={max}"
    );
}

#[test]
fn source_cactus_biased_mips_when_supplied() {
    use crate::leaf_mipmap::{Strategy, source_mips};
    use sha2::{Digest, Sha256};
    let Ok(path) = std::env::var("XYO_CACTUS_BIASED_MIP_REFERENCE") else {
        return;
    };
    let raw = std::fs::read(path).unwrap();
    assert_eq!(
        format!("{:X}", Sha256::digest(&raw)),
        "8F76DE4066CE3935BD196F079F2057B24BBA60D587D4E11C17624A713D48D5A6"
    );
    let mut r = Reference::open(
        &std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),
        None,
        &[],
    )
    .unwrap();
    let (mut cases, mut levels) = (0usize, 0usize);
    let mut current = None;
    let mut alpha4 = std::collections::BTreeMap::new();
    for l in std::str::from_utf8(&raw).unwrap().lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        if v[0] == "C" {
            let id = v[1];
            let control = v[2].parse::<u8>().unwrap();
            let path = format!("assets/minecraft/textures/block/{id}.png");
            let img = png(r.read(&path).unwrap()).unwrap();
            assert_eq!(format!("{:x}", Sha256::digest(&img.rgba)), v[6]);
            let meta = r
                .read(&format!("{path}.mcmeta"))
                .ok()
                .map(|raw| serde_json::from_slice::<Value>(&raw).unwrap());
            let strat = meta
                .as_ref()
                .and_then(|j| j["texture"]["mipmap_strategy"].as_str());
            let s = Strategy::parse(strat).unwrap();
            assert_eq!(
                format!("{s:?}")
                    .to_ascii_uppercase()
                    .replace("STRICTCUTOUT", "STRICT_CUTOUT"),
                v[3]
            );
            let original = meta
                .as_ref()
                .and_then(|j| j["texture"]["alpha_cutoff_bias"].as_f64())
                .unwrap_or(0.) as f32;
            let bias = if control == 0 { original } else { 0. };
            assert_eq!(bias, v[4].parse::<f32>().unwrap());
            assert!(img.rgba.chunks_exact(4).any(|p| p[3] == 0));
            assert!(img.rgba.chunks_exact(4).all(|p| p[3] == 0 || p[3] == 255));
            current = Some((
                id.to_owned(),
                control,
                source_mips(&img.rgba, img.width, img.height, 4, s, bias),
            ));
            cases += 1;
        } else {
            assert_eq!(v[0], "L");
            let (id, control, ms) = current.as_ref().unwrap();
            assert_eq!(v[1], id);
            assert_eq!(*control, v[2].parse::<u8>().unwrap());
            let i = v[3].parse::<usize>().unwrap();
            assert_eq!(
                format!("{:x}", Sha256::digest(&ms[i])),
                v[6],
                "Original Java cactus source mip {l}"
            );
            assert_eq!(
                ms[i].len(),
                v[4].parse::<usize>().unwrap() * v[5].parse::<usize>().unwrap() * 4
            );
            if i == 4 {
                alpha4.insert((id.clone(), *control), ms[i][3]);
            }
            levels += 1;
        }
    }
    assert_eq!((cases, levels), (8, 40));
    assert_eq!(alpha4[&("cactus_side".into(), 0)], 232);
    assert_eq!(alpha4[&("cactus_side".into(), 1)], 160);
    assert_eq!(alpha4[&("cactus_top".into(), 0)], 232);
    assert_eq!(alpha4[&("cactus_top".into(), 1)], 150);
    println!(
        "source_cactus_biased_mips_original4_control2_levels40_exact_side_top232_zero_bias160_150=true"
    );
}

#[test]
fn source_cracking_ice_world_geometry_when_supplied() {
    use sha2::{Digest, Sha256};
    let Ok(dir) = std::env::var("XYO_CRACKING_ICE_MODEL_DIR") else {
        return;
    };
    let raw =
        std::fs::read(std::path::Path::new(&dir).join("source-cracking-ice-model.tsv")).unwrap();
    assert_eq!(
        format!("{:X}", Sha256::digest(&raw)),
        "F252A7BA1C9858A8770E92996BB4585049C64205113745F299FB9ADA007D256F"
    );
    let mut r = Reference::open(
        &std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),
        None,
        &[],
    )
    .unwrap();
    #[derive(Default)]
    struct Q {
        texture: String,
        verts: Vec<[f32; 5]>,
    }
    let mut groups =
        std::collections::BTreeMap::<String, std::collections::BTreeMap<usize, Q>>::new();
    let mut total = 0;
    for l in std::str::from_utf8(&raw).unwrap().lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        assert_eq!(v[2], "0");
        let group = groups.entry(v[1].to_owned()).or_default();
        match v[0] {
            "Q" => {
                assert_eq!(v[7], "-1");
                assert_eq!(v[9], "0");
                let id = v[6].strip_prefix("minecraft:").unwrap_or(v[6]);
                group.entry(v[3].parse().unwrap()).or_default().texture =
                    format!("assets/minecraft/textures/{id}.png");
            }
            "V" => {
                let n = v[3].parse().unwrap();
                let a = std::array::from_fn(|i| v[5 + i].parse::<f32>().unwrap());
                group.entry(n).or_default().verts.push(a);
                total += 1;
            }
            "M" => assert_eq!(group.len(), v[3].parse::<usize>().unwrap()),
            _ => panic!("{l}"),
        }
    }
    let mut route_quads = 0usize;
    let mut max = 0f32;
    for b in crate::cracking_ice::FROSTED..=crate::cracking_ice::END {
        let k = crate::cracking_ice::kind(b).unwrap();
        let name = format!(
            "{}_{}",
            if k == crate::cracking_ice::FROSTED {
                "frosted_ice"
            } else {
                "brittle_ice"
            },
            crate::cracking_ice::age(b).unwrap()
        );
        let expected = &groups[&name];
        let mut tiles = Vec::new();
        let routed = source_cube(&mut r, b, &mut tiles, [255; 3])
            .expect("Actual source cracking ice atlas path");
        assert_eq!(routed.len(), 1);
        assert_eq!(routed[0].0, 1);
        let mesh = &routed[0].1;
        assert_eq!(mesh.len(), 6);
        assert_eq!(mesh.iter().filter(|q| q.cull_face.is_some()).count(), 6);
        let mut used = std::collections::BTreeSet::new();
        for (j, source) in expected {
            let mut matched = None;
            assert_eq!(source.verts.len(), 4);
            for (i, q) in mesh.iter().enumerate() {
                if used.contains(&i)
                    || tiles[q.tile].len() != 1
                    || tiles[q.tile][0].path != source.texture
                {
                    continue;
                }
                assert_eq!(tiles[q.tile][0].tint, [255; 3]);
                assert!(q.tint_index.is_none());
                assert!(q.cull_face.is_some());
                let verts: Vec<[f32; 5]> = (0..4)
                    .map(|k| {
                        [
                            q.pos[k][0],
                            q.pos[k][1],
                            q.pos[k][2],
                            q.uv[k][0],
                            q.uv[k][1],
                        ]
                    })
                    .collect();
                for reverse in [false, true] {
                    for offset in 0..4 {
                        let mut d = 0f32;
                        for k in 0..4 {
                            let n = if reverse {
                                (offset + 4 - k) % 4
                            } else {
                                (offset + k) % 4
                            };
                            for c in 0..5 {
                                d = d.max((source.verts[k][c] - verts[n][c]).abs());
                            }
                        }
                        if d < 0.000002 {
                            matched = Some((i, d));
                            break;
                        }
                    }
                    if matched.is_some() {
                        break;
                    }
                }
                if matched.is_some() {
                    break;
                }
            }
            let (i, d) = matched
                .unwrap_or_else(|| panic!("Actual source cracking ice atlas state {b} quad {j}"));
            assert!(used.insert(i));
            route_quads += 1;
            max = max.max(d);
        }
    }
    assert_eq!((groups.len(), total, route_quads), (8, 192, 48));
    println!(
        "source_cracking_ice_production_atlas8_states48_quads_actual_source_FaceBakery_exact_max={max}"
    );
}

#[test]
fn source_cracking_ice_mips_when_supplied() {
    use crate::leaf_mipmap::{Strategy, source_mips};
    use sha2::{Digest, Sha256};
    let Ok(path) = std::env::var("XYO_CRACKING_ICE_MIP_FILE") else {
        return;
    };
    let raw = std::fs::read(path).unwrap();
    assert_eq!(
        format!("{:X}", Sha256::digest(&raw)),
        "9D5556A39A2F8758DD6B34EA31F833F44BF963A4A3FC65E05F01D1A3137D70B5"
    );
    let mut r = Reference::open(
        &std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),
        None,
        &[],
    )
    .unwrap();
    let (mut cases, mut levels) = (0usize, 0usize);
    let mut current = None;
    let mut alpha4 = std::collections::BTreeMap::new();
    for l in std::str::from_utf8(&raw).unwrap().lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        if v[0] == "C" {
            let id = v[1];
            let control = v[2].parse::<u8>().unwrap();
            let path = format!("assets/minecraft/textures/block/{id}.png");
            let img = png(r.read(&path).unwrap()).unwrap();
            assert_eq!(format!("{:x}", Sha256::digest(&img.rgba)), v[6]);
            let meta = r
                .read(&format!("{path}.mcmeta"))
                .ok()
                .map(|raw| serde_json::from_slice::<Value>(&raw).unwrap());
            let strat = meta
                .as_ref()
                .and_then(|j| j["texture"]["mipmap_strategy"].as_str());
            let s = Strategy::parse(strat).unwrap();
            assert_eq!(
                format!("{s:?}")
                    .to_ascii_uppercase()
                    .replace("STRICTCUTOUT", "STRICT_CUTOUT"),
                v[3]
            );
            let original = meta
                .as_ref()
                .and_then(|j| j["texture"]["alpha_cutoff_bias"].as_f64())
                .unwrap_or(0.) as f32;
            let bias = if control == 0 { original } else { 0. };
            assert_eq!(bias, v[4].parse::<f32>().unwrap());
            assert!(meta.is_none());
            assert_eq!(s.resolved(&img.rgba), Strategy::Mean);
            assert_eq!(
                v[5],
                "Transparency[hasTransparent=false, hasTranslucent=true]"
            );
            assert!(img.rgba.chunks_exact(4).all(|p| p[3] > 0));
            assert!(img.rgba.chunks_exact(4).any(|p| p[3] < 255));
            current = Some((
                id.to_owned(),
                control,
                source_mips(&img.rgba, img.width, img.height, 4, s, bias),
            ));
            cases += 1;
        } else {
            assert_eq!(v[0], "L");
            let (id, control, ms) = current.as_ref().unwrap();
            assert_eq!(v[1], id);
            assert_eq!(*control, v[2].parse::<u8>().unwrap());
            let i = v[3].parse::<usize>().unwrap();
            assert_eq!(
                format!("{:x}", Sha256::digest(&ms[i])),
                v[6],
                "Original Java cracking ice source mip {l}"
            );
            assert_eq!(
                ms[i].len(),
                v[4].parse::<usize>().unwrap() * v[5].parse::<usize>().unwrap() * 4
            );
            if i == 4 {
                alpha4.insert((id.clone(), *control), ms[i][3]);
            }
            levels += 1;
        }
    }
    assert_eq!((cases, levels), (8, 40));
    assert_eq!(alpha4.len(), 8);
    println!("source_cracking_ice_mips_original8_levels40_exact_auto_mean_partial_alpha=true");
}

#[test]
fn source_dry_vegetation_model_geometry_when_supplied() {
    let Ok(dir) = std::env::var("XYO_DRY_VEGETATION_MODEL_REFERENCE") else {
        return;
    };
    let mut r = Reference::open(
        &std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),
        None,
        &[],
    )
    .unwrap();
    #[derive(Default)]
    struct Q {
        texture: String,
        verts: Vec<[f32; 5]>,
    }
    let mut groups =
        std::collections::BTreeMap::<(String, u16), std::collections::BTreeMap<usize, Q>>::new();
    let mut total = 0;
    for l in
        std::fs::read_to_string(std::path::Path::new(&dir).join("source-dry-vegetation-model.tsv"))
            .unwrap()
            .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        let group = groups
            .entry((v[1].to_owned(), v[2].parse().unwrap()))
            .or_default();
        match v[0] {
            "Q" => {
                let id = v[6].strip_prefix("minecraft:").unwrap_or(v[6]);
                assert_eq!(v[7], "-1");
                assert_eq!(v[8], "up");
                assert_eq!(v[9], "0");
                group.entry(v[3].parse().unwrap()).or_default().texture =
                    format!("assets/minecraft/textures/{id}.png");
            }
            "V" => {
                let n = v[3].parse().unwrap();
                let a = std::array::from_fn(|i| v[5 + i].parse::<f32>().unwrap());
                group.entry(n).or_default().verts.push(a);
                total += 1;
            }
            "M" => assert_eq!(group.len(), v[3].parse::<usize>().unwrap()),
            _ => panic!("{l}"),
        }
    }
    let mut count = 0;
    let mut max = 0f32;
    for ((model, angle), expected) in &groups {
        let mut tiles = Vec::new();
        assert_eq!(*angle, 0);
        let state = match model.as_str() {
            "dead_bush" => crate::dry_vegetation::DEAD,
            "short_dry_grass" => crate::dry_vegetation::SHORT,
            "tall_dry_grass" => crate::dry_vegetation::TALL,
            _ => panic!("Unexpected source dry model {model}"),
        };
        let routed = source_cube(&mut r, state, &mut tiles, [255; 3])
            .expect("Actual source dry vegetation atlas route");
        assert_eq!(routed.len(), 1);
        assert_eq!(routed[0].0, 1);
        let mesh = &routed[0].1;
        assert_eq!(mesh.len(), expected.len(), "{model} {angle}");
        let mut used = std::collections::BTreeSet::new();
        for (j, source) in expected {
            assert_eq!(source.verts.len(), 4);
            let mut matched = None;
            let mut best = f32::INFINITY;
            let mut bestidx = 0;
            for (i, q) in mesh.iter().enumerate() {
                if used.contains(&i)
                    || tiles[q.tile].len() != 1
                    || tiles[q.tile][0].path != source.texture
                {
                    continue;
                }
                assert_eq!(tiles[q.tile][0].tint, [255; 3]);
                assert_eq!(q.tint_index, None);
                assert!(q.cull_face.is_none());
                assert!(!q.ambient_occlusion);
                let v: Vec<[f32; 5]> = (0..4)
                    .map(|i| {
                        [
                            q.pos[i][0],
                            q.pos[i][1],
                            q.pos[i][2],
                            q.uv[i][0],
                            q.uv[i][1],
                        ]
                    })
                    .collect();
                for reverse in [false, true] {
                    for offset in 0..4 {
                        let mut d = 0f32;
                        for k in 0..4 {
                            let b = if reverse {
                                (offset + 4 - k) % 4
                            } else {
                                (offset + k) % 4
                            };
                            for n in 0..5 {
                                d = d.max((source.verts[k][n] - v[b][n]).abs());
                            }
                        }
                        if d < best {
                            best = d;
                            bestidx = i;
                        }
                        if d < 0.000002 {
                            matched = Some((i, d));
                            break;
                        }
                    }
                    if matched.is_some() {
                        break;
                    }
                }
                if matched.is_some() {
                    break;
                }
            }
            let Some((i, d)) = matched else {
                panic!(
                    "source geometry mismatch {model} angle={angle} quad={j} tex={} closest={bestidx} max_error={best} expected={:?} native pos={:?} uv={:?}",
                    source.texture, source.verts, mesh[bestidx].pos, mesh[bestidx].uv
                )
            };
            used.insert(i);
            max = max.max(d);
            count += 1;
        }
    }
    assert_eq!((groups.len(), count, total), (3, 12, 48));
    // Exercise the whole startup atlas (not only an isolated bake) so a valid
    // four-cross model cannot accidentally be routed through the cube validator.
    let atlas = build_atlas(&mut r, false).expect("Actual complete source atlas startup");
    // Three authored cocoa textures, raw and tinted Jungle leaf, sapling,
    // and four side/end sources for normal/stripped logs add ten layers.
    assert_eq!((atlas.width, atlas.height), ((221+10) * 16, 16));
    for (i, b) in crate::dry_vegetation::BLOCKS.into_iter().enumerate() {
        let key = crate::world::generic_cube_key(b).unwrap();
        let model = key.strip_prefix("cube/").unwrap();
        let mesh = &atlas.models[&key];
        assert_eq!(mesh.len(), 4);
        assert!(mesh.iter().all(|q| q.tile == 228 + i
            && q.cull_face.is_none()
            && q.tint_index.is_none()
            && !q.ambient_occlusion));
        let image = png(r
            .read(&format!("assets/minecraft/textures/block/{model}.png"))
            .unwrap())
        .unwrap();
        assert_eq!((image.width, image.height), (16, 16));
        assert!(atlas.leaf_mip_tiles[228 + i]);
        let mut opaque = 0;
        for y in 0..16 {
            for x in 0..16 {
                let s = (y * 16 + x) * 4;
                let a = (y * atlas.width as usize + (228 + i) * 16 + x) * 4;
                assert_eq!(atlas.image[a + 3], image.rgba[s + 3]);
                assert!(matches!(image.rgba[s + 3], 0 | 255));
                if image.rgba[s + 3] == 255 {
                    assert_eq!(&atlas.image[a..a + 4], &image.rgba[s..s + 4]);
                    opaque += 1;
                }
            }
        }
        assert_eq!(opaque, [78, 48, 107][i]);
    }
    // Original Acacia adds five distinct terrain layer keys: authored sapling,
    // log side/end, raw untinted leaf and the existing inventory-style tinted leaf.
    let tile_matches = |tile: usize, image: &Image, tint: [u8; 3]| -> bool {
        if (image.width, image.height) != (16, 16) {
            return false;
        }
        (0..16).all(|y| {
            (0..16).all(|x| {
                let s = (y * 16 + x) * 4;
                let a = (y * atlas.width as usize + tile * 16 + x) * 4;
                let src = &image.rgba[s..s + 4];
                let dst = &atlas.image[a..a + 4];
                dst[3] == src[3]
                    && (src[3] == 0
                        || (0..3).all(|k| {
                            dst[k] == ((src[k] as f32 * tint[k] as f32 / 255.0).round() as u8)
                        }))
            })
        })
    };
    use crate::acacia_tree as ac;
    let sap = &atlas.models["acacia_sapling"];
    assert_eq!(sap.len(), 4);
    let st = sap[0].tile;
    assert!(sap.iter().all(|q| q.tile == st
        && q.cull_face.is_none()
        && q.tint_index.is_none()
        && !q.ambient_occlusion));
    let sprite = png(r
        .read("assets/minecraft/textures/block/acacia_sapling.png")
        .unwrap())
    .unwrap();
    assert!(tile_matches(st, &sprite, [255; 3]) && atlas.leaf_mip_tiles[st]);
    let log_side = png(r
        .read("assets/minecraft/textures/block/acacia_log.png")
        .unwrap())
    .unwrap();
    let log_top = png(r
        .read("assets/minecraft/textures/block/acacia_log_top.png")
        .unwrap())
    .unwrap();
    let mut log_tiles = std::collections::BTreeSet::new();
    for b in ac::LOG_X..=ac::LOG_Z {
        let key = crate::world::generic_cube_key(b).unwrap();
        let mesh = &atlas.models[&key];
        assert_eq!(mesh.len(), 6);
        for q in mesh {
            assert!(q.cull_face.is_some() && q.tint_index.is_none());
            assert!(
                tile_matches(q.tile, &log_side, [255; 3])
                    || tile_matches(q.tile, &log_top, [255; 3])
            );
            log_tiles.insert(q.tile);
        }
    }
    assert_eq!(log_tiles.len(), 2);
    assert!(
        log_tiles
            .iter()
            .any(|&t| tile_matches(t, &log_side, [255; 3]))
            && log_tiles
                .iter()
                .any(|&t| tile_matches(t, &log_top, [255; 3]))
    );
    let leaf = png(r
        .read("assets/minecraft/textures/block/acacia_leaves.png")
        .unwrap())
    .unwrap();
    let lt = atlas.models[&format!("leaf/{}", ac::LEAF_END)][0].tile;
    for b in ac::LEAF_START..=ac::LEAF_END {
        let m = &atlas.models[&format!("leaf/{b}")];
        assert_eq!(m.len(), 6);
        assert!(
            m.iter()
                .all(|q| q.tile == lt && q.tint_index == Some(0) && q.cull_face.is_some())
        );
    }
    assert!(tile_matches(lt, &leaf, [255; 3]) && atlas.leaf_mip_tiles[lt]);
    let tinted = &atlas.models["cube/acacia_leaves"];
    assert_eq!(tinted.len(), 6);
    let tt = tinted[0].tile;
    assert!(
        tinted
            .iter()
            .all(|q| q.tile == tt && q.tint_index == Some(0))
    );
    assert!(tile_matches(tt, &leaf, [72, 181, 24]));
    let all = log_tiles
        .into_iter()
        .chain([st, lt, tt])
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(all.len(), 5);
    use crate::jungle_tree as j;
    let sap=&atlas.models["jungle_sapling"];
    let st=sap[0].tile;
    let sprite=png(r.read("assets/minecraft/textures/block/jungle_sapling.png").unwrap()).unwrap();
    assert_eq!(sap.len(),4);
    assert!(sap.iter().all(|q|q.tile==st&&q.cull_face.is_none()&&q.tint_index.is_none()&&!q.ambient_occlusion));
    assert!(tile_matches(st,&sprite,[255;3])&&atlas.leaf_mip_tiles[st]);
    let sources=["jungle_log","jungle_log_top","stripped_jungle_log","stripped_jungle_log_top"].map(|name|png(r.read(&format!("assets/minecraft/textures/block/{name}.png")).unwrap()).unwrap());
    let mut jt=std::collections::BTreeSet::new();
    for b in j::log_ids(){
        let mesh=&atlas.models[&crate::world::generic_cube_key(b).unwrap()];
        assert_eq!(mesh.len(),6);
        for q in mesh {assert!(q.cull_face.is_some()&&q.tint_index.is_none());assert!(sources.iter().any(|im|tile_matches(q.tile,im,[255;3])));jt.insert(q.tile);}
    }
    assert_eq!(jt.len(),4);
    assert!(sources.iter().all(|im|jt.iter().any(|&t|tile_matches(t,im,[255;3]))));
    let leaf=png(r.read("assets/minecraft/textures/block/jungle_leaves.png").unwrap()).unwrap();
    let lt=atlas.models[&format!("leaf/{}",j::LEAF_END)][0].tile;
    for b in j::LEAF_START..=j::LEAF_END{
        let m=&atlas.models[&format!("leaf/{b}")];assert_eq!(m.len(),6);
        assert!(m.iter().all(|q|q.tile==lt&&q.tint_index==Some(0)&&q.cull_face.is_some()));
    }
    assert!(tile_matches(lt,&leaf,[255;3])&&atlas.leaf_mip_tiles[lt]);
    let tt=atlas.models["cube/jungle_leaves"][0].tile;
    assert!(tile_matches(tt,&leaf,[72,181,24]));
    let mut ct=std::collections::BTreeSet::new();
    for b in crate::cocoa::START..=crate::cocoa::END{
        let c=crate::cocoa::Cocoa::decode(b).unwrap();
        let mesh=&atlas.models[&crate::world::generic_cube_key(b).unwrap()];
        let im=png(r.read(&format!("assets/minecraft/textures/block/cocoa_stage{}.png",c.age)).unwrap()).unwrap();
        assert_eq!(mesh.len(),8);
        let t=mesh[0].tile;
        assert!(mesh.iter().all(|q|q.tile==t&&q.tint_index.is_none()&&q.cull_face.is_none()&&!q.ambient_occlusion));
        assert!(tile_matches(t,&im,[255;3])&&atlas.leaf_mip_tiles[t]);ct.insert(t);
    }
    assert_eq!(ct.len(),3);
    let new_layers=jt.into_iter().chain(ct).chain([st,lt,tt]).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(new_layers.len(),10);
    println!("source_jungle_cocoa_production_atlas10_new_layer_keys28_leaf_states12_log_wood_states12_cocoa_states96_quads_source_alpha_and_opaque_rgb_exact=true");

    println!(
        "source_acacia_production_atlas5_new_layer_keys28_leaf_states3_logs1_sapling_source_alpha_opaque_rgb_exact=true"
    );
    println!(
        "source_dry_vegetation_production_atlas3_states12_quads_actual_complete_atlas231_tiles_source_alpha_and_opaque_rgb_exact=true"
    );
    println!(
        "source_dry_vegetation_actual_FaceBakery={} model variants exact paired positions+textureUV={} vertex_count={} max_error={max}",
        groups.len(),
        count,
        total
    );
}
