from pathlib import Path
import re,subprocess
q=Path(__file__).parent;tmp=q/'merge';dst=q/'native-run/src';root=q.parents[1]
# Resolve two independent end-of-file additions preserving both tests/modules, before runtime merge.
rx=re.compile(r'^<<<<<<<[^\n]*\n(.*?)^\|\|\|\|\|\|\|[^\n]*\n(.*?)^=======\n(.*?)^>>>>>>>[^\n]*\n',re.M|re.S)
for n in ('assets.rs','main.rs'):
 o=tmp/('ground-'+n+'.ours');s=o.read_text();s,k=rx.subn(lambda m:m[1]+m[3],s);assert k==1 and '<<<<<<<' not in s,n;o.write_text(s,encoding='utf8',newline='\n');
# Rerun diverging runtime files on rustfmt normalized independent inputs.
for n in ('assets.rs','lightblocks.rs','main.rs','world.rs','worldgen.rs'):
 paths=[]
 for name in ('ours','base','theirs'):
  f=tmp/('fmt-runtime-'+n+'.'+name+'.rs')
  src=(tmp/('ground-'+n+'.ours')) if name=='ours' and n in ('assets.rs','main.rs') else ((root/'qa/milestone-234dev-sugar-cane-model-reference/native-run/src'/n) if name=='ours' else tmp/('runtime-'+n+'.'+name))
  f.write_text(src.read_text(),encoding='utf8',newline='\n');subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(f)],check=True);paths.append(f)
 r=subprocess.run(['git','merge-file','--diff3',*map(str,paths)]); print(n,r.returncode);(dst/n).write_bytes(paths[0].read_bytes())
