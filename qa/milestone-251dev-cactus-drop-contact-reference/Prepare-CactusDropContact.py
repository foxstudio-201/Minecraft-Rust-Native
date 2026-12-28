import pathlib,sys
s=pathlib.Path(sys.argv[1]);p=s/'main.rs';t=p.read_text();p.write_text(t+'\nmod entity_inside;\n')
p=s/'entity_inside.rs';t=p.read_text();p.write_text(t+'''
// Entity.checkInsideBlocks uses original requested-axis order for each collision
// segment, a shared visited set and 16 source steps before final-position fallback.
pub fn trace_motion(from:[f64;3], to:[f64;3], requested:Option<[f64;3]>,width:f64,height:f64)->Vec<Pos>{
 let mut segments=Vec::new();
 if let Some(req)=requested.filter(|_|from!=to){
  let order=if req[0].abs()<req[2].abs(){[1,2,0]}else{[1,0,2]};
  let mut at=from;
  for axis in order {if at[axis]!=to[axis]{let old=at;at[axis]=to[axis];segments.push((old,at));}}
 }else{segments.push((from,to));}
 let mut seen=BTreeSet::new();let mut out=Vec::new();let mut remaining=16u32;
 for (a,b) in segments {if remaining==0{break}let mut last=0;for(pos,step) in trace(a,b,width,height){if step>=remaining{break}last=step;if seen.insert(pos){out.push(pos);}}
  remaining=remaining.saturating_sub(last+1);
 }
 if remaining==0 {for (pos,_) in trace(to,to,width,height){if seen.insert(pos){out.push(pos);}}}
 out
}
''')
p=s/'drops.rs';t=p.read_text();t=t.replace('fn motion_tick(&mut self, shapes: &[Bounds], friction: f32, fluid: Option<f64>) {','fn motion_tick(&mut self, shapes: &[Bounds], friction: f32, fluid: Option<f64>) -> Option<[f64;3]> {',1)
t=t.replace('        let age = self.age + 1;','        let mut movement=None;\n        let age = self.age + 1;',1).replace('            let requested = self.velocity;','            let requested = self.velocity;\n            movement=Some(requested);',1).replace('        self.age = age;\n    }','        self.age = age;\n        movement\n    }',1)
t=t.replace('    pub fn fluid_tick(&mut self, w: &World) -> crate::travel::Immersion {','    pub fn fluid_tick(&mut self, w: &World) -> crate::travel::Immersion {self.fluid_tick_trace(w).0}\n    fn fluid_tick_trace(&mut self,w:&World)->(crate::travel::Immersion,Option<[f64;3]>) {',1)
t=t.replace('        self.motion_tick(&shapes, friction, fluid);','        let movement=self.motion_tick(&shapes, friction, fluid);',1).replace('        info\n    }','        (info,movement)\n    }',1)
t=t.replace('        let post = self.body.fluid_tick(w);','''        let before=self.body.pos;
        let (post,motion)=self.body.fluid_tick_trace(w);
        // The source item entity-inside shape for cactus is a FULL block,
        // distinct from the inset rigid collision geometry. Damage is once
        // per distinct source cell per tick and stops after item removal.
        for pos in crate::entity_inside::trace_motion(before,self.body.pos,motion,0.25,0.25){
            if self.health<=0{break;}
            if crate::cactus::is_cactus(w.get(pos.0,pos.1,pos.2)){self.health-=1;}
        }
''',1)
t+='''

#[test]
fn source_cactus_drop_contact_when_supplied(){
 let Ok(dir)=std::env::var("XYO_CACTUS_CONTACT_REFERENCE") else{return;};
 let text=std::fs::read_to_string(std::path::Path::new(&dir).join("source-cactus-contact-v5.tsv")).unwrap();
 let mut scene=None; let mut checked=0;let mut ended=0;let mut reopened=0;
 for l in text.lines(){let v=l.split('\\t').collect::<Vec<_>>();if v[0]!="B"{continue}
  let f=|i:usize|v[i].parse::<f64>().unwrap();
  let tick=v[3].parse::<u32>().unwrap();if tick==0{
   let b=crate::source_catalog::BLOCK_BASE+v[1].parse::<u32>().unwrap();
   let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;65]});w.load_chunk((0,0));
   for x in 7..=9{for z in 7..=9{w.set((x,110,z),STONE);}}
   w.set((8,111,8),b);
   let mut d=spawn_block((8,111,8),ItemStack::new(DIRT,1),0,2641);
   d.body.pos=[f(4),f(5),f(6)];d.body.velocity=[0.;3];d.body.delay=0;scene=Some((w,d));
  }
  let(w,d)=scene.as_mut().unwrap();
  for i in 0..3{assert!((d.body.pos[i]-f(4+i)).abs()<1e-8,"{l} pos {:?}",d.body.pos);}
  assert_eq!(d.health,v[7].parse::<i8>().unwrap(),"{l}");
  assert_eq!(d.health<=0,v[8]=="true","{l}");
  if tick==2 && d.health>0 {
   let pos=d.body.pos;let hp=d.health;let encode=d.encode();
   let vals=encode.split_whitespace().collect::<Vec<_>>();
   *d=DropEntity::decode(&vals).unwrap();
   assert_eq!((d.body.pos,d.health),(pos,hp));reopened+=1;
  }
  if d.health>0{d.life_tick(w,false)} else {ended+=1;}
  checked+=1;
 }
 assert_eq!(checked,56);assert_eq!(reopened,8);assert!(ended>0);
 println!("source_cactus_item_entity_contact rows={checked} serialized_mid_contact={reopened} removed_rows={ended} original_border_overlap_exact=true");
}
'''
p.write_text(t)
