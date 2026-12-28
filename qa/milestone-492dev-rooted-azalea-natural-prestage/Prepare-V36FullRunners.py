from pathlib import Path
import json,hashlib
q=Path('qa/milestone-492dev-rooted-azalea-natural-prestage');p=Path('qa/milestone-491dev-azalea-tree-meal-prestage')
def sha(f):return hashlib.sha256(f.read_bytes()).hexdigest().upper()
m=json.loads((p/'source-fixture-azalea-meal.preview.json').read_text(encoding='utf-8-sig'));m['suite']='Original rooted azalea v36 source feature/placed/natural generation, original two-order world migration and inherited regressions';m['candidateHashFile']=str(q/'private-rebase-build-hash.txt');m['candidateCwd']=str(q/'native-run');m['candidateTarget']='target\\rooted-azalea-natural-private'
groups=[('XYO_ROOTED_AZALEA_REFERENCE',Path('qa/milestone-216dev-rooted-azalea-feature-reference'),['source-rooted-azalea-feature.tsv']),('XYO_ROOTED_AZALEA_PLACED_REFERENCE',Path('qa/milestone-217dev-rooted-azalea-placed-reference'),['source-rooted-azalea-placed.tsv']),('XYO_ROOTED_AZALEA_WORLDGEN_REFERENCE',Path('qa/milestone-218dev-rooted-azalea-worldgen-reference'),['positive-region.txt']+[f'source-rooted-azalea-{r}-{o}.tsv' for r in ['lush','lush-south','pale','pale-west','positive--1420-995'] for o in ['forward','reverse']])]
for n,d,fs in groups:m['envs'].append({'env':n,'relative':str(d),'files':[{'file':f,'sha256':sha(d/f)} for f in fs]})
(q/'source-fixture-rooted-azalea-natural.preview.json').write_text(json.dumps(m,indent=2)+'\n',encoding='utf8')
s=(p/'Run-PreviewFull.ps1').read_text(encoding='utf-8-sig')
s=s.replace('18.9-azalea-meal-full-test','v36-rooted-azalea-natural-full-test').replace('Set-Location qa\\milestone-491dev-azalea-tree-meal-prestage\\native-run','Set-Location qa\\milestone-492dev-rooted-azalea-natural-prestage\\native-run').replace('target\\azalea-tree-meal-private','target\\rooted-azalea-natural-private').replace('milestone-491dev-azalea-tree-meal-prestage\\private-rebase-full-exit.txt','milestone-492dev-rooted-azalea-natural-prestage\\private-rebase-full-exit.txt').replace('milestone-491dev-azalea-tree-meal-prestage\\source-fixture-azalea-meal.preview.json','milestone-492dev-rooted-azalea-natural-prestage\\source-fixture-rooted-azalea-natural.preview.json')
# Keep the actual q491 failed legacy save as an immutable source, not q492 output.
s=s.replace('$env:XYO_AZALEA_OLD_EMPTY_NATIVE_REFERENCE="$thisQa\\failed-native-retry-empty-fluid-v4"','$env:XYO_AZALEA_OLD_EMPTY_NATIVE_REFERENCE="$rootPath\\qa\\milestone-491dev-azalea-tree-meal-prestage\\failed-native-retry-empty-fluid-v4"')
a='& pwsh -NoProfile -File "D:\\dev\\26.4.1 Rust\\tools\\qa-preflight\\Assert-SourceFixture.ps1"';assert s.count(a)==1
setup='$env:XYO_ROOTED_AZALEA_REFERENCE="$rootPath\\qa\\milestone-216dev-rooted-azalea-feature-reference";$env:XYO_ROOTED_AZALEA_PLACED_REFERENCE="$rootPath\\qa\\milestone-217dev-rooted-azalea-placed-reference";$env:XYO_ROOTED_AZALEA_WORLDGEN_REFERENCE="$rootPath\\qa\\milestone-218dev-rooted-azalea-worldgen-reference";'
s=s.replace(a,setup+a);(q/'Run-PreviewFull.ps1').write_text(s,encoding='utf8')
for f in ['Run-PreviewLight.ps1','Run-PreviewExtended.ps1','Run-PreviewInstalledPreflight.ps1']:
 s=(p/f).read_text(encoding='utf-8-sig').replace('milestone-491dev-azalea-tree-meal-prestage','milestone-492dev-rooted-azalea-natural-prestage').replace('azalea-tree-meal-private','rooted-azalea-natural-private').replace('milestone-491dev-azalea-meal-runtime-','milestone-492dev-rooted-azalea-natural-runtime-').replace('18.9-azalea-meal','v36-rooted-azalea-natural').replace('source-fixture-azalea-meal.preview.json','source-fixture-rooted-azalea-natural.preview.json')
 (q/f).write_text(s,encoding='utf8')
print('V36 full and immutable 13 source fixture binding staged')
