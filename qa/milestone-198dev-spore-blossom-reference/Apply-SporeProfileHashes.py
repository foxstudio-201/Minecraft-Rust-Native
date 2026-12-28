from pathlib import Path
import sys,hashlib,re
qa=Path(sys.argv[1]);old=qa/'milestone-193dev-cave-vines-reference';new=qa/'milestone-198dev-spore-blossom-reference'
files=['source-ice-decor-shapes.tsv','source-placement-support.tsv','source-lichen-tools.tsv','source-ice-block-profile.tsv','source-decorator-support.tsv','profiles/states.tsv','profiles/ao-states.tsv','profiles/source-weather-height-states.tsv'];pairs=[(hashlib.sha256((old/x).read_bytes()).hexdigest(),hashlib.sha256((new/x).read_bytes()).hexdigest()) for x in files]
for arg in sys.argv[2:]:
 root=Path(arg)/'src'; count=0
 for n in ['freeze_gen.rs','ice_decor.rs','ice_placement.rs','precipitation_tick.rs','lichen.rs','ice_block.rs','decorators.rs','lightblocks.rs','weather.rs']:
  p=root/n;s=p.read_text(encoding='utf8');before=s
  for a,b in pairs:s=s.replace(a,b)
  s=re.sub(r'\b861\b','862',s)
  if 'XYO_CAVE_VINES_REFERENCE' in s and n in ['freeze_gen.rs','ice_decor.rs','ice_placement.rs','lichen.rs','decorators.rs']:
   s=s.replace('std::env::var("XYO_CAVE_VINES_REFERENCE")','std::env::var("XYO_SPORE_BLOSSOM_REFERENCE").or_else(|_|std::env::var("XYO_CAVE_VINES_REFERENCE"))')
  if n=='ice_block.rs':
   s=s.replace('std::env::var("XYO_PALE_MOSS_CARPET_REFERENCE")','std::env::var("XYO_SPORE_BLOSSOM_REFERENCE").or_else(|_|std::env::var("XYO_CAVE_VINES_REFERENCE")).or_else(|_|std::env::var("XYO_PALE_MOSS_CARPET_REFERENCE"))')
   s=s.replace('map.len()!=815','map.len()!=870').replace('m.len(),648','m.len(),870').replace('source_ice_profiles=648','source_ice_profiles=870')
  if s!=before:p.write_text(s,encoding='utf8');count+=1
  assert all(a not in s for a,b in pairs),(arg,n)
 print(arg,count,'source profile modules updated')
