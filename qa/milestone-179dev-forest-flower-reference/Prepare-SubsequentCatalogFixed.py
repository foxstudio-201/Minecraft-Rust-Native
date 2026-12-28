from pathlib import Path
import shutil,subprocess,json,re
base=Path(__file__).parent.parent;patch=base/'milestone-179dev-forest-flower-reference/Patch-CatalogProof.py'
for n,prefix,minimum in [(180,'ForestFlowersWorldgen',268),(182,'SingleFlower',270),(183,'NoiseFlower',None)]:
 q=next(base.glob(f'milestone-{n}dev-*reference'));st=q/'visual-catalog-fixed-run';assert not st.exists();shutil.copytree(q/'visual-single-count-final-run',st);subprocess.run(['python',str(patch),str(st/'src/main.rs')],check=True)
 src=q/'source-fixture-preflight.json';m=json.loads(src.read_text(encoding='utf-8-sig'))
 for k in ('candidateHashFile','candidateTarget','candidateCwd'):m[k]=m[k].replace('single-count','catalog-fixed')
 m['suite']+='-catalog-fixed';(q/'source-fixture-catalog-fixed.json').write_text(json.dumps(m,indent=2),encoding='utf8')
 for phase in ('Build','Full','Focused','Light','Extended','GpuQueue'):
  name=f'Run-{prefix}SingleCount{phase}'+('LongWait' if phase=='GpuQueue' else '')+'.ps1';s=(q/name).read_text(encoding='utf-8-sig').replace('single-count','catalog-fixed').replace('SingleCount','CatalogFixed').replace('source-fixture-preflight.json','source-fixture-catalog-fixed.json').replace('AddHours(4)','AddHours(12)')
  if phase=='GpuQueue':
   expr=f" -or (Get-Content \"$q\\private-catalog-fixed-full.log\" -Raw) -notmatch '{minimum} passed; 0 failed'" if minimum else ''
   proof=r'''$full="$q\private-catalog-fixed-full-exit.txt";while(!(Test-Path $full)){if((Get-Date)-gt $deadline){throw 'Corrected full timeout'};Start-Sleep 15};if((Get-Content $full -Raw).Trim() -ne '0' -or (Get-Content "$q\private-catalog-fixed-full.log" -Raw) -notmatch 'source_creative_actual_click_all_catalog_ids=\d+' '''+expr+r'''){throw 'Actual catalog regression missing'}
'''
   s=s.replace('foreach($phase in',proof+'foreach($phase in')
  (q/f'Run-{prefix}CatalogFixed{phase}.ps1').write_text(s,encoding='utf8')
 print('Prepared',q.name)
