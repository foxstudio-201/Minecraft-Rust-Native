from pathlib import Path
from PIL import Image
import numpy as np,zipfile,io,math,json,hashlib
q=Path(r'D:\dev\26.4.1 Rust\qa');a=q/'milestone-519dev-cracking-ice-runtime-focused';b=q/'milestone-518dev-cracking-ice-runtime-focused'
x,z=-6081,-1480;fx=x+.5;fz=z
frost=(np.array([fx,115.5,fz-9.5]),np.array([fx,111.6,fz-1.5]))
brittle=(np.array([fx,115.5,fz+10.5]),np.array([fx,111.6,fz+2.5]))
target=(x+8,111,z+2);close=(np.array([target[0]+3.5,114.5,target[2]+4.5]),np.array([target[0]+.5,111.5,target[2]+.5]))
witness=(np.array([x+12.5,116,z+13.5]),np.array([x+10.5,111.7,z+9.5]))
terminal=(np.array([x+16.5,115.5,z+13.5]),np.array([x+15.5,111.6,z+8.5]))
blue=(np.array([x+13.5,115.5,fz-10.5]),np.array([x+13.5,111.5,fz-2.5]))
melt=(np.array([19.1,164.7,13.8]),np.array([16.5,160.4,8.5]))
base={(x-3+2*i,111,z-2):'frosted_ice_'+str(i) for i in range(4)}|{(x-3+2*i,111,z+2):'brittle_ice_'+str(i) for i in range(4)}
with zipfile.ZipFile(r'C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar') as j: tex={k:np.asarray(Image.open(io.BytesIO(j.read('assets/minecraft/textures/block/'+k+'.png'))).convert('RGBA')).astype(int) for k in list(base.values())+['blue_ice']}
def rot(p,yaw):return np.array([[np.cos(yaw),0,np.sin(yaw)],[0,1,0],[-np.sin(yaw),0,np.cos(yaw)]])@np.array([[1,0,0],[0,np.cos(p),-np.sin(p)],[0,np.sin(p),np.cos(p)]])
f=360/math.tan(math.radians(35));report={}
for p in sorted(a.glob('*.bmp')):
 name=p.stem; im=np.asarray(Image.open(p).convert('RGB')).astype(int);old=np.asarray(Image.open(b/p.name).convert('RGB')).astype(int);pixels=np.argwhere(np.any(im!=old,2))
 info={'currentSha256':hashlib.sha256(p.read_bytes()).hexdigest().upper(),'priorSha256':hashlib.sha256((b/p.name).read_bytes()).hexdigest().upper(),'pixels':[]};report[name]=info
 if not len(pixels):continue
 cells=base.copy()
 if 'melt' in name:cam=melt;cells={(16,160,8):'frosted_ice_3'}
 elif 'all-four-frosted' in name or 'scheduled-age' in name:
  cam=frost
  if 'scheduled' in name:cells[(x-3,111,z-2)]='frosted_ice_1'
 elif 'all-four-brittle' in name:cam=brittle
 elif 'placement' in name or 'gui-atlas' in name:cam=close;cells[target]='brittle_ice_0'
 elif 'contact' in name and 'terminal' not in name:
  cam=witness;cells[target]='brittle_ice_0';cells[(x+10,111,z+8)]='brittle_ice_'+('0' if name.endswith('contact-before') else '1');cells[(x+10,111,z+10)]='brittle_ice_0'
 elif 'terminal' in name:
  cam=terminal;cells[target]='brittle_ice_0';cells[(x+10,111,z+8)]='brittle_ice_1';cells[(x+10,111,z+10)]='brittle_ice_0'
  if 'before' in name:cells[(x+15,111,z+8)]='brittle_ice_3'
 elif 'blue-' in name:
  cam=blue;cells[target]='brittle_ice_0';cells[(x+10,111,z+8)]='brittle_ice_1';cells[(x+10,111,z+10)]='brittle_ice_0';cells.update({(x+10,111,z-3):'brittle_ice_0',(x+13,111,z-3):'brittle_ice_0',(x+9,111,z-3):'blue_ice',(x+12,111,z-3):'blue_ice',(x+16,112,z-3):'blue_ice'})
 else:continue
 eye,aim=np.array(cam[0],np.float32),np.array(cam[1],np.float32);eye[1]=np.float32(eye[1]-np.float32(1.62))+np.float32(1.62);d=aim-eye;yaw=np.float32(np.arctan2(d[0],-d[2])*180/np.pi);pitch=np.float32(np.arctan2(d[1],np.sqrt(d[0]**2+d[2]**2))*180/np.pi)
 R=rot(np.deg2rad(pitch),np.deg2rad(-yaw));info['camera']={'eye':eye.tolist(),'yaw':float(yaw),'pitch':float(pitch)}
 for yy,xx in pixels:
  ray=R@np.array([(xx+.5-640)/f,(360-yy-.5)/f,-1]); ds=[]
  for cell,name2 in cells.items():
   for ax in range(3):
    for side in [0,1]:
     t=(cell[ax]+side-eye[ax])/ray[ax];w=eye+t*ray-np.array(cell)
     if t<=0 or any(w[j]<-1e-7 or w[j]>1+1e-7 for j in range(3) if j!=ax):continue
     X,Y,Z=w
     uv=([1-Z,1-Y] if side==1 else [Z,1-Y]) if ax==0 else ([X,Z] if side==1 else [X,1-Z]) if ax==1 else ([X,1-Y] if side==1 else [1-X,1-Y])
     uv=(.001+.998*np.array(uv))*16
     adjacent=[];sprite=tex[name2]
     for aa in (0,1):
      k=int(round(uv[aa]));other=int(uv[1-aa]);err=abs(uv[aa]-k)
      if 0<k<16 and 0<=other<16:
       A,B=(sprite[other,k-1],sprite[other,k]) if aa==0 else (sprite[k-1,other],sprite[k,other])
       adjacent.append({'axis':aa,'edge':k,'error':float(err),'a':A.tolist(),'b':B.tolist()})
     ds.append({'distance':float(t),'cell':list(cell),'texture':name2,'axis':ax,'side':side,'uv':uv.tolist(),'adjacent':adjacent})
  info['pixels'].append({'x':int(xx),'y':int(yy),'old':old[yy,xx].tolist(),'new':im[yy,xx].tolist(),'hits':sorted(ds,key=lambda h:h['distance'])})
assert sum(len(x['pixels']) for x in report.values())==130
assert all(p['hits'] for x in report.values() for p in x['pixels'])
print(json.dumps(report,indent=2))
