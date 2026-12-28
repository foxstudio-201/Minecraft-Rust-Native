from PIL import Image,ImageChops
from pathlib import Path
q=Path("qa/milestone-121dev-weather-live-verified")
for n in ("native-weather-rain","native-weather-snow","native-weather-clear-ocean","native-weather-old-cave-dry","native-weather-dry-badlands","native-weather-rain-no-columns"):
    Image.open(q/(n+".bmp")).convert("RGB").save(q/(n+".png"))
for a,b in [("native-weather-rain","native-weather-rain-no-columns"),("native-weather-old-cave-dry","native-weather-old-cave-no-columns")]:
    im=Image.open(q/(a+".bmp")).convert("RGB");other=Image.open(q/(b+".bmp")).convert("RGB")
    d=ImageChops.difference(im,other);print(a,b,"pixels_changed",sum(1 for x in d.getdata() if x!=(0,0,0)))
for n in ("native-frame","native-source-overworld","native-redstone-lit","native-clock-day","native-clock-night","native-clock-dawn"):
    a=Image.open(q/(n+".bmp")).convert("RGB")
    b=Image.open(Path("qa/milestone-120dev-environment-live-final")/(n+".bmp")).convert("RGB")
    print(n,"previous_pixel_change",sum(1 for x in ImageChops.difference(a,b).getdata() if x!=(0,0,0)))

