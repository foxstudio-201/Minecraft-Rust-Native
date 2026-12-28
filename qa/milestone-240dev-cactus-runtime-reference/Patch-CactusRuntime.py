from pathlib import Path
p=Path(__file__).parent/'native-run/src'
def edit(n,fn):
 f=p/n;s=f.read_text();t=fn(s);assert t!=s,n;f.write_text(t,encoding='utf8',newline='\n')
def world(s):
 s=s.replace('||crate::sugar_cane::is(b)\n','||crate::sugar_cane::is(b)||crate::cactus::is(b)\n',1).replace('.chain(crate::sugar_cane::START..=crate::sugar_cane::END)','.chain(crate::sugar_cane::START..=crate::sugar_cane::END).chain(crate::cactus::START..=crate::cactus::FLOWER)',1)
 s=s.replace('crate::redstone_power::BLOCK,crate::sugar_cane::ITEM,','crate::redstone_power::BLOCK,crate::sugar_cane::ITEM,crate::cactus::ITEM,crate::cactus::FLOWER_ITEM,',1)
 s=s.replace('pub fn generic_cube_key(b: NativeId) -> Option<String> {','pub fn generic_cube_key(b: NativeId) -> Option<String> {\n if crate::cactus::is_cactus(b)||b==crate::cactus::ITEM{return Some("cube/cactus".into())}if b==crate::cactus::FLOWER||b==crate::cactus::FLOWER_ITEM{return Some("cube/cactus_flower".into())}',1)
 s=s.replace('||crate::sugar_cane::is(b){return false}','||crate::sugar_cane::is(b)||crate::cactus::is(b){return false}',1)
 s=s.replace('if crate::sugar_cane::is(id){crate::sugar_cane::neighbor(self,v,id);}','if crate::sugar_cane::is(id){crate::sugar_cane::neighbor(self,v,id);}if crate::cactus::is(id){crate::cactus::neighbor(self,v,id);}',1)
 s=s.replace('if crate::sugar_cane::is(b){let mut out=[None;8];out[0]=Some(crate::sugar_cane::selection());return out;}','if crate::cactus::is(b){let mut out=[None;8];out[0]=crate::cactus::selection(b);return out;}if crate::sugar_cane::is(b){let mut out=[None;8];out[0]=Some(crate::sugar_cane::selection());return out;}',1)
 s=s.replace('if crate::sugar_cane::is(b){return [None;8]}','if crate::cactus::is(b){let mut out=[None;8];out[0]=crate::cactus::collision(b);return out;}if crate::sugar_cane::is(b){return [None;8]}',1)
 s=s.replace('if held==crate::sugar_cane::ITEM{return crate::sugar_cane::place(self,h.block,h.face)}','if held==crate::cactus::ITEM||held==crate::cactus::FLOWER_ITEM{return crate::cactus::place(self,h.block,h.face,held)}if held==crate::sugar_cane::ITEM{return crate::sugar_cane::place(self,h.block,h.face)}',1)
 s=s.replace('if kind==crate::sugar_cane::START{','if kind==crate::cactus::START{crate::cactus::scheduled(self,p);continue;}if kind==crate::sugar_cane::START{',1)
 s=s.replace('||crate::sugar_cane::is(b))','||crate::sugar_cane::is(b)||crate::cactus::is_cactus(b))').replace('||crate::sugar_cane::is(b)\n','||crate::sugar_cane::is(b)||crate::cactus::is_cactus(b)\n')
 s=s.replace('if crate::sugar_cane::is(state){crate::sugar_cane::random_at(self,p);continue;}','if crate::cactus::is_cactus(state){crate::cactus::random_at(self,p,&mut rng);continue;}if crate::sugar_cane::is(state){crate::sugar_cane::random_at(self,p);continue;}',1)
 s=s.replace('if crate::sugar_cane::is(state){changes+=usize::from(crate::sugar_cane::random_at(self,p));continue;}','if crate::cactus::is_cactus(state){changes+=usize::from(crate::cactus::random_at(self,p,&mut rng));continue;}if crate::sugar_cane::is(state){changes+=usize::from(crate::sugar_cane::random_at(self,p));continue;}',1)
 return s
edit('world.rs',world)
edit('palette.rs',lambda s:s.replace('if crate::lichen::is_lichen(b)||','if crate::cactus::is(b)||crate::lichen::is_lichen(b)||',1).replace('pub fn gameplay(s:&State)->Option<NativeId>{','pub fn gameplay(s:&State)->Option<NativeId>{if let Some(b)=crate::cactus::state_id(s){return Some(b)}',1))
edit('craft.rs',lambda s:s.replace('"stick" => Some(STICK),','"cactus"=>Some(crate::cactus::ITEM),"cactus_flower"=>Some(crate::cactus::FLOWER_ITEM),"stick" => Some(STICK),',1))
edit('oak_leaves.rs',lambda s:s.replace('kind==crate::sugar_cane::START','kind==crate::sugar_cane::START||kind==crate::cactus::START').replace('|crate::sugar_cane::START','|crate::sugar_cane::START|crate::cactus::START'))
edit('flat.rs',lambda s:s.replace('||id==crate::sugar_cane::ITEM','||id==crate::sugar_cane::ITEM||id==crate::cactus::FLOWER_ITEM',1).replace('(crate::sugar_cane::ITEM,"sugar_cane"),','(crate::sugar_cane::ITEM,"sugar_cane"),(crate::cactus::FLOWER_ITEM,"cactus_flower"),',1).replace('crate::sugar_cane::ITEM=>Some(339),','crate::sugar_cane::ITEM=>Some(339),crate::cactus::ITEM=>Some(429),crate::cactus::FLOWER_ITEM=>Some(430),',1))
