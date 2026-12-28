from PIL import Image,ImageChops
from pathlib import Path
q=Path('qa/milestone-124dev-cloud-live-final');prev=Path('qa/milestone-123dev-biome-visual-live-final')
for n in ('native-cloud-below','native-cloud-inside','native-cloud-above','native-cloud-no-geometry'):
 Image.open(q/(n+'.bmp')).convert('RGB').save(q/(n+'.png'))
a=Image.open(q/'native-cloud-below.png');b=Image.open(q/'native-cloud-no-geometry.png')
print('source_cloud_pixels_changed',sum(x!=(0,0,0) for x in ImageChops.difference(a,b).getdata()))
