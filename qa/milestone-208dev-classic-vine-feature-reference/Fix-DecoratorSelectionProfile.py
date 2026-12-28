from pathlib import Path
import sys
for arg in sys.argv[1:]:
 p=Path(arg)/'src/decorators.rs';s=p.read_text(encoding='utf8')
 a='let id=state_id(&n,&p).or_else(||crate::forest_flower::state_id(&n,&p)).ok_or("Unknown decorator shape state")?;';b='let id=state_id(&n,&p).or_else(||crate::forest_flower::state_id(&n,&p)).or_else(||crate::palette::gameplay(&crate::lightblocks::parse_state(v[1]).ok()?)).ok_or_else(||format!("Unknown original shape state {}",v[1]))?;';assert s.count(a)==1,(arg,'state decode');s=s.replace(a,b)
 a='if count>8||v[3]!="0"||v.len()!=4+count{return Err("Invalid decorator shape/collision count".into())}';b='let collision_count=v[3].parse::<usize>().map_err(|_|"Invalid original collision count")?;if count>8||collision_count>8||v.len()!=4+count{return Err("Invalid original selection/collision count".into())}';assert s.count(a)==1;s=s.replace(a,b)
 a='boxes.insert(id,out);';assert s.count(a)==1;s=s.replace(a,'if boxes.insert(id,out).is_some(){return Err(format!("Duplicate original selection shape {}",v[1]));}')
 a='pub fn source_sturdy_face(b:NativeId,f:usize)->Option<bool>{let s=crate::palette::game_state(b);profile_key(&registry::key(&s.name,&s.properties)).map(|v|v.face[f])}';b=a+'\npub fn source_sturdy_face_checked(b:NativeId,f:usize)->Result<bool,String>{let s=crate::palette::game_state(b);let key=registry::key(&s.name,&s.properties);let d=DATA.get_or_init(load).as_ref().map_err(Clone::clone)?;d.states.get(&key).and_then(|v|v.face.get(f)).copied().ok_or_else(||format!("Missing original vine support {key} face {f}"))}';assert s.count(a)==1;s=s.replace(a,b)
 s=s.replace('source_sturdy_face(b,face).ok_or_else(||format!("Missing original vine attachment state {b}"))?','source_sturdy_face_checked(b,face)?');p.write_text(s,encoding='utf8');print(arg)
