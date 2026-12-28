from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve(); root=q.parent
assert root.name=='qa' and q.name=='milestone-492dev-rooted-azalea-natural-prestage'
sha=(q/'private-rebase-build-hash.txt').read_text().strip()
exe=root.parent/'target/rooted-azalea-natural-private/release/xyocraft2641.exe'
assert hashlib.sha256(exe.read_bytes()).hexdigest().upper()==sha
base='milestone-492dev-'
required=set(['native-startup-loading.bmp','native-rooted-azalea-root-natural.bmp','native-rooted-azalea-root-natural-reopened.bmp','native-rooted-azalea-surface-natural.bmp','native-rooted-azalea-surface-natural-reopened.bmp'])
optional={'native-rooted-azalea-root-inspection-lit.bmp'}
actual={p.name for p in (root/(base+'rooted-azalea-natural-focused')).glob('*.bmp')}
assert required<=actual<=required|optional
plan=[('rooted-azalea',base+'rooted-azalea-natural-focused',len(actual),'focus-'),('cold-old-azalea',base+'v36-old-azalea-cold-smoke',10,'cold-azalea-'),('cold-weather',base+'v36-weather-cold-smoke',8,'cold-weather-'),('light',base+'rooted-azalea-natural-runtime-light-focused',21,'light-')]
for phase,folder,n,prefix in plan:
    assert (q/f'private-rebase-{phase}-actual-exit.txt').read_text().strip()=='0'
    assert sha in (q/f'private-rebase-{phase}-actual.log').read_text()
    assert len(list((root/folder).glob('*.bmp')))==n
out=q/'rooted-azalea-natural-lossless-exports';out.mkdir(exist_ok=True);rows=[]
for phase,folder,n,prefix in plan:
    for src in sorted((root/folder).glob('*.bmp')):
        dest=out/(prefix+src.stem+'.png');im=Image.open(src).convert('RGB');a=im.tobytes()
        if not dest.exists():im.save(dest,compress_level=6)
        assert Image.open(dest).convert('RGB').tobytes()==a
        rows.append(f'{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(a).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}')
assert len(rows)==len(actual)+39
(out/'rgb-proof.tsv').write_text('\n'.join(rows)+'\n',encoding='utf8')
print('actual natural + 18 cold + 21 light =',len(rows),'lossless RGB exports exact',sha)
