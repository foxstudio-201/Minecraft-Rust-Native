from pathlib import Path
import re,json,hashlib,shutil,subprocess
r=Path(r'D:\dev\26.4.1 Rust');q=r/'qa/milestone-521dev-grouped-jungle-direct-rebase-prestage';a=q/'normalized-source-audit';dst=q/'native-run/src'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
def read(p):return p.read_text(encoding='utf-8-sig')
def put(p,s):p.write_text(s,encoding='utf8',newline='\n')
def replace_once(s,x,y):assert s.count(x)==1,(x[:100],s.count(x));return s.replace(x,y,1)
pattern=re.compile(r'^<<<<<<<.*?\n(.*?)^=======\n(.*?)^>>>>>>>.*?\n',re.M|re.S)
records=[]
for name in ['assets.rs','craft.rs','oak_leaves.rs','palette.rs','tool.rs','mining.rs','world.rs']:
 p=dst/name;s=read(a/name/'merged-no-header.rs');old=sha(p);n=0
 if name=='mining.rs':
  def resolve(m):
   global n
   n+=1;c,h=m.groups();assert 'short_sheared' in c and 'Some(s) = cocoa' in h
   return c+'            }\n'+h
  s=pattern.sub(resolve,s);assert n==1
 if name=='world.rs':
  def resolve(m):
   global n
   n+=1;c,h=m.groups()
   if n==1:
    assert '181' in c and '187' in h
    return 'pub const CATALOG: [NativeId; 188] = [\n'
   if n==2:
    assert 'dry_vegetation' in c and 'Cocoa::decode' in h
    return h+'    }\n'+c
   if n==3:
    assert 'spruce_tree' in c and 'jungle_sapling' in h
    # Current authoritative Acacia shared-Level route is EARLIER; keep
    # current existing fallback and add Jungle shared-Level separately below.
    return c
   if n==4:
    assert not c and 'cocoa::neighbor' in h and 'dry_vegetation::neighbor' in h
    return h.split('            if crate::dry_vegetation::is(id)')[0]
   if n==5:
    assert 'place_fence_stair' in c and 'cocoa::place' in h
    return c+'        }\n'+h
   raise RuntimeError(n)
  s=pattern.sub(resolve,s);assert n==5
  # Actual Level random source, same exact new sapling path as canonical Acacia.
  anchor='        // Original acacia BoneMealItem uses the shared Level LegacyRandomSource.'
  s=replace_once(s,anchor,'''        // Original Jungle BoneMealItem also uses the shared Level LegacyRandomSource.
        if crate::jungle_tree::is_sapling(self.get(p.0,p.1,p.2)){
            let Ok(spec)=crate::jungle_sapling::installed() else {return false;};
            let mut rng=crate::farm::FarmRandom{selector:0,random:self.weather_rng.state};
            let (accepted,plan)=spec.bonemeal(p,&mut rng,&|q:Pos|self.get(q.0,q.1,q.2),self.min_y(),self.max_y());
            self.weather_rng.state=rng.random;
            if let Some(cells)=plan{let _=self.apply_oak_feature(cells,None);}
            return accepted;
        }
'''+anchor)
  # Confirm exact current source wash route retained, add only source deterministic drops.
  anchor='            "acacia_sapling"'
  assert s.count(anchor)==1
  s=s.replace(anchor,'            "jungle_sapling"=>one=ItemStack::new(crate::jungle_tree::SAPLING_ITEM,1),\n            "cocoa"=>one=ItemStack::new(crate::cocoa::BEANS,crate::cocoa::Cocoa::decode(b).expect("Original cocoa wash state").beans()),\n'+anchor,1)
  # New crops use source keyed drop position path; old controls unchanged.
 assert '<<<<<<<' not in s and '>>>>>>>' not in s,name
 put(p,s);records.append(dict(file=name,canonical=sha(r/'src'/name),initialMergeSha=old,resolved=sha(p),conflicts=n))
