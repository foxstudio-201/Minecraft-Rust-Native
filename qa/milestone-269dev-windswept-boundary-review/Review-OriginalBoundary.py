import math,csv,hashlib,pathlib
q=pathlib.Path(__file__).resolve().parent
src=q/'source-boundary.tsv'
m={(int(r['x']),int(r['y']),int(r['z'])):r['state'] for r in csv.DictReader(src.open(encoding='utf8'),delimiter='\t') if r['air']=='false'}
eye=(14162.5,75,-4052.5); t=math.atan2(.3,13); f=360/math.tan(math.radians(35))
with (q/'source-boundary-ray-review.tsv').open('w',encoding='utf8',newline='\n') as out:
 print('source_sha256',hashlib.sha256(src.read_bytes()).hexdigest(),file=out,sep='\t')
 print('camera_eye',eye,'pitch',math.degrees(t),'FOV',70,'mesh_radius',2,file=out,sep='\t')
 print('scope','original noise + surface + carvers, not source decoration; only within sampled x/y/z extent',file=out,sep='\t')
 print('pixel','first_inside_source_hit','first_outside_source_hit',file=out,sep='\t')
 for x,y in [(455,111),(510,97),(560,130),(610,131),(740,120),(785,95),(550,200),(760,220),(420,240),(850,180),(900,170),(640,290)]:
  u=(x+.5-640)/f;v=(360-y-.5)/f;d=(u,math.sin(t)+v*math.cos(t),-math.cos(t)+v*math.sin(t));nn=math.sqrt(sum(a*a for a in d));d=[a/nn for a in d];a=b=None
  for k in range(1,1500):
   p=tuple(math.floor(eye[i]+d[i]*k*.05) for i in range(3))
   if p not in m:continue
   if p[2]>=-4096 and a is None:a=p,m[p]
   if p[2]<-4096 and b is None:b=p,m[p]
  print((x,y),a,b,file=out,sep='\t')
 print('column_x','column_z','solid_y_segments_60..125',file=out,sep='\t')
 for x in (14148,14154,14162,14170,14178):
  for z in (-4095,-4096,-4097,-4098,-4100):
   segments=[]
   for y in range(60,126):
    if (x,y,z) not in m:continue
    if segments and segments[-1][1]+1==y:segments[-1][1]=y
    else:segments.append([y,y])
   print(x,z,segments,file=out,sep='\t')