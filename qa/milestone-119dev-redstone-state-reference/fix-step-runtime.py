from pathlib import Path
p=Path("src/world.rs");s=p.read_text(encoding="utf-8")
a='    pub fn travel_tick_controls(\n'
assert s.count(a)==1
s=s.replace(a,'''    /// Actual authored movement path including grounded block step effects.
    pub fn gameplay_travel_tick(&mut self,p:&mut Player,forward:f32,side:f32,jump:bool,sprint:bool,shift:bool,authoritative:bool)->bool{
        self.travel_tick_controls(p,forward,side,jump,sprint,shift,authoritative);
        self.redstone_step(p)
    }
'''+a,1)
s=s.replace('assert!(!w.redstone_step(&p));','assert!(!w.gameplay_travel_tick(&mut p,0.,0.,false,false,true,true));').replace('assert!(w.redstone_step(&p));','assert!(w.gameplay_travel_tick(&mut p,0.,0.,false,false,false,true));')
p.write_text(s,encoding="utf-8")
p=Path("src/main.rs");s=p.read_text(encoding="utf-8")
bad='''                                    let redstone_stepped = w.redstone_step(&p);
                                    if redstone_stepped && live_table.is_some() {
                                        renderer.update_proof_lighting(&w, false)?;
                                    }
'''
assert s.count(bad)==1
s=s.replace(bad,'',1)
a='''                            w.travel_tick_controls(
                                &mut p,'''
assert s.count(a)==1
s=s.replace(a,'''                            let redstone_stepped=w.gameplay_travel_tick(
                                &mut p,''',1)
a='''                            );
                            camera_eye_old = camera_eye;
                            camera_eye += (p.pose.eye() - camera_eye) * 0.5;'''
assert s.count(a)==1
s=s.replace(a,'''                            );
                            if redstone_stepped && live_table.is_some(){renderer.update_proof_lighting(&w,false)?;}
                            camera_eye_old = camera_eye;
                            camera_eye += (p.pose.eye() - camera_eye) * 0.5;''',1)
p.write_text(s,encoding="utf-8")
