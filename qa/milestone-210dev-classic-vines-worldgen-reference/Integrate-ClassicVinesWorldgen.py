from pathlib import Path
import sys
r=Path(sys.argv[1])/'src'
def one(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b)
def edit(n,fn):
 p=r/n;s=p.read_text(encoding='utf8');p.write_text(fn(s),encoding='utf8')
def moss(s):
 s=one(s,'spore:bool,standalone:bool}','spore:bool,standalone:bool,classic:bool}')
 s=one(s,'spore:false,standalone:false})','spore:false,standalone:false,classic:false})')
 return one(s,'pub fn standalone_enabled(&self)->bool{self.standalone}','pub fn standalone_enabled(&self)->bool{self.standalone}\n pub fn enable_classic(mut self,reference:&mut crate::assets::Reference)->Result<Self,String>{if !self.standalone_enabled(){return Err("Classic vines need v34".into())}validate_classic_vines(reference)?;self.classic=true;Ok(self)}\n pub fn classic_enabled(&self)->bool{self.classic}')
edit('moss_feature.rs',moss)
edit('grass_gen.rs',lambda s:one(s,'(28,"cave_vines")]', '(28,"cave_vines"),(29,"classic_vines_cave_feature")]'))
def terrain(s):
 s=one(s,'pub fn enable_latest(self)->Result<Self>{self.enable_v34()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_standalone_vines_v34";', 'pub fn enable_classic_vines(mut self)->Result<Self>{if !self.moss_gen.as_ref().is_some_and(|g|g.standalone_enabled()){return Err("Classic vines require v34".into())}self.moss_gen=Some(std::sync::Arc::new(crate::moss_feature::MossGen::load(&mut self.reference)?.enable_ceiling(&mut self.reference)?.enable_spore(&mut self.reference)?.enable_standalone(&mut self.reference)?.enable_classic(&mut self.reference)?));Ok(self)} pub fn enable_v35(self)->Result<Self>{self.enable_v34()?.enable_classic_vines()} pub fn enable_latest(self)->Result<Self>{self.enable_v35()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_classic_vines_v35";')
 s=one(s,'if self.moss_gen.as_ref().is_some_and(|g|g.standalone_enabled()){Self::LATEST_GENERATOR}', 'if self.moss_gen.as_ref().is_some_and(|g|g.classic_enabled()){Self::LATEST_GENERATOR}else if self.moss_gen.as_ref().is_some_and(|g|g.standalone_enabled()){ "overworld_source_standalone_vines_v34" }')
 s=one(s,'if self.moss_gen.as_ref().is_some_and(|m|m.standalone_enabled()){536870911}', 'if self.moss_gen.as_ref().is_some_and(|m|m.classic_enabled()){1073741823}else if self.moss_gen.as_ref().is_some_and(|m|m.standalone_enabled()){536870911}')
 a='self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));writes.extend(cells);\n }}\n if i==7';b='''self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));writes.extend(cells);
 }
 if i==0&&moss.classic_enabled()&&grass_mask&(1u32<<29)!=0{
 let bit=29usize;r.feature_seed(d,36,9);let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
 let(placed,cells)=crate::moss_feature::classic_vines_placed((k.0*16,k.1*16),&mut r,&base,&mut |p|g.biome(bit,self.biomes.get([p.0,p.1,p.2])))?;
 self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));writes.extend(cells);
 }}
 if i==7''';s=one(s,a,b)
 line=next(l for l in s.splitlines() if 'fn source_standalone_vines_worldgen_combined_when_supplied()' in l);test=line.replace('source_standalone_vines_worldgen_combined_when_supplied','source_classic_vines_worldgen_combined_when_supplied').replace('XYO_STANDALONE_VINES_WORLDGEN_REFERENCE','XYO_CLASSIC_VINES_WORLDGEN_REFERENCE').replace('standalone-vines-lush','classic-vines-lush').replace('standalone-vines-pale','classic-vines-pale').replace('enable_v34()','enable_v35()').replace('[44,45,46,47,49,48,22,21,23,17,33,30,35,31][i-15]','[44,45,46,47,49,48,22,21,23,17,33,30,35,31,36][i-15]').replace('mut spores,mut vines)=(0,0,0,0,0,0);','mut spores,mut vines,mut classic)=(0,0,0,0,0,0,0);').replace('if p[5].starts_with("Block{minecraft:cave_vines")','if p[5].starts_with("Block{minecraft:vine}"){classic+=1;}if p[5].starts_with("Block{minecraft:cave_vines")').replace('&&vines>0);println!("source_standalone_worldgen_vine_states={vines} spore_states={spores}");','&&vines>0&&classic>0);println!("source_classic_worldgen_vine_states={classic} standalone_vine_states={vines} spore_states={spores}");');assert test!=line;s+='\n'+test+'\n';return s
edit('worldgen.rs',terrain)
def world(s):
 a=s.index('fn source_ceiling_moss_v32_migration_when_supplied');front=s[:a];tail=s[a:];front=front.replace('| "overworld_source_standalone_vines_v34"','| "overworld_source_standalone_vines_v34" | "overworld_source_classic_vines_v35"').replace('|"overworld_source_standalone_vines_v34")','|"overworld_source_standalone_vines_v34"|"overworld_source_classic_vines_v35")');front=one(front,'.and_then(|t| if g=="overworld_source_standalone_vines_v34" {t.enable_standalone_vines()} else {Ok(t)})','.and_then(|t| if matches!(g,"overworld_source_standalone_vines_v34"|"overworld_source_classic_vines_v35") {t.enable_standalone_vines()} else {Ok(t)})\n                    .and_then(|t| if g=="overworld_source_classic_vines_v35" {t.enable_classic_vines()} else {Ok(t)})');return front+tail
edit('world.rs',world)
