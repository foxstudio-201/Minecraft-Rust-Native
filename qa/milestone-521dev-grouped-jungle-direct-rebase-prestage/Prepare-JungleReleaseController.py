from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage');old=q.with_name('milestone-520dev-grouped-acacia-rebase-prestage')
def transform(s):return s.replace('milestone-520dev-grouped-acacia-rebase-prestage','milestone-521dev-grouped-jungle-direct-rebase-prestage').replace('milestone-520dev-','milestone-521dev-').replace('grouped-acacia-rebase-private','grouped-jungle-direct-rebase-private')
s=transform((old/'Run-ExactGroupedAcaciaCandidate.marker-corrected.reference.ps1').read_text(encoding='utf8-sig'))
for a,b in [('ValidateSet(538)','ValidateSet(552)'),('ValidateSet(68)','ValidateSet(87)'),('100EC533C98AD751583A40D1760FBD7372A16E851A3343A5516EA0944FAAA6B1','5B6E3AD00FF385DEA90105CAEC7115C843CB9ED36AE3AE78D3D07B2E769725BB'),('Protected canonical19.9','Protected canonical20.1'),('070AE8FFD2F3AEAA9A77271752A2D8C70419A0225DB2699F8B8E0DEA77E1803D','3404467E3DB163E2CF7B9B21626FBCF04212D943781E7D47DC4FC4AAD8124648'),('milestone-519dev-grouped-dry-vegetation-rebase-prestage\\canonical19.7-source-lineage.json','milestone-520dev-grouped-acacia-rebase-prestage\\canonical19.9-source-lineage.json'),('AE03F23547C286DA9F3BDE59C14FBD3C7674B5AB0D50F51A212D583E2AE78524','070AE8FFD2F3AEAA9A77271752A2D8C70419A0225DB2699F8B8E0DEA77E1803D'),('Grouped original acacia direct and Savanna/windswept natural v41, exact current1055 profile, inherited dry/cactus/ice/water source gates','Grouped original direct Jungle sapling/tree and cocoa, source1109, no new natural generation; exact inherited canonical Acacia and water'),("ExpectedSelector 'XYO_ACACIA_PROFILE_REFERENCE'","ExpectedSelector 'XYO_JUNGLE_COCOA_PROFILE_REFERENCE'"),('rows=1055 exact_source_hashes=true before_compile=true','rows=1109 exact_source_hashes=true before_compile=true')]:
 assert a in s,a;s=s.replace(a,b)
