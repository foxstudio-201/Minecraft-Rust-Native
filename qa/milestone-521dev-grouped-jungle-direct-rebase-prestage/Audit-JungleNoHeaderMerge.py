from pathlib import Path
import json,subprocess
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage');o=q/'normalized-source-audit'
rows=[]
for d in sorted(o.iterdir()):
 if not d.is_dir():continue
 for k in ['base','current','held']:
  src=d/(k+'.rs');t=src.read_bytes()
  first,sep,body=t.partition(b'\n');assert first.rstrip().endswith(b'.rs:'),(d,k,first)
  (d/(k+'.no-header.rs')).write_bytes(body.lstrip(b'\r\n'))
 args=[str(d/(k+'.no-header.rs')) for k in ['current','base','held']]
 res=subprocess.run(['git','merge-file','-p','-L','CURRENT20.1','-L','BASE-SAVANNA','-L','HELD-JUNGLE-DIRECT',*args],capture_output=True)
 assert 0<=res.returncode<=127
 (d/'merged-no-header.rs').write_bytes(res.stdout)
 diff=subprocess.run(['git','diff','--no-index','--no-color','--unified=2',args[1],args[2]],capture_output=True)
 (d/'original-delta-no-header.diff').write_bytes(diff.stdout)
 rows.append(dict(file=d.name,conflicts=res.returncode))
(o/'no-header-report.json').write_text(json.dumps(rows,indent=2))
print(json.dumps(rows,indent=2))
