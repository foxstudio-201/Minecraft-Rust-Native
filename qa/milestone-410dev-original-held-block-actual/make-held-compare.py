from pathlib import Path
import sys
q=Path(sys.argv[1]);base=Path(sys.argv[2])
p=q/'Compare-OriginalHeldBlockSource.py'
s=(base/'Compare-OriginalHandSource.py').read_text()
s=s.replace("files={","files={\n'cuboid':('milestone-407dev-original-all-simple-held-models-reference/source-simple-item-face-uv.tsv','6B81734016DECF261E51152D128FB0DEC70CF45A84EF541C4614AE25616FA33C'),\n'cuboid_display':('milestone-407dev-original-all-simple-held-models-reference/source-simple-held-display.tsv','7A0778EA7BA22230B8D5005F00AAF8C0B2D8AA47A1BC384A384A9014A8738CCD'),")
s=s.replace("light=np.array(","cube_rows=load('cuboid');cube_display=load('cuboid_display');cube_names={x[2]:int(x[0]) for x in [l.split('\\t') for l in (out/'native-current-held-catalog-audit.tsv').read_text().splitlines()] if x[1]=='loaded_opaque_source_cuboid'};assert len(cube_names)==112\nlight=np.array(")
s=s.replace(" model='item/'+name;",''' if name in cube_names:
  quads={int(x[2]):(x[4],x[6]) for x in cube_rows if x[:2]==['Q',name]};vs=defaultdict(list)
  for x in cube_rows:
   if x[:2]==['V',name]:vs[int(x[2])].append(list(map(float,x[4:9])))
  assert len(vs)==len(quads)>0
  side=str(left).lower();ds=[x for x in cube_display if x[:3]==['P',name,side]];dn=[x for x in cube_display if x[:3]==['N',name,side]]
  g=lambda v:np.array(next(x for x in ds if list(map(float,x[3:6]))==v)[6].split(','),float)
  origin=g([0.,0.,0.]);cols=np.stack([g(v)-origin for v in ([1.,0.,0.],[0.,1.,0.],[0.,0.,1.])],axis=1)
  ncols=np.stack([np.array(next(x for x in dn if list(map(float,x[3].split(',')))==v)[4].split(','),float) for v in ([1.,0.,0.],[0.,1.,0.],[0.,0.,1.])],axis=1)
  return [(np.array(vs[i])[:,:3]@cols.T+origin,np.repeat((ncols@normals[quads[i][0]])[None,:],4,axis=0),np.array(vs[i])[:,3:]) for i in sorted(vs)]
 model='item/'+name;''')
s=s.replace('with zipfile.ZipFile(jar) as z:',"""for name in ('stone','dirt','oak_log','oak_planks','oak_slab','oak_stairs','oak_fence','moss_block','pale_moss_block','blackstone','copper_ore'):
 labels['cuboid-'+name]=[(name,False,True,'NONE',0.,0.,np.eye(4),False)]
labels['cuboid-oak_log-offhand-stairs-whack']=[('oak_log',False,True,'WHACK',.34375,0.,np.eye(4),False),('oak_stairs',True,True,'NONE',.34375,0.,np.eye(4),False)]
ids.update(cube_names)
with zipfile.ZipFile(jar) as z:""")
# Source q400 offhand uses item(false) and source test has swing zero for offhand, no swing influences.
s=s.replace("('oak_stairs',True,True,'NONE',.34375,0.,np.eye(4),False)","('oak_stairs',True,True,'NONE',0.,0.,np.eye(4),False)")
s=s.replace("path=f'assets/minecraft/textures/entity/player", "path=f'assets/minecraft/textures/entity/player")
s=s.replace(";tex=np.array(Image.open(io.BytesIO(z.read(path))).convert('RGBA'))\n   for q in quads:", ";paths=[('assets/minecraft/textures/'+x[6].removeprefix('minecraft:')+'.png') for x in cube_rows if x[:2]==['Q',name]] if name in cube_names else [path]*len(quads)\n   assert len(paths)==len(quads)\n   for q,path in zip(quads,paths):\n    tex=np.array(Image.open(io.BytesIO(z.read(path))).convert('RGBA'))")
p.write_text(s,encoding='utf-8')
