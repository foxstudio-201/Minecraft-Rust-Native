import pathlib,sys,re
s=pathlib.Path(sys.argv[1])
hashes={
'e51c33e2a4ea536a2c7a86bdf70086ae1a735cea4c7ae97aa5a828a2bf3310e7':'f6d76acb8b360d3d358d1d45277433e4bc5d6228104469e778c4b7fc87304aee',
'3e56ce3b4f976415e0be59deb41d53042da9ee7f3fad63b85d7204238f51f387':'0d3fa4c9d8bd0d9770bb396a0611833dba2dadaf890dde5e5461a1da6e493ad4',
'4c3bd36d14a9f15bda0613ff99415e8c55cec92a3e049d48deaeb050f77bf125':'ea76af5421911c4b62558be3cc1c3284b5a98df1ce4271b3ca5b552e69f695a0',
'f45cf6d7f76ea59298c6784b2643be3d7f319828956f1cf87fb45c397e63fed4':'c7e41328404880d5956bd5d83843b8e6c8d56834d309911eec6b7dea1c390542',
'6740226a455e8eaea965bf434e4ea1c251e5e3ea04b46dd0c624111fb8946d4b':'56978abd15062ffc32a8683a5058628d16bdc6778ba2a2d5b21c3a231f4a6384',
'9b89c00ca5e0da07d52c8f2342c063925329e02607460afafc20b6c8b7be05fd':'f9c32dad90b4be5c2fc23fc6ccc0b5c631ab6b7262d87fd6958aac4130f198bb',
'f2fc7e4979ed73b02e8c39bb32418d394e7c40450e0b3aad4ef1cbab1783d16e':'24167ca6c5b3ec644d3d90b84ba94074943b833301f5ed29e95ce4e77eecf664',
'5504bf598c3df7444ef3088875e58ee394402c9f9087de25821b8500dcc52e2d':'5ccd821bdaa8e1238564dd53450aba9ee167dbA45ab1cc9d171817c251dba27e'.lower()}
for name in ['decorators.rs','freeze_gen.rs','ice_block.rs','ice_decor.rs','ice_placement.rs','lichen.rs','lightblocks.rs','weather.rs']:
 p=s/name;t=p.read_text()
 for a,b in hashes.items():t=t.replace(a,b)
 t=re.sub(r'\b1011\b','1014',t);t=re.sub(r'\b1019\b','1022',t)
 t=re.sub(r'std::env::var\("XYO_CACTUS_REFERENCE"\)', 'std::env::var("XYO_DRY_VEGETATION_REFERENCE").or_else(|_|std::env::var("XYO_CACTUS_REFERENCE"))',t)
 p.write_text(t)
