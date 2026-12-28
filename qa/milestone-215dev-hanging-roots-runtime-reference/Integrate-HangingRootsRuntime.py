from pathlib import Path
import re,hashlib,sys
qa=Path(sys.argv[1]);r=Path(sys.argv[2])/'src'
def one(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b)
def edit(n,fn):
 p=r/n;s=p.read_text(encoding='utf-8-sig');p.write_text(fn(s),encoding='utf8')
def world(s):
 s=one(s,'|| b==crate::spore_blossom::BLOCK','|| b==crate::spore_blossom::BLOCK||crate::hanging_roots::is_root(b)||b==crate::hanging_roots::DIRT')
 s=one(s,'.chain([crate::spore_blossom::BLOCK])','.chain([crate::spore_blossom::BLOCK,crate::hanging_roots::WET,crate::hanging_roots::DRY,crate::hanging_roots::DIRT])')
 s=one(s,'pub const CATALOG: [NativeId; 166]','pub const CATALOG: [NativeId; 168]')
 s=one(s,'    crate::azalea_leaf::FLOWER_END,\n];','    crate::azalea_leaf::FLOWER_END,\n    crate::hanging_roots::ITEM,\n    crate::hanging_roots::DIRT,\n];')
 s=one(s,'pub fn generic_cube_key(b: NativeId) -> Option<String> {','pub fn generic_cube_key(b: NativeId) -> Option<String> {\n if crate::hanging_roots::is_root(b)||b==crate::hanging_roots::ITEM{return Some("cube/hanging_roots".into())}if b==crate::hanging_roots::DIRT{return Some("cube/rooted_dirt".into())}')
 s=one(s,'        || crate::oak_leaves::profile(b).is_some_and(|p| p.wet)\n    {','        || crate::oak_leaves::profile(b).is_some_and(|p| p.wet)||crate::hanging_roots::wet(b)\n    {')
 s=one(s,'        crate::spore_blossom::BLOCK => Some(crate::spore_blossom::selection()),','        crate::spore_blossom::BLOCK => Some(crate::spore_blossom::selection()),\n        crate::hanging_roots::DRY|crate::hanging_roots::WET=>Some(crate::hanging_roots::selection()),\n        crate::hanging_roots::DIRT=>Some(([0.;3],[1.;3])),')
 s=one(s,'if b==crate::spore_blossom::BLOCK{return false}','if b==crate::spore_blossom::BLOCK||crate::hanging_roots::is_root(b){return false}')
 s=one(s,'&& b!=crate::spore_blossom::BLOCK','&& b!=crate::spore_blossom::BLOCK&&!crate::hanging_roots::is_root(b)')
 s=one(s,'if b==crate::spore_blossom::BLOCK{let mut out=[None;8];','if crate::hanging_roots::is_root(b){let mut out=[None;8];out[0]=Some(crate::hanging_roots::selection());return out;}\n        if b==crate::spore_blossom::BLOCK{let mut out=[None;8];')
 s=one(s,'if b==crate::spore_blossom::BLOCK{return [None;8]}','if b==crate::spore_blossom::BLOCK||crate::hanging_roots::is_root(b){return [None;8]}')
 s=one(s,'            if crate::spore_blossom::lost_support','            if crate::hanging_roots::is_root(id){if let Ok((next,tick))=crate::hanging_roots::update(id,self.get(v.0,v.1+1,v.2),dy==-1){if next==AIR{self.set(v,if crate::hanging_roots::wet(id){WATER_START}else{AIR});}else if tick{self.schedule_fluid(v,crate::fluid::FluidKind::Water);}}}\n            if crate::spore_blossom::lost_support')
 s=one(s,'            } else if crate::moss::is_moss(target) {','            } else if target==crate::hanging_roots::DIRT {\n                if !crate::hanging_roots::fertilize(self,h.block){return false;}\n            } else if crate::moss::is_moss(target) {')
 s=one(s,'        if held==crate::spore_blossom::ITEM','        if held==crate::hanging_roots::ITEM{return crate::hanging_roots::place(self,h.block,h.face)}\n        if held==crate::spore_blossom::ITEM')
 s=one(s,'                } else if crate::oak_leaves::is_leaf(b) {\n                    crate::oak_leaves::with_water(b, false).unwrap()','                } else if crate::hanging_roots::is_root(b) {\n                    crate::hanging_roots::DRY\n                } else if crate::oak_leaves::is_leaf(b) {\n                    crate::oak_leaves::with_water(b, false).unwrap()')
 s=one(s,'|| crate::oak_leaves::is_leaf(self.get(h.block.0, h.block.1, h.block.2)))','|| crate::oak_leaves::is_leaf(self.get(h.block.0, h.block.1, h.block.2))||crate::hanging_roots::is_root(self.get(h.block.0,h.block.1,h.block.2)))')
 s=one(s,'|| crate::oak_leaves::profile(self.get(h.block.0, h.block.1, h.block.2))\n                        .is_some_and(|p| p.wet)','|| crate::oak_leaves::profile(self.get(h.block.0, h.block.1, h.block.2))\n                        .is_some_and(|p| p.wet)||crate::hanging_roots::wet(self.get(h.block.0,h.block.1,h.block.2))')
 return s
