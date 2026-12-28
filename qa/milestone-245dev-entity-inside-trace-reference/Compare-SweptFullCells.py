from pathlib import Path
from math import floor
from itertools import product
p=Path(__file__).parent/'source-entity-inside-trace.tsv'; rows=[];f=None
for l in p.read_text().splitlines():
 v=l.split('\t')
 if v[0]=='F':
  if f:rows.append(f)
  f=(int(v[1]),list(map(float,v[2:5])),list(map(float,v[5:8])),float(v[8]),float(v[9]),set())
 else:f[-1].add(tuple(map(int,v[1:4])))
rows.append(f);eps=9.999999747378752e-6
bad=[]
for idx,a,b,w,h,source in rows:
 d=[b[i]-a[i] for i in range(3)];low=[-w/2+eps,eps,-w/2+eps];high=[w/2-eps,h-eps,w/2-eps]
 if sum(v*v for v in d)<eps*eps: a=b;d=[0,0,0]
 rs=[range(floor(min(a[i],b[i])+low[i]),floor(max(a[i],b[i])+high[i])+1) for i in range(3)]
 actual=set()
 for cell in product(*rs):
  t0=0.;t1=1.;valid=True
  for i in range(3):
   L=cell[i]-high[i];U=cell[i]+1-low[i]
   if d[i]==0:
    if not L<=a[i]<=U:valid=False;break
   else:
    x=(L-a[i])/d[i];y=(U-a[i])/d[i];t0=max(t0,min(x,y));t1=min(t1,max(x,y))
    if t0>t1:valid=False;break
  if valid:actual.add(cell)
 if actual!=source:bad.append((idx,len(source),len(actual),source-actual,actual-source))
print('rows',len(rows),'mismatch',len(bad)); print('\n'.join(map(str,bad[:8])))