p=s/'world.rs';t=p.read_text()
t=t.replace('|| crate::cactus::is(b)\n}', '|| crate::cactus::is(b)\n        || crate::dry_vegetation::is(b)\n}',1)
t=t.replace('.chain(crate::cactus::START..=crate::cactus::FLOWER)', '.chain(crate::cactus::START..=crate::cactus::FLOWER)\n        .chain(crate::dry_vegetation::BLOCKS)',1)
t=t.replace('pub fn generic_cube_key(b: NativeId) -> Option<String> {','''pub fn generic_cube_key(b: NativeId) -> Option<String> {
    if let Some(key)=crate::dry_vegetation::model_key(b){return Some(key.into());}
''',1)
t=t.replace('pub const CATALOG: [NativeId; 174]', 'pub const CATALOG: [NativeId; 177]',1).replace('    crate::cactus::FLOWER_ITEM,\n];','    crate::cactus::FLOWER_ITEM,\n    crate::dry_vegetation::DEAD_ITEM,crate::dry_vegetation::SHORT_ITEM,crate::dry_vegetation::TALL_ITEM,\n];',1)
a=t.index('pub fn plant(');b=t.index('\n}',a);f=t[a:b];f+='\n        || crate::dry_vegetation::is(b)';t=t[:a]+f+t[b:]
t=t.replace('|| crate::cactus::is(b)\n    {','|| crate::cactus::is(b)\n        || crate::dry_vegetation::is(b)\n    {',1)
t=t.replace('            if crate::cactus::is(id) {','            if crate::dry_vegetation::is(id) {crate::dry_vegetation::neighbor(self,v,id);}\n            if crate::cactus::is(id) {',1)
t=t.replace('&& !crate::sugar_cane::is(above)','&& !crate::sugar_cane::is(above)\n            && !crate::dry_vegetation::is(above)',1)
t=t.replace('        if crate::cactus::is(b) {\n            let mut out = [None; 8];\n            out[0] = crate::cactus::selection(b);','        if crate::dry_vegetation::is(b){let mut out=[None;8];out[0]=crate::dry_vegetation::selection(b);return out;}\n        if crate::cactus::is(b) {\n            let mut out = [None; 8];\n            out[0] = crate::cactus::selection(b);',1)
t=t.replace('            if crate::forest_flower::is_tall(target) {','            if crate::dry_vegetation::is(target){if !crate::dry_vegetation::fertilize(self,h.block){return false;}} else if crate::forest_flower::is_tall(target) {',1)
t=t.replace('        if held == crate::cactus::ITEM || held == crate::cactus::FLOWER_ITEM {','        if crate::dry_vegetation::block(held).is_some(){return crate::dry_vegetation::place(self,h.block,h.face,held);}\n        if held == crate::cactus::ITEM || held == crate::cactus::FLOWER_ITEM {',1)
t=t.replace('if snow_layer(current) == Some(1) {','if snow_layer(current) == Some(1) || crate::dry_vegetation::is(current) {',1)
t=t.replace('if before != AIR\n            && snow_layer(before)','if before != AIR\n            && !crate::dry_vegetation::is(before)\n            && snow_layer(before)',1)
t=t.replace('if (n == 0 && !with_farm) || n > 7 {','if (n == 0 && !with_farm) || n > 64 {',1)
p.write_text(t)
p=s/'assets.rs';t=p.read_text().replace('.chain(crate::cactus::START..=crate::cactus::FLOWER)', '.chain(crate::cactus::START..=crate::cactus::FLOWER)\n        .chain(crate::dry_vegetation::BLOCKS)',1);p.write_text(t)
p=s/'render.rs';t=p.read_text().replace('let shift = if crate::small_dripleaf::Small::decode(b).is_some() {','let shift = if crate::dry_vegetation::is(b){crate::dry_vegetation::offset(b,(x,y,z)).map(|v|v as f32)}else if crate::small_dripleaf::Small::decode(b).is_some() {',1);p.write_text(t)
p=s/'flat.rs';t=p.read_text().replace('|| id == crate::cactus::FLOWER_ITEM','|| id == crate::cactus::FLOWER_ITEM\n        || crate::dry_vegetation::block(id).is_some()',1).replace('(crate::cactus::FLOWER_ITEM, "cactus_flower"),','(crate::cactus::FLOWER_ITEM, "cactus_flower"),\n            (crate::dry_vegetation::DEAD_ITEM,"dead_bush"),(crate::dry_vegetation::SHORT_ITEM,"short_dry_grass"),(crate::dry_vegetation::TALL_ITEM,"tall_dry_grass"),',1).replace('crate::cactus::FLOWER_ITEM => Some(430),','crate::cactus::FLOWER_ITEM => Some(430),\n        crate::dry_vegetation::DEAD_ITEM=>Some(256),crate::dry_vegetation::SHORT_ITEM=>Some(258),crate::dry_vegetation::TALL_ITEM=>Some(259),',1);p.write_text(t)
p=s/'craft.rs';t=p.read_text().replace('"cactus_flower" => Some(crate::cactus::FLOWER_ITEM),','"cactus_flower" => Some(crate::cactus::FLOWER_ITEM),\n        "dead_bush"=>Some(crate::dry_vegetation::DEAD_ITEM),"short_dry_grass"=>Some(crate::dry_vegetation::SHORT_ITEM),"tall_dry_grass"=>Some(crate::dry_vegetation::TALL_ITEM),',1);p.write_text(t)
p=s/'tool.rs';t=p.read_text().replace('if matches!(local, "cactus" | "cactus_flower")','if matches!(local, "cactus" | "cactus_flower" | "dead_bush" | "short_dry_grass" | "tall_dry_grass")',1);p.write_text(t)
p=s/'mining.rs';t=p.read_text().replace('"cactus_flower" => Some((0., true)),','"cactus_flower" | "dead_bush" | "short_dry_grass" | "tall_dry_grass" => Some((0., true)),',1)
t=t.replace('    cactus: bool,','    cactus: bool,\n    dry_vegetation: bool,',1).replace('cactus: crate::cactus::verify_loot(r),','cactus: crate::cactus::verify_loot(r),\n            dry_vegetation:crate::dry_vegetation::verify_loot(r),',1)
t=t.replace('pub fn random_key(b: NativeId) -> Option<&\'static str> {\n    match b {','''pub fn random_key(b: NativeId) -> Option<&'static str> {
    match b {
        crate::dry_vegetation::DEAD=>Some("minecraft:blocks/dead_bush"),
        crate::dry_vegetation::SHORT=>Some("minecraft:blocks/short_dry_grass"),
        crate::dry_vegetation::TALL=>Some("minecraft:blocks/tall_dry_grass"),''',1)
