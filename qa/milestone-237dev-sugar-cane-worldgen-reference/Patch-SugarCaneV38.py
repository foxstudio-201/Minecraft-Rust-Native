from pathlib import Path
p=Path('native-run/src')
def update(n,edit):
 f=p/n;s=f.read_text(encoding='utf8'); t=edit(s); assert t!=s,n;f.write_text(t,encoding='utf8',newline='\n')
def grass(s):
 s=s.replace('biomes:BTreeMap<String,u32>','biomes:BTreeMap<String,u64>').replace('let mut mask=0u32','let mut mask=0u64').replace('name:&str)->u32','name:&str)->u64')
 s=s.replace('biomes.insert(name,mask);','for (i,n) in crate::sugar_cane_feature::PLACED_NAMES.iter().enumerate(){if v["features"].get(9).and_then(Value::as_array).is_some_and(|l|l.iter().any(|v|v.as_str()==Some(&format!("minecraft:{n}")))){mask|=1u64<<(32+i);}}biomes.insert(name,mask);')
 return s
def wg(s):
 s=s.replace('source_grass_chunks:std::collections::HashMap<(i32,i32),u32>','source_grass_chunks:std::collections::HashMap<(i32,i32),u64>,sugar_cane_gen:Option<std::sync::Arc<crate::sugar_cane::Spec>>').replace('source_grass_chunks:Default::default(),','source_grass_chunks:Default::default(),sugar_cane_gen:None,')
 s=s.replace('pub fn enable_latest(self)->Result<Self>{self.enable_v37()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_lush_clay_v37";', 'pub fn enable_sugar_cane(mut self)->Result<Self>{if !self.moss_gen.as_ref().is_some_and(|m|m.clay_enabled()){return Err("Sugar cane requires v37".into())}crate::sugar_cane_feature::verify_placed(&mut self.reference)?;self.sugar_cane_gen=Some(std::sync::Arc::new(crate::sugar_cane::Spec::load(&mut self.reference)?));Ok(self)} pub fn enable_v38(self)->Result<Self>{self.enable_v37()?.enable_sugar_cane()} pub fn enable_latest(self)->Result<Self>{self.enable_v38()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_sugar_cane_v38";')
 s=s.replace('if self.moss_gen.as_ref().is_some_and(|g|g.clay_enabled()){Self::LATEST_GENERATOR}','if self.sugar_cane_gen.is_some(){Self::LATEST_GENERATOR}else if self.moss_gen.as_ref().is_some_and(|g|g.clay_enabled()){"overworld_source_lush_clay_v37"}')
 s=s.replace('let mut grass_in_palette=0u32','let mut grass_in_palette=0u64').replace('let mut grass_mask=0u32','let mut grass_mask=0u64').replace('grass_mask&(1u32<<','grass_mask&(1u64<<')
 s=s.replace('g.mask(biome)&if self.moss_gen.as_ref().is_some_and(|m|m.clay_enabled()){u32::MAX}','g.mask(biome)&if self.sugar_cane_gen.is_some(){(1u64<<36)-1}else if self.moss_gen.as_ref().is_some_and(|m|m.clay_enabled()){u32::MAX as u64}')
 needle='            if self.moss_gen.is_some(){self.moss_region_trace.insert(k,moss_region.next_long());}'
 assert s.count(needle)==1
 s=s.replace(needle,'''            if let (Some(spec),Some(g),Some(profile))=(&self.sugar_cane_gen,&grass_gen,&freeze_gen){
                for i in [2usize,1,3,0]{if grass_mask&(1u64<<(32+i))==0{continue}
                  r.feature_seed(d,crate::sugar_cane_feature::PLACED_INDEX[i],9);
                  let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
                  let mut biome=|p:crate::ore_feature::Pos|g.biome(32+i,self.biomes.get([p.0,p.1,p.2]));
                  let (placed,cells)=crate::sugar_cane_feature::placed(i,k,&mut r,&base,&|b|profile.motion_blocking(b),&mut biome,spec)?;
                  self.spruce_tree_trace.insert((k.0,k.1,32+i),(placed,r.next_long()));writes.extend(cells);
                }
            }
'''+needle)
 s=s.replace('&&crate::dripleaf_runtime::is(*b)\n','&&crate::dripleaf_runtime::is(*b)||self.sugar_cane_gen.is_some()&&crate::sugar_cane::is(*b)\n')
 assert 'enable_v38' in s and 'sugar_cane_gen:None' in s and '1u64<<36' in s
 return s
def w(s):
 # add v38 only to restore marker whitelists, not old-v37 test expectations
 before=s[:s.index('#[test]fn source_lush_clay_v37_migration_when_supplied')]; tail=s[len(before):]
 before=before.replace('| "overworld_source_lush_clay_v37"','| "overworld_source_lush_clay_v37" | "overworld_source_sugar_cane_v38"').replace('|"overworld_source_lush_clay_v37"','|"overworld_source_lush_clay_v37"|"overworld_source_sugar_cane_v38"')
 before=before.replace('if g=="overworld_source_lush_clay_v37" {t.enable_lush_clay()} else {Ok(t)})','if matches!(g,"overworld_source_lush_clay_v37"|"overworld_source_sugar_cane_v38") {t.enable_lush_clay()} else {Ok(t)})\n.and_then(|t| if g=="overworld_source_sugar_cane_v38" {t.enable_sugar_cane()} else {Ok(t)})')
 return before+tail
update('grass_gen.rs',grass);update('worldgen.rs',wg);update('world.rs',w)