lines=s.splitlines()
assert lines[6].startswith('$debugDiscovery=') and 'independent' in lines[7] and 'shadow-END-debug' in lines[8]
lines[6]='$debugDiscovery="$q\\jungle-held-corrected-debug-discovery.log";$debugPlan="$q\\jungle-targeted-debug-plan.txt";if((Get-FileHash -LiteralPath $debugDiscovery).Hash-ne"DC75C23D04F144B9F4DC9E4C8A587A5621B1D099A4AE4936A5BC545B2670A992"-or(Get-FileHash -LiteralPath $debugPlan).Hash-ne"02D442957D3F06C6A2D89E55D59AEE3F050DAD3EA7323557BE2DF28CB1BBD697"-or@(gc -LiteralPath $debugDiscovery|Where-Object {$_ -match ": test$"}).Count-ne$ExpectedTests){throw "Actual fresh exact corrected debug discovery changed"}'
lines[7]='$debugReviews=[ordered]@{"independent-held-test-only-debug-review.json"="CD126EC99C4B5819CE96A4AD97E1094910C4619AB933F0BF570DA055E6F4B8AB";"independent-jungle-held-test-only-debug-review.json"="D565C1DCC8E6BCF58D7C4338B35DA5E190EC93599511E807E86E4850A29D24C6"};foreach($name in $debugReviews.Keys){$path=Join-Path $q $name;if((Get-FileHash $path).Hash-ne$debugReviews[$name]){throw "Exact independent debug review changed $name"};$v=gc $path -Raw|ConvertFrom-Json;if(!$v.approved-or$v.newSourceMapSha256-ne$ExpectedSourceMapSha-or$v.manifestSha256-ne"4C96FACB8AA65C52F482AC649F6E84074D97A765FCE21A82FC0C488C7DBF754C"-or$v.freshArtifactSha256-ne"C7B64D5D6983A1EE2857F00E307EE0EE862D19D3D3F3CAB6EB5601CA4CB79A78"-or$v.actualDiscoveredTests-ne552-or$v.priorUnchangedSelectorsPassed-ne24-or$v.freshCorrectedSelectorPassed-ne1-or!$v.productionByteAndLineUnchanged){throw "Independent corrected held source result mismatch"}}'
lines[8]='if((Get-FileHash "$q\\debug-held-corrected-test\\xyocraft2641-test.exe").Hash-ne"C7B64D5D6983A1EE2857F00E307EE0EE862D19D3D3F3CAB6EB5601CA4CB79A78"-or(Get-FileHash "$q\\debug-targeted-test\\xyocraft2641-test.exe").Hash-ne"FC2FAC3B0225A6E7D7787F9108B6DFE50B142289053E36FBB742AF3ED56AC579"){throw "Preserved exact targeted artifacts changed"}'
s='\n'.join(lines)+'\n'
a="@{n='acacia-ground';s='Run-PreviewAcaciaGround.draft.ps1';dir='acacia-ground-item-focused';count=8})"
assert s.count(a)==1
s=s.replace(a,a[:-1]+",@{n='jungle-direct';s='Run-PreviewJungleCocoaFocused.draft.ps1';dir='jungle-cocoa-runtime-focused';count=10},@{n='jungle-ground';s='Run-PreviewJungleCocoaGround.draft.ps1';dir='jungle-cocoa-ground-item-focused';count=16})")
s=s.replace("$_ .n-notlike'acacia-*'","$_.n-notlike'jungle-*'") if False else s.replace("$_.n-notlike'acacia-*'","$_.n-notlike'jungle-*'")
s=s.replace("$_.n-like'acacia-*'","$_.n-like'jungle-*'").replace('$newGroupedCount-ne19','$newGroupedCount-ne26').replace('Exact inherited/dry grouped capture plan mismatch','Exact inherited/direct Jungle grouped capture plan mismatch')
a="Timed 'independent-grouped-early-source-visual'{"
s=s.replace(a,"Timed 'source-derived-jungle-cocoa-ground' {& python \"$q\\Compare-JungleCocoaGround.py\" \"$r\\qa\\milestone-521dev-jungle-cocoa-ground-item-focused\" *> \"$q\\private-jungle-ground-compare.log\";$c=$LASTEXITCODE;$c|Set-Content \"$q\\private-jungle-ground-compare-exit.txt\";if($c){throw 'Original source jungle/cocoa ground comparison failed'}}\n"+a)
a='-or(Get-FileHash $exe).Hash-ne$sha){throw \'Grouped independent early framing/source mismatch\'}'
assert s.count(a)==1
s=s.replace(a,'-or$proof.actualJungleDirectLogSha256-ne(Get-FileHash "$q\\private-rebase-jungle-direct-actual.log").Hash-or$proof.actualJungleGroundLogSha256-ne(Get-FileHash "$q\\private-rebase-jungle-ground-actual.log").Hash-or$proof.jungleGroundCompareLogSha256-ne(Get-FileHash "$q\\private-jungle-ground-compare.log").Hash-or$proof.actualJungleRuntimeProofSha256-ne(Get-FileHash "$r\\qa\\milestone-521dev-jungle-cocoa-runtime-focused\\native-jungle-cocoa-runtime-proof.txt").Hash'+a)
# Exact discovery: preserve all old names and demand 14 new.
a="-RequiredTests @('acacia_sapling::source_acacia_grower_selection_when_supplied'"
required=['world::source_fluid_runtime_controls::jungle_cocoa_direct_fluid_when_supplied','world::source_manual_bucket_controls::source_jungle_cocoa_manual_bucket_when_supplied','jungle_tree::source_jungle_no_vine_direct_when_supplied','jungle_tree::source_jungle_decorated_direct_when_supplied','jungle_tree::source_jungle_leaf_loot_and_lifecycle_when_supplied','jungle_tree::source_mega_jungle_direct_when_supplied','jungle_tree::source_jungle_selectors_when_supplied','jungle_sapling::source_jungle_grower_select_and_sapling_growth_meal_when_supplied','jungle_sapling::source_jungle_sapling_random_light_when_supplied','jungle_sapling::source_jungle_actual_world_meal_and_blocked_group_when_supplied','cocoa::source_cocoa_lifecycle_when_supplied','cocoa::source_cocoa_placement_camera_when_supplied','cocoa::source_cocoa_actual_player_support_runtime_when_supplied','world::source_jungle_native_leaf_lifecycle_when_supplied']
assert s.count(a)==1;s=s.replace(a,"-RequiredTests @("+','.join("'"+n+"'" for n in required)+",'acacia_sapling::source_acacia_grower_selection_when_supplied'")
for a,b in [('shadow_support::source_shadow_support_original_1055_and_native_eligibility_audit_when_supplied','shadow_support::source_shadow_support_original_1109_and_native_eligibility_audit_when_supplied'),('original_shadow_support_rows=1055 eligible340','original_shadow_support_rows=1109 eligible380'),('native_all_current_source_loot_rngs28_exact','native_all_current_source_loot_rngs29_exact'),('native_original_inventory_held_normals53100_source_diffuse_exact','native_original_inventory_held_normals54924_source_diffuse_exact'),('actual_death_catalog181_five_batches','actual_death_catalog188_six_batches'),('keep_true_all181_exact','keep_true_all188_exact'),('native_current_catalog_all181_actual','native_current_catalog_all188_actual'),('original_ground_catalog=181 exact_mesh_texture_UV_normal_quads=4425','original_ground_catalog=188 exact_mesh_texture_UV_normal_quads=4577'),('source_dry_vegetation_production_atlas3_states12_quads_actual_complete_atlas221_tiles','source_dry_vegetation_production_atlas3_states12_quads_actual_complete_atlas231_tiles')]:
 assert a in s,a;s=s.replace(a,b)
