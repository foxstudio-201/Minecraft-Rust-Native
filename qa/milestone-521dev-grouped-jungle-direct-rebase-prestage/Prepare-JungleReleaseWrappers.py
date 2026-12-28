from pathlib import Path
import re,hashlib,json
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage');old=q.with_name('milestone-520dev-grouped-acacia-rebase-prestage')
def transform(s):
 return s.replace('milestone-520dev-grouped-acacia-rebase-prestage','milestone-521dev-grouped-jungle-direct-rebase-prestage').replace('milestone-520dev-','milestone-521dev-').replace('grouped-acacia-rebase-private','grouped-jungle-direct-rebase-private').replace('source-leaf-mipmap-oracle-six-species.tsv','source-leaf-mipmap-oracle-seven-species.tsv')
def add_tint(s):
 if 'XYO_ACACIA_LEAF_COLOR_REFERENCE' in s:
  s='$env:XYO_JUNGLE_LEAF_COLOR_REFERENCE="D:\\dev\\26.4.1 Rust\\qa\\visual-source-leaf-audit\\source-jungle-leaf-colors.tsv";if((Get-FileHash $env:XYO_JUNGLE_LEAF_COLOR_REFERENCE).Hash-ne"341533795ECD4D2E74708C4DB3DC40B0E335CBB3B193358B9F6068D99B32C3E9"){throw "Original Jungle biome tint changed"}\n'+s
 return s
names=[p for p in old.glob('Run-Preview*.ps1')]+[p for p in old.glob('Compare-*.py')]
for p in names:
 s=transform(p.read_text(encoding='utf8-sig'))
 if p.name.startswith('Run-Preview') and p.name not in ('Run-PreviewFull.draft.ps1','Run-PreviewInstalledPreflight.draft.ps1'):
  s=add_tint(s)
 if p.name=='Run-PreviewFull.draft.ps1':
  s=s.replace('ValidateSet(538)','ValidateSet(552)').replace('ExpectedTests-ne538','ExpectedTests-ne552').replace('Get-ExactQ520Sha256','Get-ExactQ521Sha256').replace('q520-full','q521-full').replace('source-ground-shadow-support-1055.tsv','source-ground-shadow-support-1109.tsv')
  s=s.replace("$env:XYO_SOURCE_FLUID_RUNTIME_PROFILE=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-fluid-runtime-profile-1055.tsv'","$env:XYO_SOURCE_FLUID_RUNTIME_PROFILE_1055=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-fluid-runtime-profile-1055.tsv';$env:XYO_SOURCE_FLUID_RUNTIME_PROFILE=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-fluid-runtime-profile-1109.tsv'")
  s=s.replace("$env:XYO_SOURCE_MANUAL_BUCKET_PROFILE=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-manual-bucket-profile-1055.tsv'","$env:XYO_SOURCE_MANUAL_BUCKET_PROFILE_1055=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-manual-bucket-profile-1055.tsv';$env:XYO_SOURCE_MANUAL_BUCKET_PROFILE=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-manual-bucket-profile-1109.tsv'")
  # manifest names are exact, assign every declared env (including current and explicitly frozen historical profiles)
  a='foreach($v in $groupManifest.directFixtures)'
  assert s.count(a)==1
  s=s.replace(a,"foreach($v in $groupManifest.envs){$p=Join-Path $rootPath $v.relative;[Environment]::SetEnvironmentVariable($v.env,$p,'Process')}\n$env:XYO_SOURCE_FLUID_BOUNDARY_SLICE_1055=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-fluid-boundary-slice.tsv';$env:XYO_SOURCE_FLUID_BOUNDARY_SLICE=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-fluid-boundary-slice-1109.tsv'\n"+a)
  s=s.replace("XYO_SOURCE_FLUID_RUNTIME_PROFILE='source-fluid-runtime-profile-1055.tsv'","XYO_SOURCE_FLUID_RUNTIME_PROFILE='source-fluid-runtime-profile-1109.tsv';XYO_SOURCE_FLUID_RUNTIME_PROFILE_1055='source-fluid-runtime-profile-1055.tsv'").replace("XYO_SOURCE_MANUAL_BUCKET_PROFILE='source-manual-bucket-profile-1055.tsv'","XYO_SOURCE_MANUAL_BUCKET_PROFILE='source-manual-bucket-profile-1109.tsv';XYO_SOURCE_MANUAL_BUCKET_PROFILE_1055='source-manual-bucket-profile-1055.tsv'")
  s=s.replace("XYO_SOURCE_FLUID_BOUNDARY_SLICE='source-fluid-boundary-slice.tsv'","XYO_SOURCE_FLUID_BOUNDARY_SLICE='source-fluid-boundary-slice-1109.tsv';XYO_SOURCE_FLUID_BOUNDARY_SLICE_1055='source-fluid-boundary-slice.tsv'")
  s=s.replace('source_decorator_support_states=1055','source_decorator_support_states=1109').replace('source_ice_profiles=1055','source_ice_profiles=1109')
 if p.name=='Run-PreviewInstalledPreflight.draft.ps1':
  s=s.replace('Env:XYO_ACACIA_PROFILE_REFERENCE','Env:XYO_JUNGLE_COCOA_PROFILE_REFERENCE,Env:XYO_ACACIA_PROFILE_REFERENCE')
  s=s.replace('profiles=1055 shapes98','profiles=1109 shapes110').replace('profiles=1055 exact_source_hash','profiles=1109 exact_source_hash').replace('states=1055','states=1109').replace('profiles=1055,1055','profiles=1109,1109').replace('profiles=1055 original_catalog_models=181','profiles=1109 original_catalog_models=188')
 (q/p.name).write_text(s,encoding='utf8')
