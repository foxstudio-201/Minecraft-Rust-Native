from pathlib import Path
import sys,hashlib,zipfile,io,re
from collections import defaultdict
import numpy as np
from PIL import Image,ImageFilter,ImageDraw
qa=Path(r'D:\dev\26.4.1 Rust\qa');out=Path(sys.argv[1]);jar=Path(r'C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar')
files={
'generated_routes':('milestone-413dev-original-generated-catalog-reference/source-catalog-generated-textures.tsv','C21FAC1B6B0A4287EB27E1F9E2A0B731E6F8ADBFC8A4DF78A86BC1C77395BC54'),
'materials':('milestone-411dev-original-held-materials-reference/source-held-materials.tsv','B0A825AED96AFCE2B5552691BCA4214F3F2F9CCAD91F44EAD951F3DC09623DE1'),
'tints':('milestone-411dev-original-held-materials-reference/source-held-item-tints.tsv','6612EC9453448949793D890C7ECCD5DC589DB364F16DB83D6CC6FAA02BCACCD4'),
'animation':('milestone-415dev-original-held-animation-reference/source-magma-actual-animation-state.tsv','A58F519A19D72DB11471F63187AE7A020CEB5DCC56EE40E129EF521D696094FD'),
'cuboid':('milestone-407dev-original-all-simple-held-models-reference/source-simple-item-face-uv.tsv','6B81734016DECF261E51152D128FB0DEC70CF45A84EF541C4614AE25616FA33C'),
'cuboid_display':('milestone-407dev-original-all-simple-held-models-reference/source-simple-held-display.tsv','7A0778EA7BA22230B8D5005F00AAF8C0B2D8AA47A1BC384A384A9014A8738CCD'),
'pose':('milestone-386dev-original-firstperson-pose-reference/source-firstperson-pose.tsv','F5D7138E8F04B1344B792D33E02DE46D91857217C7497A01DCACD71AC0CCD2D8'),
'arm':('milestone-388dev-original-player-arm-mesh-reference/source-player-arm-vertices.tsv','471706217E78E9A59A0F85D8286422129513DD86BD0B296522920B082995C2AC'),
'geo':('milestone-413dev-original-generated-catalog-reference/source-generated-held-geometry.tsv','3B354E8664CA6C364B8704384AA50865757EDAA18F113BC04F8156A8D4512F38'),
'display':('milestone-394dev-original-held-display-transform-reference/source-held-display-transforms.tsv','E5844C9CCBB01514115E622C5441F105FDA4DB34F8CB69E8BE74BF62BA448CDF'),
'camera':('milestone-396dev-original-hand-camera-reference/source-hand-camera.tsv','A0C11799BDDAD0B244CA6050B504D55AA146C8AF400BCFD05EEA383BB6F89135'),
'pipeline':('milestone-399dev-original-hand-pipeline-reference/source-hand-pipeline.tsv','97C1DF37C1C29525F317A8B6E270D3EE13991F49202067BFE2D38034B3F8DAE9'),
'equip':('milestone-401dev-original-hand-equip-reference/source-hand-equip.tsv','646DF5CDFCEB522899D0D8635F29D18BE42E3BED15020BCE6EE39DC5C3398BB7')}
def load(k):
 p,h=files[k];b=(qa/p).read_bytes();assert hashlib.sha256(b).hexdigest().upper()==h,k;return [x.split('\t') for x in b.decode().splitlines()]
