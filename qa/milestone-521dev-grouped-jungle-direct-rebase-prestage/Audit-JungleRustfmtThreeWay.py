from pathlib import Path
import json,subprocess,hashlib
r=Path(r'D:\dev\26.4.1 Rust');q=r/'qa/milestone-521dev-grouped-jungle-direct-rebase-prestage';qa=r/'qa'
base=qa/'milestone-287dev-savanna-natural-visual-reference/native-run';held=qa/'milestone-299dev-jungle-selector-native-reference/native-run';cur=r
rep=json.loads((q/'three-way-initial-rebase.json').read_text())
o=q/'normalized-source-audit';assert not o.exists();o.mkdir()
rows=[]
for row in rep['rows']:
 k=row['file'];b=base/k;h=held/k;c=cur/k
 if not b.exists() or row['mode']=='identical-both':continue
 name=Path(k).name
 dest=o/name;dest.mkdir()
 for label,path in [('base',b),('held',h),('current',c)]:
  run=subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true','--emit','stdout',str(path)],capture_output=True)
  if run.returncode:
   (dest/(label+'.error.txt')).write_bytes(run.stderr)
   raise RuntimeError((name,label,run.returncode))
  (dest/(label+'.rs')).write_bytes(run.stdout)
 res=subprocess.run(['git','-c','core.autocrlf=false','merge-file','-p','-L','CURRENT20.1','-L','BASE-SAVANNA','-L','HELD-JUNGLE-DIRECT',str(dest/'current.rs'),str(dest/'base.rs'),str(dest/'held.rs')],capture_output=True)
 assert 0<=res.returncode<=127
 (dest/'merged.rs').write_bytes(res.stdout)
 diff=subprocess.run(['git','diff','--no-index','--no-color','--unified=2',str(dest/'base.rs'),str(dest/'held.rs')],capture_output=True)
 (dest/'original-delta.diff').write_bytes(diff.stdout)
 rows.append(dict(file=k,originalInitialConflicts=row['conflictBlocks'],normalizedConflicts=res.returncode,originalDiffBytes=len(diff.stdout),sourceFormatOnlyBytes=sum(len((dest/(x+'.rs')).read_bytes()) for x in ['base','current','held'])))
(o/'report.json').write_text(json.dumps(rows,indent=2))
print(json.dumps(rows,indent=2))
