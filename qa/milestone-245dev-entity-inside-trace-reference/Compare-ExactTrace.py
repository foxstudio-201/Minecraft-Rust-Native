from pathlib import Path
from math import floor
from itertools import product
from sys import float_info
p=Path(__file__).parent/'source-entity-inside-trace.tsv';rows=[];f=None
for l in p.read_text().splitlines():
 v=l.split('\t')
 if v[0]=='F':
  if f:rows.append(f)
  f=(int(v[1]),list(map(float,v[2:5])),list(map(float,v[5:8])),float(v[8]),float(v[9]),[])
 else:f[-1].append(tuple(map(int,v[1:5])))
rows.append(f);eps=9.999999747378752e-6
# Direct source algorithm, including the permuted corner.
def trace(a,b,w,h,fastfirst):
 d=[b[i]-a[i] for i in range(3)];low=[b[0]-w/2+eps,b[1]+eps,b[2]-w/2+eps];high=[b[0]+w/2-eps,b[1]+h-eps,b[2]+w/2-eps];out=[];seen=set()
 def visit(lo,hi,step,stationary=False):
  lo0=[min(lo[i],hi[i]) for i in range(3)];hi0=[max(lo[i],hi[i]) for i in range(3)];rr=[list(range(lo0[i],hi0[i]+1)) if stationary or d[i]>=0 else list(range(hi0[i],lo0[i]-1,-1)) for i in range(3)]
  axis=[2,1,0] if stationary else ([1,2,0] if abs(d[0])<abs(d[2]) else [1,0,2]);axis=axis[::-1] if fastfirst else axis
  for v in product(*(rr[i] for i in axis)):
   q=[0,0,0]
   for j,i in enumerate(axis):q[i]=v[j]
   q=tuple(q)
   if q not in seen:seen.add(q);out.append(q+(step,))
 if sum(x*x for x in d)<9.999999439624929e-11:
  visit(list(map(floor,low)),list(map(floor,high)),0,True);return out
 visit([floor(low[i]-d[i]) for i in range(3)],[floor(high[i]-d[i]) for i in range(3)],0)
 sign=[1 if v>=0 else -1 for v in d];absd=list(map(abs,d));sx,sy,sz=sign
 corner=[-sx,-sz,sy] if absd[0]<=absd[1] and absd[0]<=absd[2] else ([sz,-sy,-sx] if absd[1]<=absd[2] else [-sy,sx,-sz])
 size=[high[i]-low[i] for i in range(3)];center=[(low[i]+high[i])*.5 for i in range(3)];end=[center[i]+size[i]*.5*corner[i] for i in range(3)];start=[end[i]-d[i] for i in range(3)];delta=[end[i]-start[i] for i in range(3)];cell=list(map(floor,start));step=[(1 if v>0 else -1 if v<0 else 0) for v in d];inc=[float_info.max if step[i]==0 else step[i]/d[i] for i in range(3)];times=[inc[i]*(1-(start[i]-floor(start[i])) if step[i]>0 else start[i]-floor(start[i])) for i in range(3)];count=0
 while min(times)<=1:
  axis=0 if times[0]<times[1] and times[0]<times[2] else (1 if times[1]<times[2] else 2);cell[axis]+=step[axis];times[axis]+=inc[axis]
  best=1
  for i in range(3):
   if abs(delta[i])<=1e-7:continue
   t=(cell[i]+(1 if delta[i]<0 else 0)-start[i])/delta[i]
   q=[start[j]+t*delta[j] for j in range(3)]
   if 0<t<best and all(cell[j]-1e-7<q[j]<cell[j]+1+1e-7 for j in range(3) if j!=i):best=t
  if best>=1:continue
  count+=1;q=[max(cell[i]+eps,min(cell[i]+1-eps,start[i]+best*delta[i])) for i in range(3)];other=[floor(q[i]-size[i]*corner[i]) for i in range(3)];visit(cell,other,count)
 visit(list(map(floor,low)),list(map(floor,high)),count+1)
 return out
for fast in (False,):
 bset=[];border=[]
 for i,a,b,w,h,src in rows:
  got=trace(a,b,w,h,fast)
  if set(got)!=set(src):bset.append((i,src[:8],got[:8],set(src)-set(got),set(got)-set(src)))
  elif got!=src:border.append((i,src[:6],got[:6]))
 print('FAST FIRST',fast,'setstep mismatch',len(bset),'order mismatch',len(border));print('\n'.join(map(str,bset[:3])));print('\n'.join(map(str,border[:2])))
