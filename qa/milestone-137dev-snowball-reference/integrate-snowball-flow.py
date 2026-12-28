from pathlib import Path
p=Path('src/snowball.rs');s=p.read_text()
a='''  self.tick(|a,b|clip_world(w,a,b),|pos|{
   let b=crate::collision::Bounds{min:[pos[0]-0.125,pos[1],pos[2]-0.125],max:[pos[0]+0.125,pos[1]+0.25,pos[2]+0.125]};
   crate::travel::immersion_bounds(w,pos,[0.;3],b,0.125,true).water_height>0.
  });'''
b='''  self.tick(|a,b|clip_world(w,a,b),|_|false);
  let pos=self.pos;let b=crate::collision::Bounds{min:[pos[0]-0.125,pos[1],pos[2]-0.125],max:[pos[0]+0.125,pos[1]+0.25,pos[2]+0.125]};
  let f=crate::travel::immersion_bounds(w,pos,self.velocity,b,0.2125f32 as f64,true);
  self.in_water=f.water_height>0.;
  for i in 0..3{self.velocity[i]+=f.impulse[i]}
'''
assert s.count(a)==1;p.write_text(s.replace(a,b))
