from pathlib import Path
import zipfile,io,json,hashlib
import numpy as np
from PIL import Image
qa=Path(r'D:\dev\26.4.1 Rust\qa');out=qa/'milestone-426dev-live-hand-gameplay-focused';q=qa/'milestone-434dev-original-hotbar-overlay-reference';jar=Path(r'C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar');W,H=1280,720;gw,gh=427,240;cx=gw//2;left=cx-91;hy=gh-22
assert hashlib.sha1(jar.read_bytes()).hexdigest().upper()=='C51EE711A01FE08367403248F57AB6BE85B372AC'
frames=[l.split('\t') for l in (out/'native-live-hand-frames.tsv').read_text().splitlines()];expected={
'empty-settled':(0,10,0,4,3),'move-turn':(0,10,0,4,3),'pickaxe-settled':(1,10,0,4,3),'pickaxe-real-mining':(1,10,0,4,3),'pickaxe-after-drop':(1,10,1,4,3),'plank-real-place':(2,10,1,3,3),'bread-real-use':(3,10,1,3,3),'bread-after-consume':(3,15,1,3,2)}
with zipfile.ZipFile(jar) as z:
 def png(path):return np.array(Image.open(io.BytesIO(z.read('assets/minecraft/textures/'+path+'.png'))).convert('RGBA'))
 spec=json.loads(z.read('assets/minecraft/font/include/default.json'));provider=next(v for v in spec['providers'] if v.get('file')=='minecraft:font/ascii.png');assert provider['ascent']==7;atlas=png('font/ascii');glyphs={}
 for iy,row in enumerate(provider['chars']):
  for ix,c in enumerate(row):
   if c in '234':
    g=atlas[iy*8:(iy+1)*8,ix*8:(ix+1)*8].copy();width=max(np.nonzero(g[:,:,3])[1])+1;glyphs[c]=(g[:,:width],width+1)
 def rect(x,y,w,h):
  xs=np.arange(max(0,int(np.floor(x*W/gw))),min(W,int(np.ceil((x+w)*W/gw))));ys=np.arange(max(0,int(np.floor(y*H/gh))),min(H,int(np.ceil((y+h)*H/gh))));X,Y=np.meshgrid((xs+.5)*gw/W,(ys+.5)*gh/H);u=(X-x)/w;v=(Y-y)/h;return xs,ys,u,v,(u>=0)&(u<1)&(v>=0)&(v<1)
 def draw(img,mask,tex,x,y,w,h,c=1.,cross=False):
  xs,ys,u,v,inside=rect(x,y,w,h);dst=img[np.ix_(ys,xs)].copy();p=tex[np.clip(np.floor(v*tex.shape[0]).astype(int),0,tex.shape[0]-1),np.clip(np.floor(u*tex.shape[1]).astype(int),0,tex.shape[1]-1)].astype(float);a=p[:,:,3]/255.;rgb=p[:,:,:3]*c;valid=inside&(a>0.1 if cross else a>0)
  out=(rgb*(1.-dst/255.)+dst*(1.-rgb/255.)) if cross else rgb*a[...,None]+dst*(1-a[...,None]);dst[valid]=np.clip(np.rint(out[valid]),0,255).astype(np.uint8);img[np.ix_(ys,xs)]=dst;m=mask[np.ix_(ys,xs)];m|=valid;mask[np.ix_(ys,xs)]=m
 def sprite(img,mask,n,x,y,w,h):draw(img,mask,png('gui/sprites/hud/'+n),x,y,w,h)
 def icon(img,mask,n,x,y):draw(img,mask,png('item/'+n),x-8,y-8,16,16)
 def count(img,mask,n,anchor):
  if n<=1:return
  g,advance=glyphs[str(n)];x=anchor+9-advance;y=gh-10;draw(img,mask,g,x+1,y+1,g.shape[1],g.shape[0],.25);draw(img,mask,g,x,y,g.shape[1],g.shape[0])
 def excluded(x,y,w,h):
  xs,ys,u,v,m=rect(x,y,w,h);b=np.zeros((H,W),bool);b[np.ix_(ys,xs)]=m;return b
 results=[]
 for frame in frames:
  label=frame[0];selected,food,damage,plank,bread=expected[label];before=np.array(Image.open(out/f'native-live-hand-{label}-nohud.bmp').convert('RGB'));actual=np.array(Image.open(out/f'native-live-hand-{label}-hud.bmp').convert('RGB'));ref=before.copy();m=np.zeros((H,W),bool);sprite(ref,m,'hotbar',left,hy,182,22);sprite(ref,m,'hotbar_offhand_left',cx-120,gh-23,29,24);icon(ref,m,'apple',cx-109,gh-11);count(ref,m,2,cx-109)
  for i in reversed(range(10)):
   x=left+8*i;sprite(ref,m,'heart/container',x,gh-39,9,9);sprite(ref,m,'heart/full',x,gh-39,9,9)
  for i in range(10):
   x=cx+91-9-8*i;sprite(ref,m,'food_empty',x,gh-39,9,9);halves=food-2*i
   if halves>0:sprite(ref,m,'food_half' if halves==1 else 'food_full',x,gh-39,9,9)
  sprite(ref,m,'hotbar_selection',left-1+20*selected,hy-1,24,23);icon(ref,m,'wooden_pickaxe',left+31,gh-11);icon(ref,m,'bread',left+71,gh-11);count(ref,m,bread,left+71);count(ref,m,plank,left+51)
  draw(ref,m,png('gui/sprites/hud/crosshair'),(gw-15)//2,(gh-15)//2,15,15,cross=True)
  skip=excluded(left+51-8,gh-19,16,16);
  for slot in (4,5,6,7,8):skip|=excluded(left+11+20*slot-8,gh-19,16,16); # actual World.spawn default documented 3D sample items; no assumed empty slots # 3D oak-plank icon separately; not claimed source-composite equality here.
  if damage:skip|=excluded(left+31-6,gh-6,13,2) # source bar separate due damaged item state.
  err=np.max(np.abs(actual.astype(np.int16)-ref.astype(np.int16)),axis=2);roi=m&~skip;actual_changed=np.any(actual!=before,axis=2);unknown=actual_changed&~m&~skip;inside=int(roi.sum());within=int(((err<=2)&roi).sum());outside=int(unknown.sum());ys,xs=np.where(unknown);assert outside==24 and set(xs)=={638} and all(345<=int(y)<=371 for y in ys),(label,'unexplained HUD change',outside);assert np.array_equal(actual[ys,xs],255-before[ys,xs]),(label,'crosshair edge not original invert white');assert abs((638.5*gw/W-(gw-15)//2)-7)<.001;assert within==inside and int(err[roi].max())==0,(label,'source overlay mismatch');results.append(f'{label}\t{inside}\t{within}\t{int(err[roi].max())}\t{outside}\t{int(skip.sum())}');print(results[-1]);Image.fromarray(ref).save(q/f'source-derived-hud-partial-{label}.png')
 (q/'source-hud-overlay-comparison.tsv').write_text('label\tcompared_source_hud_pixels\twithin2\tmax_error\tactual_changed_outside_expected_and_exclusions\texcluded_plank_and_durability_pixels\n'+'\n'.join(results)+'\n',encoding='utf8')



