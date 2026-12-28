from pathlib import Path
import hashlib,json
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-520dev-grouped-acacia-rebase-prestage')
sha=lambda b:hashlib.sha256(b).hexdigest().upper()
rows=[]
for p in q.glob('Run-Preview*.ps1'):
 b=p.read_bytes();x=b.decode('utf8');lines=x.splitlines()
 hits=[i for i,l in enumerate(lines) if l.startswith('$env:XYO_ACACIA_LEAF_COLOR_REFERENCE=') and 'XYO_ACACIA_SAPLING_REFERENCE' not in l]
 if hits and hits[0]>1:
  assert len(hits)==1,(p,hits);line=lines.pop(hits[0]);lines.insert(1 if lines[0].startswith('param(') else 0,line)
  x='\n'.join(lines)+'\n'
 if p.name=='Run-PreviewV41FreshWeatherColdSmoke.ps1':
  for old,new in [("-Checkpoint '19.7-dev'","-Checkpoint '19.9-dev'"),('milestone-518dev-manual-bucket-extended-moody','milestone-519dev-manual-bucket-extended-moody'),('generator overworld_source_dry_vegetation_v40','generator overworld_source_savanna_trees_v41'),('EXACT_V40_FRESH_WEATHER_COLD_SMOKE_PASS','EXACT_V41_FRESH_WEATHER_COLD_SMOKE_PASS')]:
   assert x.count(old)==1,(old,x.count(old));x=x.replace(old,new)
 if x.encode()!=b:
  p.write_text(x,encoding='utf8',newline='')
  rows.append(dict(file=p.name,before=sha(b),after=sha(p.read_bytes())))
(q/'acacia-wrapper-source-identity-corrections.json').write_text(json.dumps(rows,indent=2)+'\n')
print(len(rows))