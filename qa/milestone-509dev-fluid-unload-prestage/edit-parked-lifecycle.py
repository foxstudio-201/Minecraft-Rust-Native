from pathlib import Path
import sys
p=Path(sys.argv[1]);f=p/'fluid.rs';t=f.read_text(encoding='utf8');a='    pub(crate) fn pending_key(&self,p:(i32,i32,i32))->Option<(u64,u64)>{self.by_pos.get(&p).copied()}';b=a+'''\n    // Source packed relative delay is restored at actual chunk reentry. Preserve the compatibility local identity, only change due.\n    pub(crate) fn retime_pos(&mut self,p:(i32,i32,i32),due:u64)->bool{let Some(old)=self.by_pos.get(&p).copied()else{return false};if old.0==due{return true}assert_eq!(self.pending.remove(&old),Some(p));let key=(due,old.1);assert!(self.pending.insert(key,p).is_none());self.by_pos.insert(p,key);self.revision=Self::next_revision();true}''';assert t.count(a)==1;t=t.replace(a,b);f.write_text(t,encoding='utf8',newline='\n')
f=p/'world.rs';t=f.read_text(encoding='utf8')
def rep(a,b):
 global t
 assert t.count(a)==1,(a[:100],t.count(a));t=t.replace(a,b)
rep('    mixed_fluid:crate::fluid_scheduler::MixedFluidTicks,','''    mixed_fluid:crate::fluid_scheduler::MixedFluidTicks,
    // Actual original LevelChunkTicks pending SavedTick list while the chunk is unregistered.
    parked_fluid:BTreeMap<crate::fluid_scheduler::ChunkKey,Vec<crate::fluid_scheduler::Saved>>,''')
rep('mixed_fluid:Default::default(),mixed_fluid_sequence:0,','mixed_fluid:Default::default(),parked_fluid:Default::default(),mixed_fluid_sequence:0,')
rep('        self.chunks.insert(k, c);\n        self.region_revision=', '''        self.chunks.insert(k, c);
        self.reenter_fluid_container(k);
        self.region_revision=''')
rep('''        let old_count=self.chunks.len();
        self.chunks
            .retain(|&(a, b), _| (a - k.0).abs() <= radius + 1 && (b - k.1).abs() <= radius + 1);''','''        let old_count=self.chunks.len();
        // Real Native eviction, not merely an inactive registered scheduler predicate.
        let mut evicted=self.chunks.keys().copied().filter(|&(a,b)|(a-k.0).abs()>radius+1||(b-k.1).abs()>radius+1).collect::<Vec<_>>();evicted.sort();
        for key in evicted{self.park_fluid_container(key);self.chunks.remove(&key);}
''')
rep('''self.mixed_fluid=core;self.mixed_fluid_sequence=next;self.mixed_fluid_revisions=self.fluid_revisions();}}''','''self.mixed_fluid=core;self.parked_fluid.clear();self.mixed_fluid_sequence=next;self.mixed_fluid_revisions=self.fluid_revisions();}}''')
# keep existing absent-target scheduling policy until actual source control; parked+new compatibility core merges at reentry without replacing any old tick.
a='    pub(crate) fn schedule_fluid_at(&mut self,p:Pos,k:crate::fluid::FluidKind,due:u64,priority:crate::fluid_scheduler::Priority){'
b='''    fn park_fluid_container(&mut self,key:Key){
        use crate::fluid_scheduler::pack_chunk;self.sync_mixed_fluid();let key=pack_chunk(key.0,key.1);if let Some(queue)=self.mixed_fluid.remove_container(key){let now=i64::try_from(self.water_tick).expect("Fluid clock source range");let saved=queue.pack(now);if !saved.is_empty(){assert!(self.parked_fluid.insert(key,saved).is_none());}}
    }
    fn reenter_fluid_container(&mut self,key:Key){
        use crate::fluid_scheduler::{pack_chunk,ChunkTicks};self.sync_mixed_fluid();let key=pack_chunk(key.0,key.1);let Some(rows)=self.parked_fluid.remove(&key)else{return};let now=i64::try_from(self.water_tick).expect("Fluid clock source range");let mut container=ChunkTicks::unpack(&rows,now).expect("Validated original parked source list");
        for t in container.drain_order(){let due=u64::try_from(t.due).expect("Validated source due");let q=if t.kind==crate::fluid::FluidKind::Water{&mut self.water_queue}else{&mut self.lava_queue};assert!(q.retime_pos(t.pos,due));}
        // Existing Native absent-target edit compatibility is distinct from true source unregister/reentry. Preserve pending additions, never replace the parked source identities.
        if let Some(extra)=self.mixed_fluid.remove_container(key){for t in extra.drain_order(){assert!(container.schedule(t));}}
        assert!(self.mixed_fluid.add_container(key,container));self.mixed_fluid_revisions=self.fluid_revisions();
    }
    fn packed_fluid_save(&self)->io::Result<(BTreeMap<u64,Vec<crate::fluid_scheduler::Saved>>,BTreeMap<(bool,Pos),u64>)>{
        use crate::fluid_scheduler::Saved;let invalid=||io::Error::new(io::ErrorKind::InvalidData,"Mixed fluid source save mismatch/range");let now=i64::try_from(self.water_tick).map_err(|_|invalid())?;
        let legacy;let current=self.mixed_fluid_revisions==self.fluid_revisions();let core=if current{&self.mixed_fluid}else{legacy=self.legacy_fluid_core().map_err(|_|invalid())?.0;&legacy};let mut lists=if current{self.parked_fluid.clone()}else{BTreeMap::new()};
        for key in core.keys(){let mut rows=core.drain_order(key).unwrap();rows.sort_by_key(|t|t.order);for t in rows{let delay=i32::try_from(t.due.checked_sub(now).ok_or_else(invalid)?).map_err(|_|invalid())?;let q=if t.kind==crate::fluid::FluidKind::Water{&self.water_queue}else{&self.lava_queue};if q.pending_key(t.pos).map(|x|x.0)!=Some(t.due as u64){return Err(invalid())}lists.entry(key).or_default().push(Saved{kind:t.kind,pos:t.pos,delay,priority:t.priority});}}
        let mut due=BTreeMap::new();for rows in lists.values(){for t in rows{let lava=t.kind==crate::fluid::FluidKind::Lava;let q=if lava{&self.lava_queue}else{&self.water_queue};if q.pending_key(t.pos).is_none(){return Err(invalid())}let time=now.checked_add(t.delay as i64).and_then(|t|u64::try_from(t).ok()).ok_or_else(invalid)?;if due.insert((lava,t.pos),time).is_some(){return Err(invalid())}}}
        if due.len()!=self.pending_water_ticks(){return Err(invalid())}Ok((lists,due))
    }
'''+a
rep(a,b)
# Existing duplicate check must consult mirror before core schedule when parked list is absent from registered core.
rep('''self.mixed_fluid_sequence=order.checked_add(1).expect("Fluid sequence overflow");self.mixed_fluid.ensure_container(chunk_key(p));''','''self.mixed_fluid_sequence=order.checked_add(1).expect("Fluid sequence overflow");let mirror=if k==crate::fluid::FluidKind::Water{&self.water_queue}else{&self.lava_queue};if mirror.positions.contains(&p){return}self.mixed_fluid.ensure_container(chunk_key(p));''')
rep('''let with_mixed_fluid=self.water_running&&self.pending_water_ticks()>0;
        let y=''', '''let with_mixed_fluid=self.water_running&&self.pending_water_ticks()>0;
        let packed_fluid=if with_mixed_fluid{Some(self.packed_fluid_save()?)}else{None};
        let y=''')
