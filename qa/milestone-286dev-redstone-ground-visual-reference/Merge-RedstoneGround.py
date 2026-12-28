from pathlib import Path
import shutil,subprocess
q=Path(__file__).parent;root=q.parent;base=root/'milestone-221dev-dripleaf-runtime-reference/runtime-run/src';theirs=root/'milestone-225dev-big-dripleaf-redstone-reference/runtime-run/src';ours=root/'milestone-226dev-source-ground-item-render-reference/native-run';dst=q/'native-run';shutil.copytree(ours,dst);tmp=q/'merge';tmp.mkdir()
for f in sorted(theirs.glob('*.rs')):
 b=base/f.name;o=dst/'src'/f.name
 if not b.exists():assert not o.exists();shutil.copyfile(f,o);print('NEW',f.name);continue
 if f.read_bytes()==b.read_bytes():continue
 paths=[]
 for role,p in [('ours',o),('base',b),('theirs',f)]:
  v=tmp/(f.name+'.'+role+'.rs');v.write_text(p.read_text(),encoding='utf8',newline='\n');subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(v)],check=True);paths.append(v)
 z=subprocess.run(['git','merge-file','--diff3',*map(str,paths)]);print(f.name,z.returncode,flush=True);o.write_bytes(paths[0].read_bytes())
