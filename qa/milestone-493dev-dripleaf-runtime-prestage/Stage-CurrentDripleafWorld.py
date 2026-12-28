from pathlib import Path
p=Path('qa/milestone-493dev-dripleaf-runtime-prestage/native-run/src')
def one(s,a,b):
 assert s.count(a)==1,(a[:100],s.count(a))
 return s.replace(a,b)
def edit(n,f):
 a=p/n;s=a.read_text(encoding='utf8');a.write_text(f(s),encoding='utf8')
def world(s):
 s=one(s,'        || b == crate::hanging_roots::DIRT\n}','        || b == crate::hanging_roots::DIRT\n        || crate::dripleaf_runtime::is(b)\n        || b == crate::redstone_power::BLOCK\n}')
 s=one(s,'            crate::hanging_roots::DIRT,\n        ])','            crate::hanging_roots::DIRT,\n        ])\n        .chain(crate::big_dripleaf::HEAD..=crate::small_dripleaf::END)\n        .chain([crate::redstone_power::BLOCK])')
 s=one(s,'pub const CATALOG: [NativeId; 168]','pub const CATALOG: [NativeId; 171]')
 s=one(s,'    crate::hanging_roots::DIRT,\n];','    crate::hanging_roots::DIRT,\n    crate::small_dripleaf::ITEM,crate::big_dripleaf::ITEM,crate::redstone_power::BLOCK,\n];')
 s=one(s,'pub fn generic_cube_key(b: NativeId) -> Option<String> {','''pub fn generic_cube_key(b: NativeId) -> Option<String> {
    if b==crate::redstone_power::BLOCK{return Some("cube/redstone_block".into())}
    if crate::dripleaf_runtime::is(b){return Some(format!("cube/dripleaf/{b}"))}
    if b==crate::small_dripleaf::ITEM{return Some(format!("cube/dripleaf/{}",crate::small_dripleaf::Small{facing:0,upper:true,wet:false}.encode()))}
    if b==crate::big_dripleaf::ITEM{return Some(format!("cube/dripleaf/{}",crate::big_dripleaf::Big{facing:0,tilt:Some(crate::big_dripleaf::Tilt::None),wet:false}.encode()))}
''')
 s=one(s,'        || crate::hanging_roots::wet(b)\n    {','        || crate::hanging_roots::wet(b)\n        || crate::dripleaf_runtime::wet(b)\n    {')
 s=one(s,'pub fn bounds(b: NativeId) -> Option<([f32; 3], [f32; 3])> {','''pub fn bounds(b: NativeId) -> Option<([f32; 3], [f32; 3])> {
    if b==crate::redstone_power::BLOCK{return Some(([0.;3],[1.;3]))}
    if crate::small_dripleaf::Small::decode(b).is_some(){return Some(crate::small_dripleaf::selection())}
    if let Some(s)=crate::big_dripleaf::Big::decode(b){let boxes=s.shapes().0;let mut a=boxes[0];for b in boxes{for i in 0..3{a.0[i]=a.0[i].min(b.0[i]);a.1[i]=a.1[i].max(b.1[i]);}}return Some(a)}
''')
 # only ordinary solid check and collision query are distinct, retain exact new contextual mud/powder and client read routes.
 a='if b == crate::spore_blossom::BLOCK || crate::hanging_roots::is_root(b) {\n        return false;';s=one(s,a,'if b == crate::spore_blossom::BLOCK || crate::hanging_roots::is_root(b)||crate::dripleaf_runtime::is(b) {\n        return false;')
 s=one(s,'            && !crate::hanging_roots::is_root(b)','            && !crate::hanging_roots::is_root(b) && !crate::dripleaf_runtime::is(b)')
 s=one(s,'        if crate::hanging_roots::is_root(b){let mut out=[None;8];','        if crate::small_dripleaf::Small::decode(b).is_some(){let mut out=[None;8];out[0]=Some(crate::small_dripleaf::selection());return out;}if let Some(s)=crate::big_dripleaf::Big::decode(b){let mut out=[None;8];for(i,b)in s.shapes().0.into_iter().enumerate(){out[i]=Some(b);}return out;}\n        if crate::hanging_roots::is_root(b){let mut out=[None;8];')
 s=one(s,'        if b == crate::spore_blossom::BLOCK || crate::hanging_roots::is_root(b) {\n            return [None; 8];','        if crate::small_dripleaf::Small::decode(b).is_some(){return [None;8]}if let Some(s)=crate::big_dripleaf::Big::decode(b){let mut out=[None;8];for(i,b)in s.shapes().1.into_iter().enumerate(){out[i]=Some(b);}return out;}\n        if b == crate::spore_blossom::BLOCK || crate::hanging_roots::is_root(b) {\n            return [None; 8];')
 s=one(s,'            if crate::hanging_roots::is_root(id) {','            if crate::dripleaf_runtime::is(id){crate::dripleaf_runtime::neighbor(self,v,id,p);}\n            if crate::hanging_roots::is_root(id) {')
 s=one(s,'            } else if target == crate::hanging_roots::DIRT {','            } else if crate::dripleaf_runtime::is(target){if !crate::dripleaf_runtime::fertilize(self,h.block){return false}} else if target == crate::hanging_roots::DIRT {')
 s=one(s,'        if held == crate::hanging_roots::ITEM {','        if held==crate::small_dripleaf::ITEM||held==crate::big_dripleaf::ITEM{return crate::dripleaf_runtime::place(self,p,h.block,h.face,held==crate::small_dripleaf::ITEM)}\n        if held == crate::hanging_roots::ITEM {')
 s=one(s,'                } else if crate::hanging_roots::is_root(b) {','                } else if crate::dripleaf_runtime::is(b){crate::dripleaf_runtime::with_water(b,false).unwrap()} else if crate::hanging_roots::is_root(b) {')
 s=one(s,'|| crate::hanging_roots::is_root(self.get(h.block.0, h.block.1, h.block.2)))','|| crate::hanging_roots::is_root(self.get(h.block.0, h.block.1, h.block.2))||crate::dripleaf_runtime::is(self.get(h.block.0,h.block.1,h.block.2)))')
 s=one(s,'|| crate::hanging_roots::wet(self.get(h.block.0, h.block.1, h.block.2))','|| crate::hanging_roots::wet(self.get(h.block.0, h.block.1, h.block.2))||crate::dripleaf_runtime::wet(self.get(h.block.0,h.block.1,h.block.2))')
 s=one(s,'            if crate::cave_vines::kind(b) == Some(kind) {','            if kind==crate::big_dripleaf::STEM||kind==crate::big_dripleaf::HEAD{crate::dripleaf_runtime::tick(self,p,kind);continue;}\n            if crate::cave_vines::kind(b) == Some(kind) {')
 return s
