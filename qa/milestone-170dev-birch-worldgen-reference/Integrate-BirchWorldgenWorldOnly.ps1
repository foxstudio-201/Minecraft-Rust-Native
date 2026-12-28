param([Parameter(Mandatory)] [string]$SourceDir)
$ErrorActionPreference='Stop'
function rep([string]$old,[string]$a,[string]$b){if(!$old.Contains($a)){throw "Missing source anchor: $a"};$old.Replace($a,$b)}
$src=Join-Path $SourceDir 'src'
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

