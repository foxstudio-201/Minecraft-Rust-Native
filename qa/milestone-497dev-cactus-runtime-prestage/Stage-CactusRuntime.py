from pathlib import Path
import hashlib,json,shutil,re
qa=Path(r"D:\dev\26.4.1 Rust\qa");q=qa/"milestone-497dev-cactus-runtime-prestage"
previous=qa/"milestone-496dev-sugar-cane-natural-prestage"/"native-run";original=qa/"milestone-240dev-cactus-runtime-reference"/"native-run"/"src";dest=q/"native-run"
assert not dest.exists();shutil.copytree(previous,dest)
def line(p):return {str(f.relative_to(p)).replace("/","\\"):hashlib.sha256(f.read_bytes()).hexdigest().upper() for f in sorted(p.rglob("*")) if f.is_file()}
(q/"prior-sugar-natural-lineage.json").write_text(json.dumps(line(previous),indent=2))
src=dest/"src";shutil.copyfile(original/"cactus.rs",src/"cactus.rs")
def edit(f, pairs):
 p=src/f;s=p.read_text(encoding="utf-8-sig")
 for old,new in pairs:
  assert s.count(old)==1,(f,old[:120],s.count(old))
  s=s.replace(old,new)
 p.write_text(s)
edit("main.rs",[("mod sugar_cane_feature;","mod sugar_cane_feature;\nmod cactus;")])
edit("palette.rs",[("if crate::lichen::is_lichen(b)||b==crate::dripstone::BLOCK","if crate::cactus::is(b)||crate::lichen::is_lichen(b)||b==crate::dripstone::BLOCK"),("pub fn gameplay(s:&State)->Option<NativeId>{if let Some(b)=crate::sugar_cane::state_id(s)","pub fn gameplay(s:&State)->Option<NativeId>{if let Some(b)=crate::cactus::state_id(s){return Some(b)}if let Some(b)=crate::sugar_cane::state_id(s)")])
edit("flat.rs",[("||id==crate::sugar_cane::ITEM||matches!","||id==crate::sugar_cane::ITEM||id==crate::cactus::FLOWER_ITEM||matches!"),('(crate::sugar_cane::ITEM,"sugar_cane"),','(crate::sugar_cane::ITEM,"sugar_cane"),(crate::cactus::FLOWER_ITEM,"cactus_flower"),'),("crate::sugar_cane::ITEM=>Some(339),","crate::sugar_cane::ITEM=>Some(339),crate::cactus::ITEM=>Some(429),crate::cactus::FLOWER_ITEM=>Some(430),")])
edit("assets.rs",[(".chain([crate::redstone_power::BLOCK,crate::sugar_cane::START])",".chain([crate::redstone_power::BLOCK,crate::sugar_cane::START,crate::cactus::START,crate::cactus::FLOWER])")])
edit("tool.rs",[('if local=="sugar_cane"{return Some((1.,false))}','if matches!(local,"cactus"|"cactus_flower"){return Some((1.,false))}if local=="sugar_cane"{return Some((1.,false))}')])
edit("mining.rs",[('"sugar_cane"|"small_dripleaf"','"cactus"=>Some((0.4,true)),"cactus_flower"=>Some((0.,true)),"sugar_cane"|"small_dripleaf"'),("    sugar_cane:bool,","    sugar_cane:bool,\n    cactus:bool,"),("sugar_cane:crate::sugar_cane::verify(r),","sugar_cane:crate::sugar_cane::verify(r),\n            cactus:crate::cactus::verify_loot(r),"),("let cane=crate::sugar_cane::is(state);","let cactus=crate::cactus::is(state);if cactus&&!loot.cactus{self.abort();return false}let cane=crate::sugar_cane::is(state);"),("if cane || dripleaf || roots","if cactus || cane || dripleaf || roots"),("if cane{w.spawn_drop(pos,ItemStack::new(crate::sugar_cane::ITEM,1));}","if cactus{w.spawn_drop(pos,ItemStack::new(crate::cactus::item(state),1));}if cane{w.spawn_drop(pos,ItemStack::new(crate::sugar_cane::ITEM,1));}")])
# Current save/state, shape, runtime support and placement only; actual contact
# will be implemented separately against source original Survival trace.
p=src/"world.rs";s=p.read_text()
s,n=re.subn(r'(?m)^(\s*\|\| crate::sugar_cane::is\(b\))$',r'\1\n        || crate::cactus::is(b)',s);assert n==2,n
pairs=[
('if crate::sugar_cane::is(b){return Some("cube/sugar_cane".into())}', 'if crate::cactus::is_cactus(b)||b==crate::cactus::ITEM{return Some("cube/cactus".into())}if b==crate::cactus::FLOWER||b==crate::cactus::FLOWER_ITEM{return Some("cube/cactus_flower".into())}if crate::sugar_cane::is(b){return Some("cube/sugar_cane".into())}'),
("crate::redstone_power::BLOCK,crate::sugar_cane::ITEM,","crate::redstone_power::BLOCK,crate::sugar_cane::ITEM,crate::cactus::ITEM,crate::cactus::FLOWER_ITEM,"),
("if crate::sugar_cane::is(b){return Some(crate::sugar_cane::selection())}", "if crate::cactus::is(b){return crate::cactus::selection(b)}if crate::sugar_cane::is(b){return Some(crate::sugar_cane::selection())}"),
("if crate::sugar_cane::is(id){crate::sugar_cane::neighbor(self,v,id);}","if crate::sugar_cane::is(id){crate::sugar_cane::neighbor(self,v,id);}if crate::cactus::is(id){crate::cactus::neighbor(self,v,id);}"),
("if crate::sugar_cane::is(b){let mut out=[None;8];out[0]=Some(crate::sugar_cane::selection());return out;}","if crate::cactus::is(b){let mut out=[None;8];out[0]=crate::cactus::selection(b);return out;}if crate::sugar_cane::is(b){let mut out=[None;8];out[0]=Some(crate::sugar_cane::selection());return out;}"),
("if crate::sugar_cane::is(b){return [None;8]}","if crate::cactus::is(b){let mut out=[None;8];out[0]=crate::cactus::collision(b);return out;}if crate::sugar_cane::is(b){return [None;8]}"),
("if held==crate::sugar_cane::ITEM{return crate::sugar_cane::place(self,h.block,h.face)}","if held==crate::cactus::ITEM||held==crate::cactus::FLOWER_ITEM{return crate::cactus::place(self,h.block,h.face,held)}if held==crate::sugar_cane::ITEM{return crate::sugar_cane::place(self,h.block,h.face)}"),
("if kind==crate::sugar_cane::START{crate::sugar_cane::scheduled(self,p);continue;}","if kind==crate::cactus::START{crate::cactus::scheduled(self,p);continue;}if kind==crate::sugar_cane::START{crate::sugar_cane::scheduled(self,p);continue;}"),
("if crate::sugar_cane::is(state){crate::sugar_cane::random_at(self,p);continue;}","if crate::cactus::is_cactus(state){crate::cactus::random_at(self,p,&mut rng);continue;}if crate::sugar_cane::is(state){crate::sugar_cane::random_at(self,p);continue;}"),
("if crate::sugar_cane::is(state){changes+=usize::from(crate::sugar_cane::random_at(self,p));continue;}","if crate::cactus::is_cactus(state){changes+=usize::from(crate::cactus::random_at(self,p,&mut rng));continue;}if crate::sugar_cane::is(state){changes+=usize::from(crate::sugar_cane::random_at(self,p));continue;}"),
("if stack.id==crate::sugar_cane::ITEM {","if matches!(stack.id,crate::sugar_cane::ITEM|crate::cactus::ITEM|crate::cactus::FLOWER_ITEM) {")
]
for old,new in pairs:
 assert s.count(old)==1,(old,s.count(old));s=s.replace(old,new)
# Three source random-tick candidate expressions, not generic collision or fluid decisions.
s,n=re.subn(r'(crate::cave_vines::decode\(b\)\.is_some_and\(crate::cave_vines::ticking\)\|\|crate::sugar_cane::is\(b\))',r'\1||crate::cactus::is_cactus(b)',s);assert n==3,n
p.write_text(s)
(q/"staged-cactus-runtime-source-lineage.json").write_text(json.dumps(line(dest),indent=2))
print("STAGED cactus direct source code and support only; pending actual player contact, item model source increments, profile tables and exact tests")