# Preserve canonical main bytes then append only new direct modules (old staged deleted Savanna QA).
p=dst/'main.rs';c=(r/'src/main.rs').read_bytes();p.write_bytes(c+b'\nmod jungle_tree;\nmod cocoa;\nmod jungle_sapling;\n')
records.append(dict(file='main.rs',canonical=sha(r/'src/main.rs'),resolved=sha(p),semantic='append three modules only; preserve all current QA including Acacia natural'))
# Source-only profile files reset to exact canonical; new metadata bindings will be applied once original actual union1109 available.
for name in ['decorators.rs','freeze_gen.rs','ice_block.rs','ice_decor.rs','ice_placement.rs','lichen.rs','lightblocks.rs','weather.rs']:
 p=dst/name;shutil.copyfile(r/'src'/name,p);assert sha(p)==sha(r/'src'/name)
# Separate Jungle source tint oracle (don't alter established oak or Acacia source counts).
p=dst/'leaf_visual.rs';s=read(r/'src/leaf_visual.rs');m=re.search(r'        if let Ok\(path\)=std::env::var\("XYO_ACACIA_LEAF_COLOR_REFERENCE"\)\{.*?\n        \}',s,re.S);assert m
clone=m.group().replace('XYO_ACACIA_LEAF_COLOR_REFERENCE','XYO_JUNGLE_LEAF_COLOR_REFERENCE').replace('acacia','jungle').replace('Acacia','Jungle')
s=replace_once(s,m.group(),m.group()+'\n'+clone);s=replace_once(s,'"minecraft:oak_leaves"|"minecraft:acacia_leaves"|"minecraft:vine"','"minecraft:oak_leaves"|"minecraft:acacia_leaves"|"minecraft:jungle_leaves"|"minecraft:vine"')
put(p,s);records.append(dict(file='leaf_visual.rs',canonical=sha(r/'src/leaf_visual.rs'),resolved=sha(p),semantic='separate source Jungle tint; existing oak/Acacia unchanged'))
# Preserve prior sampler groups, add distinct source Jungle and Cocoa groups.
p=dst/'source_sampler_qa.rs';s=read(r/'src/source_sampler_qa.rs')
old='[("leaf",["oak_leaves","birch_leaves","spruce_leaves"]),("leaf-expanded",["azalea_leaves","flowering_azalea_leaves","acacia_leaves"]),("decorator",["vine","red_mushroom","brown_mushroom"])]'
new='[("leaf",&["oak_leaves","birch_leaves","spruce_leaves"][..]),("leaf-expanded",&["azalea_leaves","flowering_azalea_leaves","acacia_leaves"][..]),("leaf-jungle",&["jungle_leaves"][..]),("decorator",&["vine","red_mushroom","brown_mushroom"][..]),("cocoa",&["cocoa_stage0","cocoa_stage1","cocoa_stage2"][..])]'
s=replace_once(s,old,new);s=replace_once(s,'else if species=="vine"','else if species=="vine"||group=="cocoa"')
# &str iteration from slice yields &&str; bind by value for prior methods.
s=replace_once(s,'for species in names{','for &species in names{')
put(p,s);records.append(dict(file='source_sampler_qa.rs',canonical=sha(r/'src/source_sampler_qa.rs'),resolved=sha(p),semantic='add new leaf-jungle and cocoa source groups; preserve prior markers'))
# Existing staged three new source files are exact held bytes.
for name in ['jungle_tree.rs','jungle_sapling.rs','cocoa.rs']:
 assert sha(dst/name)==sha(r/'qa/milestone-299dev-jungle-selector-native-reference/native-run/src'/name)
for p in dst.glob('*.rs'):
 assert '<<<<<<< CURRENT20.1' not in read(p),p
(q/'jungle-semantic-merge-resolution.json').write_text(json.dumps(records,indent=2)+'\n')
print(json.dumps(records,indent=2))
