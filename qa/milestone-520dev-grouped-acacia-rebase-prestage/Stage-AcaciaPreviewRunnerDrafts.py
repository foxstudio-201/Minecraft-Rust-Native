from pathlib import Path
import hashlib,json,re
r=Path(r'D:\dev\26.4.1 Rust');qa=r/'qa';q=qa/'milestone-520dev-grouped-acacia-rebase-prestage';old=qa/'milestone-519dev-grouped-dry-vegetation-rebase-prestage';held=qa/'milestone-503dev-savanna-acacia-natural-prestage'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
rows=[]
def write(src,dst,x):
 assert not dst.exists(),dst
 dst.write_text(x,encoding='utf8',newline='')
 rows.append(dict(fromPath=str(src.relative_to(r)),fromSha256=sha(src),toPath=str(dst.relative_to(r)),toSha256=sha(dst)))
def common(x):
 return x.replace('milestone-519dev-grouped-dry-vegetation-rebase-prestage','milestone-520dev-grouped-acacia-rebase-prestage').replace('milestone-519dev-','milestone-520dev-').replace('grouped-dry-vegetation-rebase-private','grouped-acacia-rebase-private').replace('source-leaf-mipmap-oracle-five-species.tsv','source-leaf-mipmap-oracle-six-species.tsv')
def acacia_color(x):
 # Insert after the existing first leaf-mip reference line; parameter declarations stay first.
 assignment='$env:XYO_ACACIA_LEAF_COLOR_REFERENCE="D:\\dev\\26.4.1 Rust\\qa\\visual-source-leaf-audit\\source-acacia-leaf-colors.tsv";if((Get-FileHash $env:XYO_ACACIA_LEAF_COLOR_REFERENCE).Hash-ne\'03C2266FBC4236A7DCA61C2DDCED72E355D0F0DB6130409A9B9D423C9FB8B043\'){throw "Original Acacia biome tint changed"}'
 if 'XYO_ACACIA_LEAF_COLOR_REFERENCE' in x:return x
 lines=x.splitlines()
 hits=[i for i,line in enumerate(lines) if '$env:XYO_LEAF_MIP_REFERENCE=' in line]
 if hits:lines.insert(hits[0]+1,assignment)
 return '\n'.join(lines)+'\n'
for src in sorted(old.glob('Run-Preview*.ps1')):
 if 'before-' in src.name:continue
 x=common(src.read_text(encoding='utf-8-sig'));name=src.name
 if name=='Run-PreviewV40FreshWeatherColdSmoke.ps1':
  x=x.replace('milestone-518dev-grouped-cactus-ice-rebase-prestage','milestone-519dev-grouped-dry-vegetation-rebase-prestage').replace('7C1816D0390679BAF2A842CCFEBC19D992BDCCE9CA675490D1887F6854663DB6','100EC533C98AD751583A40D1760FBD7372A16E851A3343A5516EA0944FAAA6B1').replace('v40-weather-cold-smoke','v41-weather-cold-smoke')
  name='Run-PreviewV41FreshWeatherColdSmoke.ps1'
 if name=='Run-PreviewFull.draft.ps1':
  x=x.replace('ValidateSet(523)','ValidateSet(538)').replace('Get-ExactQ519Sha256','Get-ExactQ520Sha256').replace('q519-full','q520-full')
  x=x.replace('source-ground-shadow-support-1022.tsv','source-ground-shadow-support-1055.tsv')
  x=x.replace("$env:XYO_SOURCE_FLUID_RUNTIME_PROFILE=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-fluid-runtime-profile-1022.tsv'","$env:XYO_SOURCE_FLUID_RUNTIME_PROFILE_1022=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-fluid-runtime-profile-1022.tsv'\n$env:XYO_SOURCE_FLUID_RUNTIME_PROFILE=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-fluid-runtime-profile-1055.tsv'")
  x=x.replace("$env:XYO_SOURCE_MANUAL_BUCKET_PROFILE=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-manual-bucket-profile-1022.tsv'","$env:XYO_SOURCE_MANUAL_BUCKET_PROFILE_1022=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-manual-bucket-profile-1022.tsv'\n$env:XYO_SOURCE_MANUAL_BUCKET_PROFILE=Join-Path $env:XYO_SOURCE_FLUID_ORIGINAL_DIR 'source-manual-bucket-profile-1055.tsv'")
  x=x.replace("XYO_SOURCE_FLUID_RUNTIME_PROFILE='source-fluid-runtime-profile-1022.tsv';","XYO_SOURCE_FLUID_RUNTIME_PROFILE='source-fluid-runtime-profile-1055.tsv';XYO_SOURCE_FLUID_RUNTIME_PROFILE_1022='source-fluid-runtime-profile-1022.tsv';").replace("XYO_SOURCE_MANUAL_BUCKET_PROFILE='source-manual-bucket-profile-1022.tsv';","XYO_SOURCE_MANUAL_BUCKET_PROFILE='source-manual-bucket-profile-1055.tsv';XYO_SOURCE_MANUAL_BUCKET_PROFILE_1022='source-manual-bucket-profile-1022.tsv';")
  x=x.replace("'source_decorator_support_states=1022'","'source_decorator_support_states=1055'").replace("'source_ice_profiles=1022 native_support_cases='","'source_ice_profiles=1055 native_support_cases='")
  x=x.replace("foreach($v in $groupManifest.directFixtures)","foreach($name in 'XYO_ACACIA_PROFILE_REFERENCE','XYO_ACACIA_REFERENCE','XYO_ACACIA_LEAF_REFERENCE','XYO_ACACIA_SAPLING_REFERENCE','XYO_ACACIA_GROUND_SOURCE_DIR','XYO_ACACIA_HELD_SOURCE_DIR','XYO_ACACIA_OVERLAP_REFERENCE','XYO_SAVANNA_SELECTOR_REFERENCE','XYO_SAVANNA_WORLDGEN_REFERENCE'){$v=@($groupManifest.envs|? env -eq $name);if($v.Count-ne1){throw \"Exact acacia source env missing $name\"};[Environment]::SetEnvironmentVariable($name,(Join-Path $rootPath $v[0].relative),'Process')}\nforeach($v in $groupManifest.directFixtures)")
 if name=='Run-PreviewInstalledPreflight.draft.ps1':
  x=x.replace('Env:XYO_DRY_VEGETATION_PROFILE_REFERENCE','Env:XYO_ACACIA_PROFILE_REFERENCE,Env:XYO_DRY_VEGETATION_PROFILE_REFERENCE').replace('profiles=1022','profiles=1055').replace('states=1022','states=1055').replace('profiles=1055,1022','profiles=1055,1055').replace('profiles=1022,1022','profiles=1055,1055').replace('original_catalog_models=178','original_catalog_models=181')
 x=acacia_color(x)
 write(src,q/name,x)
