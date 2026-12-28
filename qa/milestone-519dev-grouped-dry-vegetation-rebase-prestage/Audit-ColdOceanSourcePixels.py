from pathlib import Path
from PIL import Image
import numpy as np,zipfile,io,json,hashlib
q=Path(r'D:\dev\26.4.1 Rust\qa');a0=q/'milestone-519dev-v40-weather-cold-smoke';b0=q/'milestone-518dev-v39-weather-cold-smoke'
with zipfile.ZipFile(Path(r'C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar')) as z: raw=z.read('assets/minecraft/textures/block/ice.png');ice=np.asarray(Image.open(io.BytesIO(raw)).convert('RGBA')).astype(int)
f=360/np.tan(np.deg2rad(35));eye=np.array([.5,float(np.float32(68)+np.float32(1.62)),.5]);yaw=np.deg2rad(-20);pit=np.deg2rad(-8);R=np.array([[np.cos(yaw),0,np.sin(yaw)],[0,1,0],[-np.sin(yaw),0,np.cos(yaw)]])@np.array([[1,0,0],[0,np.cos(pit),-np.sin(pit)],[0,np.sin(pit),np.cos(pit)]])
sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest().upper()
rep={'sourceTextureSha256':hashlib.sha256(raw).hexdigest().upper(),'sourceCamera':{'eye':eye.tolist(),'yaw':20,'pitch':-8,'Fov':70},'frames':{},'scope':'Analytical source texel candidates and exact interval feasibility for common scalar and two quantized RGB samples; not measured GPU sampled address/light.'}
for name in ['native-weather-clear-ocean.bmp','native-weather-rain.bmp','native-weather-rain-no-columns.bmp']:
 a=np.asarray(Image.open(a0/name).convert('RGB')).astype(int);b=np.asarray(Image.open(b0/name).convert('RGB')).astype(int);pos=np.argwhere(np.any(a!=b,2));rows=[]
 for y,x in pos:
  v=R@np.array([(x+.5-640)/f,(360-y-.5)/f,-1.]);t=(63-eye[1])/v[1];p=eye+t*v;points=[('top',p,p[0]%1,p[2]%1)]
  for j,face in [(0,'west'),(2,'south')]:
   for k in range(int(np.floor(p[j]))-15,int(np.floor(p[j]))+16):
    t=(k-eye[j])/v[j];pp=eye+t*v
    if t>0 and 62<=pp[1]<=63:points.append((face,pp,pp[2 if j==0 else 0]%1,1-pp[1]%1))
  fits=[];delta=a[y,x]-b[y,x]
  for face,p,u,v in points:
   U=(.001+.998*u)*16;V=(.001+.998*v)*16
   for axis,uv in enumerate([U,V]):
    k=int(round(uv));err=abs(uv-k)
    if not 0<k<16:continue
    aa,bb=(ice[int(V),k-1],ice[int(V),k]) if axis==0 else (ice[k-1,int(U)],ice[k,int(U)])
    for old,new in [(aa,bb),(bb,aa)]:
     src=new[:3]-old[:3];lo,hi=0.,1.
     for v,d in zip(src,delta):
      if v==0:
       if d:lo=2
      else:
       l,h=sorted(((d-1)/v,(d+1)/v));lo=max(lo,l);hi=min(hi,h)
     if lo<=hi:fits.append((float(err),face,axis,k,int(V if axis==0 else U),old.tolist(),new.tolist(),float(lo),float(hi),p.tolist(),[float(U),float(V)]))
  assert fits,(name,x,y)
  rows.append({'x':int(x),'y':int(y),'oldRGB':b[y,x].tolist(),'newRGB':a[y,x].tolist(),'sourceFit':min(fits)})
 assert len(rows)==(69 if 'clear' in name else 70)
 assert max(r['sourceFit'][0] for r in rows)<.006846
 rep['frames'][name]={'changed':len(rows),'maxObservedChannelDelta':int(abs(a-b).max()),'oldRawSha256':sha(b0/name),'newRawSha256':sha(a0/name),'rows':rows}
print(json.dumps(rep,indent=2))
