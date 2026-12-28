from PIL import Image
from pathlib import Path
import hashlib
root=Path(r"D:\dev\26.4.1 Rust\qa")
files=[]
for folder,names in [
 ("milestone-162dev-fallen-oak-weather-final-focused",["native-fallen-oak-direct-feature","native-fallen-oak-reopened-support-removed","native-decorator-mip-close","native-decorator-mip-side","native-decorator-mip-distance"]),
 ("milestone-162dev-fallen-oak-weather-final-pack-focused",["native-decorator-mip-close","native-decorator-mip-side","native-decorator-mip-distance"]),
 ("milestone-162dev-weather-final-light-focused",["native-light-room-default-ao","source-derived-room-default-ao","native-source-weather-gamma-default","native-source-weather-gamma-moody"])
]:
 for name in names:files.append(root/folder/(name+".bmp"))
for src in files:
 im=Image.open(src).convert("RGB");data=im.tobytes();dst=src.with_suffix(".png");im.save(dst,format="PNG",compress_level=7)
 read=Image.open(dst).convert("RGB");assert read.size==im.size and read.tobytes()==data
 print(str(dst),im.size,hashlib.sha256(data).hexdigest(),hashlib.sha256(dst.read_bytes()).hexdigest())