from PIL import Image,ImageChops
from pathlib import Path
q=Path('qa/milestone-122dev-ice-ore-live-final');prev=Path('qa/milestone-121dev-weather-live-verified')
for n in ('native-ice-cave-ore','native-source-overworld','native-clock-day','native-weather-rain'):
    Image.open(q/(n+'.bmp')).convert('RGB').save(q/(n+'.png'))
for n in ('native-frame','native-source-overworld','native-redstone-lit','native-clock-day','native-clock-night','native-clock-dawn','native-weather-rain','native-weather-snow','native-weather-old-cave-dry'):
    a=Image.open(q/(n+'.bmp')).convert('RGB'); b=Image.open(prev/(n+'.bmp')).convert('RGB')
    print(n,'previous_pixel_change',sum(v!=(0,0,0) for v in ImageChops.difference(a,b).getdata()))
