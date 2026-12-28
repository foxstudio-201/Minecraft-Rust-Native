from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve();root=q.parent
assert root.name=="qa" and q.name=="milestone-507dev-wet-fence-stair-bucket-prestage"
sha=(q/"private-rebase-build-hash.txt").read_text().strip()
exe=root.parent/"target/wet-bucket-private/release/xyocraft2641.exe"
assert hashlib.sha256(exe.read_bytes()).hexdigest().upper()==sha
assert sha=="4E9901279769E6FFC02E583617966C8092EBE7270EE0D7EE00AB4FF60E7968A9"
for phase in ("manual-wet","runtime","fluid","water-pack","light","extended"):
 assert (q/f"private-rebase-{phase}-actual-exit.txt").read_text().strip()=="0"
 assert sha in (q/f"private-rebase-{phase}-actual.log").read_text(encoding="utf8-sig")
plan=[("milestone-507dev-manual-bucket-wet-focused",9,"manual-wet-"),("milestone-507dev-manual-bucket-default-focused",25,"default-"),("milestone-507dev-manual-bucket-focused/valid",8,"pack-valid-"),("milestone-507dev-manual-bucket-focused/malformed",3,"pack-malformed-"),("milestone-507dev-manual-bucket-focused/static",3,"pack-static-"),("milestone-507dev-manual-bucket-flow-focused",10,"runtime-"),("milestone-507dev-manual-bucket-light-focused",21,"light-")]
out=q/"manual-wet-lossless-exports";assert not out.exists();out.mkdir();rows=[]
for folder,n,prefix in plan:
 paths=sorted((root/folder).glob("*.bmp"));assert len(paths)==n
 for src in paths:
  dest=out/(prefix+src.stem+".png")
  with Image.open(src) as raw:
   im=raw.convert("RGB");rgb=im.tobytes();im.save(dest,compress_level=6)
  with Image.open(dest) as check:
   assert check.size==im.size and check.convert("RGB").tobytes()==rgb
  rows.append(f"{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(rgb).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}")
assert len(rows)==79
(out/"rgb-proof.tsv").write_text("\n".join(rows)+"\n",encoding="utf8")
print("Actual manual wet8+startup1 + runtime9+startup1 + default25 + pack14 + light21 = 79 lossless RGB",sha)
