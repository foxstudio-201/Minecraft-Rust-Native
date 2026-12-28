from pathlib import Path
import sys
p=Path(sys.argv[1]);f=p/'world.rs';t=f.read_text(encoding='utf8');a='''        self.water_tick += 1;
        self.sync_mixed_fluid();
        let chunks=&self.chunks;let selected=self.mixed_fluid.collect(i64::try_from(self.water_tick).expect("Fluid clock outside source signed range"),crate::fluid_scheduler::SOURCE_SERVER_FLUID_BUDGET,|key|chunks.contains_key(&(key as u32 as i32,(key>>32)as u32 as i32)));
        // Remove the entire selected batch before any callbacks, including stale identities.
        self.drain_fluid_mirrors(&selected);
        let mut due=Vec::with_capacity(selected.len());for event in selected{due.push(event.pos);self.process_fluid_event(event.kind,event.pos);}
        due
    }''';b='''        self.water_tick += 1;
        self.dispatch_mixed_fluid_current(None,|_,_|{})
    }
    // The game and source diagnostics share the same current-time scheduler dispatch. The
    // optional inactive registered key and observer are only supplied by the explicit QA path.
    pub(crate) fn dispatch_mixed_fluid_current(&mut self,inactive:Option<Key>,mut observe:impl FnMut(&World,crate::fluid_scheduler::Tick))->Vec<Pos>{
        self.sync_mixed_fluid();let chunks=&self.chunks;let selected=self.mixed_fluid.collect(i64::try_from(self.water_tick).expect("Fluid clock outside source signed range"),crate::fluid_scheduler::SOURCE_SERVER_FLUID_BUDGET,|key|{let k=(key as u32 as i32,(key>>32)as u32 as i32);chunks.contains_key(&k)&&inactive!=Some(k)});
        self.drain_fluid_mirrors(&selected);let mut due=Vec::with_capacity(selected.len());for event in selected{observe(self,event);due.push(event.pos);self.process_fluid_event(event.kind,event.pos);}due
    }
    pub(crate) fn registered_fluid_count(&self)->usize{self.mixed_fluid.count()}
    pub(crate) fn fluid_scheduler_chunk(&self,key:Key)->Vec<crate::fluid_scheduler::Tick>{self.mixed_fluid.drain_order(crate::fluid_scheduler::pack_chunk(key.0,key.1)).unwrap_or_default()}
    pub(crate) fn fluid_parked_chunk(&self,key:Key)->Option<&[crate::fluid_scheduler::Saved]>{self.parked_fluid.get(&crate::fluid_scheduler::pack_chunk(key.0,key.1)).map(Vec::as_slice)}''';assert t.count(a)==1;t=t.replace(a,b);a='std::env::var_os("XYO_MIXED_FLUID_ONLY_QA").is_some()';assert t.count(a)==2;t=t.replace(a,'(std::env::var_os("XYO_MIXED_FLUID_ONLY_QA").is_some()||std::env::var_os("XYO_FLUID_UNLOAD_ONLY_QA").is_some())');f.write_text(t,encoding='utf8',newline='\n')