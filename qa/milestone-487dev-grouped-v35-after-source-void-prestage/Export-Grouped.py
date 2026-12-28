from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve(); root=q.parent; assert root.name=='qa'
focus=root/'milestone-487dev-grouped-v35-runtime-focused'; light=root/'milestone-487dev-grouped-v35-runtime-light-focused'
mandatory={'native-startup-loading.bmp','native-spore-natural-unmodified.bmp','native-spore-natural-reopened.bmp','native-spore-natural-inspection-lit.bmp','native-spore-natural-particles.bmp','native-standalone-cave-vines-natural.bmp','native-standalone-cave-vines-reopened.bmp','native-classic-vine-natural.bmp','native-classic-vine-natural-reopened.bmp','native-classic-vine-inspection-lit.bmp'}
optional={'native-standalone-cave-vines-close.bmp'} # source camera only emitted if >=2 verified rays
assert (focus/'grouped-v35-focused-pass.txt').read_text().strip()=='PASS'
actual={p.name for p in focus.glob('*.bmp')};assert mandatory<=actual<=mandatory|optional,(mandatory-actual,actual-mandatory-optional)
assert len(list(light.glob('*.bmp')))==21
out=q/'grouped-lossless-exports';out.mkdir(exist_ok=True);rows=[]
for folder,prefix in [(focus,''),(light,'light-')]:
 for src in sorted(folder.glob('*.bmp')):
  dest=out/(prefix+src.stem+'.png');im=Image.open(src).convert('RGB');a=im.tobytes()
  if not dest.exists():im.save(dest,compress_level=6)
  b=Image.open(dest).convert('RGB').tobytes();assert a==b;rows.append(f'{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(a).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}')
(out/'rgb-proof.tsv').write_text('\n'.join(rows)+'\n',encoding='utf8');print(len(rows),'actual source scenes and light PNGs lossless',len(actual),'focus')