edit('world.rs',world)
edit('palette.rs',lambda s:one(one(s,'||b==crate::spore_blossom::BLOCK{return','||b==crate::spore_blossom::BLOCK||crate::hanging_roots::is_root(b)||b==crate::hanging_roots::DIRT{return'),'pub fn gameplay(s:&State)->Option<NativeId>{','pub fn gameplay(s:&State)->Option<NativeId>{if let Some(id)=crate::hanging_roots::state_id(s){return Some(id)}'))
edit('assets.rs',lambda s:one(s,'.chain([crate::spore_blossom::BLOCK])','.chain([crate::spore_blossom::BLOCK,crate::hanging_roots::DRY,crate::hanging_roots::DIRT])'))
edit('flat.rs',lambda s:one(one(one(s,'id==crate::cave_vines::BERRY_ITEM||','id==crate::cave_vines::BERRY_ITEM||id==crate::hanging_roots::ITEM||'),'[(crate::cave_vines::BERRY_ITEM,"glow_berries"),','[(crate::hanging_roots::ITEM,"hanging_roots"),(crate::cave_vines::BERRY_ITEM,"glow_berries"),'),'crate::cave_vines::BERRY_ITEM=>Some(1552),','crate::hanging_roots::ITEM=>Some(349),crate::cave_vines::BERRY_ITEM=>Some(1552),'))
edit('fluid.rs',lambda s:one(s,'    if crate::oak_leaves::is_leaf(block){','    if crate::hanging_roots::is_root(block){if item!=WATER_BUCKET{return None}return Some(if water_evaporates{block}else{crate::hanging_roots::WET})}\n    if crate::oak_leaves::is_leaf(block){'))
def mining(s):
 s=one(s,'"spore_blossom"|"cave_vines"|"cave_vines_plant"=>Some((0.,true)),','"hanging_roots"|"spore_blossom"|"cave_vines"|"cave_vines_plant"=>Some((0.,true)),"rooted_dirt"=>Some((0.5,true)),')
 s=one(s,'spore_blossom:bool,','spore_blossom:bool,hanging_roots:bool,')
 s=one(s,'spore_blossom:crate::spore_blossom::verify_loot(r),','spore_blossom:crate::spore_blossom::verify_loot(r),hanging_roots:crate::hanging_roots::verify_loot(r),')
 s=one(s,'let spore=state==crate::spore_blossom::BLOCK;','let roots=crate::hanging_roots::is_root(state)||state==crate::hanging_roots::DIRT;if roots&&!loot.hanging_roots{self.abort();return false}let spore=state==crate::spore_blossom::BLOCK;')
 s=one(s,'if spore || vine || flower','if roots || spore || vine || flower')
 s=one(s,'||crate::oak_leaves::profile(state).is_some_and(|p|p.wet) {','||crate::oak_leaves::profile(state).is_some_and(|p|p.wet)||crate::hanging_roots::wet(state) {')
 s=one(s,'            if spore{w.spawn_drop','            if roots{let drop=if state==crate::hanging_roots::DIRT{ItemStack::new(state,1)}else{crate::hanging_roots::loot(state,selected.id==crate::lichen::SHEARS)};if drop.id!=AIR{w.spawn_drop(pos,drop);}}\n            if spore{w.spawn_drop')
 return s
edit('mining.rs',mining)
edit('tool.rs',lambda s:one(one(s,'    if matches!(local,"cave_vines"|"cave_vines_plant")','    if local=="hanging_roots"{return Some((1.,true))}if local=="rooted_dirt"&&!shovel(id){return Some((1.,true))}\n    if matches!(local,"cave_vines"|"cave_vines_plant")'),'"coarse_dirt"|"dirt"|"farmland"','"coarse_dirt"|"dirt"|"rooted_dirt"|"farmland"'))
# Exact source hashes and row counts. Preserve all previous data, no fallback.
old=qa/'milestone-211dev-azalea-leaf-lifecycle-reference';new=qa/'milestone-214dev-hanging-roots-reference'
files=['source-ice-decor-shapes.tsv','source-placement-support.tsv','source-lichen-tools.tsv','source-ice-block-profile.tsv','source-decorator-support.tsv','profiles/states.tsv','profiles/ao-states.tsv','profiles/source-weather-height-states.tsv']
pairs=[(hashlib.sha256((old/x).read_bytes()).hexdigest(),hashlib.sha256((new/x).read_bytes()).hexdigest()) for x in files]
for n in ['freeze_gen.rs','ice_decor.rs','ice_placement.rs','precipitation_tick.rs','lichen.rs','ice_block.rs','decorators.rs','lightblocks.rs','weather.rs']:
 p=r/n;s=p.read_text()
 for a,b in pairs:s=s.replace(a,b)
 s=re.sub(r'\b918\b','921',s)
 if n=='ice_block.rs':s=s.replace('926','929')
 if n=='decorators.rs':s=s.replace('boxes.len()!=270','boxes.len()!=272')
 if 'std::env::var("XYO_AZALEA_LEAF_REFERENCE")' in s and n in ['freeze_gen.rs','ice_decor.rs','ice_placement.rs','lichen.rs','decorators.rs','ice_block.rs']:
  s=s.replace('std::env::var("XYO_AZALEA_LEAF_REFERENCE")','std::env::var("XYO_HANGING_ROOTS_REFERENCE").or_else(|_|std::env::var("XYO_AZALEA_LEAF_REFERENCE"))')
 p.write_text(s,encoding='utf8')
print('ROOTS_RUNTIME_PORT_READY')
