from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve();root=q.parent
assert root.name=="qa" and q.name=="milestone-506dev-fluid-supported-runtime-prestage"
sha=(q/"private-rebase-build-hash.txt").read_text().strip()
exe=root.parent/"target/fluid-runtime-private/release/xyocraft2641.exe"
assert hashlib.sha256(exe.read_bytes()).hexdigest().upper()==sha
assert sha=="9BA343A3FB1EFEEF60BE8F0B6731BAB6FCD43A748FC17E8DF747EEBF04B32200"
for phase in ("runtime","fluid","water-pack","light"):
 assert (q/f"private-rebase-{phase}-actual-exit.txt").read_text().strip()=="0"
 assert sha in (q/f"private-rebase-{phase}-actual.log").read_text(encoding="utf8-sig")
plan=[("milestone-506dev-fluid-runtime-default-focused",25,"default-"),("milestone-506dev-fluid-runtime-focused/valid",8,"pack-valid-"),("milestone-506dev-fluid-runtime-focused/malformed",3,"pack-malformed-"),("milestone-506dev-fluid-runtime-focused/static",3,"pack-static-"),("milestone-506dev-fluid-runtime-flow-focused",10,"runtime-"),("milestone-506dev-fluid-runtime-light-focused",21,"light-")]
out=q/"fluid-runtime-lossless-exports";assert not out.exists();out.mkdir();rows=[]
for folder,n,prefix in plan:
 paths=sorted((root/folder).glob("*.bmp"));assert len(paths)==n
 for src in paths:
  dest=out/(prefix+src.stem+".png")
  with Image.open(src) as raw:
   im=raw.convert("RGB");rgb=im.tobytes();im.save(dest,compress_level=6)
  with Image.open(dest) as check:
   assert check.size==im.size and check.convert("RGB").tobytes()==rgb
  rows.append(f"{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(rgb).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}")
assert len(rows)==70
(out/"rgb-proof.tsv").write_text("\n".join(rows)+"\n",encoding="utf8")
print("Actual runtime9+startup1 + default25 + pack14 + light21 = 70 lossless RGB",sha)
