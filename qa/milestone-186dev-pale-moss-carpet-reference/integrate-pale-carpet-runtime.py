from pathlib import Path
d=Path(r"D:\dev\26.4.1 Rust\qa\milestone-186dev-pale-moss-carpet-reference\runtime-run\src")
def edit(file,pairs):
 p=d/file;s=p.read_text(encoding="utf8")
 for a,b in pairs:
  if a not in s:raise RuntimeError(f"Missing {file}: {a}")
  s=s.replace(a,b)
 p.write_text(s,encoding="utf8",newline="\n")
edit("world.rs",[
 ("||crate::moss_veg::is_vegetation(b)}","||crate::moss_veg::is_vegetation(b)||crate::pale_carpet::decode(b).is_some()}"),
 (".chain(crate::moss_veg::BLOCKS)}",".chain(crate::moss_veg::BLOCKS).chain(crate::pale_carpet::START..=crate::pale_carpet::END)}"),
 ("pub fn generic_cube_key(b: NativeId) -> Option<String> {","pub fn generic_cube_key(b: NativeId) -> Option<String> {if b==crate::pale_carpet::START{return crate::pale_carpet::model_key(b)}"),
 ("pub fn model_key(&self, p: Pos, b: NativeId) -> Option<String> {","pub fn model_key(&self, p: Pos, b: NativeId) -> Option<String> {if let Some(k)=crate::pale_carpet::model_key(b){return Some(k)}"),
 ("pub const CATALOG: [NativeId; 161]","pub const CATALOG: [NativeId; 162]"),
 ("crate::moss_veg::FLOWERING,\n];","crate::moss_veg::FLOWERING,crate::pale_carpet::START,\n];"),
 ("item >= 200 && !crate::moss_veg::is_vegetation(item)","item >= 200 && item!=crate::pale_carpet::START && !crate::moss_veg::is_vegetation(item)"),
 ("if crate::moss_veg::lost_support(self,v,id,p)","if let Some(next)=crate::pale_carpet::neighbor(self,v,id){if self.set(v,next)&&next==AIR&&crate::pale_carpet::decode(id).is_some_and(|s|s.bottom){self.spawn_drop(v,ItemStack::new(crate::pale_carpet::START,1));}}if crate::moss_veg::lost_support(self,v,id,p)"),
 ("let b = self.get(p.0, p.1, p.2);if let Some(shape)=crate::moss_veg::boxes(b)","let b = self.get(p.0, p.1, p.2);if let Some(s)=crate::pale_carpet::decode(b){return crate::pale_carpet::selection(s)}if let Some(shape)=crate::moss_veg::boxes(b)"),
 ("let b = self.get(p.0, p.1, p.2);if plant(b)||crate::lichen::is_lichen(b)","let b = self.get(p.0, p.1, p.2);if let Some(s)=crate::pale_carpet::decode(b){return crate::pale_carpet::collision(s)}if plant(b)||crate::lichen::is_lichen(b)"),
 ("pub fn occludes(b: NativeId, face: usize, range: (f32, f32)) -> bool {","pub fn occludes(b: NativeId, face: usize, range: (f32, f32)) -> bool {if crate::pale_carpet::decode(b).is_some(){return false}"),
 ("if crate::moss_veg::is_vegetation(held){return crate::moss_veg::place(self,p,h.block,h.face,held)}","if held==crate::pale_carpet::START{return crate::pale_carpet::place(self,p,h.block,h.face)}if crate::moss_veg::is_vegetation(held){return crate::moss_veg::place(self,p,h.block,h.face,held)}")
])
edit("ice_placement.rs",[("pub(crate) fn replaceable(w:&World","pub fn source_replaceable(w:&World,p:Pos)->Option<bool>{support(w,p).map(|v|v.replace)}\npub(crate) fn replaceable(w:&World")])
edit("palette.rs",[
 ("||crate::moss_veg::is_vegetation(b){return crate::source_catalog","||crate::moss_veg::is_vegetation(b)||crate::pale_carpet::decode(b).is_some(){return crate::source_catalog"),
 ("pub fn gameplay(s:&State)->Option<NativeId>{","pub fn gameplay(s:&State)->Option<NativeId>{if s.name==\"minecraft:pale_moss_carpet\"{return crate::source_catalog::installed().ok()?.source_block_id(s).filter(|&b|crate::pale_carpet::decode(b).is_some())}")
])
edit("assets.rs",[
 ("    let mut models = BTreeMap::new();\n    for (key, name, p) in cases {","    for b in crate::pale_carpet::START..=crate::pale_carpet::END{let s=crate::palette::game_state(b);cases.push((crate::pale_carpet::model_key(b).unwrap(),\"pale_moss_carpet\",s.properties.clone()));}\n    let mut models = BTreeMap::new();\n    for (key, name, p) in cases {")
])
edit("craft.rs",[('"moss_carpet"=>Some(crate::moss_veg::CARPET),','"pale_moss_carpet"=>Some(crate::pale_carpet::START),"moss_carpet"=>Some(crate::moss_veg::CARPET),')])
edit("mining.rs",[
 ('"moss_block"|"pale_moss_block"|"moss_carpet"=>Some((0.1,true)),','"moss_block"|"pale_moss_block"|"moss_carpet"|"pale_moss_carpet"=>Some((0.1,true)),'),
 (".chain(crate::moss_veg::BLOCKS) {",".chain(crate::moss_veg::BLOCKS).chain(crate::pale_carpet::START..=crate::pale_carpet::END) {")
])
edit("tool.rs",[('if matches!(local,"moss_block"|"pale_moss_block"|"moss_carpet"){','if matches!(local,"moss_block"|"pale_moss_block"|"moss_carpet"|"pale_moss_carpet"){')])
print("Source pale carpet runtime staged, bonemeal and worldgen remain unenabled")
