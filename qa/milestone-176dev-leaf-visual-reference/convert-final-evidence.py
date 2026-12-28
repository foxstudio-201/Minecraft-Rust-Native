from PIL import Image
from pathlib import Path
import hashlib
root=Path(r"D:\dev\26.4.1 Rust\qa")
files=[root/"milestone-176dev-canonical-final-oak-focused"/"native-fancy-oak-direct-feature.bmp",
root/"milestone-176dev-canonical-final-oak-focused"/"native-fancy-oak-reopened.bmp",
root/"milestone-176dev-canonical-final-light-focused"/"native-light-room-default-ao.bmp",
root/"milestone-176dev-canonical-final-light-focused"/"native-light-room-no-ao.bmp",
root/"milestone-176dev-canonical-final-light-focused"/"source-derived-room-default-ao.bmp",
root/"milestone-176dev-canonical-final-light-focused"/"native-source-gamma-default-ui.bmp"]
for src in files:
    im=Image.open(src).convert("RGB");data=im.tobytes()
    dst=src.with_suffix(".png");im.save(dst,format="PNG",compress_level=7)
    read=Image.open(dst).convert("RGB")
    assert read.size==im.size and read.tobytes()==data
    print(str(dst),im.size,hashlib.sha256(data).hexdigest(),hashlib.sha256(dst.read_bytes()).hexdigest())
