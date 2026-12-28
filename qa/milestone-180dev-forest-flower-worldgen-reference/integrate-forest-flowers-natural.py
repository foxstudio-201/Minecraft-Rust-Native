from pathlib import Path
d=Path(r"D:\dev\26.4.1 Rust\qa\milestone-180dev-forest-flower-worldgen-reference\natural-run\src")
def edit(file,pairs):
 p=d/file;s=p.read_text(encoding="utf8")
 for a,b in pairs:
  if a not in s:raise RuntimeError(f"Missing anchor {file} {a}")
  s=s.replace(a,b)
 p.write_text(s,encoding="utf8",newline="\n")
edit("grass_gen.rs",[('(21,"trees_flower_forest")]','(21,"trees_flower_forest"),(22,"flower_forest_flowers")]')])
edit("worldgen.rs",[
("flower_forest_trees:bool,","flower_forest_trees:bool,forest_flowers:bool,"),
("flower_forest_trees:false,","flower_forest_trees:false,forest_flowers:false,"),
('pub fn enable_latest(self)->Result<Self>{self.enable_v28()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_flower_forest_trees_v28";','pub fn enable_forest_flowers(mut self)->Result<Self>{if !self.flower_forest_trees{return Err("Forest flowers require v28".into())}crate::flower_gen::verify(&mut self.reference)?;self.forest_flowers=true;Ok(self)} pub fn enable_v29(self)->Result<Self>{self.enable_v28()?.enable_forest_flowers()} pub fn enable_latest(self)->Result<Self>{self.enable_v29()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_forest_flowers_v29";'),
('if self.flower_forest_trees{Self::LATEST_GENERATOR}else if self.windswept_trees','if self.forest_flowers{Self::LATEST_GENERATOR}else if self.flower_forest_trees{"overworld_source_flower_forest_trees_v28"}else if self.windswept_trees'),
('if self.flower_forest_trees{4194303}else if self.windswept_trees','if self.forest_flowers{8388607}else if self.flower_forest_trees{4194303}else if self.windswept_trees'),
('if self.flower_forest_trees&&grass_mask&(1u32<<21)!=0{','''if self.forest_flowers&&grass_mask&(1u32<<22)!=0{
 r.feature_seed(d,21,9);let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
 let(placed,cells)=crate::flower_gen::place((k.0*16,k.1*16),&mut r,&base,&|b|freeze_gen.as_ref().expect("Source motion table").motion_blocking(b),|p|g.biome(22,self.biomes.get([p.0,p.1,p.2])))?;self.spruce_tree_trace.insert((k.0,k.1,22),(placed,r.next_long()));writes.extend(cells);
}
if self.flower_forest_trees&&grass_mask&(1u32<<21)!=0{''')])
# Preserve old generator marker and decoding. New version is accepted only when explicitly saved.
p=d/"world.rs";s=p.read_text(encoding="utf8")
s=s.replace('"overworld_source_flower_forest_trees_v28"','"overworld_source_flower_forest_trees_v28"|"overworld_source_forest_flowers_v29"')
# Equality checks in test fixtures and generator dispatch do not use pattern alternatives.
s=s.replace('g=="overworld_source_flower_forest_trees_v28"|"overworld_source_forest_flowers_v29"','matches!(g,"overworld_source_flower_forest_trees_v28"|"overworld_source_forest_flowers_v29")')
a='t.enable_flower_forest_trees()}else{Ok(t)})'
if a not in s:raise RuntimeError("restore generator dispatch not found")
s=s.replace(a,a+'.and_then(|t|if g=="overworld_source_forest_flowers_v29"{t.enable_forest_flowers()}else{Ok(t)})')
# Restore explicit v28 regression literals where comparisons/contains expect exact marker.
s=s.replace('pending.contains("overworld_source_flower_forest_trees_v28"|"overworld_source_forest_flowers_v29")','pending.contains("overworld_source_flower_forest_trees_v28")')
p.write_text(s,encoding="utf8",newline="\n")
# The Java TreeFeature edge update also removes paired tall flowers when their opposite half is overwritten.
edit("oak_tree.rs",[
("crate::tall_grass::LOWER=>Some((crate::tall_grass::UPPER,1)),crate::tall_grass::UPPER=>Some((crate::tall_grass::LOWER,-1)),_=>None","crate::tall_grass::LOWER=>Some((crate::tall_grass::UPPER,1)),crate::tall_grass::UPPER=>Some((crate::tall_grass::LOWER,-1)),b if crate::forest_flower::is_tall(b)=>if crate::forest_flower::upper(b){Some((b+1,-1))}else{Some((b-1,1))},_=>None"),
("if partner||support{updates.insert(p,AIR);}","if partner||support{updates.insert(p,AIR);}"),
("if let Some((opposite,dy))=pair{","if id==crate::forest_flower::LILY&&q==(p.0,p.1-1,p.2)&&!crate::grass_gen::supports_short_grass(neighbor){updates.insert(p,AIR);}if let Some((opposite,dy))=pair{")])
print("v29 natural stage source staged")