from pathlib import Path
from PIL import Image
import hashlib,sys
q=Path(sys.argv[1]).resolve();root=q.parent
assert root.name=="qa" and q.name=="milestone-519dev-grouped-dry-vegetation-rebase-prestage"
sha=(q/"private-rebase-build-hash.txt").read_text().strip()
exe=root.parent/"target/grouped-dry-vegetation-rebase-private/release/xyocraft2641.exe"
assert hashlib.sha256(exe.read_bytes()).hexdigest().upper()==sha
assert len(sys.argv)==4 and sha==sys.argv[2] and len(sha)==64
for phase in ("cold-old-azalea","cold-weather","cactus-natural","cracking-ice","brittle-ground","dry-direct","dry-natural","dry-ground","inside-fluid-ray","fluid-ambient","item-flame-rain","item-fluid-swept","motion-effects","weather-effects","survival","entity","unload","mixed-fluid","manual-wet","runtime","fluid","water-pack","light","extended"):
 assert (q/f"private-rebase-{phase}-actual-exit.txt").read_text().strip()=="0"
 assert sha in (q/f"private-rebase-{phase}-actual.log").read_text(encoding="utf8-sig")
named_count=int(sys.argv[3]);assert 1<=named_count<=100
plan=[("milestone-519dev-v39-old-azalea-cold-smoke",10,"cold-azalea-"),("milestone-519dev-v40-weather-cold-smoke",8,"cold-weather-"),("milestone-519dev-cactus-natural-focused",5,"cactus-natural-"),("milestone-519dev-cracking-ice-runtime-focused",17,"cracking-ice-"),("milestone-519dev-brittle-ice-ground-item-focused",4,"brittle-ground-"),("milestone-519dev-dry-vegetation-runtime-focused",11,"dry-direct-"),("milestone-519dev-dry-natural-focused",5,"dry-natural-"),("milestone-519dev-dry-vegetation-ground-item-focused",8,"dry-ground-"),("milestone-519dev-inside-fluid-ray-focused",10,"inside-fluid-ray-"),("milestone-519dev-fluid-ambient-focused",11,"fluid-ambient-"),("milestone-519dev-item-flame-rain-focused",9,"item-flame-rain-"),("milestone-519dev-item-fluid-swept-focused",8,"item-fluid-swept-"),("milestone-519dev-fluid-motion-effects-focused",9,"motion-effects-"),("milestone-519dev-fluid-weather-effects-focused",8,"weather-effects-"),("milestone-519dev-fluid-survival-focused",12,"survival-"),("milestone-519dev-fluid-entity-focused",9,"entity-"),("milestone-519dev-fluid-unload-focused",7,"unload-"),("milestone-519dev-mixed-fluid-focused",6,"mixed-"),("milestone-519dev-manual-bucket-wet-focused",9,"manual-wet-"),("milestone-519dev-manual-bucket-default-focused",25,"default-"),("milestone-519dev-manual-bucket-focused/valid",8,"pack-valid-"),("milestone-519dev-manual-bucket-focused/malformed",3,"pack-malformed-"),("milestone-519dev-manual-bucket-focused/static",3,"pack-static-"),("milestone-519dev-manual-bucket-flow-focused",10,"runtime-"),("milestone-519dev-manual-bucket-light-focused",21,"light-")]
out=q/"grouped-dry-vegetation-lossless-exports";assert not out.exists();out.mkdir();rows=[]
for folder,n,prefix in plan:
 paths=sorted((root/folder).glob("*.bmp"));assert len(paths)==n
 for src in paths:
  dest=out/(prefix+src.stem+".png")
  with Image.open(src) as raw:
   im=raw.convert("RGB");rgb=im.tobytes();im.save(dest,compress_level=6)
  with Image.open(dest) as check:
   assert check.size==im.size and check.convert("RGB").tobytes()==rgb
  rows.append(f"{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{hashlib.sha256(rgb).hexdigest()}\t{hashlib.sha256(dest.read_bytes()).hexdigest()}")
inherited_grouped=sum(n for _,n,_ in plan[:5]);dry_grouped=sum(n for _,n,_ in plan[5:8]);inherited_other=sum(n for _,n,_ in plan[8:]);assert named_count==inherited_grouped==44 and dry_grouped==24 and inherited_other==168 and len(rows)==sum(n for _,n,_ in plan)==236
assert any("native-dry-vegetation-water-wash-before.bmp" in row for row in rows) and any("native-dry-vegetation-water-wash-after.bmp" in row for row in rows)
(out/"rgb-proof.tsv").write_text("\n".join(rows)+"\n",encoding="utf8")
print(f"Actual lossless RGB exports={len(rows)} inherited-grouped={inherited_grouped} dry-grouped={dry_grouped} inherited-other={inherited_other}; extended127 validated separately and not duplicated",sha)


