from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve(); root=q.parent
assert root.name=='qa' and q.name=='milestone-498dev-cactus-natural-prestage'
sha=(q/'private-rebase-build-hash.txt').read_text().strip()
exe=root.parent/'target/cactus-natural-rebase-private/release/xyocraft2641.exe'
assert hashlib.sha256(exe.read_bytes()).hexdigest().upper()==sha
base='milestone-498dev-'
required={'native-startup-loading.bmp','native-cactus-natural-north.bmp','native-cactus-natural-north-reopened.bmp','native-cactus-natural-south.bmp','native-cactus-natural-south-reopened.bmp'}
optional=set()
actual={p.name for p in (root/(base+'cactus-natural-focused')).glob('*.bmp')}
assert required<=actual<=required|optional
plan=[('cactus-natural',base+'cactus-natural-focused',len(actual),'focus-'),('cold-old-azalea',base+'v39-old-azalea-cold-smoke',10,'cold-azalea-'),('cold-weather',base+'v39-weather-cold-smoke',8,'cold-weather-'),('light',base+'cactus-natural-light-focused',21,'light-')]
for phase,folder,n,prefix in plan:
    assert (q/f'private-rebase-{phase}-actual-exit.txt').read_text().strip()=='0'
    assert sha in (q/f'private-rebase-{phase}-actual.log').read_text()
    assert len(list((root/folder).glob('*.bmp')))==n
out=q/'cactus-natural-lossless-exports';out.mkdir(exist_ok=True);rows=[]
for phase,folder,n,prefix in plan:
    for src in sorted((root/folder).glob('*.bmp')):
        dest=out/(prefix+src.stem+'.png');im=Image.open(src).convert('RGB');a=im.tobytes()
        if not dest.exists():im.save(dest,compress_level=6)
        assert Image.open(dest).convert('RGB').tobytes()==a
        rows.append(f'{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(a).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}')
assert len(rows)==len(actual)+39
(out/'rgb-proof.tsv').write_text('\n'.join(rows)+'\n',encoding='utf8')
print('actual natural + 18 cold + 21 light =',len(rows),'lossless RGB exports exact',sha)
