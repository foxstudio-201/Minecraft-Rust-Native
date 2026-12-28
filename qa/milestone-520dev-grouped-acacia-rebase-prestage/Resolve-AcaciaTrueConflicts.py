from pathlib import Path
import hashlib,re,json
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-520dev-grouped-acacia-rebase-prestage')
h=lambda b:hashlib.sha256(b).hexdigest().upper()
rows=[]
for name in ['palette.rs','world.rs']:
 p=q/'native-run'/'src'/name;b=p.read_bytes()
 pat=rb'^<<<<<<< CURRENT19\.9\r?\n(.*?)^=======\r?\n(.*?)^>>>>>>> HELD20\.1\r?\n'
 matches=list(re.finditer(pat,b,re.M|re.S));assert len(matches)==(2 if name=='palette.rs' else 1)
 result=b
 for m in reversed(matches):
  c,s=m.group(1),m.group(2)
  if name=='world.rs':
   assert not c and b'fn source_acacia_sapling_native_runtime_when_supplied()' in s and b'fn source_savanna_v41_native_migration_when_supplied()' in s
   replacement=s
  elif b'pub fn gameplay' in c:
   old=b'if matches!(s.name.as_str(),"minecraft:spruce_log"'
   add=b'if matches!(s.name.as_str(),"minecraft:acacia_log"|"minecraft:acacia_leaves"|"minecraft:acacia_sapling"){return crate::source_catalog::installed().ok()?.source_block_id(s).filter(|&b|crate::acacia_tree::is_playable(b))}'
   assert c.count(old)==1 and s.count(add)==1 and b'wet_fence_stairs::state_id' in c
   replacement=c.replace(old,add+old)
  else:
   old=b'||crate::spruce_tree::is_playable(b)'
   add=b'||crate::acacia_tree::is_playable(b)'
   assert c.count(old)==1 and s.count(add)==1 and b'wet_fence_stairs::is_wet' in c
   replacement=c.replace(old,old+add)
  result=result[:m.start()]+replacement+result[m.end():]
 assert b'<<<<<<< CURRENT19.9' not in result
 p.write_bytes(result);rows.append(dict(file=name,before=h(b),after=h(result),resolved=len(matches),scope='current wet mappings plus staged exact acacia additions' if name=='palette.rs' else 'append only staged direct and v41 source tests after current dry test'))
(q/'true-merge-conflict-resolution.json').write_text(json.dumps(rows,indent=2)+'\n')
print(rows)