edit('world.rs',world)
edit('palette.rs',lambda s:one(one(s,'||b==crate::hanging_roots::DIRT{return','||b==crate::hanging_roots::DIRT||crate::dripleaf_runtime::is(b)||b==crate::redstone_power::BLOCK{return'),'pub fn gameplay(s:&State)->Option<NativeId>{','pub fn gameplay(s:&State)->Option<NativeId>{if s.name=="minecraft:redstone_block"&&s.properties.is_empty(){return Some(crate::redstone_power::BLOCK)}if let Some(b)=crate::small_dripleaf::Small::state_id(s).or_else(||crate::big_dripleaf::Big::state_id(s)){return Some(b)}'))
edit('assets.rs',lambda s:one(s,'.chain([crate::spore_blossom::BLOCK,crate::hanging_roots::DRY,crate::hanging_roots::DIRT])','.chain([crate::spore_blossom::BLOCK,crate::hanging_roots::DRY,crate::hanging_roots::DIRT]).chain(crate::big_dripleaf::HEAD..=crate::small_dripleaf::END).chain([crate::redstone_power::BLOCK])'))
edit('fluid.rs',lambda s:one(s,'    if crate::hanging_roots::is_root(block){','    if crate::dripleaf_runtime::is(block){if item!=WATER_BUCKET{return None}return crate::dripleaf_runtime::with_water(block,!water_evaporates||crate::dripleaf_runtime::wet(block))}\n    if crate::hanging_roots::is_root(block){'))
edit('oak_leaves.rs',lambda s:one(one(s,' pub fn insert_loaded(&mut self,',' pub fn schedule_kind(&mut self,p:Pos,kind:NativeId,delay:u64){assert!(delay>0);if self.positions.insert((p,kind)){let key=(self.tick+delay,self.seq);self.seq+=1;assert!(self.pending.insert(key,(p,kind)).is_none());}}\n pub fn insert_loaded(&mut self,'),'|crate::cave_vines::START|crate::cave_vines::END)||self.positions','|crate::cave_vines::START|crate::cave_vines::END|crate::big_dripleaf::HEAD|crate::big_dripleaf::STEM)||self.positions'))
print('DRIPLEAF_WORLD_STATE_SUPPORT_AND_TYPED_TICK_PRESTAGED')
