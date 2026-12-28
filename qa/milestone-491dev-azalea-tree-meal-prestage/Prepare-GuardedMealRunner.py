from pathlib import Path
import hashlib,json
q=Path('qa/milestone-491dev-azalea-tree-meal-prestage');p=Path('qa/milestone-490dev-rooted-dirt-hanging-roots-prestage')
def digest(path):return hashlib.sha256(path.read_bytes()).hexdigest().upper()
def lineage(d):return {str(x.relative_to(d)):digest(x) for x in d.rglob('*') if x.is_file()}
(q/'prior-roots-prestage-lineage.json').write_text(json.dumps(lineage(p/'native-run'),indent=2))
checked=lineage(q/'native-run');old=json.loads((q/'private-source-test-lineage.json').read_text(encoding='utf-8-sig'))
assert set(old)==set(checked) and [k for k in old if old[k]!=checked[k]]==['src\\main.rs']
assert digest(q/'main-before-actual-GPU-proof.rs')==old['src\\main.rs'] and (q/'private-actual-GPU-fixture-typecheck-exit.txt').read_text().strip()=='0'
(q/'staged-meal-runtime-lineage.json').write_text(json.dumps(checked,indent=2))
s=(p/'Run-RootsExactSourceFocus.ps1').read_text(encoding='utf-8-sig')
lines=s.splitlines();env=next(x for x in (q/'Run-PrivateAzaleaTreeSourceProof.ps1').read_text(encoding='utf-8-sig').splitlines() if 'XYO_AZALEA_EMPTY_QUEUE_REFERENCE=' in x)
setup=(
'$env:XYO_AZALEA_TREE_REFERENCE="$r\\qa\\milestone-213dev-azalea-tree-feature-reference\\wide-reference";'
'$env:XYO_AZALEA_MEAL_REFERENCE="$r\\qa\\visual-source-leaf-audit\\source-azalea-meal-wide.tsv";'
'$env:XYO_AZALEA_MEAL_FLUID_REFERENCE="$r\\qa\\visual-source-leaf-audit\\source-azalea-meal-fluid.tsv";'
'$env:XYO_AZALEA_MEAL_RETRY_REFERENCE="$r\\qa\\visual-source-leaf-audit\\source-azalea-meal-retry.tsv";'
'$env:XYO_AZALEA_TREE_NARROW_REFERENCE="$r\\qa\\milestone-213dev-azalea-tree-feature-reference\\source-azalea-tree-feature.tsv";'
+env)
cases=[
('weather-stack','world::source_actual_weather_frozen_fresh_and_restore_original_one_mib_when_supplied','source_weather_frozen_latest_fresh_restore_original1048576_stack_caller_pressure655360'),
('stack','world::source_actual_azalea_save_restore_original_one_mib_stack_when_supplied','source_actual_azalea_save_original1048576_stack_caller_pressure655360'),
('tree','azalea_tree::source_azalea_tree_feature_when_supplied','source_azalea_tree'),
('meal','azalea_tree::source_azalea_original_actual_bonemeal_wide_when_supplied','source_azalea_actual_bonemeal576_accepted432_chance198_cells14910_wet16_exact_rng_and_states=true'),
('fluid','azalea_tree::source_azalea_original_contained_fluid96_when_supplied','source_azalea_contained_fluid96_accepted72_chance36_cells3524_wet24_exact_rng_and_states=true'),
('actual','azalea_tree::source_azalea_actual_native_right_click_save_both_species_when_supplied','actual_native_azalea_both_species_18_source_right_click_cases_count_rng_cells_leaf_queue_save_reopen_exact=true'),
('retry','azalea_tree::source_azalea_actual_retry_original_rng_and_edge_ticks_when_supplied','source_azalea'),
('crop-negative','azalea_tree::source_azalea_original_narrow_crop_negative_eight_known_leaves_when_supplied','source_azalea_narrow_crop_XZ5_wide_XZ8_known8_outside_not_air_native_source_states_exact=true'),
('empty-queue','world::source_explicit_active_empty_initial_fluid_roundtrip_92_93_when_supplied','source_explicit_empty_active_time0_normal92_flat93_legacy79_and_inactive_init_preserved_nonempty_no_duplicate_malformed_rejected=true'),
('retry-actual','azalea_tree::source_azalea_actual_native_retry_24_queue_save_reopen_when_supplied','actual_native_azalea_retry24_click114_source_cells2450_queue1960_save_mid_retry_and_terminal_reopen_exact=true')]
newcases='$cases=@('+','.join("@{label='%s';filter='%s';n=1;markers=@('%s')}"%x for x in cases)+')'
out=[]
for l in lines:
 if l.startswith('$cases='):out+=[setup,newcases]
 elif l.startswith('$env:XYO_HANGING_ROOTS_REFERENCE='):continue
 else:out.append(l.replace('EXACT_ROOTS_SOURCE_FOCUS_PASS','EXACT_AZALEA_MEAL_SOURCE_FOCUS_PASS'))
