from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve();root=q.parent
assert root.name=="qa" and q.name=="milestone-516dev-fluid-ambient-prestage"
sha=(q/"private-rebase-build-hash.txt").read_text().strip()
exe=root.parent/"target/fluid-ambient-private/release/xyocraft2641.exe"
assert hashlib.sha256(exe.read_bytes()).hexdigest().upper()==sha
assert len(sys.argv)==4 and sha==sys.argv[2] and len(sha)==64
for phase in ("fluid-ambient","item-flame-rain","item-fluid-swept","motion-effects","weather-effects","survival","entity","unload","mixed-fluid","manual-wet","runtime","fluid","water-pack","light","extended"):
 assert (q/f"private-rebase-{phase}-actual-exit.txt").read_text().strip()=="0"
 assert sha in (q/f"private-rebase-{phase}-actual.log").read_text(encoding="utf8-sig")
named_count=int(sys.argv[3]);assert 1<=named_count<=100
plan=[("milestone-516dev-fluid-ambient-focused",named_count+1,"fluid-ambient-"),("milestone-516dev-item-flame-rain-focused",9,"item-flame-rain-"),("milestone-516dev-item-fluid-swept-focused",8,"item-fluid-swept-"),("milestone-516dev-fluid-motion-effects-focused",9,"motion-effects-"),("milestone-516dev-fluid-weather-effects-focused",8,"weather-effects-"),("milestone-516dev-fluid-survival-focused",12,"survival-"),("milestone-516dev-fluid-entity-focused",9,"entity-"),("milestone-516dev-fluid-unload-focused",7,"unload-"),("milestone-516dev-mixed-fluid-focused",6,"mixed-"),("milestone-516dev-manual-bucket-wet-focused",9,"manual-wet-"),("milestone-516dev-manual-bucket-default-focused",25,"default-"),("milestone-516dev-manual-bucket-focused/valid",8,"pack-valid-"),("milestone-516dev-manual-bucket-focused/malformed",3,"pack-malformed-"),("milestone-516dev-manual-bucket-focused/static",3,"pack-static-"),("milestone-516dev-manual-bucket-flow-focused",10,"runtime-"),("milestone-516dev-manual-bucket-light-focused",21,"light-")]
out=q/"fluid-ambient-lossless-exports";assert not out.exists();out.mkdir();rows=[]
for folder,n,prefix in plan:
 paths=sorted((root/folder).glob("*.bmp"));assert len(paths)==n
 for src in paths:
  dest=out/(prefix+src.stem+".png")
  with Image.open(src) as raw:
   im=raw.convert("RGB");rgb=im.tobytes();im.save(dest,compress_level=6)
  with Image.open(dest) as check:
   assert check.size==im.size and check.convert("RGB").tobytes()==rgb
  rows.append(f"{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(rgb).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}")
assert len(rows)==147+named_count+1
(out/"rgb-proof.tsv").write_text("\n".join(rows)+"\n",encoding="utf8")
print("Actual fluid ambient focus+startup + item flame/rain8+startup + swept item7+startup1 + motion effects8+startup1 + weather effects7+startup1 + survival11+startup1 + entity8+startup1 + unload6+startup1 + mixed-fluid5+startup1 + manual wet8+startup1 + runtime9+startup1 + default25 + pack14 + light21 = inherited 147 + planned ambient count + startup lossless RGB",sha)


