from pathlib import Path
import sys
p=Path(sys.argv[1]); f=p/'world.rs';t=f.read_text(encoding='utf-8')
def rep(a,b):
 global t
 assert t.count(a)==1,(a[:100],t.count(a));t=t.replace(a,b)
rep('    pub(crate) lava_queue: crate::fluid::WaterQueue,','''    pub(crate) lava_queue: crate::fluid::WaterQueue,
    mixed_fluid:crate::fluid_scheduler::MixedFluidTicks,
    mixed_fluid_sequence:i64,
    mixed_fluid_revisions:(u64,u64),''')
rep('            lava_queue: crate::fluid::WaterQueue::new(),','''            lava_queue: crate::fluid::WaterQueue::new(),
            mixed_fluid:Default::default(),mixed_fluid_sequence:0,mixed_fluid_revisions:(0,0),''')
rep('''                    let due = self.water_tick + d as u64;
                    if b == WATER_START {
                        self.water_queue.schedule(p, due);
                    } else if b == LAVA_START {
                        self.lava_queue.schedule(p, due);
                    }''','''                    if b == WATER_START {self.schedule_fluid_delay(p,crate::fluid::FluidKind::Water,d as u64);}
                    else if b == LAVA_START {self.schedule_fluid_delay(p,crate::fluid::FluidKind::Lava,d as u64);}''')
rep('''    fn schedule_fluid_delay(&mut self,p:Pos,k:crate::fluid::FluidKind,delay:u64){
        let due=self.water_tick+delay;
        if k == crate::fluid::FluidKind::Water {
            self.water_queue.schedule(p, due);
        } else {
            self.lava_queue.schedule(p, due);
        }
    }''','''    fn fluid_revisions(&self)->(u64,u64){(self.water_queue.revision,self.lava_queue.revision)}
    // Old saves and explicit diagnostic mirror resets have no mixed chronology.
    // Preserve known local sequence, water then lava, never invent a historical cross-kind order.
    fn legacy_fluid_core(&self)->Result<(crate::fluid_scheduler::MixedFluidTicks,i64),String>{
        use crate::{fluid::FluidKind,fluid_scheduler::{MixedFluidTicks,Tick,Priority,chunk_key}};
        let mut core=MixedFluidTicks::default();let mut next=0i64;
        for(kind,q)in [(FluidKind::Water,&self.water_queue),(FluidKind::Lava,&self.lava_queue)]{
            let mut rows=q.pending.iter().map(|(&(d,s),&p)|(s,d,p)).collect::<Vec<_>>();rows.sort_by_key(|x|x.0);
            for(_,d,p)in rows{let due=i64::try_from(d).map_err(|_|"Fluid due outside source signed range")?;core.ensure_container(chunk_key(p));assert!(core.schedule(Tick{kind,pos:p,due,priority:Priority::Normal,order:next}));next+=1;}
        }Ok((core,next))
    }
    fn sync_mixed_fluid(&mut self){if self.mixed_fluid_revisions!=self.fluid_revisions(){let(core,next)=self.legacy_fluid_core().expect("Validated fluid due range");self.mixed_fluid=core;self.mixed_fluid_sequence=next;self.mixed_fluid_revisions=self.fluid_revisions();}}
    pub(crate) fn schedule_fluid_at(&mut self,p:Pos,k:crate::fluid::FluidKind,due:u64,priority:crate::fluid_scheduler::Priority){
        use crate::fluid_scheduler::{Tick,chunk_key};self.sync_mixed_fluid();let order=self.mixed_fluid_sequence;self.mixed_fluid_sequence=order.checked_add(1).expect("Fluid sequence overflow");self.mixed_fluid.ensure_container(chunk_key(p));
        let accepted=self.mixed_fluid.schedule(Tick{kind:k,pos:p,due:i64::try_from(due).expect("Fluid due outside source signed range"),priority,order});
        let q=if k==crate::fluid::FluidKind::Water{&mut self.water_queue}else{&mut self.lava_queue};assert_eq!(accepted,!q.positions.contains(&p));if accepted{q.schedule(p,due);}self.mixed_fluid_revisions=self.fluid_revisions();
    }
    fn schedule_fluid_delay(&mut self,p:Pos,k:crate::fluid::FluidKind,delay:u64){
        self.schedule_fluid_at(p,k,self.water_tick+delay,crate::fluid_scheduler::Priority::Normal);
    }
    fn collect_mixed_fluid(&mut self,budget:usize,active:impl Fn(crate::fluid_scheduler::ChunkKey)->bool)->Vec<crate::fluid_scheduler::Tick>{
        self.sync_mixed_fluid();let due=self.mixed_fluid.collect(i64::try_from(self.water_tick).expect("Fluid clock outside source signed range"),budget,active);for t in &due{let q=if t.kind==crate::fluid::FluidKind::Water{&mut self.water_queue}else{&mut self.lava_queue};assert_eq!(q.remove_pos(t.pos).map(|v|v.0),Some(t.due as u64));}self.mixed_fluid_revisions=self.fluid_revisions();due
    }''')
