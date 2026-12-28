from pathlib import Path
import sys
r=Path(sys.argv[1])/'src'
def edit(n,fn):
 p=r/n;s=p.read_text(encoding='utf8');s=fn(s);p.write_text(s,encoding='utf8')
def one(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b)
def moss(s):
 s=one(s,'ceiling:Option<CeilingMoss>}','ceiling:Option<CeilingMoss>,spore:bool}')
 s=one(s,'profiles,ceiling:None})','profiles,ceiling:None,spore:false})')
 s=one(s,' pub fn ceiling_enabled(&self)->bool{self.ceiling.is_some()}',' pub fn ceiling_enabled(&self)->bool{self.ceiling.is_some()}\n pub fn enable_spore(mut self,reference:&mut crate::assets::Reference)->Result<Self,String>{if !self.ceiling_enabled(){return Err("Spore needs v32".into())}validate_spore_placed(reference)?;self.spore=true;Ok(self)}\n pub fn spore_enabled(&self)->bool{self.spore}\n pub fn spore_placed(&self,k:Key,r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,mut biome:impl FnMut(Pos)->bool)->Result<(bool,BTreeMap<Pos,NativeId>),String>{if !self.spore{return Err("Spore feature not enabled".into())}spore_placed((k.0*16,k.1*16),r,base,&|b|self.profiles.get(&b).map(|v|v.0),&mut biome)}')
 return s
edit('moss_feature.rs',moss)
edit('grass_gen.rs',lambda s:one(s,'(26,"lush_caves_ceiling_vegetation")]', '(26,"lush_caves_ceiling_vegetation"),(27,"spore_blossom")]'))
def terrain(s):
 s=one(s,'pub fn enable_latest(self)->Result<Self>{self.enable_v32()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_ceiling_moss_v32";', 'pub fn enable_spore_blossom(mut self)->Result<Self>{if !self.moss_gen.as_ref().is_some_and(|g|g.ceiling_enabled()){return Err("Spore requires v32".into())}self.moss_gen=Some(std::sync::Arc::new(crate::moss_feature::MossGen::load(&mut self.reference)?.enable_ceiling(&mut self.reference)?.enable_spore(&mut self.reference)?));Ok(self)} pub fn enable_v33(self)->Result<Self>{self.enable_v32()?.enable_spore_blossom()} pub fn enable_latest(self)->Result<Self>{self.enable_v33()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_spore_blossom_v33";')
 s=one(s,'if self.moss_gen.as_ref().is_some_and(|g|g.ceiling_enabled()){Self::LATEST_GENERATOR}', 'if self.moss_gen.as_ref().is_some_and(|g|g.spore_enabled()){Self::LATEST_GENERATOR}else if self.moss_gen.as_ref().is_some_and(|g|g.ceiling_enabled()){ "overworld_source_ceiling_moss_v32" }')
 s=one(s,'if self.moss_gen.as_ref().is_some_and(|m|m.ceiling_enabled()){134217727}', 'if self.moss_gen.as_ref().is_some_and(|m|m.spore_enabled()){268435455}else if self.moss_gen.as_ref().is_some_and(|m|m.ceiling_enabled()){134217727}')
 a='self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));writes.extend(cells);\n }}}\n if i==7'
 b='''self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));writes.extend(cells);
 }}
 if i==0&&moss.spore_enabled()&&grass_mask&(1u32<<27)!=0{
 let bit=27usize;r.feature_seed(d,35,9);let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
 let(placed,cells)=moss.spore_placed(k,&mut r,&base,|p|g.biome(bit,self.biomes.get([p.0,p.1,p.2])))?;
 self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));writes.extend(cells);
 }}
 if i==7'''
 s=one(s,a,b)
 s=one(s,'self.moss_gen.as_ref().is_some_and(|m|m.ceiling_enabled())&&crate::cave_vines::decode(*b).is_some()','self.moss_gen.as_ref().is_some_and(|m|m.ceiling_enabled())&&crate::cave_vines::decode(*b).is_some()||self.moss_gen.as_ref().is_some_and(|m|m.spore_enabled())&&*b==crate::spore_blossom::BLOCK')
 line=next(l for l in s.splitlines() if 'fn source_ceiling_moss_worldgen_combined_when_supplied()' in l)
 test=line.replace('source_ceiling_moss_worldgen_combined_when_supplied','source_spore_worldgen_combined_when_supplied').replace('XYO_CEILING_MOSS_WORLDGEN_REFERENCE','XYO_SPORE_WORLDGEN_REFERENCE').replace('ceiling-moss-','spore-').replace('enable_v32()','enable_v33()').replace('[44,45,46,47,49,48,22,21,23,17,33,30][i-15]','[44,45,46,47,49,48,22,21,23,17,33,30,35][i-15]').replace('let(mut count,mut all_count,mut large_count,mut flower_count)=(0,0,0,0);','let(mut count,mut all_count,mut large_count,mut flower_count,mut spores)=(0,0,0,0,0);').replace('if p[5].contains("moss_block")','if p[5]=="spore_blossom"{spores+=1;}if p[5].contains("moss_block")').replace('assert!(all_count>0&&flower_count>0);','assert!(all_count>0&&flower_count>0&&spores>0);println!("source_spore_worldgen_states={spores}");')
 assert test!=line;s+='\n'+test+'\n';return s
edit('worldgen.rs',terrain)
def world(s):
 # All marker allowlists and decoder gates include new marker, not older test fixtures.
 a=s.index('fn source_ceiling_moss_v32_migration_when_supplied');front=s[:a];tail=s[a:];front=front.replace('| "overworld_source_ceiling_moss_v32"','| "overworld_source_ceiling_moss_v32" | "overworld_source_spore_blossom_v33"').replace('|"overworld_source_ceiling_moss_v32")','|"overworld_source_ceiling_moss_v32"|"overworld_source_spore_blossom_v33")')
 front=one(front,'.and_then(|t| if g=="overworld_source_ceiling_moss_v32" {t.enable_ceiling_moss()} else {Ok(t)})','.and_then(|t| if matches!(g,"overworld_source_ceiling_moss_v32"|"overworld_source_spore_blossom_v33") {t.enable_ceiling_moss()} else {Ok(t)})\n                    .and_then(|t| if g=="overworld_source_spore_blossom_v33" {t.enable_spore_blossom()} else {Ok(t)})')
 return front+tail
edit('world.rs',world)
