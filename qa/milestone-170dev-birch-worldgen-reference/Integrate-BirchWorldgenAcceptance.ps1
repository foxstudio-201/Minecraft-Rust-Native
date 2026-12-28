$ErrorActionPreference='Stop';$q=$PSScriptRoot;$d="$q\dry-run\src"
function rep([string]$s,[string]$a,[string]$b){if(!$s.Contains($a)){throw "Missing anchor $a"};$s.Replace($a,$b)}
$f="$d\worldgen.rs";$s=Get-Content $f -Raw
# v25 dense forests may replace previously generated leaves with trunks. Keep the final
# state (including nonleaf tombstones) so leaf tracking cannot survive a source overwrite.
$old='self.plain_leaf_states.extend(cells.iter().filter(|(_,b)|crate::oak_leaves::is_leaf(**b)).map(|(&p,&b)|(p,b)));'
$s=rep $s $old 'self.plain_leaf_states.extend(cells.iter().filter(|(_,b)|self.birch_tree.is_some()||crate::oak_leaves::is_leaf(**b)).map(|(&p,&b)|(p,b)));'
$s=rep $s '.filter(|b|crate::oak_leaves::is_leaf(*b)).ok_or("Invalid generated leaf ID")' '.filter(|b|crate::oak_leaves::is_leaf(*b)||self.birch_tree.is_some()&&crate::world::block_valid(*b)).ok_or("Invalid generated tree state ID")'
$s=rep $s 'stage9_grass_traces={} birch_states={expected_large} all_cells={} post_marks={}",grass_trace.len(),all.len(),posts.len()' 'stage9_grass_traces={} birch_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",grass_trace.len(),all.len(),posts.len(),source_requests.len(),source_requests.iter().filter(|(_,_,id)|crate::falling::gravity_block(*id)).count()'
$s += [Environment]::NewLine+(Get-Content "$q\birch-tree-edge-gravity-queue-regression-fragment.rs" -Raw)
Set-Content $f $s -Encoding utf8
$f="$d\world.rs";Add-Content $f ([Environment]::NewLine+(Get-Content "$q\birch-v24-save-regression-fragment.rs" -Raw)) -Encoding utf8
$f="$d\main.rs";$s=Get-Content $f -Raw;$a='        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_FALLEN_BIRCH_ONLY_QA").is_some())';$line=($s -split '\r?\n'|Where-Object{$_.StartsWith($a)}|Select -First 1);if(!$line){throw 'Missing prior GPU dispatcher'};$new=$line.Replace('XYO_FALLEN_BIRCH_ONLY_QA','XYO_BIRCH_WORLDGEN_ONLY_QA').Replace('fallen_birch_world_proof','birch_worldgen_proof').Replace('fallen-birch-focused-pass','birch-worldgen-focused-pass');$s=$s.Replace($line,$new+[Environment]::NewLine+$line)+[Environment]::NewLine+(Get-Content "$q\birch-worldgen-live-fragment.rs" -Raw);Set-Content $f $s -Encoding utf8
