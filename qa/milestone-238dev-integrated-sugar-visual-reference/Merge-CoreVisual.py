from pathlib import Path
import subprocess
root=Path(__file__).resolve().parents[2]; q=Path(__file__).parent; dst=q/'native-run/src'; tmp=q/'merge';tmp.mkdir(exist_ok=True)
def merge(base,theirs,tag):
 for p in sorted(theirs.glob('*.rs')):
  b=base/p.name;o=dst/p.name
  if not b.exists():
   if o.exists() and o.read_bytes()!=p.read_bytes():raise RuntimeError('new collision '+p.name)
   if not o.exists():o.write_bytes(p.read_bytes());print(tag,'NEW',p.name)
   continue
  if p.read_text()==b.read_text():continue
  if not o.exists():raise RuntimeError('missing ours '+p.name)
  paths=[]
  for name,src in [('ours',o),('base',b),('theirs',p)]:
   f=tmp/(tag+'-'+p.name+'.'+name);f.write_text(src.read_text(),encoding='utf8',newline='\n');paths.append(f)
  r=subprocess.run(['git','merge-file','--diff3',*map(str,paths)]);print(tag,p.name,r.returncode,flush=True);o.write_bytes(paths[0].read_bytes())
merge(root/'qa/milestone-221dev-dripleaf-runtime-reference/visual-single-count-final-run/src',root/'qa/milestone-226dev-source-ground-item-render-reference/native-run/src','ground')
merge(root/'qa/milestone-221dev-dripleaf-runtime-reference/runtime-run/src',root/'qa/milestone-232dev-sugar-cane-runtime-reference/native-run/src','runtime')