# active closure must avoid borrowing self across mutable collect. Collect with split field borrowing, no key copy each game tick.
rep('''        use crate::fluid::FluidKind;
        if !self.water_running {''','''        if !self.water_running {''')
a=t.index('        let chunks = &self.chunks;',t.index('pub fn advance_water_tick'));b=t.index('\n        due\n',a)
t=t[:a]+'''        self.sync_mixed_fluid();
        let chunks=&self.chunks;let selected=self.mixed_fluid.collect(i64::try_from(self.water_tick).expect("Fluid clock outside source signed range"),crate::fluid_scheduler::SOURCE_SERVER_FLUID_BUDGET,|key|chunks.contains_key(&(key as u32 as i32,(key>>32)as u32 as i32)));
        // Remove the entire selected batch before any callbacks, including stale identities.
        for event in &selected{let q=if event.kind==crate::fluid::FluidKind::Water{&mut self.water_queue}else{&mut self.lava_queue};assert_eq!(q.remove_pos(event.pos).map(|v|v.0),Some(event.due as u64));}self.mixed_fluid_revisions=self.fluid_revisions();
        let mut due=Vec::with_capacity(selected.len());for event in selected{due.push(event.pos);self.process_fluid_event(event.kind,event.pos);}'''+t[b:]
# save format explicit mixed nonempty version; existing active-empty marker unchanged.
rep('''        let y=p.physical_position()[1];let with_void_state=explicit_empty_initial_fluid||''','''        let with_mixed_fluid=self.water_running&&self.pending_water_ticks()>0;
        let y=p.physical_position()[1];let with_void_state=with_mixed_fluid||explicit_empty_initial_fluid||''')
rep('''            if explicit_empty_initial_fluid{if self.flat.is_some(){93}else{92}} else if with_void_state''','''            if with_mixed_fluid{if self.flat.is_some(){95}else{94}} else if explicit_empty_initial_fluid{if self.flat.is_some(){93}else{92}} else if with_void_state''')
rep('''                s.push_str(&format!("lava_pending {due} {order} {x} {y} {z}\\n"));
            }
        }''','''                s.push_str(&format!("lava_pending {due} {order} {x} {y} {z}\\n"));
            }
            if with_mixed_fluid {
                // Source saves per-chunk signed sub-tick order. Reference existing mirror rows by kind and local sequence.
                let legacy;let core=if self.mixed_fluid_revisions==self.fluid_revisions(){&self.mixed_fluid}else{legacy=self.legacy_fluid_core().map_err(|e|io::Error::new(io::ErrorKind::InvalidData,e))?.0;&legacy};
                let count=core.count();if count!=self.pending_water_ticks(){return Err(io::Error::new(io::ErrorKind::InvalidData,"Mixed fluid mirror count mismatch"));}
                s.push_str(&format!("mixed_fluid {count}\\n"));for key in core.keys(){let mut rows=core.drain_order(key).unwrap();rows.sort_by_key(|t|t.order);for t in rows{let (kind,q)=if t.kind==crate::fluid::FluidKind::Water{("water",&self.water_queue)}else{("lava",&self.lava_queue)};let (due,local)=q.pending_key(t.pos).ok_or_else(||io::Error::new(io::ErrorKind::InvalidData,"Mixed fluid mirror missing"))?;if due!=t.due as u64||i32::try_from(t.due-i64::try_from(self.water_tick).map_err(|_|io::Error::new(io::ErrorKind::InvalidData,"Mixed fluid clock range"))?).is_err(){return Err(io::Error::new(io::ErrorKind::InvalidData,"Mixed fluid source delay outside range"));}s.push_str(&format!("mixed_fluid_pending {kind} {local} {}\\n",t.priority.source_name()));}}
            }
        }''')