markers=[
'source_runtime_collision_profiles=1109 shape_dedup=110 dynamic_positions=105 exact_merged_wall_pairs=72600 actual_source_wall_comparable=37440',
'source_fluid_boundary_static_crosscheck=72600 dynamic_position_samples=105 source_dynamic_nibbles=5376 exact_source_face_pairs=207936 unique_source_signatures=662',
'source_fluid_runtime1109_historical1055_exact_new54_jungle_cocoa_shapes110_wall72600=true',
'source_manual_bucket_eligibility_profiles=1109 exact_historical1055_new54_jungle_cocoa=true',
'source_jungle_cocoa_direct_fluid_wash=44 actual_state_queue_drops_Level_and_keyed_rng_exact=true',
'source_jungle_cocoa_manual_bucket=168 failures=0',
'source_jungle_no_vine_direct=480 exact_original_cells=24527 original_rng_exact=true',
'source_jungle_decorated_direct=480 exact_original_cells=46303 original_rng_exact=true',
'source_mega_jungle_direct=320 exact_original_cells=86807 original_rng_exact=true',
'source_jungle_leaf_loot_cases=3072 no_apples=true states=28 distance_updates=1176 placements=36 decay=28 shears=28',
'source_jungle_selector=fallen_jungle_tree cases=336 exact_cells=3080 original_rng_exact=true',
'source_jungle_selector=jungle_bush cases=768 exact_cells=24234 original_rng_exact=true',
'source_jungle_selector=trees_jungle cases=768 exact_cells=60992 original_rng_exact=true',
'source_jungle_selector=trees_sparse_jungle cases=768 exact_cells=48942 original_rng_exact=true',
'source-jungle-sapling-growth.tsv source_cases=448 exact_original_writes=80131 accepted=0 original_rng_exact=true two_by_two_stage_restore=true',
'source-jungle-sapling-meal-v3.tsv source_cases=576 exact_original_writes=9407 accepted=448 original_rng_exact=true two_by_two_stage_restore=true',
'source_jungle_grower_selector_cases=4096 mega_preselection_and_normal_singleton_rng_exact=true',
'source_jungle_sapling_random_light_cases=512 exact_rng_and_state=true',
'actual_jungle_direct_meal_scene=0 source_changed=68 exact_state_Level_rng_inventory_and_reopen=true',
'actual_jungle_direct_meal_scene=1 source_changed=475 exact_state_Level_rng_inventory_and_reopen=true',
'actual_jungle_direct_meal_scene=2 source_changed=0 exact_state_Level_rng_inventory_and_reopen=true',
'source_cocoa_states12_support204_random768_growth72_world_rng_exact_meal12_loot12=true',
'source_cocoa_original_direction_order2304_target_placements1536_exact=true',
'cocoa_actual_rightclick=true exact_age_facing_east=true source_outline_hit_and_adjacent_miss_same_cell=true',
'jungle_native_cross_chunk_leaf_queue=true dry_decay_air=true wet_decay_water=true',
'source_jungle_cocoa_production_atlas10_new_layer_keys28_leaf_states12_log_wood_states12_cocoa_states96_quads_source_alpha_and_opaque_rgb_exact=true',
'source_original_ground_diffuse_normal_rows=41193',
'native original 188 catalog item models third-person transforms=376 exact source socket_poses=2256 vertices=219696',
]
a="Timed 'installed-source-profile-loader'"
s=s.replace(a,"Timed 'new-original-jungle-cocoa-direct-markers'{$full=gc \"$q\\private-rebase-full.log\" -Raw;foreach($marker in @("+','.join("'"+m+"'" for m in markers)+")){if(!$full.Contains($marker)){throw \"Missing original Jungle/Cocoa marker $marker\"}}}\n"+a)
(q/'Run-ExactGroupedJungleCocoaCandidate.draft.ps1').write_text(s)
# export old exact plan + two new actual dirs.
s=transform((old/'Export-GroupedAcaciaLossless.py').read_text())
s=s.replace('"acacia-ground","inside-fluid-ray"','"acacia-ground","jungle-direct","jungle-ground","inside-fluid-ray"')
a='("milestone-521dev-acacia-ground-item-focused",8,"acacia-ground-"),'
assert s.count(a)==1
s=s.replace(a,a+'("milestone-521dev-jungle-cocoa-runtime-focused",10,"jungle-direct-"),("milestone-521dev-jungle-cocoa-ground-item-focused",16,"jungle-ground-"),')
s=s.replace('grouped-acacia-lossless-exports','grouped-jungle-cocoa-lossless-exports')
a='inherited_grouped=sum(n for _,n,_ in plan[:8]);acacia_grouped=sum(n for _,n,_ in plan[8:11]);inherited_other=sum(n for _,n,_ in plan[11:]);assert named_count==inherited_grouped==68 and acacia_grouped==19 and inherited_other==168 and len(rows)==sum(n for _,n,_ in plan)==255'
assert s.count(a)==1
s=s.replace(a,'inherited_grouped=sum(n for _,n,_ in plan[:11]);jungle_grouped=sum(n for _,n,_ in plan[11:13]);inherited_other=sum(n for _,n,_ in plan[13:]);assert named_count==inherited_grouped==87 and jungle_grouped==26 and inherited_other==168 and len(rows)==sum(n for _,n,_ in plan)==281')
s=s.replace('acacia-grouped={acacia_grouped}','jungle-grouped={jungle_grouped}')
(q/'Export-GroupedJungleCocoaLossless.py').write_text(s)
s=transform((old/'Run-Q520AudioAfterPreflight.ps1').read_text())
(q/'Run-Q521AudioAfterPreflight.ps1').write_text(s)
print('exact new release controller drafted; 14 additional required tests and source markers, new 113 grouped /281 lossless')