rep('''                s.push_str(&format!("water_pending {due} {order} {x} {y} {z}\\n"));''','''                let due=packed_fluid.as_ref().map_or(due,|(_,times)|times[&(false,(x,y,z))]);s.push_str(&format!("water_pending {due} {order} {x} {y} {z}\\n"));''')
rep('''                s.push_str(&format!("lava_pending {due} {order} {x} {y} {z}\\n"));''','''                let due=packed_fluid.as_ref().map_or(due,|(_,times)|times[&(true,(x,y,z))]);s.push_str(&format!("lava_pending {due} {order} {x} {y} {z}\\n"));''')
a=t.index('            if with_mixed_fluid {\n                // Source saves per-chunk');b=t.index('\n            }\n        }',a)
t=t[:a]+'''            if let Some((lists,times))=&packed_fluid {
                // Same v94/95 format: due in each mirror row is relative to this save time. A parked row keeps its previous packed relative delay; do not age it while absent.
                s.push_str(&format!("mixed_fluid {}\\n",times.len()));for rows in lists.values(){for t in rows{let(kind,q)=if t.kind==crate::fluid::FluidKind::Water{("water",&self.water_queue)}else{("lava",&self.lava_queue)};let(_,local)=q.pending_key(t.pos).ok_or_else(||io::Error::new(io::ErrorKind::InvalidData,"Mixed fluid mirror missing"))?;s.push_str(&format!("mixed_fluid_pending {kind} {local} {}\\n",t.priority.source_name()));}}
'''+t[b:]
rep('''            if !refs.is_empty(){return Err(invalid())}let mut core=MixedFluidTicks::default();for(key,rows)in by_chunk{let c=ChunkTicks::unpack(&rows,now).map_err(|_|invalid())?;assert!(core.add_container(key,c));}w.mixed_fluid=core;w.mixed_fluid_sequence=0;w.mixed_fluid_revisions=w.fluid_revisions();
        }else{let(core,next)=w.legacy_fluid_core().map_err(|_|invalid())?;w.mixed_fluid=core;w.mixed_fluid_sequence=next;w.mixed_fluid_revisions=w.fluid_revisions();}''','''            if !refs.is_empty(){return Err(invalid())}for rows in by_chunk.values(){ChunkTicks::unpack(rows,now).map_err(|_|invalid())?;}w.parked_fluid=by_chunk;w.mixed_fluid=MixedFluidTicks::default();w.mixed_fluid_sequence=0;w.mixed_fluid_revisions=w.fluid_revisions();
        }else{let(core,next)=w.legacy_fluid_core().map_err(|_|invalid())?;let now=w.water_tick as i64;for key in core.keys(){let ticks=core.drain_order(key).unwrap();if ticks.iter().any(|t|i32::try_from(t.due-now).is_err()){return Err(invalid())}let rows=core.pack(key,now).unwrap();if !rows.is_empty(){w.parked_fluid.insert(key,rows);}}w.mixed_fluid=Default::default();w.mixed_fluid_sequence=next;w.mixed_fluid_revisions=w.fluid_revisions();}''')
f.write_text(t,encoding='utf8',newline='\n')