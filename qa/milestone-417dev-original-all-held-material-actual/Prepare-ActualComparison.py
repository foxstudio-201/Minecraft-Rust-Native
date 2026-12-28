from pathlib import Path
import sys
q=Path(sys.argv[1]);base=Path(sys.argv[2]);s=(base/'Compare-OriginalHeldBlockSource.py').read_text()
s=s.replace("'geo':('milestone-390dev-original-generated-held-mesh-reference/source-generated-held-geometry.tsv','5151E312832B2765512C9F2659D7C44416A3208B54DEEEBAE7BD6725A96F42EC')","'geo':('milestone-413dev-original-generated-catalog-reference/source-generated-held-geometry.tsv','3B354E8664CA6C364B8704384AA50865757EDAA18F113BC04F8156A8D4512F38')")
s=s.replace("files={","files={\n'generated_routes':('milestone-413dev-original-generated-catalog-reference/source-catalog-generated-textures.tsv','C21FAC1B6B0A4287EB27E1F9E2A0B731E6F8ADBFC8A4DF78A86BC1C77395BC54'),\n'materials':('milestone-411dev-original-held-materials-reference/source-held-materials.tsv','B0A825AED96AFCE2B5552691BCA4214F3F2F9CCAD91F44EAD951F3DC09623DE1'),\n'tints':('milestone-411dev-original-held-materials-reference/source-held-item-tints.tsv','6612EC9453448949793D890C7ECCD5DC589DB364F16DB83D6CC6FAA02BCACCD4'),\n'animation':('milestone-415dev-original-held-animation-reference/source-magma-actual-animation-state.tsv','A58F519A19D72DB11471F63187AE7A020CEB5DCC56EE40E129EF521D696094FD'),")
s=s.replace("if x[1]=='loaded_opaque_source_cuboid'};assert len(cube_names)==112","if x[1].startswith('loaded_')};assert len(cube_names)==130\ngen_routes={v[1]:(int(v[0]),v[2]) for v in load('generated_routes')};assert len(gen_routes)==98;mat_rows={(v[0],int(v[1])):v for v in load('materials') if len(v)>4};source_tints={(v[0],int(v[1])):np.array([int(v[3][k:k+2],16)/255. for k in (2,4,6)]) for v in load('tints') if v[3]!='DEFERRED'};animation_rows={int(v[0]):v for v in load('animation')}")
a=s.index(" model='item/'+name;");b=s.index('\n\ndef expected',a)
s=s[:a]+''' model=gen_routes[name][1];quads={int(x[2]):x[3] for x in geo if x[:2]==['Q',model]};vs=defaultdict(list)
 for x in geo:
  if x[:2]==['V',model]:vs[int(x[2])].append(list(map(float,x[4:9])))
 assert len(vs)==len(quads)>0,(name,len(vs))
 side=str(left).lower();ds=[x for x in cube_display if x[:3]==['P',name,side]];dn=[x for x in cube_display if x[:3]==['N',name,side]]
 g=lambda v:np.array(next(x for x in ds if list(map(float,x[3:6]))==v)[6].split(','),float)
 origin=g([0.,0.,0.]);cols=np.stack([g(v)-origin for v in ([1.,0.,0.],[0.,1.,0.],[0.,0.,1.])],axis=1)
 ncols=np.stack([np.array(next(x for x in dn if list(map(float,x[3].split(',')))==v)[4].split(','),float) for v in ([1.,0.,0.],[0.,1.,0.],[0.,0.,1.])],axis=1)
 return [(np.array(vs[i])[:,:3]@cols.T+origin,np.repeat((ncols@normals[quads[i]])[None,:],4,axis=0),np.array(vs[i])[:,3:]) for i in sorted(vs)]'''+s[b:]
s=s.replace('def triangle(target,depth,mask,t,tex,rgb,front,skin):','def triangle(target,depth,mask,t,tex,rgb,front,skin,blend_item=False):').replace('if skin else src;dst[valid]','if skin or blend_item else src;dst[valid]')
s=s.replace('ids.update(cube_names)','''for name in ('grass_block','oak_leaves','birch_leaves','spruce_leaves','acacia_leaves','jungle_leaves','azalea','flowering_azalea','azalea_leaves','flowering_azalea_leaves','cactus','dirt_path','spore_blossom','big_dripleaf','small_dripleaf','rooted_dirt','ice','dandelion','short_grass','tall_grass','fern','large_fern','vine'):
 labels[f'material-{name}-00']=[(name,False,True,'NONE',0.,0.,np.eye(4),False)]
for tick in (0,1,4,7,8,15,16,23,24):labels[f'material-magma_block-{tick:02}']=[('magma_block',False,True,'NONE',0.,0.,np.eye(4),False)]
ids.update(cube_names);ids.update({n:i for n,(i,p) in gen_routes.items()})''')
a=s.index("path=f'assets/minecraft/textures/entity/player");b=s.index('    expected_all.extend',a)
s=s[:a]+'''path=f'assets/minecraft/textures/entity/player/{"slim" if slim else "wide"}/steve.png' if name=='arm' else f'assets/minecraft/textures/{gen_routes[name][1]}.png' if name in gen_routes else None
   qs=[x for x in cube_rows if x[:2]==['Q',name]];paths=[('assets/minecraft/textures/'+x[6].removeprefix('minecraft:')+'.png') for x in qs] if name in cube_names else [path]*len(quads)
   assert len(paths)==len(quads)
   for qi,(q,path) in enumerate(zip(quads,paths)):
    tex=np.array(Image.open(io.BytesIO(z.read(path))).convert('RGBA'));tint=np.ones(3);blend_item=False
    if qs:
     qsrc=qs[qi];matrow=mat_rows[(name,int(qsrc[2]))];tint=source_tints.get((name,int(qsrc[7])),np.ones(3));blend_item=matrow[4]=='true'
     if matrow[5]=='true':
      tick=int(label.rsplit('-',1)[1]);ar=animation_rows[tick];_,_,_,i,j,m,_=ar[:7];i,j,m=int(i),int(j),int(m);a=tex[i*16:(i+1)*16].astype(np.float32);b=tex[j*16:(j+1)*16].astype(np.float32);t=np.float32(m/1000.);tex=np.floor(a*(1-t)+b*t+0.5).astype(np.uint8);assert hashlib.sha256(tex.tobytes()).hexdigest()==ar[7]
    elif name!='arm':tint=source_tints.get((name,0),np.ones(3))
'''+s[b:]
s=s.replace("tex,rgb,front,name=='arm')","tex,rgb*tint,front,name=='arm',blend_item)")
(q/'Compare-OriginalAllHeldMaterials.py').write_text(s,encoding='utf8')
