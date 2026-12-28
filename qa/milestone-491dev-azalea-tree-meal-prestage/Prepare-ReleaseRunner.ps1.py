from pathlib import Path
import json,hashlib
root=Path('.').resolve();old=Path('qa/milestone-490dev-rooted-dirt-hanging-roots-prestage');q=Path('qa/milestone-491dev-azalea-tree-meal-prestage')
m=json.loads((old/'source-fixture-roots.preview.json').read_text(encoding='utf-8-sig'))
m['suite']='18.9 original direct azalea and flowering azalea bone meal, exact source RNG, edge and fluid queues, save migration and all inherited 18.8 regressions'
m['candidateHashFile']=str(q/'private-rebase-build-hash.txt');m['candidateCwd']=str(q/'native-run');m['candidateTarget']='target\\azalea-tree-meal-private'
groups={
 'XYO_AZALEA_TREE_REFERENCE':('qa/milestone-213dev-azalea-tree-feature-reference/wide-reference',['source-azalea-tree-feature.tsv']),
 'XYO_AZALEA_ORACLE_SOURCE_DIR':('qa/visual-source-leaf-audit',['source-azalea-meal-wide.tsv','source-azalea-meal-fluid.tsv','source-azalea-meal-retry.tsv','source-azalea-empty-queue.tsv']),
 'XYO_AZALEA_NARROW_REFERENCE_DIR':('qa/milestone-213dev-azalea-tree-feature-reference',['source-azalea-tree-feature.tsv']),
 'XYO_AZALEA_OLD_EMPTY_NATIVE_REFERENCE':(str(q/'failed-native-retry-empty-fluid-v4'),['azalea-retry-8-isolated.xyo'])}
for env,(folder,files) in groups.items():
 m['envs'].append({'env':env,'relative':folder,'files':[{'file':f,'sha256':hashlib.sha256((root/folder/f).read_bytes()).hexdigest().upper()} for f in files]})
(q/'source-fixture-azalea-meal.preview.json').write_text(json.dumps(m,indent=2)+'\n',encoding='utf8')
s=(old/'Run-PreviewFull.ps1').read_text(encoding='utf-8-sig')
s=s.replace('18.8-roots-full-test','18.9-azalea-meal-full-test')
s=s.replace('Set-Location qa\\milestone-490dev-rooted-dirt-hanging-roots-prestage\\native-run','Set-Location qa\\milestone-491dev-azalea-tree-meal-prestage\\native-run')
s=s.replace('target\\rooted-dirt-hanging-roots-private','target\\azalea-tree-meal-private')
s=s.replace('milestone-490dev-rooted-dirt-hanging-roots-prestage\\private-rebase-full-exit.txt','milestone-491dev-azalea-tree-meal-prestage\\private-rebase-full-exit.txt')
anchor='& pwsh -NoProfile -File "D:\\dev\\26.4.1 Rust\\tools\\qa-preflight\\Assert-SourceFixture.ps1"'
assert s.count(anchor)==1
envs=(
'$env:XYO_AZALEA_TREE_REFERENCE="$rootPath\\qa\\milestone-213dev-azalea-tree-feature-reference\\wide-reference";'
'$env:XYO_AZALEA_ORACLE_SOURCE_DIR="$rootPath\\qa\\visual-source-leaf-audit";'
'$env:XYO_AZALEA_MEAL_REFERENCE="$env:XYO_AZALEA_ORACLE_SOURCE_DIR\\source-azalea-meal-wide.tsv";'
'$env:XYO_AZALEA_MEAL_FLUID_REFERENCE="$env:XYO_AZALEA_ORACLE_SOURCE_DIR\\source-azalea-meal-fluid.tsv";'
'$env:XYO_AZALEA_MEAL_RETRY_REFERENCE="$env:XYO_AZALEA_ORACLE_SOURCE_DIR\\source-azalea-meal-retry.tsv";'
'$env:XYO_AZALEA_EMPTY_QUEUE_REFERENCE=$env:XYO_AZALEA_ORACLE_SOURCE_DIR;'
'$env:XYO_AZALEA_NARROW_REFERENCE_DIR="$rootPath\\qa\\milestone-213dev-azalea-tree-feature-reference";'
'$env:XYO_AZALEA_TREE_NARROW_REFERENCE="$env:XYO_AZALEA_NARROW_REFERENCE_DIR\\source-azalea-tree-feature.tsv";'
'$env:XYO_AZALEA_OLD_EMPTY_NATIVE_REFERENCE="$thisQa\\failed-native-retry-empty-fluid-v4";')
s=s.replace(anchor,envs+anchor).replace('milestone-490dev-rooted-dirt-hanging-roots-prestage\\source-fixture-roots.preview.json','milestone-491dev-azalea-tree-meal-prestage\\source-fixture-azalea-meal.preview.json')
assert 'target\\azalea-tree-meal-private' in s and 'milestone-491dev-azalea-tree-meal-prestage\\native-run' in s
(q/'Run-PreviewFull.ps1').write_text(s,encoding='utf8')
for filename in ['Run-PreviewLight.ps1','Run-PreviewExtended.ps1','Run-PreviewInstalledPreflight.ps1']:
 s=(old/filename).read_text(encoding='utf-8-sig').replace('milestone-490dev-rooted-dirt-hanging-roots-prestage','milestone-491dev-azalea-tree-meal-prestage').replace('rooted-dirt-hanging-roots-private','azalea-tree-meal-private').replace('milestone-490dev-roots-runtime-','milestone-491dev-azalea-meal-runtime-').replace('18.8-roots','18.9-azalea-meal')
 s=s.replace('source-fixture-roots.preview.json','source-fixture-azalea-meal.preview.json')
 (q/filename).write_text(s,encoding='utf8')
s=(old/'Run-PreviewRootsFocused.ps1').read_text(encoding='utf-8-sig').replace('milestone-490dev-rooted-dirt-hanging-roots-prestage','milestone-491dev-azalea-tree-meal-prestage').replace('rooted-dirt-hanging-roots-private','azalea-tree-meal-private').replace('milestone-490dev-roots-runtime-focused','milestone-491dev-azalea-meal-runtime-focused').replace('$env:XYO_HANGING_ROOTS_ONLY_QA=\'1\'','$env:XYO_AZALEA_MEAL_ONLY_QA=\'1\';$env:XYO_AZALEA_MEAL_REFERENCE="D:\\dev\\26.4.1 Rust\\qa\\visual-source-leaf-audit\\source-azalea-meal-wide.tsv";if((Get-FileHash $env:XYO_AZALEA_MEAL_REFERENCE).Hash-ne\'3D5ED73D56172BAFBDF6723C01CE0A0B3C6CF4635CB6ABAC2A1F1F7E7526896A\'){throw \'Original meal fixture changed\'}').replace('hanging-roots-focused-pass.txt','azalea-meal-focused-pass.txt').replace('native-hanging-roots-proof.txt','azalea-meal-proof.txt')
(q/'Run-PreviewAzaleaMealFocused.ps1').write_text(s,encoding='utf8')
print('STAGED_MEAL_FULL_LIGHT_EXTENDED_AND_FOCUS_RUNNERS_NOT_RUN')
