from pathlib import Path
import hashlib,re,sys
q=Path(sys.argv[1]);r=Path(sys.argv[2])/'src';old=q/'milestone-198dev-spore-blossom-reference';new=q/'milestone-211dev-azalea-leaf-lifecycle-reference'
def one(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b)
def edit(n,fn):
 p=r/n;s=p.read_text(encoding='utf8');p.write_text(fn(s),encoding='utf8')
def oak(s):
 s=one(s,'return crate::birch_tree::leaf_profile(b).or_else(||crate::spruce_tree::leaf_profile(b))','return crate::birch_tree::leaf_profile(b).or_else(||crate::spruce_tree::leaf_profile(b)).or_else(||crate::azalea_leaf::profile(b))')
 s=one(s,'pub fn id_for(old:NativeId,s:Leaf)->NativeId{if crate::spruce_tree::leaf_profile(old).is_some()','pub fn id_for(old:NativeId,s:Leaf)->NativeId{if let Some(flower)=crate::azalea_leaf::species(old){crate::azalea_leaf::id(flower,s)}else if crate::spruce_tree::leaf_profile(old).is_some()')
 s=one(s,'pub fn species(b:NativeId)->Option<NativeId>{if crate::spruce_tree::leaf_profile(b).is_some()','pub fn species(b:NativeId)->Option<NativeId>{if let Some(flower)=crate::azalea_leaf::species(b){Some(if flower{crate::azalea_leaf::FLOWER_END}else{crate::azalea_leaf::END})}else if crate::spruce_tree::leaf_profile(b).is_some()')
 s=one(s,'LEAVES|crate::birch_tree::LEAF_END|crate::spruce_tree::LEAF_END|crate::farmland_neighbor::KIND','LEAVES|crate::birch_tree::LEAF_END|crate::spruce_tree::LEAF_END|crate::azalea_leaf::END|crate::azalea_leaf::FLOWER_END|crate::farmland_neighbor::KIND');return s
edit('oak_leaves.rs',oak)
def palette(s):return one(s,'pub fn gameplay(s:&State)->Option<NativeId>{','pub fn gameplay(s:&State)->Option<NativeId>{if let Some(id)=crate::azalea_leaf::state_id(&s.name,&s.properties){return Some(id)}')
edit('palette.rs',palette)
def world(s):
 s=one(s,'.chain([crate::spore_blossom::BLOCK])\n}', '.chain([crate::spore_blossom::BLOCK])\n        .chain(crate::azalea_leaf::START..=crate::azalea_leaf::FLOWER_END)\n}')
 s=one(s,'pub const CATALOG: [NativeId; 164]','pub const CATALOG: [NativeId; 166]')
 s=one(s,'    crate::spore_blossom::ITEM,\n];','    crate::spore_blossom::ITEM,\n    crate::azalea_leaf::END,\n    crate::azalea_leaf::FLOWER_END,\n];')
 s=one(s,'pub fn generic_cube_key(b: NativeId) -> Option<String> {','pub fn generic_cube_key(b: NativeId) -> Option<String> {\n    if let Some(flower)=crate::azalea_leaf::species(b){return Some(if flower{"cube/flowering_azalea_leaves".into()}else{"cube/azalea_leaves".into()})}')
 s=one(s,'| crate::spruce_tree::LEAF_END\n                                    | crate::spruce_tree::SAPLING_ITEM','| crate::spruce_tree::LEAF_END\n                                    | crate::azalea_leaf::END\n                                    | crate::azalea_leaf::FLOWER_END\n                                    | crate::spruce_tree::SAPLING_ITEM')
 s=one(s,'|| held == crate::spruce_tree::LEAF_END','|| held == crate::spruce_tree::LEAF_END\n            || held == crate::azalea_leaf::END\n            || held == crate::azalea_leaf::FLOWER_END')
 s=one(s,'pub fn leaf_loot_for(&mut self, b: NativeId) -> Vec<ItemStack> {','''pub fn leaf_loot_for(&mut self, b: NativeId) -> Vec<ItemStack> {
        if let Some(flower)=crate::azalea_leaf::species(b){let key=if flower{crate::azalea_leaf::FLOWER_END}else{crate::azalea_leaf::END};let seed=self.seed;let sequence=if flower{"minecraft:blocks/flowering_azalea_leaves"}else{"minecraft:blocks/azalea_leaves"};let rng=self.random_loot.entry(key).or_insert_with(||crate::worldgen::Xoroshiro::keyed_sequence(seed,sequence));return crate::azalea_leaf::loot_roll(flower,rng);}
''');return s
edit('world.rs',world)
edit('craft.rs',lambda s:one(s,'"spruce_log"=>Some(crate::spruce_tree::LOG_Y),','"azalea_leaves"=>Some(crate::azalea_leaf::END),"flowering_azalea_leaves"=>Some(crate::azalea_leaf::FLOWER_END),"spruce_log"=>Some(crate::spruce_tree::LOG_Y),'))
def mining(s):
 s=one(s,'"oak_leaves"|"birch_leaves"|"spruce_leaves" => Some((0.200000003f32, true))','"oak_leaves"|"birch_leaves"|"spruce_leaves"|"azalea_leaves"|"flowering_azalea_leaves" => Some((0.200000003f32, true))')
 s=one(s,'crate::spruce_tree::LEAF_END=>Some("minecraft:blocks/spruce_leaves"),','crate::spruce_tree::LEAF_END=>Some("minecraft:blocks/spruce_leaves"),crate::azalea_leaf::END=>Some("minecraft:blocks/azalea_leaves"),crate::azalea_leaf::FLOWER_END=>Some("minecraft:blocks/flowering_azalea_leaves"),');return s
