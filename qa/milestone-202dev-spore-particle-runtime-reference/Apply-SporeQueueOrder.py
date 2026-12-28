from pathlib import Path
import sys
p=Path(sys.argv[1]); f=p/'src/spore_particle.rs'; s=f.read_text(encoding='utf-8'); a=s.index(' pub fn tick(&mut self,w:&World,center:Pos,counts:'); b=s.index('\n}\n#[test]fn source_spore_particle_runtime',a)
s=s[:a]+''' pub fn tick(&mut self,w:&World,center:Pos,camera:[f64;3],counts:[u32;2])->Result<(),String>{
  // Minecraft.tick calls ClientLevel.animateTick BEFORE ParticleEngine.tick.
  // Providers create particles before the per-type limiter; group acceptance happens AFTER
  // the existing particles tick and all providers have consumed their random sequence.
  self.ticks+=1;let mut pending=Vec::new();let mut air=self.particles.iter().filter(|p|!p.motion.falling).count();
  for _ in 0..667{for range in [16,32]{
   let mut off=||self.sample.next_int(range)as i32-self.sample.next_int(range)as i32;
   let p=(center.0+off(),center.1+off(),center.2+off());
   if !w.chunks.contains_key(&World::key(p.0,p.2))||w.get(p.0,p.1,p.2)!=crate::spore_blossom::BLOCK{continue}
   self.sampled_blossoms+=1;for spawn in emit(p,&mut self.animation,&|q|{if !w.chunks.contains_key(&World::key(q.0,q.2)){Ok(false)}else{crate::spore_blossom::full_collision(w.get(q.0,q.1,q.2))}})?{
    // Both spore particle types have overrideLimiter=false. Default ALL still respects
    // ClientLevel.doAddParticle's squared camera-distance cutoff (1024 inclusive).
    if !visible_distance(spawn.position,camera){self.rejected+=1;continue}
    let kind=usize::from(!spawn.falling);
    if counts[kind]==0{return Err("Empty spore particle source sprites".into())}
    let mut random=FarmRandom::new(self.particle_seed.next_long());let(motion,sprite)=Motion::spawn(spawn,&mut random,&mut self.provider,counts[kind]);
    if kind==1&&air>=AIR_PARTICLE_LIMIT{self.rejected+=1;continue}
    pending.push(RenderParticle{motion,sprite});if kind==1{air+=1;}
   }
  }}
  for p in &mut self.particles{p.motion.tick(|min,max,dy|clip_down(w,min,max,dy));}
  self.particles.retain(|p|!p.motion.removed);
  for particle in pending{if !group_accept(self.particles.len(),&mut self.provider){self.rejected+=1;continue}let kind=usize::from(!particle.motion.falling);self.particles.push(particle);self.emitted[kind]+=1;}
  Ok(())
 }
''' +s[b:]; s=s.replace('rt.tick(&w,(8,110,8),[1,1])','rt.tick(&w,(8,110,8),[8.5,111.62,8.5],[1,1])'); s+='''
fn visible_distance(position:[f64;3],camera:[f64;3])->bool {let x=position[0]-camera[0];let y=position[1]-camera[1];let z=position[2]-camera[2];x*x+y*y+z*z<=1024.}
fn group_accept(n:usize,r:&mut impl OreRandom)->bool{if n>=16384{return false}if n<12288{return true}let f=(16384-n)as f32/4096.;r.next_float()<f*f}
#[test]fn source_spore_particle_limiter_boundaries(){let mut r=FarmRandom::new(2641);let mut control=r;assert!(group_accept(12287,&mut r));assert!(!group_accept(16384,&mut r));assert_eq!(r.next_long(),control.next_long());let mut r=FarmRandom::new(2641);let mut control=r;assert!(group_accept(12288,&mut r));control.next_float();assert_eq!(r.next_long(),control.next_long());for n in 12288..16384{let mut a=FarmRandom::new(n as u64);let mut b=a;let f=(16384-n)as f32/4096.;assert_eq!(group_accept(n,&mut a),b.next_float()<f*f);assert_eq!(a.next_long(),b.next_long());}assert!(visible_distance([32.,0.,0.],[0.;3]));assert!(!visible_distance([32.0000001,0.,0.],[0.;3]));println!("source_spore_limiter_boundaries=4099 camera_cutoff_inclusive=true provider_before_limit=true group_after_tick=true");}
'''; f.write_text(s,encoding='utf-8'); f=p/'src/render.rs'; s=f.read_text(encoding='utf-8'); key='tick(w,center,v.sprites.each_ref().map(|r|r.len()as u32))';
if key in s:s=s.replace(key,'tick(w,center,p.eye().map(f64::from),v.sprites.each_ref().map(|r|r.len()as u32))');f.write_text(s,encoding='utf-8')
