from PIL import Image
from pathlib import Path
import hashlib
p=Path(r"D:\dev\26.4.1 Rust\qa")
for folder in ("milestone-163dev-hive-verified-final-focused","milestone-163dev-hive-verified-light-focused","milestone-163dev-hive-verified-pack-focused"):
 for f in sorted((p/folder).glob("*.bmp")):
  im=Image.open(f).convert("RGB");dst=f.with_suffix(".png");im.save(dst,format="PNG",compress_level=7);assert Image.open(dst).convert("RGB").tobytes()==im.tobytes()
  print(folder,f.name,hashlib.sha256(im.tobytes()).hexdigest())
