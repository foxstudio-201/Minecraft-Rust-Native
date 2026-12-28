from pathlib import Path
import shutil,os
root=Path.cwd();q=root/'qa/milestone-129dev-oit-reference';d=q/'dry-run'
d.mkdir(exist_ok=True);(d/'src').mkdir(exist_ok=True);(d/'qa/milestone-129dev-oit-reference').mkdir(parents=True,exist_ok=True)
for n in ['main.rs','startup.rs','render.rs','fog_gl.rs']:shutil.copy(root/'src'/n,d/'src'/n)
for n in ['oit-gl-stage.rs','oit-math-stage.rs','oit-shader-qa-stage.rs']:shutil.copy(q/n,d/'qa/milestone-129dev-oit-reference'/n)
qroot=q;os.chdir(d)
exec((q/'integrate-oit-live.py').read_text())

exec((qroot/'integrate-oit-proof-support.py').read_text())
exec((qroot/'integrate-oit-horizon.py').read_text())