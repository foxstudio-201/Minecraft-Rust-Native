from pathlib import Path
import sys, re, ast, hashlib, zipfile, io
import numpy as np
from PIL import Image,ImageFilter
qa=Path(r'D:\dev\26.4.1 Rust\qa');out=qa/'milestone-426dev-live-hand-gameplay-focused';prior=qa/'milestone-417dev-original-all-held-material-focused';source=qa/'milestone-430dev-live-hand-exact-frame-reference';base=qa/'milestone-417dev-original-all-held-material-actual/Compare-OriginalAllHeldMaterials.py'
# Reuse only the previously source-hash-validated model/texture and rasterizer definitions, not its fixed labels or HUD mask.
sys.argv=[str(base),str(prior)];g={};exec(base.read_text().split('def apply_source_status_hud',1)[0],g)
load=g['load'];zfile=g['jar'];g['ids'].update(g['cube_names']);g['ids'].update({n:i for n,(i,p) in g['gen_routes'].items()});byid={i:n for n,i in g['ids'].items()};byid[0]='arm'
rows=[l.split('\t') for l in (source/'source-live-hand-exact-frames.tsv').read_text().splitlines()];refs={(r[0],r[1]):np.array(r[2:],float) for r in rows};frames=[l.split('\t') for l in (out/'native-live-hand-frames.tsv').read_text().splitlines()];assert len(frames)==8
mat=g['mat'];point=g['point'];rot=g['rot'];light=g['light'];maxvert=0.;results=[];total=0
with zipfile.ZipFile(zfile) as z:
 for a in frames:
  label=a[0];cam=mat(refs[label,'camera']);inv=mat(refs[label,'inverse']);native_cam=np.array(ast.literal_eval(a[15]),float);native_sway=np.array(ast.literal_eval(a[13]),float);view=refs[label,'view'];assert np.max(abs(native_cam-refs[label,'camera']))<=3e-6,(label,'camera',native_cam,refs[label,'camera']);assert np.max(abs(native_sway-refs[label,'sway']))<=3e-6,(label,'sway');assert abs(float(a[11])-view[2])<=3e-6 and abs(float(a[12])-view[3])<=3e-6,(label,'bob')
  rgb=np.array([float(v) for v in re.search(r'rgb=\[([^]]+)\]',a[16])[1].split(',')]);baseline=np.array(Image.open(out/f'native-live-hand-{label}-baseline.bmp').convert('RGB'));reference=baseline.copy();depth=np.zeros((720,1280));mask=np.zeros((720,1280),bool);act=[];expected=[]
  for l in (out/f'native-live-hand-{label}-vertices.tsv').read_text().splitlines():
   v=l.split('\t');act.append((v[0],v[1]=='true',np.array(v[2:],float)))
  for left,native_id in [(False,int(a[5])),(True,int(a[6]))]:
   if left and native_id==0:continue
   name=byid[native_id];eq=mat(refs[label,'left' if left else 'right']);quads=g['original_mesh'](name,left,True);tag='arm' if native_id==0 else str(native_id);qs=[x for x in g['cube_rows'] if x[:2]==['Q',name]] if name in g['cube_names'] else []
   path='assets/minecraft/textures/entity/player/slim/steve.png' if name=='arm' else f'assets/minecraft/textures/{g["gen_routes"][name][1]}.png' if name in g['gen_routes'] else None
   paths=['assets/minecraft/textures/'+x[6].removeprefix('minecraft:')+'.png' for x in qs] if qs else [path]*len(quads);assert len(paths)==len(quads)
   for qi,((v,n,uv),p) in enumerate(zip(quads,paths)):
    v=np.array([point(cam,point(eq,x)) for x in v]);normal=np.array([rot(cam,rot(eq,x)) for x in n]);world_n=np.array([rot(inv,x) for x in normal]);f=np.minimum(1.,np.maximum(0.,world_n@light.T).sum(axis=1)*.6+.4);q=np.c_[v,normal,uv,f];expected.extend((tag,left,x.copy()) for x in q)
    tex=np.array(Image.open(io.BytesIO(z.read(p))).convert('RGBA'));tint=np.ones(3);blend=False
    if qs:
     r=qs[qi];mr=g['mat_rows'][name,int(r[2])];tint=g['source_tints'].get((name,int(r[7])),np.ones(3));blend=mr[4]=='true';assert mr[5]!='true'
    elif name!='arm':tint=g['source_tints'].get((name,0),np.ones(3))
    q[:,3:6]=world_n;q=g['clip'](q)
    if len(q)<3:continue
    proj=g['proj'];xy=np.c_[(q[:,0]*proj[0,0]/-q[:,2]+1)*640,(1-q[:,1]*proj[1,1]/-q[:,2])*360];front=((xy[1,0]-xy[0,0])*(xy[2,1]-xy[0,1])-(xy[1,1]-xy[0,1])*(xy[2,0]-xy[0,0]))<0
    for i in range(1,len(q)-1):g['triangle'](reference,depth,mask,q[[0,i,i+1]],tex,rgb*tint,front,name=='arm',blend)
  assert len(act)==len(expected),(label,len(act),len(expected));used=set();me=0.
  for tag,left,v in expected:
   err,i=min((np.max(abs(v-av)),i) for i,(at,al,av) in enumerate(act) if at==tag and al==left and i not in used);assert err<=3e-6,(label,tag,err,v,act[i]);used.add(i);me=max(me,err)
  rendered=np.array(Image.open(out/f'native-live-hand-{label}-nohud.bmp').convert('RGB'));changed=np.any(rendered!=baseline,axis=2);expanded=np.array(Image.fromarray(mask.astype(np.uint8)*255).filter(ImageFilter.MaxFilter(5)))>0;interior=np.array(Image.fromarray(mask.astype(np.uint8)*255).filter(ImageFilter.MinFilter(5)))>0;outside=int(np.count_nonzero(changed&~expanded));err=np.max(np.abs(rendered.astype(np.int16)-reference.astype(np.int16)),axis=2);inside=int(interior.sum());within=int(np.count_nonzero((err<=2)&interior));maxpix=int(err[interior].max()) if inside else 0
  Image.fromarray(reference).save(out/f'source-derived-live-hand-{label}-nohud.png');hud=np.array(Image.open(out/f'native-live-hand-{label}-hud.bmp').convert('RGB'));hud_changed=np.any(hud!=rendered,axis=2);hud_region=np.zeros_like(mask);hud_region[342:379,623:657]=True;hud_region[595:720,:]=True;outside_hud=int(np.count_nonzero(hud_changed&~hud_region));assert outside_hud==0,(label,'unexpected HUD changes',outside_hud)
  results.append(f'{label}\t{len(act)}\t{me:.9g}\t{int(changed.sum())}\t{outside}\t{inside}\t{within}\t{maxpix}\t{int(hud_changed.sum())}\t{outside_hud}');print(results[-1]);total+=len(act);maxvert=max(maxvert,me);assert outside==0,(label,'outside original projected geometry',outside)
 (out/'source-live-hand-exact-comparison.tsv').write_text('label\tvertices\tmax_vertex_error\tall_nohud_changed_pixels\toutside_original_mask\tinterior_pixels\tinterior_within2\tmax_interior_error\tactual_hud_changed_pixels\tactual_hud_outside_expected_regions\n'+'\n'.join(results)+'\n',encoding='utf8');print('source_live_hand_dynamic_frames=8 all_nohud_frame_region_compared=true original_java_matrix_source_geometry_reference_vertices=',total,'max=',maxvert,'HUD overlay independently bounded; not whole Java client screenshot')

