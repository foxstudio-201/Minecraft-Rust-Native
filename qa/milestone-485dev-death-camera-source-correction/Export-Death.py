from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve();root=q.parent;assert root.name=="qa";out=q/'death-lossless-exports';out.mkdir(exist_ok=True);rows=[]
for suffix,prefix,count in [('focused','',15),('light-focused','light-',21)]:
 folder=root/('milestone-485dev-death-camera-runtime-'+suffix);paths=sorted(folder.glob('*.bmp'));assert len(paths)==count,(folder,len(paths),count)
 for src in paths:
  dest=out/(prefix+src.stem+'.png');im=Image.open(src).convert('RGB');a=im.tobytes()
  if not dest.exists():im.save(dest,compress_level=6)
  b=Image.open(dest).convert('RGB').tobytes();assert a==b;rows.append(f'{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(a).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}')
(out/'rgb-proof.tsv').write_text('\n'.join(rows)+'\n',encoding='utf8');print(len(rows),'actual lossless PNGs')