for name in ('Run-PreviewAcaciaFocused.draft.ps1','Run-PreviewAcaciaGround.draft.ps1','Run-PreviewSavannaNaturalFocused.draft.ps1'):
 src=held/name;x=src.read_text(encoding='utf-8-sig').replace('milestone-503dev-savanna-acacia-natural-prestage','milestone-520dev-grouped-acacia-rebase-prestage').replace('milestone-502dev-acacia-runtime-focused','milestone-520dev-acacia-runtime-focused').replace('milestone-502dev-acacia-ground-item-focused','milestone-520dev-acacia-ground-item-focused').replace('milestone-503dev-savanna-acacia-natural-focused','milestone-520dev-savanna-acacia-natural-focused').replace('savanna-acacia-natural-rebase-private','grouped-acacia-rebase-private').replace('source-leaf-mipmap-oracle-five-species.tsv','source-leaf-mipmap-oracle-six-species.tsv')
 if name=='Run-PreviewSavannaNaturalFocused.draft.ps1':
  x=x.replace('python "$root\\tools\\qa-preflight\\Record-OutdoorReopenMetadataWithFluid.py"','$helper="$root\\qa\\milestone-518dev-grouped-cactus-ice-rebase-prestage\\Record-OutdoorReopenMetadataWithFluid-q518.py";if((Get-FileHash $helper).Hash-ne\'D2A377052CA6974E0E6A7E9179784340E5D6D3905021E2C50AA6A5D3521E1928\'){throw "Exact approved current camera helper changed"};python $helper')
 x=acacia_color(x)
 write(src,q/name,x)
for name in ('Compare-BrittleGuiAtlas.py','Compare-BrittleIceGround.py','Compare-DryVegetationGround.py','Run-Q519AudioAfterPreflight.ps1'):
 src=old/name;dst=q/name.replace('Q519','Q520')
 x=common(src.read_text(encoding='utf-8-sig')).replace('q519','q520').replace('Q519','Q520')
 write(src,dst,x)
src=qa/'milestone-502dev-acacia-runtime-prestage'/'Compare-AcaciaGround.py';x=src.read_text(encoding='utf-8-sig').replace('milestone-502dev-acacia-runtime-prestage','milestone-520dev-grouped-acacia-rebase-prestage').replace('milestone-503dev-savanna-acacia-natural-prestage','milestone-520dev-grouped-acacia-rebase-prestage').replace('milestone-502dev-acacia-ground-item-focused','milestone-520dev-acacia-ground-item-focused').replace('savanna-acacia-natural-rebase-private','grouped-acacia-rebase-private').replace('acacia-runtime-rebase-private','grouped-acacia-rebase-private')
write(src,q/src.name,x)
(q/'acacia-runner-draft-lineage.json').write_text(json.dumps(rows,indent=2)+'\n')
print(len(rows))