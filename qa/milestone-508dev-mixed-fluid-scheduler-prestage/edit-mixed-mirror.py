from pathlib import Path
import sys
p=Path(sys.argv[1]); f=p/'fluid.rs'; t=f.read_text(encoding='utf-8'); start=t.index('pub(crate) struct WaterQueue {'); end=t.index('\nfn scheduler_set(',start); old=t[start:end]
new='''pub(crate) struct WaterQueue {
    pub(crate) pending: std::collections::BTreeMap<(u64,u64), (i32,i32,i32)>,
    pub(crate) positions: std::collections::BTreeSet<(i32,i32,i32)>,
    pub(crate) sequence:u64,
    by_pos:std::collections::BTreeMap<(i32,i32,i32),(u64,u64)>,
    pub(crate) revision:u64,
}
impl WaterQueue {
    fn next_revision()->u64 { static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1); NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed) }
    pub(crate) fn new()->Self {Self{pending:Default::default(),positions:Default::default(),sequence:0,by_pos:Default::default(),revision:Self::next_revision()}}
    pub(crate) fn schedule(&mut self,p:(i32,i32,i32),time:u64){if self.positions.insert(p){let key=(time,self.sequence);self.pending.insert(key,p);self.by_pos.insert(p,key);self.sequence+=1;self.revision=Self::next_revision();}}
    pub(crate) fn pending_key(&self,p:(i32,i32,i32))->Option<(u64,u64)>{self.by_pos.get(&p).copied()}
    pub(crate) fn remove_pos(&mut self,p:(i32,i32,i32))->Option<(u64,u64)>{let key=self.by_pos.remove(&p)?;assert_eq!(self.pending.remove(&key),Some(p));assert!(self.positions.remove(&p));self.revision=Self::next_revision();Some(key)}
    pub(crate) fn drain_active(&mut self,time:u64,active:impl Fn((i32,i32,i32))->bool)->Vec<(i32,i32,i32)>{let positions=self.pending.range(..=(time,u64::MAX)).filter_map(|(_,p)|active(*p).then_some(*p)).collect::<Vec<_>>();for &p in &positions{self.remove_pos(p).unwrap();}positions}
    pub(crate) fn restore_event(&mut self,due:u64,order:u64,p:(i32,i32,i32))->bool{if order>=self.sequence||self.positions.contains(&p)||self.pending.keys().any(|&(_,o)|o==order){return false}self.positions.insert(p);self.pending.insert((due,order),p);self.by_pos.insert(p,(due,order));self.revision=Self::next_revision();true}
    fn drain(&mut self,time:u64)->Vec<(i32,i32,i32)>{self.drain_active(time,|_|true)}
}'''
f.write_text(t[:start]+new+t[end:],encoding='utf-8',newline='\n')
f=p/'fluid_scheduler.rs';t=f.read_text(encoding='utf-8');t=t.replace('#[derive(Default)]\npub struct MixedFluidTicks','#[derive(Clone,Default)]\npub struct MixedFluidTicks');t=t.replace(' pub fn count(&self)->usize{self.chunks.values().map(ChunkTicks::count).sum()}',' pub fn count(&self)->usize{self.chunks.values().map(ChunkTicks::count).sum()}\n pub fn ensure_container(&mut self,key:ChunkKey){if !self.chunks.contains_key(&key){assert!(self.add_container(key,ChunkTicks::default()));}}\n pub fn keys(&self)->impl Iterator<Item=ChunkKey>+\'_ {self.chunks.keys().copied()}');f.write_text(t,encoding='utf-8',newline='\n')