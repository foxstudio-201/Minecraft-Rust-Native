from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve();root=q.parent
assert root.name=="qa" and q.name=="milestone-509dev-fluid-unload-prestage"
sha=(q/"private-rebase-build-hash.txt").read_text().strip()
exe=root.parent/"target/fluid-unload-private/release/xyocraft2641.exe"
assert hashlib.sha256(exe.read_bytes()).hexdigest().upper()==sha
assert len(sys.argv)==3 and sha==sys.argv[2] and len(sha)==64
for phase in ("unload","mixed-fluid","manual-wet","runtime","fluid","water-pack","light","extended"):
 assert (q/f"private-rebase-{phase}-actual-exit.txt").read_text().strip()=="0"
 assert sha in (q/f"private-rebase-{phase}-actual.log").read_text(encoding="utf8-sig")
plan=[("milestone-509dev-fluid-unload-focused",7,"unload-"),("milestone-509dev-mixed-fluid-focused",6,"mixed-"),("milestone-509dev-manual-bucket-wet-focused",9,"manual-wet-"),("milestone-509dev-manual-bucket-default-focused",25,"default-"),("milestone-509dev-manual-bucket-focused/valid",8,"pack-valid-"),("milestone-509dev-manual-bucket-focused/malformed",3,"pack-malformed-"),("milestone-509dev-manual-bucket-focused/static",3,"pack-static-"),("milestone-509dev-manual-bucket-flow-focused",10,"runtime-"),("milestone-509dev-manual-bucket-light-focused",21,"light-")]
out=q/"fluid-unload-lossless-exports";assert not out.exists();out.mkdir();rows=[]
for folder,n,prefix in plan:
 paths=sorted((root/folder).glob("*.bmp"));assert len(paths)==n
 for src in paths:
  dest=out/(prefix+src.stem+".png")
  with Image.open(src) as raw:
   im=raw.convert("RGB");rgb=im.tobytes();im.save(dest,compress_level=6)
  with Image.open(dest) as check:
   assert check.size==im.size and check.convert("RGB").tobytes()==rgb
  rows.append(f"{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(rgb).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}")
assert len(rows)==92
(out/"rgb-proof.tsv").write_text("\n".join(rows)+"\n",encoding="utf8")
print("Actual unload6+startup1 + mixed-fluid5+startup1 + manual wet8+startup1 + runtime9+startup1 + default25 + pack14 + light21 = 92 lossless RGB",sha)

