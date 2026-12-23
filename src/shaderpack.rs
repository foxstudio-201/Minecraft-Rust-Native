//! Local shaderpack discovery and bounded source include expansion. No GLSL execution.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, String>;
const MAX_ENTRY: u64 = 16 * 1024 * 1024;
const MAX_EXPANDED: usize = 24 * 1024 * 1024;
const MAX_FILES: usize = 50_000;
fn safe(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('/')
        && !s.contains(['\\', ':', '\0'])
        && s.split('/').all(|x| !x.is_empty() && x != "." && x != "..")
}
fn resolve(from: &str, name: &str) -> Result<String> {
    if name.contains(['\\', ':', '\0']) || name.is_empty() {
        return Err("Unsafe shader include path".into());
    }
    let mut stack = if name.starts_with('/') {
        Vec::new()
    } else {
        from.rsplit_once('/')
            .map(|(p, _)| p.split('/').collect())
            .unwrap_or_else(Vec::new)
    };
    for part in name.trim_start_matches('/').split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if stack.pop().is_none() {
                    return Err("Shader include escapes root".into());
                }
            }
            x => stack.push(x),
        }
    }
    let s = stack.join("/");
    if safe(&s) {
        Ok(s)
    } else {
        Err("Unsafe resolved include".into())
    }
}
enum Source {
    Zip(zip::ZipArchive<fs::File>),
    Folder(PathBuf),
}
struct Pack {
    source: Source,
    entries: BTreeSet<String>,
    prefix: String,
}
impl Pack {
    fn open(path: &Path) -> Result<Self> {
        if path.is_dir() {
            let root = path.canonicalize().map_err(|e| e.to_string())?;
            let shader = root
                .join("shaders")
                .canonicalize()
                .map_err(|e| e.to_string())?;
            if !shader.starts_with(&root) {
                return Err("Shader directory escapes pack".into());
            }
            let mut entries = BTreeSet::new();
            let mut pending = vec![shader.clone()];
            while let Some(dir) = pending.pop() {
                for e in fs::read_dir(dir).map_err(|e| e.to_string())? {
                    let e = e.map_err(|e| e.to_string())?;
                    let t = e.file_type().map_err(|e| e.to_string())?;
                    if t.is_symlink() {
                        continue;
                    }
                    let file = e.path().canonicalize().map_err(|e| e.to_string())?;
                    if !file.starts_with(&shader) {
                        return Err("Shader folder entry escapes root".into());
                    }
                    if t.is_dir() {
                        pending.push(file);
                    } else if t.is_file() {
                        let rel = file
                            .strip_prefix(&shader)
                            .map_err(|e| e.to_string())?
                            .to_string_lossy()
                            .replace('\\', "/");
                        if safe(&rel) {
                            entries.insert(rel);
                        }
                    }
                    if entries.len() + pending.len() > MAX_FILES {
                        return Err("Shader pack too many entries".into());
                    }
                }
            }
            return Ok(Self {
                source: Source::Folder(shader),
                entries,
                prefix: String::new(),
            });
        }
        let file = fs::File::open(path).map_err(|e| e.to_string())?;
        let mut z = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
        if z.len() > MAX_FILES {
            return Err("Shader pack too many ZIP entries".into());
        }
        let mut all = BTreeSet::new();
        for i in 0..z.len() {
            let f = z.by_index(i).map_err(|e| e.to_string())?;
            if !f.is_dir() && safe(f.name()) {
                if !all.insert(f.name().to_string()) {
                    return Err("Duplicate shader ZIP path".into());
                }
            }
        }
        let prefix = if all.iter().any(|s| s.starts_with("shaders/")) {
            "shaders/".to_string()
        } else {
            let roots = all
                .iter()
                .filter_map(|s| {
                    s.split_once("/shaders/")
                        .map(|(p, _)| format!("{p}/shaders/"))
                })
                .collect::<BTreeSet<_>>();
            if roots.len() != 1 {
                return Err("Missing or ambiguous shader root".into());
            }
            roots.into_iter().next().unwrap()
        };
        let entries = all
            .iter()
            .filter_map(|s| s.strip_prefix(&prefix))
            .filter(|s| safe(s))
            .map(str::to_owned)
            .collect::<BTreeSet<_>>();
        if entries.is_empty() {
            return Err("Empty shader pack".into());
        }
        Ok(Self {
            source: Source::Zip(z),
            entries,
            prefix,
        })
    }
    fn read(&mut self, key: &str, cap: u64) -> Result<Vec<u8>> {
        if !safe(key) || !self.entries.contains(key) {
            return Err(format!("Missing or unsafe shader resource {key}"));
        }
        let mut bytes = Vec::new();
        match &mut self.source {
            Source::Zip(z) => {
                let f = z
                    .by_name(&format!("{}{key}", self.prefix))
                    .map_err(|e| e.to_string())?;
                if f.size() > cap {
                    return Err("Shader ZIP resource too large".into());
                }
                f.take(cap + 1)
                    .read_to_end(&mut bytes)
                    .map_err(|e| e.to_string())?;
            }
            Source::Folder(root) => {
                let path = root.join(key).canonicalize().map_err(|e| e.to_string())?;
                if !path.starts_with(root) {
                    return Err("Shader resource escapes pack".into());
                }
                fs::File::open(path)
                    .map_err(|e| e.to_string())?
                    .take(cap + 1)
                    .read_to_end(&mut bytes)
                    .map_err(|e| e.to_string())?;
            }
        };
        if bytes.len() as u64 > cap {
            return Err("Shader resource too large".into());
        }
        Ok(bytes)
    }
    fn text(&mut self, key: &str) -> Result<String> {
        let bytes = self.read(key, MAX_ENTRY)?;
        let s = String::from_utf8(bytes).map_err(|_| format!("Non UTF-8 shader {key}"))?;
        Ok(s.replace("\r\n", "\n").replace('\r', "\n"))
    }
    fn stages(&self) -> Vec<String> {
        self.entries
            .iter()
            .filter(|p| {
                ["vsh", "fsh", "gsh", "csh", "tcs", "tes"]
                    .iter()
                    .any(|e| p.ends_with(&format!(".{e}")))
            })
            .cloned()
            .collect()
    }
    fn expand(&mut self, key: &str) -> Result<String> {
        let mut output = String::new();
        let mut stack = BTreeSet::new();
        let mut sources = BTreeMap::new();
        self.expand_into(key, &mut output, &mut stack, &mut sources, 0)?;
        if output.is_empty() {
            output.push('\n');
        }
        Ok(output)
    }
    fn expand_into(
        &mut self,
        key: &str,
        out: &mut String,
        stack: &mut BTreeSet<String>,
        cache: &mut BTreeMap<String, String>,
        depth: usize,
    ) -> Result<()> {
        if depth > 64 || !stack.insert(key.to_owned()) {
            return Err(format!("Shader include loop/depth {key}"));
        }
        let source = if let Some(s) = cache.get(key) {
            s.clone()
        } else {
            let s = self.text(key)?;
            cache.insert(key.to_owned(), s.clone());
            s
        };
        for line in source.lines() {
            let trimmed = line.trim_matches(|c: char| c <= ' ');
            if let Some(name) = trimmed.strip_prefix("#include") {
                let name = name.trim_matches(|c: char| c <= ' ');
                let name = name.strip_prefix('"').unwrap_or(name);
                let name = name.strip_suffix('"').unwrap_or(name);
                let path = resolve(key, name)?;
                self.expand_into(&path, out, stack, cache, depth + 1)?;
            } else {
                out.push_str(line);
                out.push('\n');
            }
            if out.len() > MAX_EXPANDED {
                return Err(format!("Expanded shader too large {key}"));
            }
        }
        stack.remove(key);
        Ok(())
    }
}

