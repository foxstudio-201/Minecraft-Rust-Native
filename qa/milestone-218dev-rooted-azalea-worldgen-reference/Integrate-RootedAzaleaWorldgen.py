from pathlib import Path
import sys
r=Path(sys.argv[1])/'src'
def one(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b)
def edit(n,fn):
 p=r/n;s=p.read_text(encoding='utf-8-sig');p.write_text(fn(s),encoding='utf8')
def root(s):
 a=' pub fn place(&self,p:Pos,r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,solid:&impl Fn(NativeId)->bool,surface:&impl Fn(i32,i32)->i32,min:i32,max:i32)->Result<(bool,BTreeMap<Pos,NativeId>),String>{'
 b=a+'let(ok,cells,_)=self.place_edges(p,r,base,solid,surface,min,max,false)?;Ok((ok,cells))}\n pub fn place_edges(&self,p:Pos,r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,solid:&impl Fn(NativeId)->bool,surface:&impl Fn(i32,i32)->i32,min:i32,max:i32,edges:bool)->Result<(bool,BTreeMap<Pos,NativeId>,Vec<(Pos,NativeId)>),String>{'
 s=one(s,a,b);s=one(s,'if base(p)!=AIR{return Ok((false,BTreeMap::new()))}','if base(p)!=AIR{return Ok((false,BTreeMap::new(),Vec::new()))}')
 s=one(s,'let mut out=BTreeMap::new();for i in 0..100','let mut out=BTreeMap::new();let mut req=Vec::new();for i in 0..100')
 s=one(s,'let Some(w)=self.tree.place(at,r,base,min,max)else{continue};out.extend(w);','let Some(w)=self.tree.place(at,r,base,min,max)else{continue};if edges{let(cells,ticks)=crate::oak_tree::source_tree_edge_updates_with_ticks(&w,base);out.extend(cells);req.extend(ticks);}else{out.extend(w);}')
 s=one(s,'Ok((true,out))','Ok((true,out,req))')
 a=' pub fn placed(&self,origin:(i32,i32),r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,solid:&impl Fn(NativeId)->bool,biome:&mut impl FnMut(Pos)->bool,min:i32,max:i32)->Result<(bool,BTreeMap<Pos,NativeId>),String>{'
 b=a+'let(ok,cells,_)=self.placed_edges(origin,r,base,solid,biome,min,max,false)?;Ok((ok,cells))}\n pub fn placed_edges(&self,origin:(i32,i32),r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,solid:&impl Fn(NativeId)->bool,biome:&mut impl FnMut(Pos)->bool,min:i32,max:i32,edges:bool)->Result<(bool,BTreeMap<Pos,NativeId>,Vec<(Pos,NativeId)>),String>{'
 s=one(s,a,b);s=one(s,'let mut all=BTreeMap::new();let mut success=false;','let mut all=BTreeMap::new();let mut success=false;let mut requests=Vec::new();')
 s=one(s,'let(ok,cells)=self.place(p,r,&get,solid,&surface,min,max)?;success|=ok;all.extend(cells);','let(ok,cells,ticks)=self.place_edges(p,r,&get,solid,&surface,min,max,edges)?;success|=ok;all.extend(cells);requests.extend(ticks);')
 return one(s,'Ok((success,all))','Ok((success,all,requests))')
edit('rooted_azalea.rs',root)
def moss(s):
 s=one(s,'standalone:bool,classic:bool}','standalone:bool,classic:bool,rooted:Option<crate::rooted_azalea::RootSpec>}')
 s=one(s,'standalone:false,classic:false})','standalone:false,classic:false,rooted:None})')
 a='pub fn classic_enabled(&self)->bool{self.classic}'
 b=a+'''\n pub fn enable_rooted(mut self,reference:&mut crate::assets::Reference)->Result<Self,String>{if !self.classic_enabled(){return Err("Rooted azalea needs v35".into())}crate::rooted_azalea::RootSpec::validate_placed(reference)?;self.rooted=Some(crate::rooted_azalea::RootSpec::load(reference)?);Ok(self)}
 pub fn rooted_enabled(&self)->bool{self.rooted.is_some()}
 pub fn rooted_placed(&self,k:Key,r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,mut biome:impl FnMut(Pos)->bool)->Result<(bool,BTreeMap<Pos,NativeId>,Vec<(Pos,NativeId)>),String>{let spec=self.rooted.as_ref().ok_or("Rooted azalea not enabled")?;let missing=std::cell::RefCell::new(None);let solid=|b|if let Some(v)=self.profiles.get(&b){v.0}else{*missing.borrow_mut()=Some(b);false};let(ok,mut cells,mut ticks)=spec.placed_edges((k.0*16,k.1*16),r,base,&solid,&mut biome,-64,320,true)?;if let Some(b)=missing.into_inner(){return Err(format!("Original rooted azalea solid profile missing {b}"))}let owned=|p:Pos|(-64..320).contains(&p.1)&&(p.0.div_euclid(16)-k.0).abs()<=1&&(p.2.div_euclid(16)-k.1).abs()<=1;cells.retain(|p,_|owned(*p));ticks.retain(|(p,_)|owned(*p));Ok((ok,cells,ticks))}
'''
 return one(s,a,b)
