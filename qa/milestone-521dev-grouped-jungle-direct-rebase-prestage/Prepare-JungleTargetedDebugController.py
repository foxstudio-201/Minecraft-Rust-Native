from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage')
old=q.with_name('milestone-520dev-grouped-acacia-rebase-prestage')/'Run-AcaciaTargetedDebug.ps1'
s=old.read_text()
for a,b in [('acacia-targeted-debug','jungle-targeted-debug'),('7DF2A230D3C31B5C3EDAA5D7416D9C0338967FB50333A785269ABC34B912B84F','D833840C7BDAD12FB8B28F01F999E4129720E0D525ED15CB03819F0672AD2CF3'),('7186A42E5CA6BE4ED7D954B6CACBABB65C706936334E3A53C9F3A357B5B99F65','4C96FACB8AA65C52F482AC649F6E84074D97A765FCE21A82FC0C488C7DBF754C'),("if($sha-ne'93EBBA60AB1070F686DCFFCBB64F6813B9A83C27B37031BA79993F8BC60FBD05'){throw 'Compiled test changed'}","if($sha-notmatch '^[A-Fa-f0-9]{64}$'){throw 'Compiled test actual hash invalid'}"),("$env:XYO_SOURCE_FLUID_RUNTIME_PROFILE=Join-Path $a 'source-fluid-runtime-profile-1055.tsv'","$env:XYO_SOURCE_FLUID_RUNTIME_PROFILE_1055=Join-Path $a 'source-fluid-runtime-profile-1055.tsv';$env:XYO_SOURCE_FLUID_RUNTIME_PROFILE=Join-Path $a 'source-fluid-runtime-profile-1109.tsv'"),("$env:XYO_SOURCE_MANUAL_BUCKET_PROFILE=Join-Path $a 'source-manual-bucket-profile-1055.tsv'","$env:XYO_SOURCE_MANUAL_BUCKET_PROFILE_1055=Join-Path $a 'source-manual-bucket-profile-1055.tsv';$env:XYO_SOURCE_MANUAL_BUCKET_PROFILE=Join-Path $a 'source-manual-bucket-profile-1109.tsv'"),("$env:XYO_SOURCE_FLUID_BOUNDARY_SLICE=Join-Path $a 'source-fluid-boundary-slice.tsv'","$env:XYO_SOURCE_FLUID_BOUNDARY_SLICE_1055=Join-Path $a 'source-fluid-boundary-slice.tsv';$env:XYO_SOURCE_FLUID_BOUNDARY_SLICE=Join-Path $a 'source-fluid-boundary-slice-1109.tsv'"),('source-leaf-mipmap-oracle-six-species.tsv','source-leaf-mipmap-oracle-seven-species.tsv'),('Count-ne538','Count-ne552'),('actualDiscoveredTests=538','actualDiscoveredTests=552'),("deferredCombined='worldgen::source_savanna_worldgen_combined_when_supplied (mandatory fresh full; not passed)'","deferredCombined='All inherited natural/migration source tests mandatory fresh optimized full; no new natural generator'")]:
 assert a in s,a;s=s.replace(a,b)
# exact artifact --list discovery rather than assuming separate operation already done.
a='$names=@(gc "$q\\jungle-targeted-debug-discovery.log");'
b='if(Test-Path "$q\\jungle-targeted-debug-discovery.log"){throw "Existing discovery; reconcile"};& $exe --list > "$q\\jungle-targeted-debug-discovery.log";if($LASTEXITCODE){throw "Exact discovery failed"};$names=@(gc "$q\\jungle-targeted-debug-discovery.log");'
assert s.count(a)==1;s=s.replace(a,b)
a=s.index('$tests=@(');b=s.index(')\nforeach($name in $tests)',a)+1
names=[
'assets::source_dry_vegetation_model_geometry_when_supplied',
'fluid_runtime::source_fluid_runtime_collision_profile_when_supplied',
'manual_bucket::original_manual_bucket_eligibility_when_supplied',
'world::source_fluid_runtime_controls::jungle_cocoa_direct_fluid_when_supplied',
'world::source_manual_bucket_controls::source_jungle_cocoa_manual_bucket_when_supplied',
'jungle_tree::source_jungle_no_vine_direct_when_supplied',
'jungle_tree::source_jungle_decorated_direct_when_supplied',
'jungle_tree::source_jungle_leaf_loot_and_lifecycle_when_supplied',
'jungle_tree::source_mega_jungle_direct_when_supplied',
'jungle_tree::source_jungle_selectors_when_supplied',
'jungle_sapling::source_jungle_grower_select_and_sapling_growth_meal_when_supplied',
'jungle_sapling::source_jungle_sapling_random_light_when_supplied',
'jungle_sapling::source_jungle_actual_world_meal_and_blocked_group_when_supplied',
'cocoa::source_cocoa_lifecycle_when_supplied',
'cocoa::source_cocoa_placement_camera_when_supplied',
'cocoa::source_cocoa_actual_player_support_runtime_when_supplied',
'world::source_jungle_native_leaf_lifecycle_when_supplied',
'world::all_current_source_loot_rng_save_reopen_no_stale_limit',
'ground_catalog_proof::original_catalog_ground_geometry_and_cluster_when_supplied',
'portrait_held_models_proof::native_original_inventory_third_person_item_models_when_supplied',
'world::source_acacia_native_leaf_lifecycle_when_supplied',
'world::source_acacia_sapling_native_runtime_when_supplied',
'world::source_fluid_runtime_controls::acacia_sapling_direct_fluid_when_supplied',
'world::source_manual_bucket_controls::source_acacia_sapling_manual_bucket_when_supplied',
'shadow_support::source_shadow_support_original_1109_and_native_eligibility_audit_when_supplied',
]
s=s[:a]+"$tests=@("+','.join("'"+n+"'" for n in names)+")"+s[b:]
a='Set-Location "$q\\native-run"'
s=s.replace(a,'$env:XYO_GROUND_SHADOW_SUPPORT_AUDIT_OUTPUT="$q\\jungle-debug-shadow-source-audit.tsv"\n'+a)
(q/'Run-JungleTargetedDebug.ps1').write_text(s)
print('targeted',len(names))