# exact existing function generic Xoroshiro stream for dead bush.
needle='pub fn random_roll(';x=t.index(needle);y=t.index('{',x)+1;t=t[:y]+'''\n    if crate::dry_vegetation::is(b){return crate::dry_vegetation::loot(b,false,false,rng).unwrap_or(ItemStack::EMPTY);}
'''+t[y:]
t=t.replace('        let cactus = crate::cactus::is(state);','        let dry=crate::dry_vegetation::is(state); if dry&&!loot.dry_vegetation{self.abort();return false;}\n        let cactus = crate::cactus::is(state);',1)
t=t.replace('let Some(items) = (if cactus','let Some(items) = (if dry || cactus',1)
t=t.replace('            if cactus {\n                w.spawn_drop','            if dry {let drop=crate::dry_vegetation::runtime_loot(w,state,selected.id==crate::lichen::SHEARS);if drop.id!=AIR{w.spawn_drop(pos,drop);}}\n            if cactus {\n                w.spawn_drop',1)
p.write_text(t)
p=s/'dry_vegetation.rs';t=p.read_text();t+='''
pub fn model_key(b:NativeId)->Option<&'static str>{match block(b).unwrap_or(b){DEAD=>Some("cube/dead_bush"),SHORT=>Some("cube/short_dry_grass"),TALL=>Some("cube/tall_dry_grass"),_=>None}}
fn installed()->Result<&'static Vec<bool>,String>{static P:std::sync::OnceLock<Result<Vec<bool>,String>>=std::sync::OnceLock::new();P.get_or_init(||{
 #[cfg(test)]if let Ok(d)=std::env::var("XYO_DRY_VEGETATION_REFERENCE"){return load_support(&std::path::Path::new(&d).join("source-dry-vegetation-support.tsv"));}
 let exe=std::env::current_exe().map_err(|e|e.to_string())?;load_support(&exe.parent().ok_or("Dry vegetation data root")?.join("source-data/dry-vegetation-2641/source-dry-vegetation-support.tsv"))
}).as_ref().map_err(Clone::clone)}
fn survive(w:&World,p:Pos)->bool{let b=w.get(p.0,p.1-1,p.2);let raw=if b>=BLOCK_BASE&&b<ITEM_BASE{b-BLOCK_BASE}else{crate::source_catalog::installed().expect("source registry").source_block_id(crate::palette::game_state(b)).expect("Original dry vegetation support block")-BLOCK_BASE};installed().expect("Original dry vegetation support")[raw as usize]}
pub fn place(w:&mut World,clicked:Pos,face:Pos,held:NativeId)->bool{
 let Some(b)=block(held)else{return false};let current=w.get(clicked.0,clicked.1,clicked.2);
 let replace=|w:&World,p:Pos|{let old=w.get(p.0,p.1,p.2);old!=b && crate::ice_placement::source_replaceable_id(old).unwrap_or(false)};
 let p=if current!=b&&replace(w,clicked){clicked}else{(clicked.0+face.0,clicked.1+face.1,clicked.2+face.2)};
 p.1>w.min_y()&&p.1<w.max_y()&&replace(w,p)&&survive(w,p)&&w.set(p,b)
}
pub fn runtime_loot(w:&mut World,b:NativeId,shear:bool)->ItemStack{
 if shear{return ItemStack::new(item(b).expect("dry item"),1);}if b==DEAD{w.random_loot(b)}else{ItemStack::EMPTY}
}
pub fn neighbor(w:&mut World,p:Pos,b:NativeId){if is(b)&&!survive(w,p)&&w.set(p,AIR){let drop=runtime_loot(w,b,false);if drop.id!=AIR{w.spawn_drop(p,drop);}}}
pub fn fertilize(w:&mut World,p:Pos)->bool{let b=w.get(p.0,p.1,p.2);let q=HORIZONTAL.map(|d|(p.0+d.0,p.1,p.2+d.2));let eligible=q.map(|v|w.get(v.0,v.1,v.2)==AIR&&survive(w,v));let mut rng=w.farm_random.unwrap_or_else(||crate::farm::FarmRandom::new(w.seed));let(ok,next,idx)=meal(b,eligible,&mut rng);if !ok{return false;}if b==TALL{w.farm_random=Some(rng);}if next!=b{w.set(p,next)}else if let Some(i)=idx{w.set(q[i],SHORT)}else{false}}
pub fn verify_loot(r:&mut crate::assets::Reference)->bool{
 use serde_json::json;
 for n in ["dead_bush","short_dry_grass","tall_dry_grass"]{
  let id=format!("minecraft:{n}");
  let expected=if n=="dead_bush"{json!({"type":"minecraft:block","pools":[{"entries":[{"type":"minecraft:alternatives","children":[{"type":"minecraft:item","condition":"minecraft:tool/can_shear","name":id},{"type":"minecraft:item","modifier":[{"type":"minecraft:set_count","count":{"type":"minecraft:uniform","max":2,"min":0}},{"type":"minecraft:explosion_decay"}],"name":"minecraft:stick"}]}],"rolls":1}],"random_sequence":format!("minecraft:blocks/{n}")})}
  else{json!({"type":"minecraft:block","pools":[{"condition":{"type":"minecraft:any_of","terms":["minecraft:tool/can_shear","minecraft:tool/can_silk_touch"]},"entries":[{"type":"minecraft:item","name":id}],"rolls":1}],"random_sequence":format!("minecraft:blocks/{n}")})};
  if r.base_json(&format!("data/minecraft/loot_table/blocks/{n}.json")).ok()!=Some(expected){return false;}
 }true
}
'''
p.write_text(t)
