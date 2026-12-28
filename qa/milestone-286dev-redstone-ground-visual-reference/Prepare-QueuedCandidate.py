from pathlib import Path
import json,hashlib,re
r=Path(r'D:\dev\26.4.1 Rust');q=Path(__file__).parent;old=r/'qa/milestone-221dev-dripleaf-runtime-reference';src=r/'qa/milestone-225dev-big-dripleaf-redstone-reference';ground=r/'qa/milestone-226dev-source-ground-item-render-reference'
for phase in ('Build','Full','Focused','Light','Extended','GpuQueue'):
 s=(old/f'Run-DripleafSingleCount{phase}.ps1').read_text(encoding='utf-8-sig');s=s.replace('18.8-single-count','18.9-single-count').replace('dripleaf-runtime-single-count-private','redstone-ground-single-count-private').replace('Run-DripleafSingleCount','Run-RedstoneGroundSingleCount')
 if phase=='Build':
  s=s.replace('milestone-218dev-rooted-azalea-worldgen-reference','milestone-221dev-dripleaf-runtime-reference').replace('rooted-azalea-natural-single-count-private','dripleaf-runtime-single-count-private').replace('visual-single-count-final-run','native-run').replace('milestone-220dev-big-dripleaf-reference','milestone-225dev-big-dripleaf-redstone-reference')
 elif phase=='Full':
  s=s.replace('Set-Location qa\\milestone-221dev-dripleaf-runtime-reference\\visual-single-count-final-run','Set-Location qa\\milestone-286dev-redstone-ground-visual-reference\\native-run').replace('milestone-221dev-dripleaf-runtime-reference\\source-fixture-preflight.json','milestone-286dev-redstone-ground-visual-reference\\source-fixture-preflight.json')
  a='& pwsh -NoProfile -File "D:\\dev\\26.4.1 Rust\\tools\\qa-preflight\\Assert-SourceFixture.ps1"'
  assert a in s
  s=s.replace(a,'$env:XYO_DRIPLEAF_POWER_REFERENCE="D:\\dev\\26.4.1 Rust\\qa\\milestone-225dev-big-dripleaf-redstone-reference";$env:XYO_RUNTIME_LIGHT_PROFILES="$env:XYO_DRIPLEAF_POWER_REFERENCE\\profiles";$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES;$env:XYO_GROUND_ITEM_RENDER_REFERENCE="D:\\dev\\26.4.1 Rust\\qa\\milestone-226dev-source-ground-item-render-reference";\n'+a)
 elif phase=='GpuQueue':
  s=s.replace('milestone-218dev-rooted-azalea-worldgen-reference','milestone-221dev-dripleaf-runtime-reference').replace("n='dripleaf'","n='redstone-dripleaf'")
 else:
  s=s.replace('milestone-221dev-dripleaf-runtime-reference','milestone-286dev-redstone-ground-visual-reference').replace('milestone-221dev-dripleaf-single-count-','milestone-286dev-redstone-ground-single-count-')
  if phase=='Focused':s=s.replace('Get-Content "$q\\native-dripleaf-proof.txt";','Get-Content "$q\\native-dripleaf-proof.txt";Get-Content "$q\\native-redstone-dripleaf-proof.txt";')
 (q/f'Run-RedstoneGroundSingleCount{phase}.ps1').write_text(s,encoding='utf-8')
m=json.loads((old/'source-fixture-preflight.json').read_text(encoding='utf-8-sig'));m.update(suite=q.name,candidateHashFile='qa\\'+q.name+'\\private-single-count-build-hash.txt',candidateCwd='qa\\'+q.name+'\\native-run',candidateTarget='target\\redstone-ground-single-count-private')
h=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
for e in m['envs']:
 if e['env'] in ('XYO_RUNTIME_LIGHT_PROFILES','XYO_WEATHER_HEIGHT_REFERENCE'):
  e['relative']='qa\\'+src.name+'\\profiles'
  for f in e['files']:f['sha256']=h(src/'profiles'/f['file'])
for directory,env,files in [(src,'XYO_DRIPLEAF_POWER_REFERENCE',['source-big-dripleaf-power.tsv','source-big-dripleaf-power-tool.tsv']),(ground,'XYO_GROUND_ITEM_RENDER_REFERENCE',['source-ground-item-render.tsv'])]:
 m['envs'].append({'env':env,'relative':'qa\\'+directory.name,'files':[{'file':f,'sha256':h(directory/f)} for f in files]})
for f in m['candidateMetadata']:
 t=f['file'].split('\\')[-1];path=src/'profiles'/t if t in ('states.tsv','ao-states.tsv','source-weather-height-states.tsv') else src/t;f['sha256']=h(path)
(q/'source-fixture-preflight.json').write_text(json.dumps(m,indent=2),encoding='utf-8')
print('Prepared six runner scripts and exact preflight')
