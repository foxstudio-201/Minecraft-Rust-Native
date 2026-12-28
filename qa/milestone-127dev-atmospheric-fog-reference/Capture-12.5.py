from PIL import Image,ImageChops
from pathlib import Path
q=Path('qa/milestone-125dev-atmospheric-fog-live-final')
for n in ('native-fog-off','native-fog-sky-only','native-video-quality','native-video-display','native-cloud-fast','native-cloud-off','native-cloud-below','native-clock-day','native-clock-dawn','native-clock-night','native-weather-rain'):
 Image.open(q/(n+'.bmp')).convert('RGB').save(q/(n+'.png'))
a=Image.open(q/'native-fog-off.png');b=Image.open(q/'native-fog-sky-only.png')
print('source_fog_changed_pixels',sum(x!=(0,0,0) for x in ImageChops.difference(a,b).getdata()))
a=Image.open(q/'native-cloud-fast.png');b=Image.open(q/'native-cloud-below.png');print('source_cloud_fast_fancy_pixels_changed',sum(x!=(0,0,0) for x in ImageChops.difference(a,b).getdata()))
