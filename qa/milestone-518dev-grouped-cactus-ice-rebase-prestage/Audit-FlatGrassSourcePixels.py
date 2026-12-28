from PIL import Image
import numpy as np,sys,zipfile,io,math,pathlib,hashlib,json
root=pathlib.Path(sys.argv[1]);out=pathlib.Path(sys.argv[2]);jar=pathlib.Path(sys.argv[3])
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
old=root/'milestone-517dev-manual-bucket-extended-moody';new=root/'milestone-518dev-manual-bucket-extended-moody'
z=zipfile.ZipFile(jar)
get=lambda p:np.array(Image.open(io.BytesIO(z.read('assets/minecraft/textures/'+p+'.png'))).convert('RGBA'))
g=get('block/grass_block_top');c=get('colormap/grass');t=c[int((1-.4*.8)*255),int((1-.8)*255),:3];assert t.tolist()==[145,189,89]
pal=np.rint(g[:,:,:3].astype(float)*t/255).astype(int);hot=get('gui/sprites/hud/hotbar')
x,y=[np.array(Image.open(p/'native-flat-world.bmp').convert('RGB')) for p in [old,new]]
xx0,yy0=[np.array(Image.open(p/'native-flat-reopened.bmp').convert('RGB')) for p in [old,new]]
assert np.array_equal(np.any(x!=y,2),np.any(xx0!=yy0,2));assert np.array_equal(x[np.any(x!=y,2)],xx0[np.any(x!=y,2)]) and np.array_equal(y[np.any(x!=y,2)],yy0[np.any(x!=y,2)])
m=np.any(x!=y,2);assert int(m.sum())==474 and x[676,633].tolist()==[52,133,17];m[676,633]=0
yy,xx=np.where(m);f=np.array([0,math.sin(math.radians(-25)),-math.cos(math.radians(-25))]);up=np.cross([1,0,0],f)
eye=np.array([.5,float(np.float32(np.float32(-59.999000549316406)+np.float32(1.62))),.5]);k=math.tan(math.radians(35));rows=[]
for i,j in zip(xx,yy):
 i=int(i);j=int(j);d=f+np.array([1,0,0])*(i+.5-640)/360*k+up*(360-j-.5)/360*k;p=eye+d*((-60-eye[1])/d[1]);uv=(p[[0,2]]%1*.998+.001)*16
 cx,cy=np.floor(uv).astype(int);a=x[j,i].astype(int);b=y[j,i].astype(int)
 ns=[(u,v,pal[(cy+v)%16,(cx+u)%16]) for u,v in [(0,0),(1,0),(-1,0),(0,1),(0,-1)]]
 pairs=[(p,q) for p in ns for q in ns if abs(p[0]-q[0])+abs(p[1]-q[1])==1]
 exact=[(p,q) for p,q in pairs if np.array_equal(a,p[2]) and np.array_equal(b,q[2])]
 hotpixel=None; blend=None
 if exact: kind='source_adjacent_exact';p,q=exact[0]
 elif j>=650:
  hx=int((i+.5)*427/1280-122);hy=int((j+.5)/3-218);hotpixel=hot[hy,hx].astype(float)
  blend=lambda v:np.rint(v*(1-hotpixels[3]/255)+hotpixels[:3]*hotpixels[3]/255).astype(int)
  hotpixels=hotpixel
  exact=[(p,q) for p,q in pairs if np.array_equal(a,blend(p[2])) and np.array_equal(b,blend(q[2]))]
  assert exact,(i,j);kind='source_hotbar_alpha186_exact';p,q=exact[0];assert hotpixel[3]==186
 else:
  assert (i,j) in [(455,151),(248,153)]
  scores=[]
  for p,q in pairs:
   ds=q[2]-p[2];dv=b-a;den=ds@ds
   if den:
    scale=float(np.clip(ds@dv/den,0,1));scores.append((max(abs(dv-ds*scale)),scale,p,q))
  score,scale,p,q=min(scores,key=lambda v:v[0]);kind='source_adjacent_distant_fog_pigment';assert score<=1.1
 rows.append(dict(pixel=[i,j],worldPoint=[float(v) for v in eye+d*((-60-eye[1])/d[1])],nominalUV=uv.tolist(),uvBoundaryDistance=float(min(abs(uv[0]-round(uv[0])),abs(uv[1]-round(uv[1])))),kind=kind,oldSourceTexel=[int((cx+p[0])%16),int((cy+p[1])%16)],newSourceTexel=[int((cx+q[0])%16),int((cy+q[1])%16)],oldSourceRGB=p[2].tolist(),newSourceRGB=q[2].tolist(),oldActualRGB=a.tolist(),newActualRGB=b.tolist(),hotbarRGBA=hotpixel.tolist() if hotpixel is not None else None,fogPigmentScale=scale if kind.endswith('fog_pigment') else None))
from collections import Counter
counts=Counter(r['kind'] for r in rows);assert counts==dict(source_adjacent_exact=464,source_hotbar_alpha186_exact=7,source_adjacent_distant_fog_pigment=2)
report=dict(scope='Exact actual Flat source texture projection/alpha witness; 2 horizon source pigment changes under fog, no observed GPU fragment address or whole raster parity claim',actualOldSha=sha(old/'native-flat-world.bmp'),actualNewSha=sha(new/'native-flat-world.bmp'),oldReopenSha=sha(old/'native-flat-reopened.bmp'),newReopenSha=sha(new/'native-flat-reopened.bmp'),sourceGrassPngSha=hashlib.sha256(z.read('assets/minecraft/textures/block/grass_block_top.png')).hexdigest().upper(),sourceHotbarPngSha=hashlib.sha256(z.read('assets/minecraft/textures/gui/sprites/hud/hotbar.png')).hexdigest().upper(),sourceGrassColormapPngSha=hashlib.sha256(z.read('assets/minecraft/textures/colormap/grass.png')).hexdigest().upper(),sourceTint=t.tolist(),sourceOldAtlasTiles=205,sourceNewAtlasTiles=213,logicalGui=[427,240],sourceFlatSurfaceY=-60,sourceCameraEye=eye.tolist(),yaw=0,pitch=-25,fov=70,counts=dict(counts),rows=rows)
out.write_text(json.dumps(report,indent=2)+'\n');print(counts)
