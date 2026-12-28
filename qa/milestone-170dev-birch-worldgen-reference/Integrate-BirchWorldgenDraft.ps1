param([Parameter(Mandatory)] [string]$SourceDir)
$ErrorActionPreference='Stop'
function rep([string]$old,[string]$a,[string]$b){if(!$old.Contains($a)){throw "Missing source anchor: $a"};$old.Replace($a,$b)}
$src=Join-Path $SourceDir 'src'
$f=Join-Path $src 'birch_tree.rs';$s=Get-Content $f -Raw
$start=' pub fn place_birch_placed(&self,tall:bool,origin:(i32,i32),r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,solid_top:&impl Fn(NativeId)->bool,survives:&impl Fn(NativeId)->bool,ocean_floor:&impl Fn(NativeId)->bool,mut biome:impl FnMut(Pos)->bool,min:i32,max:i32)->(bool,BTreeMap<Pos,NativeId>,BTreeMap<Pos,HivePlan>){'
$wrapper=' pub fn place_birch_placed(&self,tall:bool,origin:(i32,i32),r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,solid_top:&impl Fn(NativeId)->bool,survives:&impl Fn(NativeId)->bool,ocean_floor:&impl Fn(NativeId)->bool,biome:impl FnMut(Pos)->bool,min:i32,max:i32)->(bool,BTreeMap<Pos,NativeId>,BTreeMap<Pos,HivePlan>){let(ok,w,h,_)=self.place_birch_placed_trace(tall,origin,r,base,solid_top,survives,ocean_floor,biome,min,max);(ok,w,h)}'
$new=$start.Replace('place_birch_placed(','place_birch_placed_trace(').Replace('BTreeMap<Pos,HivePlan>){','BTreeMap<Pos,HivePlan>,Vec<(Pos,NativeId)>){')
$s=rep $s $start ($wrapper+[Environment]::NewLine+$new)
$s=rep $s 'let mut success=false;for _ in 0..count' 'let mut success=false;let mut requests=Vec::new();for _ in 0..count'
$s=rep $s 'success=true;all.extend(w);' 'success=true;let state=|p|w.get(&p).copied().unwrap_or_else(||read(p));for p in crate::oak_tree::source_leaf_edge_requests(&w,&read){requests.push((p,crate::oak_leaves::species(state(p)).expect("Source requested leaf species")));}all.extend(w);'
$s=rep $s '(success,all,hives)}' '(success,all,hives,requests)}'
Set-Content $f $s -Encoding utf8
$f=Join-Path $src 'grass_gen.rs';$s=Get-Content $f -Raw
$s=rep $s 'mask|=1<<12;' 'mask|=1<<12;'
$needle='biomes.insert(name,mask);'
$s=rep $s $needle 'for (i,n) in [(13,"birch_tall"),(14,"trees_birch")]{if v["features"].get(9).and_then(Value::as_array).is_some_and(|l|l.iter().any(|v|v.as_str()==Some(&format!("minecraft:{n}")))){mask|=1<<i;}}biomes.insert(name,mask);'
Set-Content $f $s -Encoding utf8
$f=Join-Path $src 'worldgen.rs';$s=Get-Content $f -Raw
$s=rep $s 'plains_tree:Option<std::sync::Arc<crate::oak_tree::OakSpec>>,' 'plains_tree:Option<std::sync::Arc<crate::oak_tree::OakSpec>>,birch_tree:Option<std::sync::Arc<crate::birch_tree::BirchSpec>>,birch_tree_trace:std::collections::BTreeMap<(i32,i32,usize),(bool,u64)>,plain_leaf_species:Vec<NativeId>,'
$s=rep $s 'plains_tree:None,plain_tree_trace:Default::default()' 'plains_tree:None,birch_tree:None,birch_tree_trace:Default::default(),plain_leaf_species:Default::default(),plain_tree_trace:Default::default()'
$s=rep $s 'pub fn enable_latest(self)->Result<Self>{self.enable_v24()} pub const LATEST_GENERATOR: &''static str = "overworld_source_plains_trees_v24";' 'pub fn enable_birch_trees(mut self)->Result<Self>{if self.plains_tree.is_none(){return Err("Birch trees require v24".into())}crate::birch_tree::BirchSpec::verify_fallen(&mut self.reference)?;crate::birch_tree::BirchSpec::verify_birch_selectors(&mut self.reference)?;crate::birch_tree::BirchSpec::verify_birch_placed(&mut self.reference)?;self.birch_tree=Some(std::sync::Arc::new(crate::birch_tree::BirchSpec::load(&mut self.reference)?));Ok(self)} pub fn enable_v25(self)->Result<Self>{self.enable_v24()?.enable_birch_trees()} pub fn enable_latest(self)->Result<Self>{self.enable_v25()} pub const LATEST_GENERATOR: &''static str = "overworld_source_birch_trees_v25";'
$s=rep $s 'if self.plains_tree.is_some(){Self::LATEST_GENERATOR}' 'if self.birch_tree.is_some(){Self::LATEST_GENERATOR}else if self.plains_tree.is_some(){"overworld_source_plains_trees_v24"}'
$s=rep $s 'let plains_tree=self.plains_tree.clone();let mut grass_mask' 'let plains_tree=self.plains_tree.clone();let birch_tree=self.birch_tree.clone();let mut grass_mask'
$frag=(Get-Content (Join-Path $PSScriptRoot 'birch-worldgen-integration-fragment.rs') -Raw).Replace('let mut tall_trace=Vec::<(crate::ore_feature::Pos,NativeId)>::new();','')
$s=rep $s '{if i==1&&grass_mask&(1u16<<12)!=0' ('{if i==7{if let Some(birch)=&birch_tree{'+$frag+'}}if i==1&&grass_mask&(1u16<<12)!=0')
$s=rep $s 'self.plain_leaf_requests.extend(requested.into_iter().map(|p|(k,p)));' 'for p in requested{self.plain_leaf_requests.push((k,p));let b=cells.get(&p).copied().unwrap_or_else(||base(p));self.plain_leaf_species.push(crate::oak_leaves::species(b).expect("Source requested leaf species"));}'
$s=rep $s 'pub fn drain_tree_runtime(&mut self)->(Vec<crate::ore_feature::Pos>,' 'pub fn drain_tree_runtime(&mut self)->(Vec<(crate::ore_feature::Pos,NativeId)>,'
$s=rep $s 'std::mem::take(&mut self.plain_leaf_requests).into_iter().map(|(_,p)|p).collect()' 'std::mem::take(&mut self.plain_leaf_requests).into_iter().zip(std::mem::take(&mut self.plain_leaf_species)).map(|((_,p),b)|(p,b)).collect()'
$s=rep $s 'for &((cx,cz),(x,y,z)) in &self.plain_leaf_requests{s+=&format!("source_tree_leaf_request {cx} {cz} {x} {y} {z}\n");}' 'assert_eq!(self.plain_leaf_requests.len(),self.plain_leaf_species.len());for (&((cx,cz),(x,y,z)),&b) in self.plain_leaf_requests.iter().zip(&self.plain_leaf_species){if b==crate::world::LEAVES{s+=&format!("source_tree_leaf_request {cx} {cz} {x} {y} {z}\n");}else{s+=&format!("source_tree_leaf_request {cx} {cz} {x} {y} {z} {b}\n");}}'
$s=rep $s 'if v.len()!=6||v[0]!="source_tree_leaf_request"' 'if !(v.len()==6||self.birch_tree.is_some()&&v.len()==7)||v[0]!="source_tree_leaf_request"'
$s=rep $s 'self.plain_leaf_requests.push((k,p));}' 'self.plain_leaf_requests.push((k,p));let b=if v.len()==7{v[6].parse::<NativeId>().ok().filter(|b|*b==crate::birch_tree::LEAF_END).ok_or("Invalid leaf request species")?}else{crate::world::LEAVES};self.plain_leaf_species.push(b);}'
$s += [Environment]::NewLine+(Get-Content (Join-Path $PSScriptRoot 'birch-worldgen-combined-regression-fragment.rs') -Raw)
Set-Content $f $s -Encoding utf8
$f=Join-Path $src 'world.rs';$s=Get-Content $f -Raw
$s=rep $s 'for p in requests{if self.edits.get(&p).is_none_or(|b|crate::oak_leaves::is_leaf(*b)){self.leaf_queue.schedule(p);}}' 'for(p,b)in requests{if self.edits.get(&p).is_none_or(|b|crate::oak_leaves::is_leaf(*b)){self.leaf_queue.schedule_for(p,b);}}'
$s=rep $s 'if g=="overworld_source_plains_trees_v24"{t.enable_plains_trees()}else{Ok(t)})' 'if matches!(g,"overworld_source_plains_trees_v24"|"overworld_source_birch_trees_v25"){t.enable_plains_trees()}else{Ok(t)}).and_then(|t|if g=="overworld_source_birch_trees_v25"{t.enable_birch_trees()}else{Ok(t)})'
$s=rep $s '|"overworld_source_plains_trees_v24"' '|"overworld_source_plains_trees_v24"|"overworld_source_birch_trees_v25"'
# Space-separated arms from older formatted Rust match lists, only when not already updated.
$s=$s.Replace('| "overworld_source_plains_trees_v24"','| "overworld_source_plains_trees_v24" | "overworld_source_birch_trees_v25"'); $s=$s.Replace('"overworld_source_birch_trees_v25"|"overworld_source_birch_trees_v25"','"overworld_source_birch_trees_v25"')
Set-Content $f $s -Encoding utf8
$f=Join-Path $src 'main.rs';$s=Get-Content $f -Raw
$s=rep $s 'let mut w=new_normal_world(cfg,2641)?;assert_eq!(w.source_generator_marker(),Some("overworld_source_plains_trees_v24"));' 'let mut w=World::new_source(open_source_terrain(cfg,2641)?.enable_v24()?);assert_eq!(w.source_generator_marker(),Some("overworld_source_plains_trees_v24"));'
Set-Content $f $s -Encoding utf8