(q/'Run-AzaleaMealExactSourceFocus.ps1').write_text('\n'.join(out)+'\n')
s=(p/'Run-AfterVerifiedAzaleaCanonical-Preview.ps1').read_text(encoding='utf-8-sig').splitlines()
s[1]=s[1].replace('milestone-489dev-azalea-leaves-after-portrait-prestage','milestone-490dev-rooted-dirt-hanging-roots-prestage').replace('azalea-leaves-after-portrait-private','rooted-dirt-hanging-roots-private').replace('$t="$r\\target\\rooted-dirt-hanging-roots-private"','$t="$r\\target\\azalea-tree-meal-private"')
s[2]=s[2].replace('380 passed; 0 failed','384 passed; 0 failed').replace('18.7 prerequisite','18.8 prerequisite')
s[3]=s[3].replace('prior-azalea-prestage-lineage.json','prior-roots-prestage-lineage.json').replace('Prior azalea source','Prior rooted dirt source')
s[4]=s[4].replace('private-source-v6-test-lineage.json','staged-meal-runtime-lineage.json')
s[5]=s[5].replace('private-source-v6','private-source').replace('PRIVATE_ROOTS_SOURCE_FOCUS_PASS','PRIVATE_AZALEA_TREE_MEAL_SOURCE_PASS')
s[6]="foreach($case in 'tree','meal','fluid','actual','retry','crop-negative','empty-queue','retry-actual'){if((gc \"$q\\private-source-$case-exit.txt\" -Raw).Trim()-ne'0'-or(gc \"$q\\private-source-$case.stdout.log\" -Raw)-notmatch '1 passed; 0 failed'){throw \"Private source phase failed $case\"}};if((gc \"$q\\private-actual-GPU-fixture-typecheck-exit.txt\" -Raw).Trim()-ne'0'){throw 'Visual fixture typecheck failed'}"
s[7]=s[7].replace('source-fixture-roots.preview.json','source-fixture-azalea-meal.preview.json')
s[11]=s[11].replace('18.8-rooted-dirt-hanging-roots-release','18.9-azalea-tree-meal-release')
s[16]="$prev=gc \"$p\\source-fixture-roots.preview.json\" -Raw|ConvertFrom-Json;foreach($e in $m.candidateMetadata){$o=$prev.candidateMetadata|Where-Object file -eq $e.file;if(!$o-or$o.sha256-ne$e.sha256-or(Get-FileHash (Join-Path $sd $e.file)).Hash-ne$e.sha256){throw \"Inherited metadata differs $($e.file)\"}}"
for i in [19,20,22]:s[i]=s[i].replace('source-fixture-roots.preview.json','source-fixture-azalea-meal.preview.json')
s[22]=s[22].replace('ExpectedTestCount 384','ExpectedTestCount 392');needle=' -RequiredTests @(';s[22]=s[22].replace(needle,needle+','.join("'%s'"%x[1] for x in cases[2:])+',')
s[23]=s[23].replace('exact-roots-source-focus','exact-azalea-meal-source-focus').replace('Run-RootsExactSourceFocus.ps1','Run-AzaleaMealExactSourceFocus.ps1').replace('EXACT_ROOTS_SOURCE_FOCUS_PASS','EXACT_AZALEA_MEAL_SOURCE_FOCUS_PASS')
s[24]=s[24].replace('gpu-roots','gpu-azalea-meal').replace('Run-PreviewRootsFocused.ps1','Run-PreviewAzaleaMealFocused.ps1').replace('private-rebase-roots-actual','private-rebase-azalea-meal-actual')
s[25]=s[26]=''
s[27]=s[27].replace('384 passed; 0 failed','392 passed; 0 failed').replace("foreach($marker in '","foreach($marker in "+','.join("'%s'"%x[2] for x in cases[2:])+",'")
s[29]=s[29].replace('18.8-$($phase.n)','18.9-$($phase.n)')
(q/'Run-AfterVerifiedRootsCanonical-Preview.ps1').write_text('\n'.join(s)+'\n')
print('MEAL_GUARDED_PIPELINE_DRAFT_STAGED')