/// Resolve an actual final shader pair from the selected pack, never modify original files.
pub fn final_sources(
    path: &Path,
    dimension: &str,
    enable_option: Option<&str>,
) -> Result<(String, String)> {
    let mut p = Pack::open(path)?;
    let stage = |p: &Pack, file: &str| {
        let scoped = format!("{dimension}/{file}");
        if !dimension.is_empty() && p.entries.contains(&scoped) {
            scoped
        } else {
            file.to_owned()
        }
    };
    let vs = stage(&p, "final.vsh");
    let fs = stage(&p, "final.fsh");
    let vertex = p.expand(&vs)?;
    let mut fragment = p.expand(&fs)?;
    if let Some(option) = enable_option {
        // An opt-in existing boolean option must be declared exactly once as a commented define.
        // This mirrors a shaderpack option toggle in memory; no source file is patched.
        if !option
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err("Bad option name".into());
        }
        let mut changed = 0;
        let mut source = String::new();
        for l in fragment.lines() {
            let t = l.trim_start();
            let declared = t
                .strip_prefix("//")
                .map(str::trim_start)
                .and_then(|t| t.strip_prefix("#define"))
                .map(str::trim_start);
            if declared.and_then(|d| d.split_whitespace().next()) == Some(option) {
                let lead = l.len() - t.len();
                source.push_str(&l[..lead]);
                source.push_str(t.strip_prefix("//").unwrap().trim_start());
                changed += 1;
            } else {
                source.push_str(l);
            }
            source.push('\n');
        }
        if changed != 1 {
            return Err(format!("Unsupported option definition, matches={changed}"));
        }
        fragment = source;
    }
    Ok((vertex, fragment))
}
fn property_inventory(s: &str) -> Value {
    let mut groups = BTreeMap::<String, usize>::new();
    let mut lines = 0;
    for l in s.lines() {
        let l = l.trim();
        if l.starts_with('#') || l.starts_with('!') || l.is_empty() {
            continue;
        }
        if let Some((k, _)) = l.split_once('=') {
            let k = k.trim();
            let head = k.split('.').next().unwrap_or(k);
            *groups.entry(head.to_owned()).or_default() += 1;
            lines += 1;
        }
    }
    json!({"keyValueLines":lines,"prefixCounts":groups,"semanticsApplied":false})
}
fn inspect(path: &Path, oracle: Option<&Path>) -> Result<Value> {
    let mut p = Pack::open(path)?;
    let stages = p.stages();
    let mut expanded = 0;
    let mut failures = Vec::new();
    let mut matches = 0;
    let expected = oracle
        .map(|p| fs::read_to_string(p).map_err(|e| e.to_string()))
        .transpose()?;
    let mut refs = BTreeMap::new();
    if let Some(v) = expected.as_ref() {
        for row in v.lines() {
            let r = row.split('\t').collect::<Vec<_>>();
            if r.len() != 3 {
                return Err("Invalid shader oracle".into());
            }
            refs.insert(
                r[0].trim_start_matches('/').to_owned(),
                (
                    r[1].parse::<usize>().map_err(|e| e.to_string())?,
                    r[2].to_owned(),
                ),
            );
        }
    }
    for stage in &stages {
        match p.expand(stage) {
            Ok(s) => {
                expanded += 1;
                if let Some((lines, sha)) = refs.get(stage) {
                    let got = format!("{:x}", Sha256::digest(s.as_bytes()));
                    if s.lines().count() != *lines || got != *sha {
                        return Err(format!(
                            "Iris include oracle mismatch {stage} lines={} expected={lines} hash={got} expected={sha}",
                            s.lines().count()
                        ));
                    }
                    matches += 1;
                }
            }
            Err(e) => failures.push(json!({"stage":stage,"error":e})),
        }
    }
    if expected.is_some() && matches != refs.len() {
        return Err(format!("Iris oracle incomplete: {matches}/{}", refs.len()));
    }
    let textures = p
        .entries
        .iter()
        .filter(|s| {
            [".png", ".dds", ".raw", ".jpg", ".tga"]
                .iter()
                .any(|e| s.ends_with(e))
        })
        .count();
    let props = if p.entries.contains("shaders.properties") {
        property_inventory(&p.text("shaders.properties")?)
    } else {
        json!({})
    };
    let dims = p
        .entries
        .iter()
        .filter_map(|s| s.split_once('/').map(|(x, _)| x))
        .filter(|x| x.starts_with("world"))
        .collect::<BTreeSet<_>>();
    Ok(
        json!({"name":path.file_name().and_then(|n|n.to_str()).unwrap_or("pack"),"entries":p.entries.len(),"stages":stages.len(),"expandedStages":expanded,"irisFileNodeOracleMatches":matches,"failures":failures,"textureResources":textures,"dimensionFolders":dims,"properties":props,"gpuCompiled":false,"rendered":false}),
    )
}
// Audit-only normalization of raw control characters inside otherwise valid JSON strings.
// The original source file is never modified, and strict parsing status stays visible.
fn metadata_json(bytes: &[u8]) -> Result<(Value, bool)> {
    if let Ok(m) = serde_json::from_slice(bytes) {
        return Ok((m, true));
    }
    let mut out = Vec::with_capacity(bytes.len());
    let mut in_string = false;
    let mut escaped = false;
    for &b in bytes {
        if in_string {
            if escaped {
                out.push(b);
                escaped = false;
            } else if b == b'\\' {
                out.push(b);
                escaped = true;
            } else if b == b'"' {
                out.push(b);
                in_string = false;
            } else if b < 32 {
                out.extend_from_slice(format!("\\u{b:04x}").as_bytes());
            } else {
                out.push(b);
            }
        } else {
            out.push(b);
            if b == b'"' {
                in_string = true;
            }
        }
    }
    let m = serde_json::from_slice(&out).map_err(|e| e.to_string())?;
    Ok((m, false))
}
fn inspect_mod(path: &Path) -> Result<Value> {
    let file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    if z.len() > MAX_FILES {
        return Err("Mod JAR too many entries".into());
    }
    let names = (0..z.len())
        .filter_map(|i| z.by_index(i).ok().map(|f| f.name().to_owned()))
        .collect::<BTreeSet<_>>();
    let mut meta = json!({});
    let mut platform = "unknown";
    if names.contains("fabric.mod.json") {
        platform = "fabric";
        let f = z.by_name("fabric.mod.json").map_err(|e| e.to_string())?;
        let mut data = Vec::new();
        f.take(1024 * 1024 + 1)
            .read_to_end(&mut data)
            .map_err(|e| e.to_string())?;
        if data.len() > 1024 * 1024 {
            return Err("Mod metadata too large".into());
        }
        let (m, strict) = metadata_json(&data)?;
        meta = json!({"id":m["id"],"version":m["version"],"strictJson":strict,"entrypointGroups":m["entrypoints"].as_object().map_or(0,|o|o.len()),"mixins":m["mixins"].as_array().map_or(0,|o|o.len()),"dependencies":m["depends"].as_object().map_or(0,|o|o.len()),"minecraft":m["depends"]["minecraft"]});
    } else if names.contains("quilt.mod.json") {
        platform = "quilt";
    } else if names.contains("META-INF/neoforge.mods.toml") {
        platform = "neoforge";
    } else if names.contains("META-INF/mods.toml") {
        platform = "forge";
    }
    let count = |prefix: &str| {
        names
            .iter()
            .filter(|s| s.starts_with(prefix) && !s.ends_with('/'))
            .count()
    };
    Ok(
        json!({"archive":path.file_name().and_then(|x|x.to_str()),"loader":platform,"metadata":meta,"javaClasses":names.iter().filter(|s|s.ends_with(".class")).count(),"assetEntries":count("assets/"),"dataEntries":count("data/"),"nativeExecutable":false}),
    )
}
pub fn audit(
    shader_root: &Path,
    mod_root: Option<&Path>,
    oracle_dir: Option<&Path>,
    out: &Path,
) -> Result<String> {
    let mut packs = Vec::new();
    let mut mods = Vec::new();
    let mut paths = fs::read_dir(shader_root)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.extension()
                .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("zip"))
                || p.is_dir() && p.join("shaders").is_dir()
        })
        .collect::<Vec<_>>();
    paths.sort();
    for path in paths {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let oracle = oracle_dir.and_then(|dir| match name {
            "ComplementaryReimagined_r5.9.3.zip" => Some(dir.join("complementary.tsv")),
            "BSLClassic_v10.0.zip" => Some(dir.join("bsl.tsv")),
            "photon_v1.3b.zip" => Some(dir.join("photon.tsv")),
            _ => None,
        });
        match inspect(&path, oracle.as_deref()) {
            Ok(info) => packs.push(info),
            Err(e) => {
                if oracle.is_some() {
                    return Err(e);
                }
                packs.push(json!({"name":name,"error":e,"gpuCompiled":false}));
            }
        }
    }
    if let Some(root) = mod_root {
        let mut paths = fs::read_dir(root)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.extension()
                    .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("jar"))
            })
            .collect::<Vec<_>>();
        paths.sort();
        for p in paths {
            match inspect_mod(&p){Ok(m)=>mods.push(m),Err(e)=>mods.push(json!({"archive":p.file_name().and_then(|s|s.to_str()),"error":e,"nativeExecutable":false}))}
        }
    }
    let stages = packs
        .iter()
        .map(|p| p["stages"].as_u64().unwrap_or(0))
        .sum::<u64>();
    let expanded = packs
        .iter()
        .map(|p| p["expandedStages"].as_u64().unwrap_or(0))
        .sum::<u64>();
    let matches = packs
        .iter()
        .map(|p| p["irisFileNodeOracleMatches"].as_u64().unwrap_or(0))
        .sum::<u64>();
    let fabric = mods.iter().filter(|m| m["loader"] == "fabric").count();
    let report = json!({"packCount":packs.len(),"stageCount":stages,"expandedStages":expanded,"irisFileNodeOracleMatches":matches,"modArchives":mods.len(),"fabricArchives":fabric,"packs":packs,"mods":mods,"nativeShaderPackRendering":false,"javaModExecution":false});
    fs::write(
        out.join("local-pack-audit.json"),
        serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(format!(
        "shader_pack_count={}\nshader_stage_count={stages}\nexpanded_stages={expanded}\nactual_Iris_FileNode_oracle_matches={matches}\njava_mod_archives={}\nfabric_mod_archives={fabric}\nshader_gpu_rendering=false\njava_mod_execution=false\n",
        packs.len(),
        mods.len()
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_resolution() {
        assert_eq!(
            resolve("world0/gbuffers.vsh", "/lib/f.glsl").unwrap(),
            "lib/f.glsl"
        );
        assert_eq!(
            resolve("world0/gbuffers.vsh", "../lib/f.glsl").unwrap(),
            "lib/f.glsl"
        );
        assert!(resolve("gbuffers.vsh", "../bad.glsl").is_err());
        assert!(resolve("x", "C:/bad").is_err());
        assert!(!safe("x/../bad"));
    }
    #[test]
    fn properties_classification() {
        let v = property_inventory(
            "# comment\nprofile.HIGH=FOG SHADOWS\ntexture.gbuffers.foo=/a.png\nuniform.float.a=frameTimeCounter\n",
        );
        assert_eq!(v["prefixCounts"]["profile"], 1);
        assert_eq!(v["prefixCounts"]["texture"], 1);
        assert_eq!(v["prefixCounts"]["uniform"], 1);
    }
    #[test]
    fn zip_folder_includes_and_cycle() {
        use std::io::Write;
        let root = std::env::temp_dir().join(format!(
            "xyocraft_pack_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("folder/shaders/world0")).unwrap();
        fs::create_dir_all(root.join("folder/shaders/lib")).unwrap();
        let files = [
            (
                "world0/f.vsh",
                "#version 330\n#include \"/lib/a.glsl\"\n#include \"../lib/a.glsl\"\nvoid main(){}\n",
            ),
            ("lib/a.glsl", "float x;\n"),
            ("lib/c.glsl", "#include \"/lib/c.glsl\""),
            ("lib/escape.glsl", "#include \"../../outside\""),
        ];
        for (k, v) in files {
            fs::write(root.join("folder/shaders").join(k), v).unwrap();
        }
        let file = fs::File::create(root.join("sample.zip")).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        for (k, v) in files {
            zip.start_file(
                format!("root/shaders/{k}"),
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            zip.write_all(v.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        let mut a = Pack::open(&root.join("folder")).unwrap();
        let mut b = Pack::open(&root.join("sample.zip")).unwrap();
        let expected = "#version 330\nfloat x;\nfloat x;\nvoid main(){}\n";
        assert_eq!(a.expand("world0/f.vsh").unwrap(), expected);
        assert_eq!(b.expand("world0/f.vsh").unwrap(), expected);
        assert!(a.expand("lib/c.glsl").is_err());
        assert!(b.expand("lib/escape.glsl").is_err());
        // The temp fixture is unique and owned by this test; remove only these known files, no recursive delete.
        drop(a);
        drop(b);
        fs::remove_file(root.join("sample.zip")).unwrap();
        for (k, _) in files {
            fs::remove_file(root.join("folder/shaders").join(k)).unwrap();
        }
        fs::remove_dir(root.join("folder/shaders/world0")).unwrap();
        fs::remove_dir(root.join("folder/shaders/lib")).unwrap();
        fs::remove_dir(root.join("folder/shaders")).unwrap();
        fs::remove_dir(root.join("folder")).unwrap();
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn metadata_controls_are_labeled() {
        let (v, strict) =
            metadata_json(b"{\"description\":\"A\nB\",\"id\":\"native-test\"}").unwrap();
        assert!(!strict);
        assert_eq!(v["description"], "A\nB");
        assert!(metadata_json(b"{bad}").is_err());
    }
}