edit('mining.rs',mining)
# Raw asset path selection; the independent visual overlay has a dedicated source-model guard that will also be updated.
edit('assets.rs', lambda s:one(s,'.chain([crate::spruce_tree::LEAF_END])','.chain([crate::spruce_tree::LEAF_END]).chain([crate::azalea_leaf::END,crate::azalea_leaf::FLOWER_END])'))
# Complete source metadata digest and exact row-count migration (918 playable + 8 additional ice states).
files=['source-ice-decor-shapes.tsv','source-placement-support.tsv','source-lichen-tools.tsv','source-ice-block-profile.tsv','source-decorator-support.tsv','profiles/states.tsv','profiles/ao-states.tsv','profiles/source-weather-height-states.tsv'];pairs=[(hashlib.sha256((old/x).read_bytes()).hexdigest(),hashlib.sha256((new/x).read_bytes()).hexdigest()) for x in files]
for n in ['freeze_gen.rs','ice_decor.rs','ice_placement.rs','precipitation_tick.rs','lichen.rs','ice_block.rs','decorators.rs','lightblocks.rs','weather.rs']:
 p=r/n;s=p.read_text(encoding='utf8');before=s
 for a,b in pairs:s=s.replace(a,b)
 s=re.sub(r'\b862\b','918',s)
 if 'std::env::var("XYO_SPORE_BLOSSOM_REFERENCE")' in s and n in ['freeze_gen.rs','ice_decor.rs','ice_placement.rs','lichen.rs','decorators.rs','ice_block.rs']:
  s=s.replace('std::env::var("XYO_SPORE_BLOSSOM_REFERENCE")','std::env::var("XYO_AZALEA_LEAF_REFERENCE").or_else(|_|std::env::var("XYO_SPORE_BLOSSOM_REFERENCE"))')
 if n=='ice_block.rs':s=s.replace('map.len()!=870','map.len()!=926').replace('m.len(),870','m.len(),926').replace('source_ice_profiles=870','source_ice_profiles=926')
 if s!=before:p.write_text(s,encoding='utf8')