# Direct new wrappers use same verified actual gameplay invocation, independent source hashes and exact frame set.
s=(q/'Run-PreviewAcaciaFocused.draft.ps1').read_text()
s=s.replace('milestone-521dev-acacia-runtime-focused','milestone-521dev-jungle-cocoa-runtime-focused').replace('XYO_ACACIA_RUNTIME_ONLY_QA','XYO_JUNGLE_COCOA_RUNTIME_ONLY_QA')
s=s.replace('$env:XYO_ACACIA_SAPLING_REFERENCE=', '$env:XYO_JUNGLE_SAPLING_REFERENCE="D:\\dev\\26.4.1 Rust\\qa\\milestone-295dev-jungle-sapling-reference";$env:XYO_ACACIA_SAPLING_REFERENCE=',1)
s=s.replace('native-acacia-runtime-proof.txt','native-jungle-cocoa-runtime-proof.txt').replace('acacia-focused-pass.txt','jungle-cocoa-focused-pass.txt')
a=s.index('$required=@(');b=s.index(');if(@(Compare-Object',a)
files=['native-startup-loading.bmp','native-jungle-sapling-planted.bmp','native-jungle-single-grown.bmp','native-jungle-mega-blocked.bmp','native-jungle-mega-before.bmp','native-jungle-mega-grown.bmp','native-jungle-mega-reopened.bmp','native-cocoa-placed-age0.bmp','native-cocoa-grown-age2.bmp','native-cocoa-support-loss-beans.bmp']
s=s[:a]+'$required=@('+','.join('"'+f+'"' for f in files)+s[b:]
s=s.replace('Exact Acacia actual frame set differs','Exact Jungle/Cocoa actual frame set differs')
(q/'Run-PreviewJungleCocoaFocused.draft.ps1').write_text(s)
s=(q/'Run-PreviewAcaciaGround.draft.ps1').read_text().replace('milestone-521dev-acacia-ground-item-focused','milestone-521dev-jungle-cocoa-ground-item-focused').replace('XYO_GROUND_ACACIA_ONLY_QA','XYO_GROUND_JUNGLE_COCOA_ONLY_QA')
s=s.replace('Get-Content "$q\\ground-catalog-focused-pass.txt";','if(@(Get-ChildItem $q -File -Filter "*.bmp").Count-ne16){throw "Exact source 7-item ground actual set differs"};Get-Content "$q\\ground-catalog-focused-pass.txt";')
(q/'Run-PreviewJungleCocoaGround.draft.ps1').write_text(s)
s=(q/'Compare-AcaciaGround.py').read_text()
for a,b in [('acacia-ground-increment','jungle-cocoa-ground-increment'),('CC54FB3CE101A14849164AA682DE0BCD2641CA173B2F5FACBD346A8A8AE4226F','6BA2B78CBA74367F60FA516DE4993C5C2A14836C82B58E398E82F1C60E2047BB'),('0271B9DD0048C5DAEFD70E596D4B7A7EC1A3375669A8AF523C720BFE6DF632B8','D35E1F6512144B76EBECAA7802C138514080FFD6C64885F6FE7A9100F8234811'),('5E0479DE15010324E89901800F7AE28FD462AC259941CA40960FCF4DE8DE4829','C3CCF66F286F10265520267FCC4F947355D23E5EFA89DB92C39DFA10AB3C54FF'),('0D0E00720F0834CAC68074F4A2DBAE437C0AEE099608A199F1A01D4E3211FB82','0B7A560C5A6A98AABCFB097E36AB48AFFED0205C50B2BA5B77DDEFB26017E6CD'),('actual Acacia log','actual Jungle log')]:
 assert a in s,a;s=s.replace(a,b)
s=s.replace('len(results)==3','len(results)==7').replace('len(cat)==3','len(cat)==7')
(q/'Compare-JungleCocoaGround.py').write_text(s)
print('copied exact inherited wrappers',len(names),'and new 2 actual + source comparator')