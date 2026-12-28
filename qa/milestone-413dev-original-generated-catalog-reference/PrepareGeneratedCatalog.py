from pathlib import Path
import sys,zipfile,json,re
r=Path(sys.argv[1]);q=Path(sys.argv[2]); jar=Path(r'C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar')
reg={int(v[1])+0x80000000:v[2].removeprefix('minecraft:') for v in [l.split('\t') for l in (r/'target/release/source-data/state-registry-2641/source-native-state-ids.tsv').read_text().splitlines()] if v[0]=='I'}
rows=[]
with zipfile.ZipFile(jar) as z:
 for line in (r/'qa/milestone-407dev-original-all-simple-held-models-reference/native-current-held-catalog-audit.tsv').read_text().splitlines():
  v=line.split('\t')
  if v[1]=='generated_source':
   id=int(v[0]);m=re.fullmatch(r'Some\(\["([^"]+)"\]\)',v[2]);name=m.group(1) if m else reg[id];rows.append((id,name))
 rows.append((22,'dandelion'))
 assert len(rows)==len(set(rows))==98
 out=[]
 for id,name in rows:
  item=json.loads(z.read(f'assets/minecraft/items/{name}.json'))['model'];assert item['type']=='minecraft:model',(id,name)
  model=item['model'];textures={}
  for _ in range(32):
   if model.removeprefix('minecraft:')=='builtin/generated':break
   data=json.loads(z.read('assets/minecraft/models/'+model.removeprefix('minecraft:')+'.json'))
   for k,v in data.get('textures',{}).items():textures.setdefault(k,v)
   model=data['parent']
  else:raise ValueError(name)
  layer=textures['layer0'];assert 'layer1' not in textures,(name,textures)
  while layer.startswith('#'):layer=textures[layer[1:]]
  path=layer.removeprefix('minecraft:');assert 'assets/minecraft/textures/'+path+'.png' in z.namelist()
  out.append(f'{id}\t{name}\t{path}')
 (q/'source-catalog-generated-textures.tsv').write_text('\n'.join(out)+'\n',encoding='utf8')
 (q/'source-generated-paths.txt').write_text('\n'.join(sorted(set(x.split('\t')[2] for x in out)))+'\n',encoding='utf8')
 p=Path(sys.argv[3]);s=p.read_text();a=s.index('var paths=new ArrayList<String>();');b=s.index('\n int images=',a);s=s[:a]+'var paths=java.nio.file.Files.readAllLines(java.nio.file.Path.of(args[1]));'+s[b:]
 s=s.replace('public class GeneratedHeldMeshOracle','public class GeneratedCatalogMeshOracle')
 (q/'GeneratedCatalogMeshOracle.java').write_text(s)
 print(len(rows),'catalog items',len(set(x.split('\t')[2] for x in out)),'unique textures')
