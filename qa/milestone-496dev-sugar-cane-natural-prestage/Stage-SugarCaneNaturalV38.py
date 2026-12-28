from pathlib import Path
import hashlib,json,re,shutil
qa=Path(r"D:\dev\26.4.1 Rust\qa")
q=qa/"milestone-496dev-sugar-cane-natural-prestage"
prev=qa/"milestone-495dev-sugar-cane-runtime-prestage"/"native-run"
original=qa/"milestone-244dev-sugar-cane-migration-reference"/"native-run"/"src"
dest=q/"native-run"
assert not dest.exists()
shutil.copytree(prev,dest)
def lineage(p):
 return {str(f.relative_to(p)).replace("/","\\"):hashlib.sha256(f.read_bytes()).hexdigest().upper() for f in sorted(p.rglob("*")) if f.is_file()}
(q/"prior-sugar-runtime-lineage.json").write_text(json.dumps(lineage(prev),indent=2))
p=dest/"src"
def edit(file, replacements):
 path=p/file
 s=path.read_text(encoding="utf-8-sig")
 for old,new in replacements:
  assert s.count(old)==1,(file,old[:100],s.count(old))
  s=s.replace(old,new)
 path.write_text(s,encoding="utf-8")
shutil.copyfile(original/"sugar_cane_feature.rs",p/"sugar_cane_feature.rs")
# Old original q230->q244 GrassGen only changes the validated stage9 palette bits.
old230=qa/"milestone-230dev-lush-clay-worldgen-reference"/"native-run"/"src"/"grass_gen.rs"
assert (p/"grass_gen.rs").read_text()==old230.read_text()
shutil.copyfile(original/"grass_gen.rs",p/"grass_gen.rs")
src=(original/"worldgen.rs").read_text()
enable=src[src.index("pub fn enable_sugar_cane("):src.index(" pub fn enable_v38(")]
assert "verify_placed" in enable and "Spec::load" in enable
oldlatest="pub fn enable_latest(self)->Result<Self>{self.enable_v37()} pub const LATEST_GENERATOR: &'static str = \"overworld_source_lush_clay_v37\";"
newlatest=enable+" pub fn enable_v38(self)->Result<Self>{self.enable_through_version(38)} pub fn enable_latest(self)->Result<Self>{self.enable_v38()} pub const LATEST_GENERATOR: &'static str = \"overworld_source_sugar_cane_v38\";"
cane_stage=src[src.index("            if let (Some(spec),Some(g),Some(profile))=(&self.sugar_cane_gen"):src.index("\n",src.index("            }",src.index("            if let (Some(spec),Some(g),Some(profile))=(&self.sugar_cane_gen")))+1]
# Independently extract exact complete old feature stage by its known closure body.
end=src.index("\n            if self.moss_gen.is_some()",src.index("            if let (Some(spec),Some(g),Some(profile))=(&self.sugar_cane_gen"))
cane_stage=src[src.index("            if let (Some(spec),Some(g),Some(profile))=(&self.sugar_cane_gen"):end]
assert "writes.extend(cells)" in cane_stage and "PLACED_INDEX" in cane_stage
edit("worldgen.rs",[
("moss_gen: Option<std::sync::Arc<crate::moss_feature::MossGen>>,","moss_gen: Option<std::sync::Arc<crate::moss_feature::MossGen>>,\n    sugar_cane_gen:Option<std::sync::Arc<crate::sugar_cane::Spec>>,"),
("moss_gen: None,","moss_gen: None,\n            sugar_cane_gen:None,"),
("source_grass_chunks: std::collections::HashMap<(i32, i32), u32>,","source_grass_chunks: std::collections::HashMap<(i32, i32), u64>,"),
("assert!((9..=37).contains(&version));","assert!((9..=38).contains(&version));"),
("let stages:[fn(Self)->Result<Self>;36]=","let stages:[fn(Self)->Result<Self>;37]="),
("Self::enable_rooted_azalea,Self::enable_lush_clay\n","Self::enable_rooted_azalea,Self::enable_lush_clay,Self::enable_sugar_cane\n"),
(oldlatest,newlatest),
('if self.moss_gen.as_ref().is_some_and(|g|g.clay_enabled()){Self::LATEST_GENERATOR}', 'if self.sugar_cane_gen.is_some(){Self::LATEST_GENERATOR}else if self.moss_gen.as_ref().is_some_and(|g|g.clay_enabled()){"overworld_source_lush_clay_v37"}'),
("let mut grass_in_palette = 0u32;","let mut grass_in_palette = 0u64;"),
("let mut grass_mask = 0u32;","let mut grass_mask = 0u64;"),
("& if self.moss_gen.as_ref().is_some_and(|m|m.clay_enabled()){u32::MAX}","& if self.sugar_cane_gen.is_some(){(1u64<<36)-1}else if self.moss_gen.as_ref().is_some_and(|m|m.clay_enabled()){u32::MAX as u64}"),
("            if self.moss_gen.is_some() {\n                self.moss_region_trace.insert(k, moss_region.next_long());",cane_stage+"\n            if self.moss_gen.is_some() {\n                self.moss_region_trace.insert(k, moss_region.next_long());"),
("||self.moss_gen.as_ref().is_some_and(|m|m.clay_enabled())&&crate::dripleaf_runtime::is(*b)","||self.moss_gen.as_ref().is_some_and(|m|m.clay_enabled())&&crate::dripleaf_runtime::is(*b)||self.sugar_cane_gen.is_some()&&crate::sugar_cane::is(*b)")
])
path=p/"worldgen.rs";s=path.read_text();s,n=re.subn(r"(grass_mask\s*&\s*\(1)u32",r"\g<1>u64",s);assert n==14,n
# Retain current combined v37/v36 tests; new original v38 source test only.
start=src.index("#[test]fn source_sugar_cane_worldgen_combined_when_supplied")
s+="\n"+src[start:]
path.write_text(s)
path=p/"world.rs";s=path.read_text()
s,n=re.subn(r'(\|\s*"overworld_source_lush_clay_v37")',r'\1|"overworld_source_sugar_cane_v38"',s);assert n>=25,n
old='.and_then(|t|if g=="overworld_source_lush_clay_v37"{t.enable_lush_clay()}else{Ok(t)})'
new='.and_then(|t|if matches!(g,"overworld_source_lush_clay_v37"|"overworld_source_sugar_cane_v38"){t.enable_lush_clay()}else{Ok(t)})\n                    .and_then(|t|if g=="overworld_source_sugar_cane_v38"{t.enable_sugar_cane()}else{Ok(t)})'
assert s.count(old)==1
s=s.replace(old,new)
src=(original/"world.rs").read_text();start=src.index("#[test]fn source_sugar_cane_v38_migration_when_supplied")
s+="\n"+src[start:]
path.write_text(s)
edit("main.rs",[("mod sugar_cane;","mod sugar_cane;\nmod sugar_cane_feature;")])
(q/"staged-sugar-natural-v38-source-lineage.json").write_text(json.dumps(lineage(dest),indent=2))
print("STAGED_SOURCE_V38 exact original feature and old v37 preserved; source verification pending")

