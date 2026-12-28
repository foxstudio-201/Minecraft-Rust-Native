from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-199dev-spore-particle-reference');p=q/'direct-run/src'
f=p/'spore_blossom.rs';s=f.read_text();key='pub fn full_collision(b:NativeId)->Result<bool,String>'
i=s.index(key)
s=s[:i]+'''pub fn full_collision_source_state(state:&crate::palette::State)->Result<bool,String>{let id=crate::source_catalog::installed()?.source_block_id(state).ok_or("Missing original collision state")?;installed()?.get((id-crate::source_catalog::BLOCK_BASE)as usize).map(|v|v.1).ok_or_else(||"Missing source collision state profile".into())}
'''+s[i:]
f.write_text(s,encoding='utf-8')
f=p/'spore_particle.rs';s=f.read_text();a=s.index(' let fixture=');b=s.index('\n let(mut found',a)
s=s[:a]+''' let fixture=|q:Pos,scene:i32|{let dx=q.0-p.0;let dy=q.1-p.1;let dz=q.2-p.2;let m=(dx+3*dy+dz).rem_euclid(5);match scene{0=>"minecraft:air",1=>if m<2{"minecraft:stone"}else{"minecraft:air"},2=>match m{0=>"minecraft:stone",1=>"minecraft:water[level=0]",2=>"minecraft:glass",3=>"minecraft:oak_slab[type=bottom,waterlogged=false]",_=>"minecraft:air"},_=>"minecraft:stone"}};
'''+s[b:]
s=s.replace('crate::spore_blossom::full_collision(fixture(q,scene))','crate::spore_blossom::full_collision_source_state(&crate::lightblocks::parse_state(fixture(q,scene)).unwrap())')
f.write_text(s,encoding='utf-8')
