from PIL import Image, ImageChops
from pathlib import Path
q=Path('qa/milestone-123dev-biome-visual-live-final');prev=Path('qa/milestone-122dev-ice-ore-live-final')
for n in ('native-biome-old-plains-sky','native-biome-source-badlands-sky','native-clock-night','native-clock-dawn','native-weather-rain'):
 Image.open(q/(n+'.bmp')).convert('RGB').save(q/(n+'.png'))
a=Image.open(q/'native-biome-old-plains-sky.png');b=Image.open(q/'native-biome-source-badlands-sky.png')
print('same_tick_source_biome_pixels_changed',sum(x!=(0,0,0) for x in ImageChops.difference(a,b).getdata()))
for n in ('native-frame','native-source-overworld','native-redstone-lit','native-ice-cave-ore','native-clock-day','native-clock-night','native-clock-dawn','native-weather-rain','native-weather-snow','native-weather-old-cave-dry'):
 a=Image.open(q/(n+'.bmp')).convert('RGB');b=Image.open(prev/(n+'.bmp')).convert('RGB');print(n,'prior_pixels_changed',sum(x!=(0,0,0) for x in ImageChops.difference(a,b).getdata()))
