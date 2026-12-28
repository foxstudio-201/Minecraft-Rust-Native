from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve(); root=q.parent
assert root.name=='qa' and q.name=='milestone-495dev-sugar-cane-runtime-prestage'
sha=(q/'private-rebase-build-hash.txt').read_text().strip()
exe=root.parent/'target/sugar-cane-runtime-rebase-private/release/xyocraft2641.exe'
assert hashlib.sha256(exe.read_bytes()).hexdigest().upper()==sha
base='milestone-495dev-'
plan=[('sugar-cane',base+'sugar-cane-runtime-focused',9,'focus-'),('sugar-cane-ground',base+'sugar-cane-ground-item-focused',4,'ground-'),('light',base+'sugar-cane-runtime-light-focused',21,'light-')]
assert (q/'private-sugar-cane-ground-compare-exit.txt').read_text().strip()=='0'
for phase,folder,n,prefix in plan:
    assert (q/f'private-rebase-{phase}-actual-exit.txt').read_text().strip()=='0'
    assert sha in (q/f'private-rebase-{phase}-actual.log').read_text()
    assert len(list((root/folder).glob('*.bmp')))==n
out=q/'sugar-cane-runtime-lossless-exports';out.mkdir(exist_ok=True);rows=[]
for phase,folder,n,prefix in plan:
    for src in sorted((root/folder).glob('*.bmp')):
        dest=out/(prefix+src.stem+'.png');im=Image.open(src).convert('RGB');a=im.tobytes()
        if not dest.exists():im.save(dest,compress_level=6)
        assert Image.open(dest).convert('RGB').tobytes()==a
        rows.append(f'{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(a).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}')
assert len(rows)==34
(out/'rgb-proof.tsv').write_text('\n'.join(rows)+'\n',encoding='utf8')
print('actual cane9 + ground4 + light21 = 34 lossless RGB exports exact',sha)