edit('moss_feature.rs',moss)
edit('grass_gen.rs',lambda s:one(s,'(29,"classic_vines_cave_feature")]','(29,"classic_vines_cave_feature"),(30,"rooted_azalea_tree")]'))
def terrain(s):
 s=one(s,'pub fn enable_latest(self)->Result<Self>{self.enable_v35()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_classic_vines_v35";','pub fn enable_rooted_azalea(mut self)->Result<Self>{if !self.moss_gen.as_ref().is_some_and(|g|g.classic_enabled()){return Err("Rooted azalea requires v35".into())}self.moss_gen=Some(std::sync::Arc::new(crate::moss_feature::MossGen::load(&mut self.reference)?.enable_ceiling(&mut self.reference)?.enable_spore(&mut self.reference)?.enable_standalone(&mut self.reference)?.enable_classic(&mut self.reference)?.enable_rooted(&mut self.reference)?));Ok(self)} pub fn enable_v36(self)->Result<Self>{self.enable_v35()?.enable_rooted_azalea()} pub fn enable_latest(self)->Result<Self>{self.enable_v36()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_rooted_azalea_v36";')
 s=one(s,'if self.moss_gen.as_ref().is_some_and(|g|g.classic_enabled()){Self::LATEST_GENERATOR}','if self.moss_gen.as_ref().is_some_and(|g|g.rooted_enabled()){Self::LATEST_GENERATOR}else if self.moss_gen.as_ref().is_some_and(|g|g.classic_enabled()){"overworld_source_classic_vines_v35"}')
 s=one(s,'if self.moss_gen.as_ref().is_some_and(|m|m.classic_enabled()){1073741823}','if self.moss_gen.as_ref().is_some_and(|m|m.rooted_enabled()){2147483647}else if self.moss_gen.as_ref().is_some_and(|m|m.classic_enabled()){1073741823}')
 a=' if i==0&&moss.spore_enabled()&&grass_mask&(1u32<<27)!=0{'
 b=''' if i==0&&moss.rooted_enabled()&&grass_mask&(1u32<<30)!=0{
 let bit=30usize;r.feature_seed(d,34,9);let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
 let(placed,cells,requests)=moss.rooted_placed(k,&mut r,&base,|p|g.biome(bit,self.biomes.get([p.0,p.1,p.2])))?;
 self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));for(p,b)in requests{self.plain_leaf_requests.push((k,p));self.plain_leaf_species.push(b);}self.plain_leaf_states.extend(cells.iter().map(|(&p,&b)|(p,b)));writes.extend(cells);
 }
'''+a
 s=one(s,a,b)
 s=one(s,'matches!(*b,crate::spruce_tree::LEAF_END|crate::farmland_neighbor::KIND)||crate::falling::gravity_block(*b)','matches!(*b,crate::spruce_tree::LEAF_END|crate::farmland_neighbor::KIND)||self.moss_gen.as_ref().is_some_and(|g|g.rooted_enabled())&&matches!(*b,crate::azalea_leaf::END|crate::azalea_leaf::FLOWER_END)||crate::falling::gravity_block(*b)')
 line=next(l for l in s.splitlines() if 'fn source_classic_vines_worldgen_combined_when_supplied()' in l)
 test=line.replace('source_classic_vines_worldgen_combined_when_supplied','source_rooted_azalea_worldgen_combined_when_supplied').replace('XYO_CLASSIC_VINES_WORLDGEN_REFERENCE','XYO_ROOTED_AZALEA_WORLDGEN_REFERENCE').replace('classic-vines-lush','rooted-azalea-lush').replace('classic-vines-pale','rooted-azalea-pale').replace('enable_v35()','enable_v36()').replace('[44,45,46,47,49,48,22,21,23,17,33,30,35,31,36][i-15]','[44,45,46,47,49,48,22,21,23,17,33,30,35,31,36,34][i-15]').replace('("oak_leaves","1")=>crate::world::LEAVES,','("oak_leaves","1")=>crate::world::LEAVES,("azalea_leaves","1")=>crate::azalea_leaf::END,("flowering_azalea_leaves","1")=>crate::azalea_leaf::FLOWER_END,').replace('||crate::decorators::vine(b).is_some(){format!','||crate::decorators::vine(b).is_some()||crate::hanging_roots::is_root(b){format!')
 test=test.replace('mut vines,mut classic)=(0,0,0,0,0,0,0);','mut vines,mut classic,mut rooted,mut hanging,mut azalea)=(0,0,0,0,0,0,0,0,0,0);').replace('if p[5].starts_with("Block{minecraft:vine}")','if p[5]=="rooted_dirt"{rooted+=1;}if p[5].starts_with("Block{minecraft:hanging_roots}"){hanging+=1;}if p[5].starts_with("Block{minecraft:azalea_leaves}")||p[5].starts_with("Block{minecraft:flowering_azalea_leaves}"){azalea+=1;}if p[5].starts_with("Block{minecraft:vine}")').replace('println!("source_classic_worldgen_vine_states={classic} standalone_vine_states={vines} spore_states={spores}");','println!("source_rooted_azalea_worldgen_states rooted_dirt={rooted} hanging_roots={hanging} azalea_leaves={azalea}");')
 # Optional positive source region only when explicitly supplied by candidate oracle, never assert positive on negative fixtures.
 a='for(region,ox,oz)in[("rooted-azalea-lush",444,212),("rooted-azalea-lush-south",444,213),("rooted-azalea-pale",232,-56),("rooted-azalea-pale-west",-360,-376)]{'
 b='let mut regions=vec![("rooted-azalea-lush".to_owned(),444,212),("rooted-azalea-lush-south".to_owned(),444,213),("rooted-azalea-pale".to_owned(),232,-56),("rooted-azalea-pale-west".to_owned(),-360,-376)];let positive=std::fs::read_to_string(dir.join("positive-region.txt")).ok().filter(|s|s.trim().starts_with("positive-"));if let Some(s)=&positive{let x=s.trim().strip_prefix("positive-").unwrap();let (cx,cz)=x.split_once("-").unwrap();regions.push((format!("rooted-azalea-positive-{x}"),cx.parse().unwrap(),cz.parse().unwrap()));}for(region,ox,oz)in regions{'
 test=one(test,a,b);test=test.replace('assert!(all_count>0&&flower_count>0&&vines>0&&classic>0);','assert!(all_count>0&&flower_count>0&&vines>0&&classic>0);if positive.is_some(){assert!(rooted>0&&hanging>0&&azalea>0,"Positive source fixture must contain actual roots and leaves")}')
 s+='\n'+test+'\n';return s
edit('worldgen.rs',terrain)
def world(s):
 a=s.index('fn source_classic_v35_migration_when_supplied');front=s[:a];tail=s[a:]
 front=front.replace('| "overworld_source_classic_vines_v35"','| "overworld_source_classic_vines_v35" | "overworld_source_rooted_azalea_v36"').replace('|"overworld_source_classic_vines_v35")','|"overworld_source_classic_vines_v35"|"overworld_source_rooted_azalea_v36")')
 front=one(front,'.and_then(|t| if g=="overworld_source_classic_vines_v35" {t.enable_classic_vines()} else {Ok(t)})','.and_then(|t| if matches!(g,"overworld_source_classic_vines_v35"|"overworld_source_rooted_azalea_v36") {t.enable_classic_vines()} else {Ok(t)})\n .and_then(|t| if g=="overworld_source_rooted_azalea_v36" {t.enable_rooted_azalea()} else {Ok(t)})');return front+tail
edit('world.rs',world)
print('ROOTED_AZALEA_V36_SOURCE_READY')