rep('''        let with_void_state=explicit_empty_initial_fluid||matches!(raw_header''','''        let with_mixed_fluid=matches!(raw_header,Some("XYO_VOXEL_WORLD 94")|Some("XYO_VOXEL_WORLD 95"));
        let with_void_state=with_mixed_fluid||explicit_empty_initial_fluid||matches!(raw_header''')
rep('''| Some("XYO_VOXEL_WORLD 92") => Some("XYO_VOXEL_WORLD 40"),''','''| Some("XYO_VOXEL_WORLD 92") | Some("XYO_VOXEL_WORLD 94") => Some("XYO_VOXEL_WORLD 40"),''')
rep('''| Some("XYO_VOXEL_WORLD 93") => Some("XYO_VOXEL_WORLD 41"),''','''| Some("XYO_VOXEL_WORLD 93") | Some("XYO_VOXEL_WORLD 95") => Some("XYO_VOXEL_WORLD 41"),''')
a=t.index('        if with_drops {',t.index('if p.len() != 4 || p[0] != "lava_clock"'))
t=t[:a]+'''        if w.water_tick>i64::MAX as u64||w.water_queue.pending.keys().chain(w.lava_queue.pending.keys()).any(|(due,_)|*due>i64::MAX as u64){return Err(invalid());}
        if with_mixed_fluid {
            use crate::{fluid::FluidKind,fluid_scheduler::{MixedFluidTicks,ChunkTicks,Saved,Priority,chunk_key}};
            let row=it.next().ok_or_else(invalid)?.split_whitespace().collect::<Vec<_>>();if row.len()!=2||row[0]!="mixed_fluid"{return Err(invalid())}let count=row[1].parse::<usize>().map_err(|_|invalid())?;if count==0||count!=w.pending_water_ticks(){return Err(invalid())}
            let mut refs=BTreeMap::new();for(kind,q)in [(0,&w.water_queue),(1,&w.lava_queue)]{for(&(due,local),&p)in &q.pending{refs.insert((kind,local),(due,p));}}
            let mut by_chunk=BTreeMap::<u64,Vec<Saved>>::new();let now=w.water_tick as i64;let mut previous_key=None;
            for _ in 0..count{let row=it.next().ok_or_else(invalid)?.split_whitespace().collect::<Vec<_>>();if row.len()!=4||row[0]!="mixed_fluid_pending"{return Err(invalid())}let(k,kind)=match row[1]{"water"=>(0,FluidKind::Water),"lava"=>(1,FluidKind::Lava),_=>return Err(invalid())};let local=row[2].parse::<u64>().map_err(|_|invalid())?;let priority=Priority::parse(row[3]).ok_or_else(invalid)?;let (due,pos)=refs.remove(&(k,local)).ok_or_else(invalid)?;let key=chunk_key(pos);if previous_key.is_some_and(|prev|prev>key){return Err(invalid())}previous_key=Some(key);let delay=i32::try_from(due as i64-now).map_err(|_|invalid())?;by_chunk.entry(key).or_default().push(Saved{kind,pos,delay,priority});}
            if !refs.is_empty(){return Err(invalid())}let mut core=MixedFluidTicks::default();for(key,rows)in by_chunk{let c=ChunkTicks::unpack(&rows,now).map_err(|_|invalid())?;assert!(core.add_container(key,c));}w.mixed_fluid=core;w.mixed_fluid_sequence=0;w.mixed_fluid_revisions=w.fluid_revisions();
        }else{let(core,next)=w.legacy_fluid_core().map_err(|_|invalid())?;w.mixed_fluid=core;w.mixed_fluid_sequence=next;w.mixed_fluid_revisions=w.fluid_revisions();}
'''+t[a:]
f.write_text(t,encoding='utf-8',newline='\n')