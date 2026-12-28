from zipfile import ZipFile
from pathlib import Path
from PIL import Image
import hashlib,io,json,re
from collections import Counter
root=Path.cwd(); folder=root/'qa/visual-source-leaf-audit'; jar=Path.home()/'AppData/Local/XyoLauncher/shared/versions/26.4.1/26.4.1.jar';z=ZipFile(jar); base='assets/minecraft/'
blocks=['dirt_path','blackstone','crimson_planks','warped_planks','poplar_planks']+['stripped_'+s+'_log' for s in ['oak','birch','spruce','acacia','jungle']]+['stripped_jungle_wood']
items=['gold_ingot','gold_nugget']+[t+'_'+s for t in ['wooden','stone','iron','golden','diamond','netherite'] for s in ['pickaxe','shovel','axe','sword','hoe']]
sha=lambda x:hashlib.sha256(x).hexdigest(); compact=lambda x:json.dumps(x,separators=(',',':'),ensure_ascii=True,sort_keys=True)
def raw(path):return z.read(base+path)
def js(path):return json.loads(raw(path))
def model(id):return js('models/'+id.replace('minecraft:','')+'.json')
def resolved(id):
 m=model(id);p=m.get('parent'); r=resolved(p) if p and not p.startswith('builtin/') else {'parents':[],'textures':{},'display':{},'elements':[],'gui_light':None}
 r['parents'].append(id);r['textures'].update(m.get('textures',{}));r['display'].update(m.get('display',{}));r['elements']=m.get('elements',r['elements']);r['gui_light']=m.get('gui_light',r['gui_light']);return r
def tex(name,vars):
 while name.startswith('#'):name=vars[name[1:]]
 return name.replace('minecraft:','')
seen=set();out=[]
def row(*v):out.append('\t'.join(map(str,v)))
def texture(name):
 if name in seen:return
 seen.add(name);p='textures/'+name+'.png';data=raw(p);i=Image.open(io.BytesIO(data)).convert('RGBA');a=Counter(i.getchannel('A').getdata());meta=js(p+'.mcmeta') if base+p+'.mcmeta' in z.namelist() else {};policy=meta.get('texture',{});auto='MEAN' if a[255]==i.width*i.height else ('CUTOUT' if set(a)<= {0,255} else 'ALPHA');row('T',name,i.width,i.height,a[0],a[255],sum(v for k,v in a.items() if k not in (0,255)),sha(data),sha(i.tobytes()),compact(meta),auto)
for b in blocks:
 path='blockstates/'+b+'.json';v=js(path)['variants'];row('B',b,sha(raw(path)),len(v));
 for prop,variants in v.items():
  for k,var in enumerate(variants if isinstance(variants,list) else [variants]):
   id=var['model'];r=resolved(id);row('M',b,prop,k,compact(var),compact(r['parents']),compact(r['textures']),len(r['elements']));
   for j,e in enumerate(r['elements']):
    for f,face in sorted(e['faces'].items()):
     t=tex(face['texture'],r['textures']);texture(t);row('F',b,prop,k,j,f,compact(e['from']),compact(e['to']),compact(e.get('rotation')),compact(face.get('uv')),face.get('rotation',0),face.get('cullface','none'),face.get('tintindex',-1),t)
for name in items:
 path='items/'+name+'.json';m=js(path)['model'];assert m['type']=='minecraft:model';r=resolved(m['model']);row('I',name,sha(raw(path)),m['model'],compact(r['parents']),r['gui_light'],compact(r['display']),compact(r['textures']));texture(tex('#layer0',r['textures']))
# Preserve actual Java source shape/light rows from existing independent-source CPU exports.
for path in [root/'qa/milestone-368dev-dirt-path-material-profiles/profiles/states.tsv',root/'qa/milestone-368dev-dirt-path-material-profiles/profiles/geometry.tsv',root/'qa/milestone-371dev-stripped-log-source-profiles/source-stripped-log.tsv']:
 for line in path.read_text().splitlines():
  if any(re.search(r'\bminecraft:'+re.escape(b)+r'(?:\[|\]|\}|\s|$)',line) for b in blocks):row('S',path.name,line)
# Source mip level hashes already independently generated from actual Java MipmapGenerator, include source rows for present opaque textures.
mean=folder/'source-static-opaque-mean-mipmap-oracle.tsv'
for line in mean.read_text().splitlines():
 if any(('textures/'+t+'.png') in line for t in seen):row('P',line)
output=folder/'source-material-tool-visual.tsv';output.write_text('\n'.join(out)+'\n',encoding='utf-8');print('PASS blocks',len(blocks),'items',len(items),'textures',len(seen),'rows',len(out),'sha256',sha(output.read_bytes()));print('counts',Counter(x.split('\t')[0] for x in out))