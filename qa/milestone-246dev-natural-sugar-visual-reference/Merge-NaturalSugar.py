from pathlib import Path
import subprocess
q=Path(__file__).parent;r=q.parents[1];dst=q/'native-run/src';base=r/'qa/milestone-232dev-sugar-cane-runtime-reference/native-run/src';theirs=r/'qa/milestone-244dev-sugar-cane-migration-reference/native-run/src';tmp=q/'merge';tmp.mkdir(exist_ok=True)
for f in sorted(theirs.glob('*.rs')):
 b=base/f.name;o=dst/f.name
 if not b.exists():assert not o.exists();o.write_bytes(f.read_bytes());print('NEW',f.name);continue
 if b.read_text()==f.read_text():continue
 # Metadata has already been updated to same verified q231 values in visual q238.
 if f.name in ('decorators.rs','freeze_gen.rs','ice_block.rs','ice_decor.rs','ice_placement.rs','lichen.rs','lightblocks.rs','weather.rs'):continue
 paths=[]
 for n,src in [('ours',o),('base',b),('theirs',f)]:
  a=tmp/(f.name+'.'+n+'.rs');a.write_text(src.read_text(),encoding='utf8',newline='\n');subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(a)],check=True);paths.append(a)
 res=subprocess.run(['git','merge-file','--diff3',*map(str,paths)]);o.write_bytes(paths[0].read_bytes());print(f.name,res.returncode,flush=True)