mat=lambda v:np.array(v,dtype=float).reshape(4,4,order='F')
point=lambda m,p:(m@np.r_[p,1])[:3]
rot=lambda m,p:m[:3,:3]@p
poses=load('pose');arms=load('arm');geo=load('geo');display=load('display');camera=load('camera');pipeline=load('pipeline');equip=load('equip')
cube_rows=load('cuboid');cube_display=load('cuboid_display');cube_names={x[2]:int(x[0]) for x in [l.split('\t') for l in (out/'native-current-held-catalog-audit.tsv').read_text().splitlines()] if x[1].startswith('loaded_')};assert len(cube_names)==130
gen_routes={v[1]:(int(v[0]),v[2]) for v in load('generated_routes')};assert len(gen_routes)==98;mat_rows={(v[0],int(v[1])):v for v in load('materials') if len(v)>4};source_tints={(v[0],int(v[1])):np.array([int(v[3][k:k+2],16)/255. for k in (2,4,6)]) for v in load('tints') if v[3]!='DEFERRED'};animation_rows={int(v[0]):v for v in load('animation')}
light=np.array([list(map(float,next(x for x in pipeline if x[:2]==['L',n])[2:])) for n in ('DIFFUSE_LIGHT_0','DIFFUSE_LIGHT_1')]);proj=mat(next(x for x in camera if x[0]=='P' and x[1:3]==['1280','720'] and float(x[3])==128 and float(x[4])==70 and x[5]=='false')[6:]);proj[2,2]*=-1;proj[2,3]*=-1
bobmat=mat(next(x for x in camera if x[:2]==['B','true'] and float(x[2])==-0.4375 and float(x[3])==0.5)[4:])
def pose(k,left,style,swing=0.,e=0.,eat=False):
 h='LEFT' if left else 'RIGHT'
 if eat:return mat(next(x for x in poses if x[:2]==['EAT',h] and float(x[2])==0 and float(x[5])==0.5 and float(x[6])==12 and int(x[7])==32)[8:])
 def m(at):return mat(next(x for x in poses if x[:2]==[k,h] and float(x[2])==at and float(x[3])==swing and x[4]==style)[8:])
 if e==0:return m(0.)
 a,z=m(0.),m(1.);return a+(z-a)*e
normals={'east':[1,0,0],'west':[-1,0,0],'up':[0,1,0],'down':[0,-1,0],'south':[0,0,1],'north':[0,0,-1]}
ids={'wooden_pickaxe':207,'apple':203,'bread':204,'shears':2147484927}
assert next(x for x in pipeline if x[:2]==['P','item_cutout'])[4]=='true'

def original_mesh(name,left,slim):
 if name=='arm':
  a=[x for x in arms if x[0]=='V' and x[1]==str(slim).lower() and x[2]==str(left).lower() and x[3]=='true'];assert len(a)==48
  return [(np.array([[float(v) for v in x[5:8]] for x in a[i:i+4]]),np.array([[float(v) for v in x[8:11]] for x in a[i:i+4]]),np.array([[float(v) for v in x[11:13]] for x in a[i:i+4]])) for i in range(0,len(a),4)]
 if name in cube_names:
  quads={int(x[2]):(x[4],x[6]) for x in cube_rows if x[:2]==['Q',name]};vs=defaultdict(list)
  for x in cube_rows:
   if x[:2]==['V',name]:vs[int(x[2])].append(list(map(float,x[4:9])))
  assert len(vs)==len(quads)>0
  side=str(left).lower();ds=[x for x in cube_display if x[:3]==['P',name,side]];dn=[x for x in cube_display if x[:3]==['N',name,side]]
  g=lambda v:np.array(next(x for x in ds if list(map(float,x[3:6]))==v)[6].split(','),float)
  origin=g([0.,0.,0.]);cols=np.stack([g(v)-origin for v in ([1.,0.,0.],[0.,1.,0.],[0.,0.,1.])],axis=1)
  ncols=np.stack([np.array(next(x for x in dn if list(map(float,x[3].split(',')))==v)[4].split(','),float) for v in ([1.,0.,0.],[0.,1.,0.],[0.,0.,1.])],axis=1)
  return [(np.array(vs[i])[:,:3]@cols.T+origin,np.repeat((ncols@normals[quads[i][0]])[None,:],4,axis=0),np.array(vs[i])[:,3:]) for i in sorted(vs)]
 model=gen_routes[name][1];quads={int(x[2]):x[3] for x in geo if x[:2]==['Q',model]};vs=defaultdict(list)
 for x in geo:
  if x[:2]==['V',model]:vs[int(x[2])].append(list(map(float,x[4:9])))
 assert len(vs)==len(quads)>0,(name,len(vs))
 side=str(left).lower();ds=[x for x in cube_display if x[:3]==['P',name,side]];dn=[x for x in cube_display if x[:3]==['N',name,side]]
 g=lambda v:np.array(next(x for x in ds if list(map(float,x[3:6]))==v)[6].split(','),float)
 origin=g([0.,0.,0.]);cols=np.stack([g(v)-origin for v in ([1.,0.,0.],[0.,1.,0.],[0.,0.,1.])],axis=1)
 ncols=np.stack([np.array(next(x for x in dn if list(map(float,x[3].split(',')))==v)[4].split(','),float) for v in ([1.,0.,0.],[0.,1.,0.],[0.,0.,1.])],axis=1)
 return [(np.array(vs[i])[:,:3]@cols.T+origin,np.repeat((ncols@normals[quads[i]])[None,:],4,axis=0),np.array(vs[i])[:,3:]) for i in sorted(vs)]

