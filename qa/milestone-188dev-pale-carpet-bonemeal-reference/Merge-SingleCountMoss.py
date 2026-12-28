from pathlib import Path
import subprocess
q=Path(__file__).parent;root=q.parents[1];dst=q/'visual-single-count-final-run/src';base=root/'qa/milestone-183dev-noise-flower-worldgen-reference/visual-mean-padded-camera-run/src';theirs=q/'visual-mean-padded-camera-run/src';tmp=q/'single-count-source-merge';tmp.mkdir(exist_ok=True)
for f in sorted(theirs.glob('*.rs')):
 b=base/f.name;o=dst/f.name
 if not b.exists():assert not o.exists();o.write_bytes(f.read_bytes());print('NEW',f.name);continue
 if b.read_text()==f.read_text():continue
 paths=[]
 for name,src in [('ours',o),('base',b),('theirs',f)]:
  a=tmp/(f.name+'.'+name);a.write_text(src.read_text(),encoding='utf8',newline='\n');paths.append(a)
 r=subprocess.run(['git','merge-file','--diff3',*map(str,paths)]);o.write_bytes(paths[0].read_bytes());print(f.name,r.returncode,flush=True)
