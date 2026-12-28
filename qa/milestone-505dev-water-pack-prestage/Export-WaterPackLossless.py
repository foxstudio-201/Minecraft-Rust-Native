from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve();root=q.parent
assert root.name=="qa" and q.name=="milestone-505dev-water-pack-prestage"
sha=(q/"private-rebase-build-hash.txt").read_text().strip()
exe=root.parent/"target/water-pack-private/release/xyocraft2641.exe"
assert hashlib.sha256(exe.read_bytes()).hexdigest().upper()==sha
assert sha=="BCB6FF3525072DA34BDFC3C78BE6FFD0E2E4D2968625D6779963D9438B398ED9"
for phase in ("fluid","water-pack","water-cutout","light"):
 assert (q/f"private-rebase-{phase}-actual-exit.txt").read_text().strip()=="0"
 assert sha in (q/f"private-rebase-{phase}-actual.log").read_text(encoding="utf8-sig")
plan=[("milestone-505dev-water-pack-default-focused",25,"default-"),("milestone-505dev-water-pack-focused/valid",8,"pack-valid-"),("milestone-505dev-water-pack-focused/malformed",3,"pack-malformed-"),("milestone-505dev-water-pack-focused/static",3,"pack-static-"),("milestone-505dev-water-pack-cutout-focused",25,"pack-cutout-"),("milestone-505dev-water-pack-light-focused",21,"light-")]
out=q/"water-pack-lossless-exports";assert not out.exists();out.mkdir();rows=[]
for folder,n,prefix in plan:
 paths=sorted((root/folder).glob("*.bmp"));assert len(paths)==n
 for src in paths:
  dest=out/(prefix+src.stem+".png")
  with Image.open(src) as raw:
   im=raw.convert("RGB");rgb=im.tobytes();im.save(dest,compress_level=6)
  with Image.open(dest) as check:
   assert check.size==im.size and check.convert("RGB").tobytes()==rgb
  rows.append(f"{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(rgb).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}")
assert len(rows)==85
(out/"rgb-proof.tsv").write_text("\n".join(rows)+"\n",encoding="utf8")
print("Actual default25 + genuine pack14 + binary source cutoff25 + light21 = 85 lossless RGB",sha)
