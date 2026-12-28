from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve();root=q.parent;out=q/'ground-lossless-selected-exports';out.mkdir(exist_ok=True)
# Keep all raw ground BMPs for independent actual proof; duplicate only selected views and the small inherited light/escape/physics sets.
sel=[('physics-focused','physics-',None),('escape-focused','escape-',None),('light-focused','light-',None),('focused','ground-',[(1,'source-pose'),(1,'ordinary-shadow'),(12,'source-pose'),(21,'source-pose'),(94,'source-pose'),(207,'source-pose'),(2147484071,'source-pose'),(2147484071,'ordinary-shadow'),(2147484887,'source-pose')]),('pack-control-focused','pack-control-',[(2147484887,'source-pose')]),('pack-override-focused','pack-override-',[(2147484887,'source-pose')])]
rows=[]
for suffix,prefix,chosen in sel:
 folder=root/(q.name+'-'+suffix); assert folder.is_dir(),folder
 paths=sorted(folder.glob('*.bmp')) if chosen is None else [folder/f'native-ground-item-{i}-{name}.bmp' for i,name in chosen]
 assert paths and all(p.is_file() for p in paths),paths
 for src in paths:
  dest=out/(prefix+src.stem+'.png'); im=Image.open(src).convert('RGB'); a=im.tobytes()
  if not dest.exists(): im.save(dest,compress_level=6)
  b=Image.open(dest).convert('RGB').tobytes();assert a==b;rows.append(f'{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(a).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}')
(out/'rgb-proof.tsv').write_text('\n'.join(rows)+'\n',encoding='utf8');print(len(rows),'actual lossless selected PNGs')
