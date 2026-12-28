from pathlib import Path
import shutil,os
root=Path.cwd();q=root/'qa/milestone-130dev-fluid-fog-reference';d=q/'dry-run'
d.mkdir(exist_ok=True);(d/'src').mkdir(exist_ok=True);(d/'qa/milestone-130dev-fluid-fog-reference').mkdir(parents=True,exist_ok=True)
for n in (root/'src').glob('*.rs'):shutil.copy(n,d/'src'/n.name)
for n in ['fluid-fog-stage.rs','water-biome-stage.rs','fluid-visual-stage.rs']:shutil.copy(q/n,d/'qa/milestone-130dev-fluid-fog-reference'/n)
qroot=q;os.chdir(d);exec((q/'integrate-medium-fog.py').read_text())

exec((qroot/'integrate-fluid-visuals.py').read_text())