def expected(name,left,slim,style,swing,e,bob,eat):
 eq=pose('ARM_FULL_DERIVED' if name=='arm' else 'ITEM',left,style,swing,e,eat)
 out=[]
 for v,n,uv in original_mesh(name,left,slim):
  p=np.array([point(bob,point(eq,x)) for x in v]);n=np.array([rot(bob,rot(eq,x)) for x in n]);f=np.minimum(1.,np.maximum(0.,n@light.T).sum(axis=1)*0.6+0.4)
  out.append(np.c_[p,n,uv,f])
 return out

def clip(poly):
 q=[]
 for a,b in zip(poly,np.roll(poly,-1,axis=0)):
  ia,ib=a[2]<=-0.05,b[2]<=-0.05
  if ia:q.append(a)
  if ia!=ib:q.append(a+(b-a)*((-0.05-a[2])/(b[2]-a[2])))
 return np.array(q)
def triangle(target,depth,mask,t,tex,rgb,front,skin,blend_item=False):
 # perspective correct source UV and diffuse; 24-bit framebuffer color comparison only.
 p=t[:,:3];xy=np.c_[(p[:,0]*proj[0,0]/-p[:,2]+1)*640,(1-p[:,1]*proj[1,1]/-p[:,2])*360]
 a,b,c=xy;area=(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
 if abs(area)<1e-9 or (not skin and not front):return
 x0=max(0,int(np.floor(xy[:,0].min())));x1=min(1279,int(np.ceil(xy[:,0].max())));y0=max(0,int(np.floor(xy[:,1].min())));y1=min(719,int(np.ceil(xy[:,1].max())))
 if x1<x0 or y1<y0:return
 X,Y=np.meshgrid(np.arange(x0,x1+1)+0.5,np.arange(y0,y1+1)+0.5);w0=((b[0]-X)*(c[1]-Y)-(b[1]-Y)*(c[0]-X))/area;w1=((c[0]-X)*(a[1]-Y)-(c[1]-Y)*(a[0]-X))/area;w2=1-w0-w1;inside=(w0>=-1e-8)&(w1>=-1e-8)&(w2>=-1e-8)
 weights=np.stack([w0,w1,w2],axis=-1)/(-p[:,2]);inv=weights.sum(axis=-1);weights/=np.where(inv==0,1,inv)[...,None];uv=weights@t[:,6:8];ix=np.clip(np.floor(uv[...,0]*tex.shape[1]).astype(int),0,tex.shape[1]-1);iy=np.clip(np.floor(uv[...,1]*tex.shape[0]).astype(int),0,tex.shape[0]-1);color=tex[iy,ix].astype(float);alpha=color[...,3]/255.
 n=weights@t[:,3:6];f=np.minimum(1.,np.maximum(0.,n@light.T*(1 if front else -1)).sum(axis=-1)*0.6+0.4);z=depth[y0:y1+1,x0:x1+1];valid=inside&(alpha>=0.1)&(inv>=z-1e-10);dst=target[y0:y1+1,x0:x1+1];src=np.clip(color[...,:3]*rgb[None,None,:]*f[...,None],0,255);blend=src*alpha[...,None]+dst*(1-alpha[...,None]) if skin or blend_item else src;dst[valid]=np.rint(blend[valid]).astype(np.uint8);z[valid]=inv[valid];mask[y0:y1+1,x0:x1+1][valid]=True

def apply_source_status_hud(z,img,hand_mask):
 # Source HUD draws hearts/food AFTER the 3D hand. The baseline already contains it; recompose only hand-covered pixels using original source sprites.
 gw,gh=427,240;cx=gw//2;left=cx-91;covered=np.zeros_like(hand_mask)
 def sprite(name,x,y):
  tex=np.array(Image.open(io.BytesIO(z.read('assets/minecraft/textures/gui/sprites/hud/'+name+'.png'))).convert('RGBA'));x0=max(0,int(np.floor(x*1280/gw)));x1=min(1279,int(np.ceil((x+9)*1280/gw)));y0=max(0,int(np.floor(y*720/gh)));y1=min(719,int(np.ceil((y+9)*720/gh)));X,Y=np.meshgrid((np.arange(x0,x1+1)+0.5)*gw/1280,(np.arange(y0,y1+1)+0.5)*gh/720);u=(X-x)/9.;v=(Y-y)/9.;inside=(u>=0)&(u<1)&(v>=0)&(v<1);px=tex[np.clip(np.floor(v*tex.shape[0]).astype(int),0,tex.shape[0]-1),np.clip(np.floor(u*tex.shape[1]).astype(int),0,tex.shape[1]-1)].astype(float);alpha=px[...,3]/255.;mask=inside&(alpha>0)&hand_mask[y0:y1+1,x0:x1+1];dst=img[y0:y1+1,x0:x1+1];blend=px[...,:3]*alpha[...,None]+dst*(1-alpha[...,None]);dst[mask]=np.rint(blend[mask]).astype(np.uint8);covered[y0:y1+1,x0:x1+1][mask]=True
 for i in reversed(range(10)):
  x=left+8*i;sprite('heart/container',x,gh-39);sprite('heart/full',x,gh-39)
 for i in range(10):
  x=cx+91-9-8*i;sprite('food_empty',x,gh-39);sprite('food_full',x,gh-39)
 return covered

def rgb_from_proof(label):
 l=next(x for x in (out/'native-original-hand-proof.txt').read_text().splitlines() if x.startswith(label+' '));return np.array([float(v) for v in re.search(r'rgb=\[([^]]+)\]',l)[1].split(',')])
labels={'empty-slim':[('arm',False,True,'NONE',0.,0.,np.eye(4),False)],'empty-classic':[('arm',False,False,'NONE',0.,0.,np.eye(4),False)],'empty-whack':[('arm',False,True,'WHACK',.34375,0.,np.eye(4),False)],'wooden-pickaxe-idle':[('wooden_pickaxe',False,True,'NONE',0.,0.,np.eye(4),False)],'wooden-pickaxe-whack':[('wooden_pickaxe',False,True,'WHACK',.34375,0.,np.eye(4),False)],'shears-offhand-apple':[('shears',False,True,'NONE',0.,0.,np.eye(4),False),('apple',True,True,'NONE',0.,0.,np.eye(4),False)],'bread-eat':[('bread',False,True,'NONE',0.,0.,np.eye(4),True)],'wooden-pickaxe-bob':[('wooden_pickaxe',False,True,'NONE',0.,0.,bobmat,False)]}
for t in range(5,12):
 row=next(x for x in equip if x[:2]==['hotbar_swap',str(t)]);labels[f'swap-{t:02}']=[(row[7].split(',')[0],False,True,'NONE',0.,1-float(row[9]),np.eye(4),False),(row[8].split(',')[0],True,True,'NONE',0.,1-float(row[11]),np.eye(4),False)]
for name in ('stone','dirt','oak_log','oak_planks','oak_slab','oak_stairs','oak_fence','moss_block','pale_moss_block','blackstone','copper_ore'):
 labels['cuboid-'+name]=[(name,False,True,'NONE',0.,0.,np.eye(4),False)]
labels['cuboid-oak_log-offhand-stairs-whack']=[('oak_log',False,True,'WHACK',.34375,0.,np.eye(4),False),('oak_stairs',True,True,'NONE',0.,0.,np.eye(4),False)]
for name in ('grass_block','oak_leaves','birch_leaves','spruce_leaves','acacia_leaves','jungle_leaves','azalea','flowering_azalea','azalea_leaves','flowering_azalea_leaves','cactus','dirt_path','spore_blossom','big_dripleaf','small_dripleaf','rooted_dirt','ice','dandelion','short_grass','tall_grass','fern','large_fern','vine'):
 labels[f'material-{name}-00']=[(name,False,True,'NONE',0.,0.,np.eye(4),False)]
for tick in (0,1,4,7,8,15,16,23,24):labels[f'material-magma_block-{tick:02}']=[('magma_block',False,True,'NONE',0.,0.,np.eye(4),False)]
ids.update(cube_names);ids.update({n:i for n,(i,p) in gen_routes.items()})
with zipfile.ZipFile(jar) as z:
 summary=[];total=0
 for label,parts in labels.items():
  actual=[]
  for l in (out/f'native-hand-{label}-vertices.tsv').read_text().splitlines():
   v=l.split('\t');actual.append((v[0],v[1]=='true',np.array(v[2:],float)))
  expected_all=[];reference=np.array(Image.open(out/f'native-hand-{label}-baseline.bmp').convert('RGB'));baseline=reference.copy();depth=np.zeros((720,1280));mask=np.zeros((720,1280),bool);rgb=rgb_from_proof(label)
  for part in parts:
   name,left,slim,*_=part;quads=expected(*part);tag='arm' if name=='arm' else str(ids[name]);path=f'assets/minecraft/textures/entity/player/{"slim" if slim else "wide"}/steve.png' if name=='arm' else f'assets/minecraft/textures/{gen_routes[name][1]}.png' if name in gen_routes else None
   qs=[x for x in cube_rows if x[:2]==['Q',name]];paths=[('assets/minecraft/textures/'+x[6].removeprefix('minecraft:')+'.png') for x in qs] if name in cube_names else [path]*len(quads)
   assert len(paths)==len(quads)
   for qi,(q,path) in enumerate(zip(quads,paths)):
    tex=np.array(Image.open(io.BytesIO(z.read(path))).convert('RGBA'));tint=np.ones(3);blend_item=False
    if qs:
     qsrc=qs[qi];matrow=mat_rows[(name,int(qsrc[2]))];tint=source_tints.get((name,int(qsrc[7])),np.ones(3));blend_item=matrow[4]=='true'
     if matrow[5]=='true':
      tick=int(label.rsplit('-',1)[1]);ar=animation_rows[tick];_,_,_,i,j,m,_=ar[:7];i,j,m=int(i),int(j),int(m);a=tex[i*16:(i+1)*16].astype(np.float32);b=tex[j*16:(j+1)*16].astype(np.float32);t=np.float32(m/1000.);tex=np.floor(a*(1-t)+b*t+0.5).astype(np.uint8);assert hashlib.sha256(tex.tobytes()).hexdigest()==ar[7]
    elif name!='arm':tint=source_tints.get((name,0),np.ones(3))
    expected_all.extend((tag,left,v) for v in q)
    q=clip(q)
    if len(q)<3:continue
    xy=np.c_[(q[:,0]*proj[0,0]/-q[:,2]+1)*640,(1-q[:,1]*proj[1,1]/-q[:,2])*360];front=((xy[1,0]-xy[0,0])*(xy[2,1]-xy[0,1])-(xy[1,1]-xy[0,1])*(xy[2,0]-xy[0,0]))<0
    for i in range(1,len(q)-1):triangle(reference,depth,mask,q[[0,i,i+1]],tex,rgb*tint,front,name=='arm',blend_item)
  assert len(actual)==len(expected_all),(label,len(actual),len(expected_all));maxerr=0.;used=set()
  for tag,left,v in expected_all:
   matches=[(np.max(np.abs(v-a)),i) for i,(tt,ll,a) in enumerate(actual) if tt==tag and ll==left and i not in used];err,i=min(matches);assert err<=0.000003,(label,tag,err,v,actual[i]);used.add(i);maxerr=max(maxerr,err)
  total+=len(actual)
  rendered=np.array(Image.open(out/f'native-hand-{label}.bmp').convert('RGB'));changed=np.any(rendered!=baseline,axis=2);region=np.ones_like(mask);region[645:]=False;region[342:379,623:657]=False
  raw_error=np.max(np.abs(rendered.astype(np.int16)-reference.astype(np.int16)),axis=2);hud_covered=apply_source_status_hud(z,reference,mask);hud_raw_mismatch=int(np.count_nonzero((raw_error>2)&region&hud_covered));
  expanded=np.array(Image.fromarray(mask.astype(np.uint8)*255).filter(ImageFilter.MaxFilter(5)))>0;interior=np.array(Image.fromarray(mask.astype(np.uint8)*255).filter(ImageFilter.MinFilter(5)))>0;outside=np.count_nonzero(changed & region & ~expanded);err=np.abs(rendered.astype(np.int16)-reference.astype(np.int16));inside=interior&region;count=int(inside.sum());maxpixel=int(err[inside].max()) if count else 0;within=int((err.max(axis=2)[inside]<=2).sum());visible=int((changed&region).sum())
  Image.fromarray(reference).save(out/f'source-derived-hand-{label}.png');summary.append(f'{label}\t{len(actual)}\t{maxerr:.9g}\t{visible}\t{outside}\t{count}\t{within}\t{maxpixel}\t{hud_raw_mismatch}')
  assert visible>0 or label=='swap-08',(label,'No visible geometry')
  print(summary[-1])
 (out/'source-hand-reference-comparison.tsv').write_text('label\tactual_vertices\tmax_vertex_error\tchanged_pixels\toutside_source_projected_mask\tinterior_pixels\tinterior_rgb_within2\tmax_interior_channel_error\tsource_status_hud_overlay_raw_mismatch\n'+'\n'.join(summary)+'\n',encoding='utf8');print(f'source_hand_original_composed_vertices={total} exact_tolerance=3e-6; CPU reference metrics recorded, not actual Java client screenshot')

