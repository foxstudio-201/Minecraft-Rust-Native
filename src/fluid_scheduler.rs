//! Source-only original Java 26.4.1 LevelTicks<Fluid> core.
//! One scheduler for both water and lava. No live World integration in this
//! prestage; source-oracle and source save migration gates must pass first.
use crate::{fluid::FluidKind,world::Pos};
use std::{cmp::Ordering,collections::{BTreeMap,BTreeSet}};
pub const SOURCE_SERVER_FLUID_BUDGET:usize=65_536;
pub type ChunkKey=u64;
pub fn chunk_key(p:Pos)->ChunkKey{(p.0.div_euclid(16) as u32 as u64)|((p.2.div_euclid(16) as u32 as u64)<<32)}
pub fn pack_chunk(cx:i32,cz:i32)->ChunkKey{(cx as u32 as u64)|((cz as u32 as u64)<<32)}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum Priority{ExtremelyHigh,VeryHigh,High,Normal,Low,VeryLow,ExtremelyLow}
impl Priority{
 pub fn parse(s:&str)->Option<Self>{Some(match s{"EXTREMELY_HIGH"=>Self::ExtremelyHigh,"VERY_HIGH"=>Self::VeryHigh,"HIGH"=>Self::High,"NORMAL"=>Self::Normal,"LOW"=>Self::Low,"VERY_LOW"=>Self::VeryLow,"EXTREMELY_LOW"=>Self::ExtremelyLow,_=>return None})}
 pub fn source_name(self)->&'static str{match self{Self::ExtremelyHigh=>"EXTREMELY_HIGH",Self::VeryHigh=>"VERY_HIGH",Self::High=>"HIGH",Self::Normal=>"NORMAL",Self::Low=>"LOW",Self::VeryLow=>"VERY_LOW",Self::ExtremelyLow=>"EXTREMELY_LOW"}}
}
fn kind_key(k:FluidKind)->u8{if k==FluidKind::Water{0}else{1}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Tick{pub kind:FluidKind,pub pos:Pos,pub due:i64,pub priority:Priority,pub order:i64}
impl Tick{
 fn drain_key(self)->(i64,Priority,i64){(self.due,self.priority,self.order)}
 fn intra_key(self)->(Priority,i64){(self.priority,self.order)}
 fn identity(self)->(u8,Pos){(kind_key(self.kind),self.pos)}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Saved{pub kind:FluidKind,pub pos:Pos,pub delay:i32,pub priority:Priority}
#[derive(Clone,Debug,Default)]
pub struct ChunkTicks{ordered:BTreeMap<(i64,Priority,i64),Tick>,identity:BTreeSet<(u8,Pos)>}
impl ChunkTicks{
 pub fn schedule(&mut self,t:Tick)->bool{
  // Source identity uses type AND position. Native's global signed order
  // allocator is unique inside a chunk, including original unpacked negatives.
  if self.identity.contains(&t.identity())||self.ordered.contains_key(&t.drain_key()){return false}
  self.identity.insert(t.identity());self.ordered.insert(t.drain_key(),t);true
 }
 pub fn peek(&self)->Option<Tick>{self.ordered.first_key_value().map(|(_,t)|*t)}
 fn pop(&mut self)->Option<Tick>{let(_,t)=self.ordered.pop_first()?;assert!(self.identity.remove(&t.identity()));Some(t)}
 pub fn count(&self)->usize{self.ordered.len()}
 pub fn drain_order(&self)->Vec<Tick>{self.ordered.values().copied().collect()}
 pub fn pack(&self,now:i64)->Vec<Saved>{
  // Actual LevelChunkTicks.pack copies its local priority queue and sorts by
  // SUB_TICK_ORDERING solely, never by due or local heap layout.
  let mut ticks=self.drain_order();ticks.sort_by_key(|t|t.order);
  ticks.into_iter().map(|t|Saved{kind:t.kind,pos:t.pos,delay:t.due.wrapping_sub(now) as i32,priority:t.priority}).collect()
 }
 pub fn unpack(list:&[Saved],now:i64)->Result<Self,String>{
  let mut q=Self::default();let first=-(list.len()as i64);
  for(i,s)in list.iter().enumerate(){let due=now.checked_add(s.delay as i64).ok_or("Saved fluid due overflow")?;if !q.schedule(Tick{kind:s.kind,pos:s.pos,due,priority:s.priority,order:first+i as i64}){return Err("Duplicate saved source fluid identity/order".into())}}
  Ok(q)
 }
}
// Actual FastUtil 8.5.19 Long2LongOpenHashMap nextTickForContainer. Its
// default expected16/f=.75 allocates n32, zero uses its reserved null slot;
// iteration returns zero, then descending occupied slots, then wrapped keys
// moved during iterator removal. This matters for restored cross-chunk ties.
#[derive(Clone,Debug)]
struct NextTickMap{slots:Vec<Option<(ChunkKey,i64)>>,zero:Option<i64>,size:usize}
#[derive(Clone,Copy)]
enum Visit{Keep,Update(i64),Remove,Take}
const MIN_N:usize=32;
fn mix(k:u64)->u64{let mut h=k.wrapping_mul(0x9E3779B97F4A7C15);h^=h>>32;h^(h>>16)}
fn max_fill(n:usize)->usize{(n*3/4).min(n-1)}
fn array_size(expected:usize)->usize{((expected*4+2)/3).max(2).next_power_of_two()}
impl Default for NextTickMap{fn default()->Self{Self{slots:vec![None;MIN_N],zero:None,size:0}}}
impl NextTickMap{
 fn locate(&self,k:ChunkKey)->Result<usize,usize>{debug_assert_ne!(k,0);let mask=self.slots.len()-1;let mut p=mix(k)as usize&mask;loop{match self.slots[p]{None=>return Err(p),Some((at,_))if at==k=>return Ok(p),_=>p=(p+1)&mask}}}
 fn raw_insert(&mut self,k:ChunkKey,v:i64){let at=self.locate(k).unwrap_err();self.slots[at]=Some((k,v));}
 fn rehash(&mut self,n:usize){let old=std::mem::replace(&mut self.slots,vec![None;n]);for(k,v)in old.into_iter().rev().flatten(){self.raw_insert(k,v);}}
 fn put(&mut self,k:ChunkKey,v:i64){if k==0{if self.zero.replace(v).is_some(){return}}else{match self.locate(k){Ok(p)=>{self.slots[p]=Some((k,v));return},Err(p)=>self.slots[p]=Some((k,v))}}let before=self.size;self.size+=1;if before>=max_fill(self.slots.len()){self.rehash(array_size(self.size+1));}}
 fn shift_remove(&mut self,mut last:usize,mut wrapped:Option<&mut Vec<ChunkKey>>){
  let mask=self.slots.len()-1;loop{let mut p=(last+1)&mask;loop{
   let Some((key,value))=self.slots[p]else{self.slots[last]=None;return};let home=mix(key)as usize&mask;
   let move_here=if last<=p{last>=home||home>p}else{last>=home&&home>p};
   if move_here{if p<last{if let Some(w)=wrapped.as_mut(){(**w).push(key);}}self.slots[last]=Some((key,value));last=p;break}
   p=(p+1)&mask;
  }}
 }
 fn remove(&mut self,k:ChunkKey)->bool{if k==0{if self.zero.take().is_none(){return false}}else{let Ok(p)=self.locate(k)else{return false};self.shift_remove(p,None)}self.size-=1;let n=self.slots.len();if n>MIN_N&&n>16&&self.size<max_fill(n)/4{self.rehash(n/2)}true}
 fn take_ready(&mut self,mut visitor:impl FnMut(ChunkKey,i64)->Visit)->Vec<ChunkKey>{
  let mut ready=Vec::new();let mut remaining=self.size;let mut zero_first=self.zero.is_some();let mut cursor=self.slots.len();let mut wrapped=Vec::new();let mut wrap_cursor=0;
  while remaining>0{remaining-=1;
   let (key,value,slot,from_wrap)=if zero_first{zero_first=false;(0,self.zero.unwrap(),None,false)}else{
    let mut found=None;while cursor>0{cursor-=1;if let Some((k,v))=self.slots[cursor]{found=Some((k,v,Some(cursor),false));break}}
    if let Some(f)=found{f}else{let k=wrapped[wrap_cursor];wrap_cursor+=1;let p=self.locate(k).expect("Source wrapped iterator key");let (_,v)=self.slots[p].unwrap();(k,v,Some(p),true)}
   };
   let decision=visitor(key,value);match decision{
    Visit::Keep=>{},
    Visit::Update(v)=>{if key==0{self.zero=Some(v)}else{self.slots[slot.unwrap()]=Some((key,v));}},
    Visit::Remove|Visit::Take=>{if matches!(decision,Visit::Take){ready.push(key)}if key==0{self.zero=None;self.size-=1}else if from_wrap{assert!(self.remove(key))}else{self.shift_remove(slot.unwrap(),Some(&mut wrapped));self.size-=1}}
   }
  }
  ready
 }
 #[cfg(test)]fn insertion_scan(&mut self)->Vec<(u64,i64)>{let mut out=Vec::new();self.take_ready(|k,v|{out.push((k,v));Visit::Keep});out}
}
// Actual Java PriorityQueue: siftUp compares strictly <, siftDown selects
// right only if left>right and stops if replacement<=selected child.
// Equal comparator results are NOT a global stable FIFO.
#[derive(Default)]
struct ContainerHeap(Vec<ChunkKey>);
impl ContainerHeap{
 fn push(&mut self,x:ChunkKey,cmp:impl Fn(ChunkKey,ChunkKey)->Ordering){let mut i=self.0.len();self.0.push(x);while i>0{let parent=(i-1)/2;if cmp(x,self.0[parent])!=Ordering::Less{break}self.0[i]=self.0[parent];i=parent}self.0[i]=x;}
 fn peek(&self)->Option<ChunkKey>{self.0.first().copied()}
 fn pop(&mut self,cmp:impl Fn(ChunkKey,ChunkKey)->Ordering)->Option<ChunkKey>{let out=*self.0.first()?;let x=self.0.pop().unwrap();let n=self.0.len();if n>0{let mut i=0;while i<n/2{let mut child=i*2+1;let right=child+1;if right<n&&cmp(self.0[child],self.0[right])==Ordering::Greater{child=right}if cmp(x,self.0[child])!=Ordering::Greater{break}self.0[i]=self.0[child];i=child}self.0[i]=x}Some(out)}
}
#[derive(Clone,Default)]
pub struct MixedFluidTicks{chunks:BTreeMap<ChunkKey,ChunkTicks>,next:NextTickMap}
impl MixedFluidTicks{
 pub fn add_container(&mut self,key:ChunkKey,container:ChunkTicks)->bool{if self.chunks.contains_key(&key){return false}if let Some(t)=container.peek(){self.next.put(key,t.due)}self.chunks.insert(key,container);true}
 pub fn remove_container(&mut self,key:ChunkKey)->Option<ChunkTicks>{self.next.remove(key);self.chunks.remove(&key)}
 pub fn schedule(&mut self,t:Tick)->bool{let key=chunk_key(t.pos);let Some(c)=self.chunks.get_mut(&key)else{return false};if !c.schedule(t){return false}if c.peek()==Some(t){self.next.put(key,t.due);}true}
 pub fn count(&self)->usize{self.chunks.values().map(ChunkTicks::count).sum()}
 pub fn ensure_container(&mut self,key:ChunkKey){if !self.chunks.contains_key(&key){assert!(self.add_container(key,ChunkTicks::default()));}}
 pub fn keys(&self)->impl Iterator<Item=ChunkKey>+'_ {self.chunks.keys().copied()}
 pub fn prune_empty(&mut self,key:ChunkKey){if self.chunks.get(&key).is_some_and(|c|c.count()==0){self.remove_container(key);}}
 pub fn pack(&self,key:ChunkKey,now:i64)->Option<Vec<Saved>>{self.chunks.get(&key).map(|c|c.pack(now))}
 pub fn drain_order(&self,key:ChunkKey)->Option<Vec<Tick>>{self.chunks.get(&key).map(ChunkTicks::drain_order)}
 fn refresh(&mut self,key:ChunkKey){if let Some(t)=self.chunks.get(&key).and_then(ChunkTicks::peek){self.next.put(key,t.due);}else{self.next.remove(key);}}
 /// Collect first, execute callbacks later. Newly scheduled due-now callbacks
 /// cannot enter this returned batch. Source LevelTicks separate fluid budget
 /// is 65536 for water+lava together; tests may supply the original small budget.
 pub fn collect(&mut self,now:i64,budget:usize,active:impl Fn(ChunkKey)->bool)->Vec<Tick>{
  let chunks=&self.chunks;let eligible=self.next.take_ready(|key,due|{if due>now{return Visit::Keep}let Some(t)=chunks.get(&key).and_then(ChunkTicks::peek)else{return Visit::Remove};if t.due>now{return Visit::Update(t.due)}if active(key){Visit::Take}else{Visit::Keep}});
  let mut heap=ContainerHeap::default();
  for key in eligible{heap.push(key,|a,b|self.chunks[&a].peek().unwrap().intra_key().cmp(&self.chunks[&b].peek().unwrap().intra_key()));}
  let mut selected=Vec::new();
  while selected.len()<budget{let Some(key)=heap.pop(|a,b|self.chunks[&a].peek().unwrap().intra_key().cmp(&self.chunks[&b].peek().unwrap().intra_key()))else{break};selected.push(self.chunks.get_mut(&key).unwrap().pop().unwrap());
   // Original drainFromCurrentContainer compares the next due local tick to
   // the *intra-tick* priority+signed order of the competing container head.
   while selected.len()<budget{let Some(t)=self.chunks[&key].peek()else{break};if t.due>now{break}if let Some(other)=heap.peek(){if t.intra_key()>self.chunks[&other].peek().unwrap().intra_key(){break}}selected.push(self.chunks.get_mut(&key).unwrap().pop().unwrap());}
   if selected.len()<budget&&self.chunks[&key].peek().is_some_and(|t|t.due<=now){heap.push(key,|a,b|self.chunks[&a].peek().unwrap().intra_key().cmp(&self.chunks[&b].peek().unwrap().intra_key()));}else{self.refresh(key)}
  }
  // Original rescheduleLeftoverContainers traverses queue's remaining heap.
  for key in heap.0{self.refresh(key)}
  selected
 }
}
#[cfg(test)]mod tests{
 use super::*;
 fn fluid(s:&str)->FluidKind{match s{"minecraft:water"=>FluidKind::Water,"minecraft:lava"=>FluidKind::Lava,_=>panic!("Original fluid {s}")}}
 fn p(v:&[&str],i:usize)->Pos{(v[i].parse().unwrap(),v[i+1].parse().unwrap(),v[i+2].parse().unwrap())}
 const CH:[(i32,i32);3]=[(0,0),(1,0),(0,1)];
 #[test]fn source_actual_original_mixed_fluid_level_ticks_when_supplied(){
  use sha2::{Sha256,Digest};let Some(path)=std::env::var_os("XYO_SOURCE_FLUID_MIXED_TICKS")else{return};let bytes=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&bytes)),"E3FBDDAEA3EB29EBD3F84BA0FFABAAD6BC7844F604D2CF4F8BF54A31BA43B9F2");let text=std::str::from_utf8(&bytes).unwrap();let mut rows=BTreeMap::<usize,Vec<Vec<&str>>>::new();let mut end=false;
  for l in text.lines(){let v=l.split('\t').collect::<Vec<_>>();if v[0]=="END"{assert_eq!(v[1],"16");end=true;continue}rows.entry(v[1].parse().unwrap()).or_default().push(v);}
  assert!(end);assert_eq!(rows.len(),16);let mut counts=[0;7];
  for(id,v)in rows{let mut scheduler=MixedFluidTicks::default();let keys=CH.map(|(x,z)|pack_chunk(x,z));for key in keys{assert!(scheduler.add_container(key,ChunkTicks::default()));}
   let c=v.iter().find(|r|r[0]=="C").unwrap();let scene=c[2].parse::<usize>().unwrap();let reopen=c[3]=="1";assert_eq!(id,scene*2+usize::from(reopen));
   for r in v.iter().filter(|r|r[0]=="I"){let t=Tick{kind:fluid(r[2]),pos:p(r,3),due:r[6].parse().unwrap(),priority:Priority::parse(r[7]).unwrap(),order:r[8].parse().unwrap()};let accepted=scheduler.schedule(t);assert_eq!(accepted,t.order!=8);counts[0]+=1;}
   assert_eq!(scheduler.count(),c[4].parse::<usize>().unwrap());counts[1]+=1;
   for(i,key)in keys.into_iter().enumerate(){let source=v.iter().filter(|r|r[0]=="P"&&r[2].parse::<usize>().unwrap()==i).enumerate().map(|(ordinal,r)|{assert_eq!(r[3].parse::<usize>().unwrap(),ordinal);Saved{kind:fluid(r[4]),pos:p(r,5),delay:r[8].parse().unwrap(),priority:Priority::parse(r[9]).unwrap()}}).collect::<Vec<_>>();let packed=scheduler.pack(key,102).unwrap();assert_eq!(packed,source,"Source pack {id} chunk{i}");counts[2]+=source.len();if reopen{let old=scheduler.remove_container(key).unwrap();assert_eq!(old.count(),packed.len());assert!(scheduler.add_container(key,ChunkTicks::unpack(&packed,102).unwrap()));}}
   for(i,key)in keys.into_iter().enumerate(){let source=v.iter().filter(|r|r[0]=="U"&&r[2].parse::<usize>().unwrap()==i).map(|r|Tick{kind:fluid(r[3]),pos:p(r,4),due:r[7].parse().unwrap(),priority:Priority::parse(r[8]).unwrap(),order:r[9].parse().unwrap()}).collect::<Vec<_>>();assert_eq!(scheduler.drain_order(key).unwrap(),source,"Source unpack {id} chunk{i}");counts[3]+=source.len();}
   let mut added=false;for now in 104..=110{let budget=if scene>=6{2}else{100};let selected=scheduler.collect(now,budget,|_|true);let expected=v.iter().filter(|r|r[0]=="E"&&r[2].parse::<i64>().unwrap()==now).enumerate().map(|(ordinal,r)|{assert_eq!(r[3].parse::<usize>().unwrap(),ordinal);(fluid(r[4]),p(r,5))}).collect::<Vec<_>>();
    assert_eq!(selected.iter().map(|t|(t.kind,t.pos)).collect::<Vec<_>>(),expected,"Source actual LevelTicks order scene{id} tick{now}");counts[4]+=expected.len();
    if !selected.is_empty()&&!added{let a=v.iter().find(|r|r[0]=="A").unwrap();assert_eq!(a[2].parse::<i64>().unwrap(),now);let t=Tick{kind:fluid(a[3]),pos:p(a,4),due:now,priority:Priority::ExtremelyHigh,order:1000};assert_eq!(a[7],"false");assert!(!selected.iter().any(|s|s.identity()==t.identity()));assert!(scheduler.schedule(t));added=true;counts[5]+=1;}
    let n=v.iter().find(|r|r[0]=="N"&&r[2].parse::<i64>().unwrap()==now).unwrap();assert_eq!(scheduler.count(),n[3].parse::<usize>().unwrap(),"Source pending after scene{id} tick{now}");counts[6]+=1;
   }
   assert_eq!(scheduler.count(),0);
  }
  assert_eq!(counts,[144,16,128,128,144,16,112]);println!("original_mixed_fluid_LevelTicks16_cases_input144_pack128_unpack128_events144_callbacks16_counts112 exact_source=true");
 }
 #[test]fn source_map_zero_and_descending_slot_fixture(){let mut m=NextTickMap::default();let a=pack_chunk(0,0);let b=pack_chunk(1,0);let c=pack_chunk(0,1);m.put(a,105);m.put(b,105);m.put(c,105);assert_eq!(m.insertion_scan(),vec![(a,105),(c,105),(b,105)]);assert_eq!(m.take_ready(|_,_|Visit::Take),vec![a,c,b]);assert_eq!(m.size,0);}
 #[test]fn source_actual_fastutil_next_container_map_when_supplied(){
  use sha2::{Sha256,Digest};let Some(path)=std::env::var_os("XYO_SOURCE_FLUID_SCHEDULER_FASTUTIL")else{return};let bytes=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&bytes)),"1A3B3B1103EE5D9006CFF6412749CC1E97003175788BDE1E913FA85836F68880");
  let mut rows=BTreeMap::<usize,Vec<Vec<&str>>>::new();let mut end=false;for l in std::str::from_utf8(&bytes).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();if v[0]=="END"{assert_eq!(v[1],"152");end=true;continue}rows.entry(v[1].parse().unwrap()).or_default().push(v)}assert!(end);assert_eq!(rows.len(),153);
  let key=|v:&str|v.parse::<i64>().unwrap()as u64;let val=|v:&str|v.parse::<i64>().unwrap();let mut map=NextTickMap::default();let mut iter_actions=0;let mut slots=0;let mut traversal=0;
  for(step,r)in rows{let o=r.iter().find(|v|v[0]=="O").unwrap();let k=key(o[3]);let v=val(o[4]);let old=val(o[5]);let lookup=|m:&NextTickMap,k:u64|if k==0{m.zero.unwrap_or(i64::MAX)}else{m.locate(k).ok().and_then(|p|m.slots[p]).map(|x|x.1).unwrap_or(i64::MAX)};
   match o[2]{"init"=>map=NextTickMap::default(),"put"=>{assert_eq!(lookup(&map,k),old,"FastUtil previous put {step}");map.put(k,v)},"remove"=>{assert_eq!(lookup(&map,k),old,"FastUtil previous remove {step}");assert_eq!(map.remove(k),old!=i64::MAX);},"iterator_begin"=>{let expected=r.iter().filter(|v|v[0]=="I").collect::<Vec<_>>();let mut i=0;let out=map.take_ready(|k,v|{let a=expected[i];assert_eq!((a[2].parse::<usize>().unwrap(),key(a[3]),val(a[4])),(i,k,v),"FastUtil actual iterator action {step}/{i}");i+=1;match a[5]{"remove"=>Visit::Remove,"set"=>Visit::Update(val(a[6])),_=>panic!("Unknown original iterator action")}});assert!(out.is_empty());assert_eq!(i,expected.len());iter_actions+=i},_=>panic!("Original FastUtil operation {}",o[2])}
   let m=r.iter().find(|v|v[0]=="M").unwrap();assert_eq!((map.slots.len(),map.size,map.zero.is_some()),(m[2].parse().unwrap(),m[3].parse().unwrap(),m[4]=="true"),"FastUtil backing capacity/size/zero {step}");
   let mut actual=map.slots.iter().enumerate().filter_map(|(i,v)|v.map(|(k,v)|(i,(k,v)))).collect::<BTreeMap<_,_>>();
   if let Some(v)=map.zero{actual.insert(map.slots.len(),(0,v));}
   let expected=r.iter().filter(|v|v[0]=="S").map(|v|(v[2].parse::<usize>().unwrap(),(key(v[3]),val(v[4])))).collect::<BTreeMap<_,_>>();
   assert_eq!(actual,expected,"FastUtil actual slot layout {step}");slots+=expected.len();
   let order=r.iter().filter(|v|v[0]=="T").enumerate().map(|(i,v)|{assert_eq!(i,v[2].parse::<usize>().unwrap());(key(v[3]),val(v[4]))}).collect::<Vec<_>>();
   assert_eq!(map.insertion_scan(),order,"FastUtil actual iterator scan {step}");traversal+=order.len();
  }
  assert!(iter_actions>0&&slots>0&&traversal==slots);println!("source_fastutil8_5_19_map153_snapshots actual_slots={slots} traversal={traversal} iterator_actions={iter_actions} exact=true");
 }
}