//! Minecraft 26.4.1 client LightmapRenderStateExtractor.tick, legacy RNG.
//! This stream is client-only, independent of world generation/gameplay RNG.
pub const DEFAULT_GAMMA:f32=0.5;
pub struct Flicker{state:u64,pub value:f32}
impl Flicker{
    pub fn new(seed:u64)->Self{Self{state:(seed^0x5deece66d)&((1u64<<48)-1),value:0.}}
    pub fn client()->Self{
        use std::sync::atomic::{AtomicU64,Ordering};
        static UNIQUE:AtomicU64=AtomicU64::new(8682522807148012);
        let old=UNIQUE.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|v|Some(v.wrapping_mul(1181783497276652981))).unwrap();
        let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;
        let seed=std::env::var("XYO_VISUAL_FLICKER_SEED").ok().and_then(|s|s.parse::<i64>().ok()).map(|n|n as u64)
            .unwrap_or(old.wrapping_mul(1181783497276652981)^now);
        Self::new(seed)
    }
    fn next_float(&mut self)->f32{
        self.state=self.state.wrapping_mul(0x5deece66d).wrapping_add(11)&((1u64<<48)-1);
        (self.state>>24) as f32*(1./16777216.)
    }
    pub fn tick(&mut self){
        let a=self.next_float();let b=self.next_float();let c=self.next_float();let d=self.next_float();
        self.value=(self.value+(a-b)*c*d*0.1)*0.9;
    }
}
#[test]fn source_flicker_bits_when_supplied(){
    let Ok(path)=std::env::var("XYO_SOURCE_FLICKER_REFERENCE") else{return};
    let mut current=None;let mut f=Flicker::new(0);let mut ticks=0;let mut count=0;
    for l in std::fs::read_to_string(path).unwrap().lines(){
        let a=l.split('\t').collect::<Vec<_>>();let seed=a[0].parse::<i64>().unwrap();
        if current!=Some(seed){current=Some(seed);f=Flicker::new(seed as u64);ticks=0;}
        f.tick();ticks+=1;assert_eq!(ticks,a[1].parse::<usize>().unwrap());
        assert_eq!(f.value.to_bits(),u32::from_str_radix(a[2],16).unwrap(),"{l}");count+=1;
    }
    assert_eq!(count,1792);println!("source_client_flicker_bits_exact={count}");
}
