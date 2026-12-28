param([Parameter(Mandatory)][string]$SourceDir)
$ErrorActionPreference='Stop';$q=$PSScriptRoot;$d=Join-Path $SourceDir 'src'
function rep([string]$s,[string]$a,[string]$b){if(!$s.Contains($a)){throw "Missing spruce integration anchor: $a"};$s.Replace($a,$b)}
$s=(Get-Content "$q\direct-run\src\spruce_tree.rs" -Raw)+[Environment]::NewLine+(Get-Content "$q\spruce-leaf-runtime-fragment.rs" -Raw);Set-Content "$d\spruce_tree.rs" $s -Encoding utf8
$f="$d\main.rs";Add-Content $f ([Environment]::NewLine+'mod spruce_tree;') -Encoding utf8
$f="$d\oak_leaves.rs";$s=Get-Content $f -Raw
$s=rep $s 'return crate::birch_tree::leaf_profile(b)' 'return crate::birch_tree::leaf_profile(b).or_else(||crate::spruce_tree::leaf_profile(b))'
$s=rep $s 'if crate::birch_tree::leaf_profile(old).is_some(){crate::birch_tree::leaf_id(s)}else{id(s)}' 'if crate::spruce_tree::leaf_profile(old).is_some(){crate::spruce_tree::leaf_id(s)}else if crate::birch_tree::leaf_profile(old).is_some(){crate::birch_tree::leaf_id(s)}else{id(s)}'
$s=rep $s '||crate::birch_tree::log(b){0}' '||crate::birch_tree::log(b)||crate::spruce_tree::log(b){0}'
$s=rep $s 'pub fn species(b:NativeId)->Option<NativeId>{if crate::birch_tree' 'pub fn species(b:NativeId)->Option<NativeId>{if crate::spruce_tree::leaf_profile(b).is_some(){Some(crate::spruce_tree::LEAF_END)}else if crate::birch_tree'
$s=rep $s 'matches!(kind,LEAVES|crate::birch_tree::LEAF_END)' 'matches!(kind,LEAVES|crate::birch_tree::LEAF_END|crate::spruce_tree::LEAF_END)'
Set-Content $f $s -Encoding utf8
$f="$d\assets.rs";$s=Get-Content $f -Raw
$s=rep $s 'cases.push(("birch_sapling".into(),"birch_sapling",props(&[("stage","0")])));' 'cases.push(("birch_sapling".into(),"birch_sapling",props(&[("stage","0")])));cases.push(("spruce_sapling".into(),"spruce_sapling",props(&[("stage","0")])));'
$s=rep $s '.chain([crate::birch_tree::LEAF_END])' '.chain([crate::birch_tree::LEAF_END]).chain(crate::spruce_tree::LOG_X..=crate::spruce_tree::LOG_Z).chain([crate::spruce_tree::LEAF_END])'
$s=rep $s 'if crate::birch_tree::leaf_profile(b).is_some(){[128,167,85]}else{grass}' 'if crate::spruce_tree::leaf_profile(b).is_some(){[97,153,97]}else if crate::birch_tree::leaf_profile(b).is_some(){[128,167,85]}else{grass}'
Set-Content $f $s -Encoding utf8
$f="$d\palette.rs";$s=Get-Content $f -Raw
$s=rep $s '||crate::birch_tree::is_playable(b){return crate::source_c' '||crate::birch_tree::is_playable(b)||crate::spruce_tree::is_playable(b){return crate::source_c'
$s=rep $s 'pub fn gameplay(s:&State)->Option<NativeId>{if matches!(s.name.as_str(),"minecraft:birch_log"' 'pub fn gameplay(s:&State)->Option<NativeId>{if matches!(s.name.as_str(),"minecraft:spruce_log"|"minecraft:spruce_leaves"|"minecraft:spruce_sapling"){return crate::source_catalog::installed().ok()?.source_block_id(s).filter(|&b|crate::spruce_tree::is_playable(b))}if matches!(s.name.as_str(),"minecraft:birch_log"'
Set-Content $f $s -Encoding utf8
$f="$d\flat.rs";$s=Get-Content $f -Raw;$s=rep $s '|crate::birch_tree::SAPLING_ITEM|' '|crate::birch_tree::SAPLING_ITEM|crate::spruce_tree::SAPLING_ITEM|';$s=rep $s '(crate::birch_tree::SAPLING_ITEM,"birch_sapling")])' '(crate::birch_tree::SAPLING_ITEM,"birch_sapling"),(crate::spruce_tree::SAPLING_ITEM,"spruce_sapling")])';Set-Content $f $s -Encoding utf8
$f="$d\render.rs";$s=Get-Content $f -Raw;$s=rep $s '|crate::birch_tree::SAPLING_ITEM) {' '|crate::birch_tree::SAPLING_ITEM|crate::spruce_tree::SAPLING_ITEM) {';Set-Content $f $s -Encoding utf8
$f="$d\craft.rs";$s=Get-Content $f -Raw;$s=rep $s '"birch_log"=>Some(crate::birch_tree::LOG_Y),' '"spruce_log"=>Some(crate::spruce_tree::LOG_Y),"spruce_leaves"=>Some(crate::spruce_tree::LEAF_END),"spruce_sapling"=>Some(crate::spruce_tree::SAPLING_ITEM),"birch_log"=>Some(crate::birch_tree::LOG_Y),';Set-Content $f $s -Encoding utf8
$f="$d\mining.rs";$s=Get-Content $f -Raw
$s=rep $s '"oak_log"|"birch_log"' '"oak_log"|"birch_log"|"spruce_log"'
$s=rep $s '"oak_leaves"|"birch_leaves"' '"oak_leaves"|"birch_leaves"|"spruce_leaves"'
$s=rep $s '"oak_sapling"|"birch_sapling"' '"oak_sapling"|"birch_sapling"|"spruce_sapling"'
$s=rep $s 'leaf: bool,birch_leaf:bool,' 'leaf: bool,birch_leaf:bool,spruce_leaf:bool,'
$s=rep $s 'crate::birch_tree::LEAF_END=>Some("minecraft:blocks/birch_leaves"),' 'crate::birch_tree::LEAF_END=>Some("minecraft:blocks/birch_leaves"),crate::spruce_tree::LEAF_END=>Some("minecraft:blocks/spruce_leaves"),'
$s=rep $s '.chain([crate::birch_tree::SAPLING_0,crate::birch_tree::SAPLING_1]) {' '.chain([crate::birch_tree::SAPLING_0,crate::birch_tree::SAPLING_1]).chain(crate::spruce_tree::LOG_X..=crate::spruce_tree::LOG_Z).chain([crate::spruce_tree::SAPLING_0,crate::spruce_tree::SAPLING_1]) {'
$s=rep $s 'birch_leaf:crate::birch_tree::leaf_loot_schema(r),' 'birch_leaf:crate::birch_tree::leaf_loot_schema(r),spruce_leaf:crate::spruce_tree::leaf_loot_schema(r),'
$s=rep $s 'let leaf=if crate::birch_tree::leaf_profile(state).is_some()' 'let leaf=if crate::spruce_tree::leaf_profile(state).is_some(){loot.spruce_leaf}else if crate::birch_tree::leaf_profile(state).is_some()'
$s=rep $s 'if crate::birch_tree::leaf_profile(state).is_some(){crate::birch_tree::LEAF_END}else{LEAVES}' 'crate::oak_leaves::species(state).expect("Correct leaf item species")'
Set-Content $f $s -Encoding utf8
$f="$d\tool.rs";$s=Get-Content $f -Raw
$s=rep $s '"oak_log"|"birch_log"' '"oak_log"|"birch_log"|"spruce_log"'
$s=rep $s '"oak_leaves"|"birch_leaves"' '"oak_leaves"|"birch_leaves"|"spruce_leaves"'
$s=rep $s '"oak_sapling" | "birch_sapling"' '"oak_sapling" | "birch_sapling" | "spruce_sapling"'
Set-Content $f $s -Encoding utf8
$f="$d\world.rs";$s=Get-Content $f -Raw
$s=rep $s '||crate::birch_tree::is_playable(b)}' '||crate::birch_tree::is_playable(b)||crate::spruce_tree::is_playable(b)}'
$s=rep $s '.chain([crate::birch_tree::SAPLING_0,crate::birch_tree::SAPLING_1])}' '.chain([crate::birch_tree::SAPLING_0,crate::birch_tree::SAPLING_1]).chain(crate::spruce_tree::LOG_X..=crate::spruce_tree::LOG_Z).chain(crate::spruce_tree::LEAF_START..=crate::spruce_tree::LEAF_END).chain([crate::spruce_tree::SAPLING_0,crate::spruce_tree::SAPLING_1])}'
$s=rep $s 'pub fn generic_cube_key(b: NativeId) -> Option<String> {if crate::birch_tree' 'pub fn generic_cube_key(b: NativeId) -> Option<String> {if crate::spruce_tree::leaf_profile(b).is_some(){return Some("cube/spruce_leaves".into())} if crate::spruce_tree::log(b){return Some(format!("cube/spruce_log/axis={}",["x","y","z"][(b-crate::spruce_tree::LOG_X)as usize]))}if crate::birch_tree'
$s=rep $s 'crate::birch_tree::LOG_Y,crate::birch_tree::LEAF_END,crate::birch_tree::SAPLING_ITEM' 'crate::birch_tree::LOG_Y,crate::birch_tree::LEAF_END,crate::birch_tree::SAPLING_ITEM,crate::spruce_tree::LOG_Y,crate::spruce_tree::LEAF_END,crate::spruce_tree::SAPLING_ITEM'
$s=rep $s '||crate::birch_sapling::is_sapling(b)' '||crate::birch_sapling::is_sapling(b)||crate::spruce_tree::is_sapling(b)'
$s=rep $s 'pub fn fertilize_oak_sapling(&mut self,p:Pos)->bool{' 'pub fn fertilize_oak_sapling(&mut self,p:Pos)->bool{if crate::spruce_tree::is_sapling(self.get(p.0,p.1,p.2)){return false} // Source spruce sapling growth (including giant 2x2) is deferred; never substitute oak.'
$s=rep $s 'if crate::birch_sapling::is_sapling(above){crate::birch_tree::SAPLING_ITEM}else{OAK_SAPLING_ITEM}' 'if crate::spruce_tree::is_sapling(above){crate::spruce_tree::SAPLING_ITEM}else if crate::birch_sapling::is_sapling(above){crate::birch_tree::SAPLING_ITEM}else{OAK_SAPLING_ITEM}'
$s=rep $s 'crate::birch_tree::SAPLING_0|crate::birch_tree::SAPLING_1=>return Some("birch_sapling".into()),' 'crate::birch_tree::SAPLING_0|crate::birch_tree::SAPLING_1=>return Some("birch_sapling".into()),crate::spruce_tree::SAPLING_0|crate::spruce_tree::SAPLING_1=>return Some("spruce_sapling".into()),'
$s=rep $s 'crate::birch_tree::LOG_Y|crate::birch_tree::LEAF_END|crate::birch_tree::SAPLING_ITEM|' 'crate::birch_tree::LOG_Y|crate::birch_tree::LEAF_END|crate::birch_tree::SAPLING_ITEM|crate::spruce_tree::LOG_Y|crate::spruce_tree::LEAF_END|crate::spruce_tree::SAPLING_ITEM|'
$s=rep $s 'if held==LEAVES||held==crate::birch_tree::LEAF_END{' 'if held==LEAVES||held==crate::birch_tree::LEAF_END||held==crate::spruce_tree::LEAF_END{'
$s=rep $s 'let mut target = if held==crate::birch_tree::SAPLING_ITEM' 'let mut target = if held==crate::spruce_tree::SAPLING_ITEM{crate::spruce_tree::SAPLING_0}else if held==crate::birch_tree::SAPLING_ITEM'
$s=rep $s 'if held==crate::birch_tree::LOG_Y{target=' 'if held==crate::spruce_tree::LOG_Y{target=if h.face.0!=0{crate::spruce_tree::LOG_X}else if h.face.2!=0{crate::spruce_tree::LOG_Z}else{crate::spruce_tree::LOG_Y};}if held==crate::birch_tree::LOG_Y{target='
$s=rep $s 'pub fn leaf_loot_for(&mut self,b:NativeId)->Vec<ItemStack>{if crate::birch_tree::leaf_profile(b).is_some()' 'pub fn leaf_loot_for(&mut self,b:NativeId)->Vec<ItemStack>{if crate::spruce_tree::leaf_profile(b).is_some(){let seed=self.seed;let rng=self.random_loot.entry(crate::spruce_tree::LEAF_END).or_insert_with(||crate::worldgen::Xoroshiro::keyed_sequence(seed,"minecraft:blocks/spruce_leaves"));return crate::spruce_tree::loot_roll(rng)}if crate::birch_tree::leaf_profile(b).is_some()'
$s=rep $s 'fn advance_sapling_with_light(&mut self,p:Pos,rng:&mut crate::farm::FarmRandom,light:&crate::lightblocks::LocalBlockLight)->Result<Option<bool>,String>{let(sky_rain' 'fn advance_sapling_with_light(&mut self,p:Pos,rng:&mut crate::farm::FarmRandom,light:&crate::lightblocks::LocalBlockLight)->Result<Option<bool>,String>{if crate::spruce_tree::is_sapling(self.get(p.0,p.1,p.2)){return Ok(None)}let(sky_rain'
$s=rep $s 'let requests=crate::oak_tree::source_leaf_edge_requests(&tree,' 'let requests=crate::oak_tree::source_tree_edge_tick_requests(&tree,'
$s=rep $s 'for p in requests{let b=self.get(p.0,p.1,p.2);self.leaf_queue.schedule_for(p,b);}' 'for(p,b)in requests{if crate::falling::gravity_block(b){self.falling.schedule(p,b);}else{self.leaf_queue.schedule_for(p,b);}}'
Set-Content $f $s -Encoding utf8
