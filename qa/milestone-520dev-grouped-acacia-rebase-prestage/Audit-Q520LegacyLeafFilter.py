import sys,math,hashlib,json,collections,numpy as np
from pathlib import Path
stage=Path(__file__).resolve().parent;src=(stage/'Audit-Q520LegacyMaterialRays.py').read_text();exec(src[:src.index('out=[];counts=')].replace('if len(out)>=4:break','if len(out)>=20:break'),globals())
F=np.float32;sl=[]
for i in range(256):
 x=F(i)/F(255);y=F(((float(x)+.055)/1.055)**2.4) if x>=F(.04045) else F(x/F(12.92));sl.append(F(np.floor(F(y*F(1023)+F(.5)))/F(1023)))
ls=[]
for i in range(1024):
 x=F(i)/F(1023);y=F(1.055*float(x)**.4166666666666667-.055) if x>=F(.0031308) else F(F(12.92)*x);ls.append(int(np.floor(F(y*F(255)+F(.5)))))
def cov(a,sc):
 h,w=a.shape[:2]
 if h==1 or w==1:return F(float('nan'))
 total=F(0);alpha=np.clip(a[:,:,3].astype(F)/F(255)*F(sc),F(0),F(1))
 for y in range(h-1):
  for x in range(w-1):
   aa,b,c,d=alpha[y,x],alpha[y,x+1],alpha[y+1,x],alpha[y+1,x+1];cnt=0
   for j in range(4):
    for i in range(4):
     u=(F(i)+F(.5))/F(4);v=(F(j)+F(.5))/F(4);z=aa*(F(1)-u)*(F(1)-v)+b*u*(F(1)-v)+c*(F(1)-u)*v+d*u*v
     if z>F(.5):cnt+=1
   total+=F(cnt)/F(16)
 return total/F((w-1)*(h-1))
first=leaf.copy();dark=min((first[y,x,:3].tolist() for x in range(16) for y in range(16) if first[y,x,3]),key=sum);first[first[:,:,3]==0,:3]=np.array(dark)*3//4;base=cov(first,1);mips=[first]
for k in range(4):
 prev=mips[-1];w=len(prev)//2;a=np.zeros((w,w,4),dtype=np.uint8)
 for y in range(w):
  for x in range(w):
   v=[prev[2*y+dy,2*x+dx] for dy,dx in [(0,0),(0,1),(1,0),(1,1)]]
   for j in range(4):
    total=F(0)
    for p0 in v:
     if p0[3]:total+=sl[p0[j]]
    a[y,x,j]=ls[int(np.floor(F(total/F(4)*F(1023))))]
 lo,hi,sc,best,err=F(0),F(4),F(1),F(1),F(np.finfo(F).max)
 for _ in range(5):
  c=cov(a,sc);e=abs(c-base)
  if e<err:best,err=sc,e
  if c<base:lo=sc
  elif c>base:hi=sc
  else:break
  sc=F((lo+hi)*F(.5))
 a[:,:,3]=np.floor(np.clip(a[:,:,3].astype(F)/F(255)*best+F(.025),F(0),F(1))*F(255)).astype(np.uint8);mips.append(a)
oracle=stage.parent/'visual-source-leaf-audit/source-leaf-mipmap-oracle-five-species.tsv';expected={l.split('\t')[1]:l.split('\t')[4] for l in oracle.read_text().splitlines() if l.startswith('oak\t')};hashes=[hashlib.sha256(a.tobytes()).hexdigest() for a in mips];assert all(hashes[i]==expected[str(i)] for i in range(5))
def sample(im,q):
 u,v=q-.5;ix,iy=math.floor(u),math.floor(v);fx,fy=u-ix,v-iy
 def p(x,y):return im[np.clip(y,0,len(im)-1),np.clip(x,0,len(im)-1)].astype(float)
 return (p(ix,iy)*(1-fx)+p(ix+1,iy)*fx)*(1-fy)+(p(ix,iy+1)*(1-fx)+p(ix+1,iy+1)*fx)*fy
