from pathlib import Path
from PIL import Image
import hashlib,sys
proof=Path(sys.argv[1]);qa=Path(sys.argv[2]).resolve()
for line in proof.read_text(encoding='utf-8-sig').splitlines():
    row=line.split('\t')
    if len(row)!=5:continue
    rel,name,dim,rgb,png=row
    if len(rgb)!=64 or not rel.lower().endswith('.bmp'):continue
    rel=rel.replace('\\','/')
    p=(qa/rel).resolve()
    if not p.is_relative_to(qa) or not p.is_file() or not p.parent.name.startswith('milestone-'):continue
    with Image.open(p) as img:
        a=img.convert('RGB');w,h=a.size
        if f'{w}x{h}'!=dim or hashlib.sha256(a.tobytes()).hexdigest()!=rgb.lower():continue
    print(f'{p}\t{hashlib.sha256(p.read_bytes()).hexdigest()}')
