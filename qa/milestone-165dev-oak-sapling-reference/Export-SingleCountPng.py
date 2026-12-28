from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]); root=q.parent; out=q/'single-count-lossless-exports'
out.mkdir(exist_ok=True); rows=[]
for folder,prefix in [('milestone-165dev-sapling-single-count-focused',''),('milestone-165dev-sapling-single-count-font-pack-focused','pack-'),('milestone-165dev-sapling-single-count-light-focused','light-')]:
 for src in sorted((root/folder).glob('*.bmp')):
  dest=out/(prefix+src.stem+'.png'); im=Image.open(src).convert('RGB'); a=im.tobytes()
  if not dest.exists(): im.save(dest,compress_level=6)
  b=Image.open(dest).convert('RGB').tobytes();assert a==b;rows.append(f'{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(a).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}')
(out/'rgb-proof.tsv').write_text('\n'.join(rows)+'\n',encoding='utf8');print(len(rows),'actual lossless PNGs')

