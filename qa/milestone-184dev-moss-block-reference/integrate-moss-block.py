from pathlib import Path
d=Path(r"D:\dev\26.4.1 Rust\qa\milestone-184dev-moss-block-reference\runtime-run\src")
def edit(file,pairs):
 p=d/file;s=p.read_text(encoding="utf8")
 for a,b in pairs:
  if a not in s:raise RuntimeError(f"Missing {file}: {a}")
  s=s.replace(a,b)
 p.write_text(s,encoding="utf8",newline="\n")
edit("main.rs",[("mod forest_flower;","mod forest_flower;\nmod moss;")])
edit("world.rs",[
 ("||crate::forest_flower::is_flower(b)}","||crate::forest_flower::is_flower(b)||crate::moss::is_moss(b)}"),
 (".chain(crate::forest_flower::STATES)}",".chain(crate::forest_flower::STATES).chain(crate::moss::BLOCKS)}"),
 ("pub fn generic_cube_key(b: NativeId) -> Option<String> {","pub fn generic_cube_key(b: NativeId) -> Option<String> {if let Some(n)=crate::moss::name(b){return Some(format!(\"cube/{n}\"))}"),
 ("pub const CATALOG: [NativeId; 156]","pub const CATALOG: [NativeId; 158]"),
 ("crate::forest_flower::CORNFLOWER_ITEM,\n];","crate::forest_flower::CORNFLOWER_ITEM,crate::moss::BLOCKS[0],crate::moss::BLOCKS[1],\n];"),
 ("item >= 200 && !crate::forest_flower::item(item)","item >= 200 && !crate::moss::is_moss(item) && !crate::forest_flower::item(item)")
])
edit("palette.rs",[
 ("||crate::forest_flower::is_flower(b){return crate::source_catalog","||crate::forest_flower::is_flower(b)||crate::moss::is_moss(b){return crate::source_catalog"),
 ("pub fn gameplay(s:&State)->Option<NativeId>{","pub fn gameplay(s:&State)->Option<NativeId>{if let Some(b)=crate::moss::id(&s.name){return s.properties.is_empty().then_some(b)}")
])
edit("assets.rs",[
 (".chain([crate::spruce_tree::LEAF_END])\n    {",".chain([crate::spruce_tree::LEAF_END]).chain(crate::moss::BLOCKS)\n    {")
])
edit("craft.rs",[('"wooden_hoe" => Some(WOODEN_HOE),','"moss_block"=>Some(crate::moss::BLOCKS[0]),"pale_moss_block"=>Some(crate::moss::BLOCKS[1]),"wooden_hoe" => Some(WOODEN_HOE),')])
edit("mining.rs",[
 ('"ice"=>Some((0.5,true)),','"moss_block"|"pale_moss_block"=>Some((0.1,true)),"ice"=>Some((0.5,true)),'),
 (".chain([crate::spruce_tree::SAPLING_0,crate::spruce_tree::SAPLING_1]) {",".chain([crate::spruce_tree::SAPLING_0,crate::spruce_tree::SAPLING_1]).chain(crate::moss::BLOCKS) {")
])
edit("tool.rs",[('let local = name.strip_prefix("minecraft:").unwrap_or(name);','let local = name.strip_prefix("minecraft:").unwrap_or(name);\n    if matches!(local,"moss_block"|"pale_moss_block"){return Some(if id==WOODEN_HOE{(2.,true)}else{(1.,false)})}')])
print("Moss playable source staged")
