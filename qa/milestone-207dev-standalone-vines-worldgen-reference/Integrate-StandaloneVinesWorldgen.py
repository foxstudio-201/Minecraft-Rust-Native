from pathlib import Path
import sys
r=Path(sys.argv[1])/'src'
def one(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b)
def edit(n,fn):
 p=r/n;s=p.read_text(encoding='utf8');p.write_text(fn(s),encoding='utf8')
def moss(s):
 s=one(s,'ceiling:Option<CeilingMoss>,spore:bool}','ceiling:Option<CeilingMoss>,spore:bool,standalone:bool}')
 s=one(s,'profiles,ceiling:None,spore:false})','profiles,ceiling:None,spore:false,standalone:false})')
 return one(s,'pub fn spore_enabled(&self)->bool{self.spore}','pub fn spore_enabled(&self)->bool{self.spore}\n pub fn enable_standalone(mut self,reference:&mut crate::assets::Reference)->Result<Self,String>{if !self.spore_enabled(){return Err("Standalone cave vines need v33".into())}validate_standalone_vines(reference)?;self.standalone=true;Ok(self)}\n pub fn standalone_enabled(&self)->bool{self.standalone}')
edit('moss_feature.rs',moss)
edit('grass_gen.rs',lambda s:one(s,'(27,"spore_blossom")]', '(27,"spore_blossom"),(28,"cave_vines")]'))
def terrain(s):
 s=one(s,'pub fn enable_latest(self)->Result<Self>{self.enable_v33()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_spore_blossom_v33";', 'pub fn enable_standalone_vines(mut self)->Result<Self>{if !self.moss_gen.as_ref().is_some_and(|g|g.spore_enabled()){return Err("Standalone vines require v33".into())}self.moss_gen=Some(std::sync::Arc::new(crate::moss_feature::MossGen::load(&mut self.reference)?.enable_ceiling(&mut self.reference)?.enable_spore(&mut self.reference)?.enable_standalone(&mut self.reference)?));Ok(self)} pub fn enable_v34(self)->Result<Self>{self.enable_v33()?.enable_standalone_vines()} pub fn enable_latest(self)->Result<Self>{self.enable_v34()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_standalone_vines_v34";')
 s=one(s,'if self.moss_gen.as_ref().is_some_and(|g|g.spore_enabled()){Self::LATEST_GENERATOR}', 'if self.moss_gen.as_ref().is_some_and(|g|g.standalone_enabled()){Self::LATEST_GENERATOR}else if self.moss_gen.as_ref().is_some_and(|g|g.spore_enabled()){ "overworld_source_spore_blossom_v33" }')
 s=one(s,'if self.moss_gen.as_ref().is_some_and(|m|m.spore_enabled()){268435455}', 'if self.moss_gen.as_ref().is_some_and(|m|m.standalone_enabled()){536870911}else if self.moss_gen.as_ref().is_some_and(|m|m.spore_enabled()){268435455}')
 marker=' let choice=if i==7{Some((24usize,17,true))}else if i==0{Some((25usize,33,false))}else{None};'
 at=''' if i==0&&moss.standalone_enabled()&&grass_mask&(1u32<<28)!=0{
 let bit=28usize;r.feature_seed(d,31,9);let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
 let(placed,cells)=crate::moss_feature::standalone_cave_vines_placed((k.0*16,k.1*16),&mut r,&base,&mut |p|g.biome(bit,self.biomes.get([p.0,p.1,p.2])))?;
 self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));writes.extend(cells);
 }
''';s=one(s,marker,at+marker)
 line=next(l for l in s.splitlines() if 'fn source_spore_worldgen_combined_when_supplied()' in l);test=line.replace('source_spore_worldgen_combined_when_supplied','source_standalone_vines_worldgen_combined_when_supplied').replace('XYO_SPORE_WORLDGEN_REFERENCE','XYO_STANDALONE_VINES_WORLDGEN_REFERENCE').replace('spore-lush','standalone-vines-lush').replace('spore-pale','standalone-vines-pale').replace('enable_v33()','enable_v34()').replace('[44,45,46,47,49,48,22,21,23,17,33,30,35][i-15]','[44,45,46,47,49,48,22,21,23,17,33,30,35,31][i-15]').replace('mut flower_count,mut spores)=(0,0,0,0,0);','mut flower_count,mut spores,mut vines)=(0,0,0,0,0,0);').replace('if p[5]=="spore_blossom"','if p[5].starts_with("Block{minecraft:cave_vines"){vines+=1;}if p[5]=="spore_blossom"').replace('&&spores>0);println!("source_spore_worldgen_states={spores}");','&&vines>0);println!("source_standalone_worldgen_vine_states={vines} spore_states={spores}");');assert test!=line;s+='\n'+test+'\n';return s
edit('worldgen.rs',terrain)
def world(s):
 a=s.index('fn source_ceiling_moss_v32_migration_when_supplied');front=s[:a];tail=s[a:];front=front.replace('| "overworld_source_spore_blossom_v33"','| "overworld_source_spore_blossom_v33" | "overworld_source_standalone_vines_v34"').replace('|"overworld_source_spore_blossom_v33")','|"overworld_source_spore_blossom_v33"|"overworld_source_standalone_vines_v34")');front=one(front,'.and_then(|t| if g=="overworld_source_spore_blossom_v33" {t.enable_spore_blossom()} else {Ok(t)})','.and_then(|t| if matches!(g,"overworld_source_spore_blossom_v33"|"overworld_source_standalone_vines_v34") {t.enable_spore_blossom()} else {Ok(t)})\n                    .and_then(|t| if g=="overworld_source_standalone_vines_v34" {t.enable_standalone_vines()} else {Ok(t)})');return front+tail
edit('world.rs',world)
