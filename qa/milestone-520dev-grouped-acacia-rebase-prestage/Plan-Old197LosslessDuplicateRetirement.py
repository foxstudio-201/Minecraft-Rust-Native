from pathlib import Path
from PIL import Image
import json,hashlib,sys
r=Path(sys.argv[1]); proof=Path(sys.argv[2]); out=Path(sys.argv[3])
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest().upper()
rows=[]
for line in proof.read_text(encoding='utf-8-sig').splitlines():
 rawname,pngname,dims,rgb,pngsha=line.split('\t')
 raw=r/'qa'/rawname; png=proof.parent/pngname
 assert raw.is_file() and png.is_file()
 assert png.resolve().parent==proof.parent.resolve() and raw.resolve().is_relative_to((r/'qa').resolve())
 assert sha(png)==pngsha.upper()
 with Image.open(raw) as im:
  a=im.convert('RGB'); ar=a.tobytes(); assert f'{a.width}x{a.height}'==dims
 with Image.open(png) as im:
  b=im.convert('RGB'); assert b.size==a.size and b.tobytes()==ar
 assert hashlib.sha256(ar).hexdigest()==rgb
 rows.append(dict(path=str(png.resolve()),sha256=sha(png),bytes=png.stat().st_size,retainedRaw=str(raw.resolve()),retainedRawSha256=sha(raw),decodedRgbSha256=rgb))
assert len(rows)==212 and len(set(x['path'] for x in rows))==212
out.write_text(json.dumps(rows,indent=2),encoding='utf8')
print('EXACT_DUPLICATE_PNG_PLAN',len(rows),sum(x['bytes'] for x in rows))
