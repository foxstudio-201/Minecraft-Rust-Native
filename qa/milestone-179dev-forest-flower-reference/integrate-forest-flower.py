from pathlib import Path
d=Path(r"D:\dev\26.4.1 Rust\qa\milestone-179dev-forest-flower-reference\runtime-run\src")
def edit(file,pairs):
 p=d/file;s=p.read_text(encoding="utf-8")
 for a,b in pairs:
  if a not in s:raise RuntimeError(f"missing {file}: {a}")
  s=s.replace(a,b)
 p.write_text(s,encoding="utf-8",newline="\n")
edit("world.rs",[
("pub const CATALOG: [NativeId; 144]","pub const CATALOG: [NativeId; 148]"),
("crate::spruce_tree::SAPLING_ITEM,\n];","crate::spruce_tree::SAPLING_ITEM,crate::forest_flower::LILAC_ITEM,crate::forest_flower::ROSE_ITEM,crate::forest_flower::PEONY_ITEM,crate::forest_flower::LILY_ITEM,\n];"),
("||crate::spruce_tree::is_playable(b)}","||crate::spruce_tree::is_playable(b)||crate::forest_flower::is_flower(b)}"),
("chain([crate::spruce_tree::SAPLING_0,crate::spruce_tree::SAPLING_1])}","chain([crate::spruce_tree::SAPLING_0,crate::spruce_tree::SAPLING_1]).chain(crate::forest_flower::STATES)}"),
("||crate::fern::is_fern(b)","||crate::fern::is_fern(b)||crate::forest_flower::is_flower(b)"),
("if let Some(next)=crate::decorators::update(self,v,id,p)","if let Some(drop)=crate::forest_flower::neighbor(self,v,id,p){let stack=if drop{crate::forest_flower::loot(id)}else{ItemStack::EMPTY};if self.set(v,AIR)&&stack.id!=AIR{self.spawn_drop(v,stack);}} if let Some(next)=crate::decorators::update(self,v,id,p)"),
("&&!crate::fern::is_large(above)","&&!crate::fern::is_large(above)&&!crate::forest_flower::is_flower(above)"),
(".or_else(||crate::hive::model(b)){return Some(key)}",".or_else(||crate::hive::model(b)).or_else(||crate::forest_flower::model_key(b)){return Some(key)}"),
("out[0] = Some(if crate::tall_grass::is_tall(b)||crate::fern::is_large(b){","out[0] = Some(if crate::forest_flower::is_flower(b){crate::forest_flower::shape(b,p)}else if crate::tall_grass::is_tall(b)||crate::fern::is_large(b){"),
("if item == AIR || item >= 200 && !matches!(item,","if item == AIR || item >= 200 && !crate::forest_flower::item(item) && !matches!(item,"),
("if sapling(self.get(h.block.0,h.block.1,h.block.2)){if !self.fertilize_oak_sapling(h.block){return false}}else if","let target=self.get(h.block.0,h.block.1,h.block.2);if crate::forest_flower::is_tall(target){if !crate::forest_flower::bonemeal(self,h.block,target){return false}}else if sapling(target){if !self.fertilize_oak_sapling(h.block){return false}}else if"),
("if !place {\n            return self.set(","if !place {\n            let target=self.get(h.block.0,h.block.1,h.block.2);if crate::forest_flower::is_flower(target){return crate::forest_flower::creative_remove(self,h.block,target)}\n            return self.set("),
("if crate::decorators::item(held){return crate::decorators::place(self,p,h.block,h.face,held)}","if crate::forest_flower::item(held){return crate::forest_flower::place(self,h.block,h.face,held)}if crate::decorators::item(held){return crate::decorators::place(self,p,h.block,h.face,held)}")])
edit("palette.rs",[
("||crate::spruce_tree::is_playable(b){return crate::source_catalog","||crate::spruce_tree::is_playable(b)||crate::forest_flower::is_flower(b){return crate::source_catalog"),
("if let Some(b)=crate::decorators::state_id(&s.name,&s.properties)","if let Some(b)=crate::forest_flower::state_id(&s.name,&s.properties).or_else(||crate::decorators::state_id(&s.name,&s.properties))")])
edit("assets.rs",[('cases.push(("poppy".into(),"poppy",BTreeMap::new()));','cases.push(("poppy".into(),"poppy",BTreeMap::new()));for n in ["lilac","rose_bush","peony"]{for h in ["upper","lower"]{cases.push((format!("{n}/{h}"),n,props(&[("half",h)])));}}cases.push(("lily_of_the_valley".into(),"lily_of_the_valley",BTreeMap::new()));')])
edit("render.rs",[("b==DANDELION||b==crate::oak_sapling::POPPY","b==DANDELION||b==crate::oak_sapling::POPPY||b==crate::forest_flower::LILY"),("if (RAW_COPPER..=NETHERITE_SHOVEL).contains(&b)||matches!(b,","if (RAW_COPPER..=NETHERITE_SHOVEL).contains(&b)||crate::forest_flower::item(b)||matches!(b,")])
edit("flat.rs",[("(200..=236).contains(&id)||matches!(id,","(200..=236).contains(&id)||crate::forest_flower::item(id)||matches!(id,"),('(crate::spruce_tree::SAPLING_ITEM,"spruce_sapling")])','(crate::spruce_tree::SAPLING_ITEM,"spruce_sapling"),(crate::forest_flower::LILAC_ITEM,"lilac"),(crate::forest_flower::ROSE_ITEM,"rose_bush"),(crate::forest_flower::PEONY_ITEM,"peony"),(crate::forest_flower::LILY_ITEM,"lily_of_the_valley")])')])
edit("craft.rs",[('"poppy"=>Some(crate::oak_sapling::POPPY_ITEM),','"poppy"=>Some(crate::oak_sapling::POPPY_ITEM),"lilac"=>Some(crate::forest_flower::LILAC_ITEM),"rose_bush"=>Some(crate::forest_flower::ROSE_ITEM),"peony"=>Some(crate::forest_flower::PEONY_ITEM),"lily_of_the_valley"=>Some(crate::forest_flower::LILY_ITEM),')])
edit("mining.rs",[
('"dandelion"|"poppy" => Some','"dandelion"|"poppy"|"lilac"|"rose_bush"|"peony"|"lily_of_the_valley" => Some'),
("tall_grass: bool,fern:bool,large_fern:bool,decorator:bool,","tall_grass: bool,fern:bool,large_fern:bool,decorator:bool,forest_flower:bool,"),
("decorator:crate::decorators::source_loot(r),","decorator:crate::decorators::source_loot(r),forest_flower:crate::forest_flower::source_loot(r),"),
("let tall=crate::tall_grass::is_tall(state);","let flower=crate::forest_flower::is_flower(state);if flower&&!loot.forest_flower{self.abort();return false}let tall=crate::tall_grass::is_tall(state);"),
("if tall || large_fern || fern || copper || random || leaf || wheat || decorator {","if flower || tall || large_fern || fern || copper || random || leaf || wheat || decorator {"),
("let tall_items=if tall{","let tall_items=if flower{crate::forest_flower::loot(state)}else if tall{")])
edit("tool.rs",[('"dandelion"|"poppy" => Some','"dandelion"|"poppy"|"lilac"|"rose_bush"|"peony"|"lily_of_the_valley" => Some')])
print("native integration staged")