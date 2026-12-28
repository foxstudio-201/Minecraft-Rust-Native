param([Parameter(Mandatory)][string]$Manifest,[Parameter(Mandatory)][string]$CandidateSource,[Parameter(Mandatory)][string]$CanonicalSourceMapPath,[Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$CanonicalSourceMapSha256,[Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$ExpectedCanonicalExeSha256)
$ErrorActionPreference='Stop';$root=(Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path;$src=(Resolve-Path -LiteralPath $CandidateSource).Path
if(!$src.StartsWith("$root\qa\",[StringComparison]::OrdinalIgnoreCase)){throw 'Expected isolated source tree'}
$lineage=& "$PSScriptRoot\Assert-CanonicalSourceLineage.ps1" -CanonicalSourceMapPath $CanonicalSourceMapPath -CanonicalSourceMapSha256 $CanonicalSourceMapSha256 -ExpectedCanonicalExeSha256 $ExpectedCanonicalExeSha256 -PassThru
if($lineage.status-ne'PASS'){throw 'Canonical exact source lineage not proved'}
$m=gc -LiteralPath $Manifest -Raw|ConvertFrom-Json
$declared=(Resolve-Path -LiteralPath (Join-Path $root $m.candidateCwd)).Path;if($declared-ne$src){throw 'Profile fixture manifest does not bind exact candidate cwd'}
$consumers=[ordered]@{
 'light-2641\states.tsv'=@('lightblocks.rs')
 'light-2641\ao-states.tsv'=@('lightblocks.rs')
 'weather-2641\source-weather-height-states.tsv'=@('weather.rs','freeze_gen.rs','precipitation_tick.rs')
 'ice-decor-2641\source-ice-decor-shapes.tsv'=@('ice_decor.rs','ice_placement.rs','freeze_gen.rs','precipitation_tick.rs')
 'ice-decor-2641\source-placement-support.tsv'=@('ice_placement.rs')
 'lichen-2641\source-lichen-tools.tsv'=@('lichen.rs')
 'ice-block-2641\source-ice-block-profile.tsv'=@('ice_block.rs')
 'source-decorator-support.tsv'=@('decorators.rs')
 'shadow-2641\source-ground-shadow-support.tsv'=@('shadow_support.rs')
 'moss-gen-2641\source-placed-moss-profiles.tsv'=@('moss_feature.rs')
 'spore-2641\source-spore-support.tsv'=@('spore_blossom.rs')
 'hanging-roots-2641\source-hanging-roots.tsv'=@('hanging_roots.rs')
 'cactus-2641\source-cactus-support-registry.tsv'=@('cactus.rs')
 'state-registry-2641\source-native-state-ids.tsv'=@('source_catalog.rs')
 'source-biome-parameters.tsv'=@('worldgen.rs')
 'source-biome-rtree-order.tsv'=@('worldgen.rs')
 'farmland-2641\source-farmland-support-registry.tsv'=@('farmland_neighbor.rs')
 'lichen-2641\source-lichen-shapes.tsv'=@('lichen.rs')
 'pointed-gen-2641\source-pointed-solid.tsv'=@('pointed_gen.rs')
}
if(@($m.candidateMetadata|?{$_.file.Replace('/','\')-eq'dry-vegetation-2641\source-dry-vegetation-support.tsv'}).Count-eq1){$consumers['dry-vegetation-2641\source-dry-vegetation-support.tsv']=@('dry_vegetation.rs')}
if(@($m.candidateMetadata|?{$_.file.Replace('/','\')-eq'fluid-render-2641\source-fluid-compact-registry-v2.tsv'}).Count-eq1){$consumers['fluid-render-2641\source-fluid-compact-registry-v2.tsv']=@('fluid_render_geometry.rs')}
$consumers['fluid-runtime-2641\source-fluid-runtime-profile.tsv']=@('fluid_runtime.rs')
$consumers['fluid-runtime-2641\source-fluid-boundary-slice.tsv']=@('fluid_runtime.rs')
$consumers['fluid-runtime-2641\source-manual-bucket-profile.tsv']=@('manual_bucket.rs')
if($consumers.Count-ne@($m.candidateMetadata).Count){throw 'Unexpected uncovered installed profile'}
$count=0
foreach($name in $consumers.Keys){
 $e=@($m.candidateMetadata|?{$_.file.Replace('/','\')-eq$name});if($e.Count-ne1){throw "Missing original profile $name"};$e=$e[0]
 if((Get-FileHash -LiteralPath (Join-Path $root $e.source)).Hash-ne$e.sha256){throw "Original profile changed $name"}
 foreach($f in $consumers[$name]){$path=Join-Path "$src\src" $f;$text=[IO.File]::ReadAllText($path);if($f-eq"farmland_neighbor.rs"){if(!$text.Contains("source-data/farmland-2641/source-farmland-support-registry.tsv")-or(Get-FileHash (Join-Path $root "target/release/source-data/farmland-2641/source-farmland-support-registry.tsv")).Hash-ne$e.sha256){throw "Inherited farmland loader or canonical audit changed"};if(!$lineage.Map.ContainsKey("src\farmland_neighbor.rs")-or(Get-FileHash -LiteralPath $path).Hash-ne$lineage.Map["src\farmland_neighbor.rs"]){throw "Inherited farmland loader changed"}}elseif($text.IndexOf($e.sha256,[StringComparison]::OrdinalIgnoreCase)-lt0){throw "Production consumer $f lacks expected original $name SHA $($e.sha256)"};$count++}
}
$weather=@($m.candidateMetadata|?{$_.file.Replace('/','\')-eq'weather-2641\source-weather-height-states.tsv'})[0]
$shapes=@($m.candidateMetadata|?{$_.file.Replace('/','\')-eq'ice-decor-2641\source-ice-decor-shapes.tsv'})[0]
if($weather.rowCount-ne$shapes.rowCount){throw 'Motion and support state counts differ'}
$n=[int]$weather.rowCount
$w=[IO.File]::ReadAllText("$src\src\weather.rs");$p=[IO.File]::ReadAllText("$src\src\precipitation_tick.rs")
if([regex]::Matches($w,('profiles\.len\(\) !=\s*'+$n+'\s*\{')).Count-ne1-or[regex]::Matches($p,('[ms]\.len\(\) !=\s*'+$n+'\b')).Count-ne2){throw "Production weather/precipitation state count mismatch expected $n"}
# Existing selector binding separately checks test priority; this guard never substitutes production metadata.
"QA_PRODUCTION_PROFILE_CONSUMER_BINDING_PASS files=$($consumers.Count) bindings=$count rows=$n exact_source_hashes=true before_compile=true canonical_lineage_sha=$($lineage.mapSha256) canonical_source_files=$($lineage.sourceFiles)"


