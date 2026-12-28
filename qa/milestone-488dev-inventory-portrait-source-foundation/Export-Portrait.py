from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve();root=q.parent;assert root.name=='qa'
focus=root/'milestone-488dev-portrait-runtime-focused';light=root/'milestone-488dev-portrait-runtime-light-focused';sha=(q/'private-rebase-build-hash.txt').read_text().strip();exe=root.parent/'target/inventory-portrait-after-v35-ground-private/release/xyocraft2641.exe';assert hashlib.sha256(exe.read_bytes()).hexdigest().upper()==sha
assert (q/'private-rebase-portrait-actual-exit.txt').read_text().strip()=='0' and (q/'private-rebase-light-actual-exit.txt').read_text().strip()=='0';assert sha in (q/'private-rebase-portrait-actual.log').read_text() and sha in (q/'private-rebase-light-actual.log').read_text()
plan=[('wide',26),('slim',26),('pack-upper',2),('pack-meta',2),('pack-overlay',2)];folders=[]
for label,count in plan:
 d=focus/label;assert (d/'actual-exit.txt').read_text().strip()=='0';assert len(list(d.glob('*.bmp')))==count;folders.append((d,label+'-'))
assert len(list(light.glob('*.bmp')))==21;folders.append((light,'light-'));out=q/'portrait-lossless-exports';out.mkdir(exist_ok=True);rows=[]
for folder,prefix in folders:
 for src in sorted(folder.glob('*.bmp')):
  dest=out/(prefix+src.stem+'.png');im=Image.open(src).convert('RGB');a=im.tobytes()
  if not dest.exists():im.save(dest,compress_level=6)
  assert Image.open(dest).convert('RGB').tobytes()==a;rows.append(f'{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(a).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}')
assert len(rows)==79;(out/'rgb-proof.tsv').write_text('\n'.join(rows)+'\n',encoding='utf8');print('actual portrait58 and light21 = 79 lossless RGB exports exact',sha)