from pathlib import Path
import subprocess,shutil
R=Path(r'D:\dev\26.4.1 Rust\qa');a=R/'milestone-185dev-moss-vegetation-reference/visual-mean-padded-camera-run/src';b=R/'milestone-186dev-pale-moss-carpet-reference/visual-mean-padded-camera-run/src';c=R/'milestone-424dev-moss-vegetation-rebase/native-run';q=R/'milestone-429dev-pale-carpet-rebase';out=q/'native-run';shutil.copytree(c,out);work=q/'merge-inputs';work.mkdir()
for f in sorted(set(x.name for x in a.glob('*.rs'))|set(x.name for x in b.glob('*.rs'))):
 x,y,z=a/f,b/f,out/'src'/f
 if not x.exists(): assert y.exists() and not z.exists();shutil.copy2(y,z);print('ADD',f);continue
 assert y.exists()
 if x.read_bytes()==y.read_bytes():continue
 if z.read_bytes()==x.read_bytes():shutil.copy2(y,z);print('COPY',f);continue
 d=work/f;d.mkdir();p=[]
 for n,src in [('ours',z),('base',x),('theirs',y)]:
  t=d/(n+'.rs');shutil.copy2(src,t);subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(t)],check=True);p.append(t)
 result=subprocess.run(['git','merge-file','-p',*map(str,p)],capture_output=True);(d/'result.rs').write_bytes(result.stdout);z.write_bytes(result.stdout);print('MERGE',f,'conflicts',result.returncode)