def uv_at(cam,pix,h):
 e,d,f=ray(cam,*pix);face=h['sourceFace'];k='xyz'.index(face[1]);point=np.array(h['sourceWorldPoint']);p=e+d*((point[k]-e[k])/d[k])-np.array(h['cell']);x,y,z=p
 return np.array({'+x':(1-z,1-y),'-x':(z,1-y),'+y':(x,z),'-y':(x,1-z),'+z':(x,1-y),'-z':(1-x,1-y)}[face])*16
def samples(cam,pix,h):
 uv=uv_at(cam,pix,h);dx=uv_at(cam,(pix[0]+1,pix[1]),h)-uv;dy=uv_at(cam,(pix[0],pix[1]+1),h)-uv;rho=max(np.linalg.norm(dx),np.linalg.norm(dy));lam=max(0,min(3.999999,math.log2(rho)));ss=np.sqrt(dx*dx+dy*dy);center=np.floor(uv+.5)-.5;smooth=center+np.clip((uv-center-.5)/np.maximum(ss,1e-30)+.5,0,1);i=int(lam);f=lam-i
 return uv,lam,[sample(mips[i],v/(2**i))*(1-f)+sample(mips[i+1],v/(2**(i+1)))*f for v in [uv,smooth]]
data=json.load((stage/'q520-extended-legacy-material-ray-supplement.json').open());out=[];counts=collections.Counter()
for row in data['rows']:
 if not row['classification'].startswith('HOLD') or not row['sourceFirstCubeCandidates'] or row['sourceFirstCubeCandidates'][0]['sourceMaterial']!='leaf':continue
 scene=row['scene'];pix=tuple(row['pixel']);cam=cams[scene];e,d,f=ray(cam,*pix);ed=edits(scene) if scene in ['native-edited','native-frame'] else floor;hits=geom(e,d,ed);allc=[];matches=[[],[]]
 for h in hits:
  if h['sourceMaterial']!='leaf':continue
  u,l,ss=samples(cam,pix,h);fog=max(0,min(1,(h['depth']-27)/21));fc=np.array([178.7,200.9,237.7]) if scene.startswith('native-shapes') or scene=='native-models' else np.array([.51,.73,.94])*255
  for kind,v in zip(['nominal','sourceSmooth'],ss):
   rgb=np.rint(v[:3]*ltint*h['shade']*(1-fog)+fc*fog).astype(int).tolist();c={'sourceCell':h['cell'],'sourceFace':h['sourceFace'],'sourceLocalUV':u.tolist(),'lambda':l,'sampleKind':kind,'rawFilteredRGBA':v.tolist(),'sourceLitFogRGBRounded':rgb,'sourceAlphaThresholdAtLeast127_5':bool(v[3]>=127.5),'sourceFogFactor':fog};allc.append(c)
   for i,x in enumerate([row['oldRGB'],row['newRGB']]):
    if rgb==x:matches[i].append(c)
 label='source_exact_filtered_RGB_both_candidate_alpha_survival_unmeasured' if all(matches) else 'HOLD_source_filtered_fragment_not_exact' 
 counts[(scene,label)]+=1;out.append({'scene':scene,'pixel':pix,'oldRGB':row['oldRGB'],'newRGB':row['newRGB'],'classification':label,'exactSourceRGBMatches':matches,'sourceCandidateSamples':allc if max(abs(a-b) for a,b in zip(row['oldRGB'],row['newRGB']))>1 else allc[:4]})
report={'scope':'Source oak dark-cutout mip algorithm recreated byte-exact original five Java level hashes. Source geometry DDA and actual source tint/flat shade, nominal and leafNearest analytic source sample candidates; alpha actual raster survivor and derivatives not measured. No tolerance or second execution.','mipOracleSha256':sha(oracle),'exactSourceMipHashes':hashes,'sourceLeafRawPngSha256':pnghash['oak_leaves'],'sourceTint':[119,171,47],'previousSourceGeometrySha256':sha(stage/'q520-extended-legacy-material-ray-supplement.json'),'summary':[{'scene':k[0],'classification':k[1],'count':v} for k,v in counts.items()],'rows':out}
dest=stage/'q520-extended-legacy-leaf-filter-witness.json'
with dest.open('x',encoding='utf8',newline='\n') as f:json.dump(report,f,separators=(',',':'));f.write('\n')
print(sha(dest),counts,flush=True)