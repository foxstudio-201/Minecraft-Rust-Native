from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve(); root=q.parent
assert root.name=="qa" and q.name=="milestone-504dev-fluid-source-lighting-prestage"
sha=(q/"private-rebase-build-hash.txt").read_text().strip()
exe=root.parent/"target/fluid-lighting-private/release/xyocraft2641.exe"
assert hashlib.sha256(exe.read_bytes()).hexdigest().upper()==sha
assert sha=="4304EB454B49470A3A3CED821994AB2AE151E01B0396C83186475413E70C07D4"
plan=[("fluid","milestone-504dev-fluid-source-visual-focused",25,"focus-"),("light","milestone-504dev-fluid-source-light-focused",21,"light-")]
for phase,folder,n,prefix in plan:
 assert (q/f"private-rebase-{phase}-actual-exit.txt").read_text().strip()=="0"
 assert sha in (q/f"private-rebase-{phase}-actual.log").read_text(encoding="utf-8-sig")
 assert len(list((root/folder).glob("*.bmp")))==n
out=q/"fluid-source-visual-lossless-exports"
assert not out.exists()
out.mkdir();rows=[]
for phase,folder,n,prefix in plan:
 for src in sorted((root/folder).glob("*.bmp")):
  dest=out/(prefix+src.stem+".png")
  with Image.open(src) as raw:
   im=raw.convert("RGB"); data=im.tobytes();im.save(dest,compress_level=6)
  with Image.open(dest) as check:
   assert check.size==im.size and check.convert("RGB").tobytes()==data
  rows.append(f"{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(data).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}")
assert len(rows)==46
(out/"rgb-proof.tsv").write_text("\n".join(rows)+"\n",encoding="utf8")
print("actual water focus25 + light21 = 46 lossless RGB exact",sha)
