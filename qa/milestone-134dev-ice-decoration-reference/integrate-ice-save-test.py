from pathlib import Path
p=Path('src/world.rs');s=p.read_text()
a=s.index('#[test]\nfn source_v13_save_border_preserved_v14_when_supplied()')
start=s.index('{',a);balance=1;i=start+1
while balance:
 if s[i]=='{':balance+=1
 elif s[i]=='}':balance-=1
 i+=1
t=s[a:i].replace('source_v13_save_border_preserved_v14_when_supplied','source_v14_save_border_preserved_v15_when_supplied').replace('XYO_SPRINGS_REFERENCE','XYO_ICE_DECOR_REFERENCE').replace('enable_v13()','enable_v14()').replace('let k = (64, 176);','let k = (-32, -120);').replace('let neighbor = (65, 176);','let neighbor = (-31, -120);').replace('xyocraft-v13-border','xyocraft-v14-border').replace('let mut fresh = World::new_source(open(2641).unwrap().enable_v14().unwrap());','let mut fresh = World::new_source(open(2641).unwrap().enable_latest().unwrap());').replace('New v14','New v15').replace('generator overworld_source_all_underground_v13','generator overworld_source_springs_v14').replace('source_v13_old_save_neighbor_cells','source_v14_old_save_neighbor_cells').replace('new_v14_cells_changed','new_v15_cells_changed')
t=t.replace('assert_eq!(old.get(1055, 89, 2831), STONE);','assert_eq!(old.get(-495,-7,-1905),AIR);').replace('assert_eq!(fresh.get(1055, 89, 2831), WATER_START);','assert_eq!(fresh.get(-495,-7,-1905),crystal_id(4,false));')
assert '1055, 89, 2831' not in t
p.write_text(s+'\n'+t+'\n')

