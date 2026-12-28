from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve();root=q.parent;assert root.name=='qa'
sha=(q/'private-rebase-build-hash.txt').read_text().strip();exe=root.parent/'target/rooted-dirt-hanging-roots-private/release/xyocraft2641.exe';assert hashlib.sha256(exe.read_bytes()).hexdigest().upper()==sha
plan=[('roots','milestone-490dev-roots-runtime-focused',4,'focus-'),('roots-ground','milestone-490dev-roots-ground-item-focused',6,'ground-'),('light','milestone-490dev-roots-runtime-light-focused',21,'light-')]
for phase,folder,n,prefix in plan:
 assert (q/f'private-rebase-{phase}-actual-exit.txt').read_text().strip()=='0';assert sha in (q/f'private-rebase-{phase}-actual.log').read_text();assert len(list((root/folder).glob('*.bmp')))==n
out=q/'roots-lossless-exports';out.mkdir(exist_ok=True);rows=[]
for phase,folder,n,prefix in plan:
 for src in sorted((root/folder).glob('*.bmp')):
  dest=out/(prefix+src.stem+'.png');im=Image.open(src).convert('RGB');a=im.tobytes()
  if not dest.exists():im.save(dest,compress_level=6)
  assert Image.open(dest).convert('RGB').tobytes()==a;rows.append(f'{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(a).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}')
assert len(rows)==31;(out/'rgb-proof.tsv').write_text('\n'.join(rows)+'\n',encoding='utf8');print('actual roots4+ground6+light21 = 31 lossless RGB exports exact',sha)