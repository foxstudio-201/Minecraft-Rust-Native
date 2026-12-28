from pathlib import Path
d=Path(r"D:\dev\26.4.1 Rust\qa\milestone-185dev-moss-vegetation-reference\runtime-run\src")
def edit(file,pairs):
 p=d/file;s=p.read_text(encoding="utf8")
 for a,b in pairs:
  if a not in s:raise RuntimeError(f"Missing {file}: {a}")
  s=s.replace(a,b)
 p.write_text(s,encoding="utf8",newline="\n")
edit("main.rs",[("mod moss;","mod moss;\nmod moss_veg;")])
edit("world.rs",[
 ("||crate::moss::is_moss(b)}","||crate::moss::is_moss(b)||crate::moss_veg::is_vegetation(b)}"),
 (".chain(crate::moss::BLOCKS)}",".chain(crate::moss::BLOCKS).chain(crate::moss_veg::BLOCKS)}"),
 ("pub fn generic_cube_key(b: NativeId) -> Option<String> {","pub fn generic_cube_key(b: NativeId) -> Option<String> {if let Some(n)=crate::moss_veg::name(b){return Some(format!(\"cube/{n}\"))}"),
 ("pub const CATALOG: [NativeId; 158]","pub const CATALOG: [NativeId; 161]"),
 ("crate::moss::BLOCKS[0],crate::moss::BLOCKS[1],\n];","crate::moss::BLOCKS[0],crate::moss::BLOCKS[1],crate::moss_veg::CARPET,crate::moss_veg::AZALEA,crate::moss_veg::FLOWERING,\n];"),
 ("item >= 200 && !crate::moss::is_moss(item)","item >= 200 && !crate::moss_veg::is_vegetation(item) && !crate::moss::is_moss(item)"),
 ("if let Some(drop)=crate::forest_flower::neighbor(self,v,id,p)","if crate::moss_veg::lost_support(self,v,id,p)&&self.set(v,AIR){self.spawn_drop(v,ItemStack::new(id,1));}if let Some(drop)=crate::forest_flower::neighbor(self,v,id,p)"),
 ("let b = self.get(p.0, p.1, p.2);if let Some(shape)=crate::decorators::boxes(b)","let b = self.get(p.0, p.1, p.2);if let Some(shape)=crate::moss_veg::boxes(b){return shape}if let Some(shape)=crate::decorators::boxes(b)"),
 ("pub fn bounds(b: NativeId) -> Option<([f32; 3], [f32; 3])> {\n    match b {","pub fn bounds(b: NativeId) -> Option<([f32; 3], [f32; 3])> {\n    match b {\n        crate::moss_veg::CARPET=>Some(([0.;3],[1.,0.0625,1.])),"),
 ("pub fn occludes(b: NativeId, face: usize, range: (f32, f32)) -> bool {","pub fn occludes(b: NativeId, face: usize, range: (f32, f32)) -> bool {if matches!(b,crate::moss_veg::AZALEA|crate::moss_veg::FLOWERING){return false}if b==crate::moss_veg::CARPET{return match face{2=>false,3=>true,_=>range.1<=0.0625}}"),
 ("if crate::forest_flower::item(held){return crate::forest_flower::place(self,h.block,h.face,held)}","if crate::moss_veg::is_vegetation(held){return crate::moss_veg::place(self,p,h.block,h.face,held)}if crate::forest_flower::item(held){return crate::forest_flower::place(self,h.block,h.face,held)}")
])
edit("palette.rs",[
 ("||crate::moss::is_moss(b){return crate::source_catalog","||crate::moss::is_moss(b)||crate::moss_veg::is_vegetation(b){return crate::source_catalog"),
 ("pub fn gameplay(s:&State)->Option<NativeId>{","pub fn gameplay(s:&State)->Option<NativeId>{if let Some(b)=crate::moss_veg::id(&s.name){return s.properties.is_empty().then_some(b)}")
])
edit("assets.rs",[
 (".chain(crate::moss::BLOCKS)\n    {",".chain(crate::moss::BLOCKS).chain(crate::moss_veg::BLOCKS)\n    {"),
 ("} else {\n            validated_cube(&mesh).map_err(|e| format!(\"{name}: {e}\"))?;","} else if name==\"moss_carpet\" {if mesh.len()!=6||mesh.iter().any(|q|q.pos.iter().any(|p|p[1]<0.||p[1]>0.0625)){return Err(\"Original moss carpet model geometry\".into())}} else if matches!(name,\"azalea\"|\"flowering_azalea\"){if mesh.len()!=14||mesh.iter().filter(|q|q.cull_face.is_some()).count()!=5{return Err(\"Original azalea 14-quad model geometry\".into())}} else {\n            validated_cube(&mesh).map_err(|e| format!(\"{name}: {e}\"))?;")
])
edit("craft.rs",[('"moss_block"=>Some(crate::moss::BLOCKS[0]),','"moss_carpet"=>Some(crate::moss_veg::CARPET),"azalea"=>Some(crate::moss_veg::AZALEA),"flowering_azalea"=>Some(crate::moss_veg::FLOWERING),"moss_block"=>Some(crate::moss::BLOCKS[0]),')])
edit("mining.rs",[
 ('"moss_block"|"pale_moss_block"=>Some((0.1,true)),','"moss_block"|"pale_moss_block"|"moss_carpet"=>Some((0.1,true)),"azalea"|"flowering_azalea"=>Some((0.,true)),'),
 (".chain(crate::moss::BLOCKS) {",".chain(crate::moss::BLOCKS).chain(crate::moss_veg::BLOCKS) {")
])
edit("tool.rs",[('if matches!(local,"moss_block"|"pale_moss_block"){','if matches!(local,"azalea"|"flowering_azalea"){return Some((1.,false))}if matches!(local,"moss_block"|"pale_moss_block"|"moss_carpet"){')])
print("Moss vegetation source gameplay staged")
