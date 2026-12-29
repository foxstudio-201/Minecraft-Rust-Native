//! Source FlowingFluid scheduled-event decisions. Runtime source block-state
//! collision/hold data and ordered Level callbacks are supplied by the adapter.
//! This is distinct from the source visual face-occlusion data.
use crate::{fluid::{self,FluidKind},world::Pos};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Liquid { pub kind:FluidKind,pub level:u8 }
impl Liquid {
    fn is_source(self)->bool { fluid::source(self.level) }
    fn amount(self)->u8 { fluid::amount(self.level) }
    fn is_falling(self)->bool { self.level>=8 }
}
pub type Fluid=Option<Liquid>;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Direction{Down,Up,North,South,West,East}
impl Direction{
    pub fn offset(self,p:Pos)->Pos {match self{Self::Down=>(p.0,p.1-1,p.2),Self::Up=>(p.0,p.1+1,p.2),Self::North=>(p.0,p.1,p.2-1),Self::South=>(p.0,p.1,p.2+1),Self::West=>(p.0-1,p.1,p.2),Self::East=>(p.0+1,p.1,p.2)}}
    pub fn opposite(self)->Self{match self{Self::Down=>Self::Up,Self::Up=>Self::Down,Self::North=>Self::South,Self::South=>Self::North,Self::West=>Self::East,Self::East=>Self::West}}
    pub fn axis(self)->usize{match self{Self::West|Self::East=>0,Self::Down|Self::Up=>1,_=>2}}
    pub fn positive(self)->bool{matches!(self,Self::Up|Self::South|Self::East)}
}
// Direction.Plane.HORIZONTAL visitation; EnumMap writes by Direction ordinal.
const H:[Direction;4]=[Direction::North,Direction::East,Direction::South,Direction::West];
const EMIT:[usize;4]=[0,2,3,1];

pub trait Runtime {
    type State:Copy;
    fn state(&self,pos:Pos)->Self::State;
    fn liquid(&self,state:Self::State)->Fluid;
    fn is_solid(&self,state:Self::State)->bool;
    fn may_hold(&self,state:Self::State)->bool;
    fn holds(&self,pos:Pos,state:Self::State,fluid:Fluid)->bool;
    fn replace(&self,pos:Pos,state:Self::State,fluid:Fluid,dir:Direction)->bool;
    fn pass_wall(&self,from:Pos,a:Self::State,dir:Direction,to:Pos,b:Self::State)->bool;
    fn legacy_state(&self,fluid:Fluid)->Self::State;
    // Apply original Level.setBlockAndUpdate and then its explicit scheduled
    // event. The callback may cause other synchronous state/queue changes.
    fn update_center(&mut self,pos:Pos,old:Liquid,new:Fluid);
    // Original spreadTo reads current target state again at execution time.
    fn spread_to(&mut self,pos:Pos,dir:Direction,kind:FluidKind,fluid:Fluid);
}

struct Event{kind:FluidKind,convert:bool,drop:u8,slope:u8}
impl Event {
    fn source(&self,f:Fluid)->bool{f.is_some_and(|f|f.kind==self.kind&&f.is_source())}
    fn same(&self,f:Fluid)->bool{f.is_some_and(|f|f.kind==self.kind)}
    fn flowing8(&self)->Fluid{Some(Liquid{kind:self.kind,level:8})}
    fn new_liquid<R:Runtime>(&self,w:&R,p:Pos,c:R::State)->Fluid{
        let(mut max,mut count)=(0,0);
        for dir in H{let q=dir.offset(p);let b=w.state(q);if let Some(f)=w.liquid(b){if f.kind==self.kind&&w.pass_wall(p,c,dir,q,b){max=max.max(f.amount());count+=f.is_source() as u8;}}}
        if self.convert&&count>=2{let b=w.state(Direction::Down.offset(p));if w.is_solid(b)||self.source(w.liquid(b)){return Some(Liquid{kind:self.kind,level:0})}}
        let q=Direction::Up.offset(p);let b=w.state(q);
        if self.same(w.liquid(b))&&w.pass_wall(p,c,Direction::Up,q,b){return self.flowing8()}
        (max>self.drop).then(||Liquid{kind:self.kind,level:8-(max-self.drop)})
    }
    fn maybe<R:Runtime>(&self,w:&R,p:Pos,c:R::State,dir:Direction,q:Pos,b:R::State)->bool{
        !self.source(w.liquid(b))&&w.may_hold(b)&&w.pass_wall(p,c,dir,q,b)
    }
    fn hole<R:Runtime>(&self,w:&R,p:Pos,c:R::State,q:Pos,b:R::State)->bool{
        w.pass_wall(p,c,Direction::Down,q,b)&&(self.same(w.liquid(b))||w.may_hold(b)&&w.holds(q,b,self.flowing8()))
    }
    fn distance<R:Runtime>(&self,w:&R,p:Pos,c:R::State,depth:u8,ignore:Direction)->u16{
        let mut best=1000;
        for dir in H{if dir==ignore{continue}let q=dir.offset(p);let b=w.state(q);
            if !self.maybe(w,p,c,dir,q,b)||!w.holds(q,b,self.flowing8()){continue}
            let below=Direction::Down.offset(q);if self.hole(w,q,b,below,w.state(below)){return depth as u16}
            if depth<self.slope{best=best.min(self.distance(w,q,b,depth+1,dir.opposite()))}
        }best
    }
    fn side<R:Runtime>(&self,w:&mut R,p:Pos,c:R::State,f:Liquid){
        if !f.is_falling()&&f.amount()<=self.drop{return}
        let mut best=1000;let mut select=[None;4];
        for(i,dir)in H.into_iter().enumerate(){let q=dir.offset(p);let b=w.state(q);
            if !self.maybe(w,p,c,dir,q,b){continue}
            let n=self.new_liquid(w,q,b);if !w.holds(q,b,n){continue}
            let below=Direction::Down.offset(q);let d=if self.hole(w,q,b,below,w.state(below)){0}else{self.distance(w,q,b,1,dir.opposite())};
            if d<best{select=[None;4];}
            if d<=best{if w.replace(q,b,n,dir){select[i]=Some(n)}best=d;}
        }
        for i in EMIT{if let Some(n)=select[i]{let dir=H[i];w.spread_to(dir.offset(p),dir,self.kind,n)}}
    }
    fn tick<R:Runtime>(&self,w:&mut R,p:Pos){
        let mut c=w.state(p);let Some(mut f)=w.liquid(c)else{return};if f.kind!=self.kind{return}
        if !f.is_source(){let n=self.new_liquid(w,p,c);if n!=Some(f){c=w.legacy_state(n);w.update_center(p,f,n);let Some(new)=n else{return};f=new;}}
        let q=Direction::Down.offset(p);let b=w.state(q);
        if self.maybe(w,p,c,Direction::Down,q,b){let n=self.new_liquid(w,q,b);if w.replace(q,b,n,Direction::Down)&&w.holds(q,b,n){
            w.spread_to(q,Direction::Down,self.kind,n);
            if H.into_iter().filter(|d|self.source(w.liquid(w.state(d.offset(p))))).count()>=3{self.side(w,p,c,f)}return
        }}
        if f.is_source()||!self.hole(w,p,c,q,b){self.side(w,p,c,f)}
    }
}
pub fn tick<R:Runtime>(w:&mut R,p:Pos,kind:FluidKind,convert:bool,fast_lava:bool){
    let(_,drop)=fluid::delay_and_drop(kind,fast_lava);let slope=if kind==FluidKind::Lava&&!fast_lava{2}else{4};Event{kind,convert,drop,slope}.tick(w,p)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RuntimeBlock{pub native:crate::world::NativeId,pub raw:u32}
/// Resolve the exact original state, including legacy Native fence/stair shape
/// aliases. Runtime uses authoritative world neighbors, not the separate
/// client-render loaded-state lookup.
pub fn runtime_block(w:&crate::world::World,p:Pos,b:crate::world::NativeId)->RuntimeBlock{
    use crate::{source_catalog,palette,world};use std::sync::OnceLock;
    let cat=source_catalog::installed().expect("Source block registry required for fluid runtime");
    let dynamic=if let Some((f,top))=world::stair_state(b){let s=palette::game_state(b);let mut props=s.properties.clone();props.insert("shape".into(),world::SHAPES[w.stair_shape(p,f,top)].into());Some(palette::State::new(&s.name,props).unwrap())}
    else if crate::wet_fence_stairs::is_fence(b){let s=palette::game_state(b);let mut props=s.properties.clone();let mask=w.fence_mask(p);for(i,d)in world::FACING.iter().enumerate(){props.insert((*d).into(),(mask&(1<<i)!=0).to_string());}Some(palette::State::new(&s.name,props).unwrap())}
    else{None};
    static LEGACY:OnceLock<Vec<u32>>=OnceLock::new();
    let raw=if let Some(s)=dynamic{cat.source_block_id(&s).expect("Source dynamic fluid runtime state")-source_catalog::BLOCK_BASE}
    else if b>=source_catalog::BLOCK_BASE{b-source_catalog::BLOCK_BASE}
    else{LEGACY.get_or_init(||(0..=world::MAX_STATE).map(|b|cat.source_block_id(palette::game_state(b)).expect("Source mapped fluid runtime state")-source_catalog::BLOCK_BASE).collect())[b as usize]};
    RuntimeBlock{native:b,raw}
}
impl RuntimeBlock{
    pub fn liquid(self)->Fluid{crate::world::contained_fluid(self.native).map(|(kind,level)|Liquid{kind,level:level.min(8)})}
    pub fn with_source_water(self)->Option<crate::world::NativeId>{
        let cat=crate::source_catalog::installed().expect("Source block registry required for fluid runtime");
        let state=cat.source_block(crate::source_catalog::BLOCK_BASE+self.raw).expect("Source fluid target registry");
        let mut props=state.properties.clone();let old=props.get_mut("waterlogged")?;if old!="false"&&old!="true"{return None}*old="true".into();
        let next=crate::palette::State::new(&state.name,props).ok()?;crate::palette::native_projection(&next)
    }
}
#[derive(Clone,Debug)]
struct CollisionShape{full:bool,boxes:Vec<[f64;6]>}
#[derive(Clone,Debug)]
pub struct RuntimeProfile{
    pub solid:bool,pub dynamic:bool,pub may_hold:bool,pub container:bool,pub washed:bool,
    liquid:Fluid,shape:usize,holds:u64,replace_air:[u64;4],replace_same:[u64;4]
}
impl RuntimeProfile{
    pub fn holds(&self,f:Fluid)->bool{self.holds&(1u64<<fluid_index(f))!=0}
    pub fn replace(&self,f:Fluid,dir:Direction,same_above:bool)->bool{
        let i=(dir as usize)*33+fluid_index(f);let bits=if same_above{&self.replace_same}else{&self.replace_air};bits[i/64]&(1u64<<(i%64))!=0
    }
}
const LEGACY_SHA:&str="0487BDCE943DC80761B708FB71A5CBCE294AB9FD8EE09800106693D760248F31";
const LEGACY_1019_SHA:&str="2233EDF6DD5E52508B8950577986C044A2C8421AF4C291EE08841F7CE51DE690";
const LEGACY_1022_SHA:&str="D41AD17DDD7C2677ACF42F28FF8508D180797FF71060B2704532D0E5C586B747";
const LEGACY_1055_SHA:&str="F1E3451358687E24D6236854D3DECD62A392614A0B218E36BB0F6BAF69F689DA";
const SHA:&str="2BEF5AADC2466636ED490D17196B2EBD81C51376485F63CC738D3E09D4F753D9";
struct ProfileSet{raw:Vec<Option<RuntimeProfile>>,shapes:Vec<CollisionShape>,wall_matrix:Vec<bool>}
fn fluid_index(f:Fluid)->usize{match f{None=>0,Some(f)=>1+f.level as usize+if f.kind==FluidKind::Lava{16}else{0}}}
fn source_fluid(s:&str,amount:u8,falling:bool)->Fluid{let kind=match s{"minecraft:water"=>FluidKind::Water,"minecraft:lava"=>FluidKind::Lava,"minecraft:empty"=>return None,_=>panic!("Unknown source runtime fluid {s}")};Some(Liquid{kind,level:if falling{8}else{8-amount}})}
fn bitset<const N:usize>(s:&str,count:usize)->[u64;N]{assert_eq!(s.len(),count);let mut b=[0;N];for(i,c)in s.bytes().enumerate(){match c{b'0'=>{},b'1'=>b[i/64]|=1<<(i%64),_=>panic!("Invalid source runtime bit")}}b}
fn direction(s:&str)->Direction{match s{"down"=>Direction::Down,"up"=>Direction::Up,"north"=>Direction::North,"south"=>Direction::South,"west"=>Direction::West,"east"=>Direction::East,_=>panic!("Unexpected source fluid runtime direction {s}")}}
fn dynamic_collision(b:RuntimeBlock,p:Pos)->Option<[[f64;6];1]>{
    let point=crate::pointed::profile(b.native)?;let d=crate::pointed::offset(p);let half=[3.,3.,4.,5.,6.][point.thickness]/16.;let(lo,hi)=if point.thickness==1{if point.up{(0.,11./16.)}else{(5./16.,1.)}}else{(0.,1.)};
    Some([[0.5-half+d[0],lo,0.5-half+d[2],0.5+half+d[0],hi,0.5+half+d[2]]])
}
impl ProfileSet{
    fn parse(raw:&str,verify:bool,expected_states:usize)->Self{
        assert!(matches!(expected_states,1011|1019|1022|1055|1109));let shape_count=if expected_states==1109{110}else{98};let wall_count=shape_count*shape_count*6;let comparable=if expected_states==1109{37440}else{26928};
        let mut data=Self{raw:vec![None;37840],shapes:Vec::new(),wall_matrix:Vec::new()};let(mut states,mut inputs,mut dyns,mut matrix,mut comps)=(0,0,0,0,0);let mut end=false;let mut pending_dynamic=Vec::<(u32,Pos,usize)>::new();
        for l in raw.lines(){let v=l.split('\t').collect::<Vec<_>>();let flag=|i:usize|v[i].parse::<bool>().unwrap();let n=|i:usize|v[i].parse::<usize>().unwrap();match v[0]{
            "I"=>{assert_eq!(n(1),inputs);let f=source_fluid(v[2],n(3)as u8,flag(6));let canonical=if inputs==0{0}else if inputs<=16{1+(inputs-1).min(8)}else{17+(inputs-17).min(8)};assert_eq!(fluid_index(f),canonical);assert_eq!(f.is_some_and(|x|x.is_source()),flag(5));inputs+=1;},
            "B"=>{let raw=n(1);let ice=(17647..=17654).contains(&raw);let dry=[2365,2368,2369].contains(&raw);let acacia=matches!(raw,38|39|151..=153|379..=406);let jungle=matches!(raw,36|37|148..=150|183..=185|219..=221|246..=248|351..=378|11628..=11639);assert_eq!(flag(2),!ice&&!dry&&!acacia&&!jungle);assert!(!jungle||expected_states==1109);assert!(!ice||expected_states>=1019);assert!(!dry||expected_states>=1022);assert!(!acacia||expected_states>=1055);assert_eq!(v.len(),17);let prof=RuntimeProfile{solid:flag(4),dynamic:flag(5),may_hold:flag(6),container:flag(7),washed:flag(8),liquid:source_fluid(v[9],n(10)as u8,flag(12)),shape:n(13),holds:bitset::<1>(v[14],33)[0],replace_air:bitset(v[15],198),replace_same:bitset(v[16],198)};if ice{assert!(prof.solid&&!prof.dynamic&&!prof.may_hold&&!prof.container&&!prof.washed&&prof.liquid.is_none()&&prof.shape==1);}if dry{assert!(!prof.solid&&!prof.dynamic&&prof.may_hold&&!prof.container&&prof.washed&&prof.liquid.is_none()&&prof.shape==0);assert_eq!(prof.holds,(1u64<<33)-1);assert_eq!(prof.replace_air,bitset::<4>(&"1".repeat(198),198));assert_eq!(prof.replace_same,bitset::<4>(&"1".repeat(198),198));}if matches!(raw,36..=39){assert!(!prof.solid&&!prof.dynamic&&prof.may_hold&&!prof.container&&prof.washed&&prof.liquid.is_none()&&prof.shape==0);assert_eq!(prof.holds,(1u64<<33)-1);}if matches!(raw,148..=153|183..=185|219..=221|246..=248){assert!(prof.solid&&!prof.dynamic&&!prof.may_hold&&!prof.container&&!prof.washed&&prof.liquid.is_none()&&prof.shape==1);}if matches!(raw,351..=406){assert!(prof.solid&&!prof.dynamic&&prof.may_hold&&prof.container&&!prof.washed&&prof.shape==1);assert_eq!(prof.holds,1<<1);assert_eq!(prof.liquid,(raw%2==1).then_some(Liquid{kind:FluidKind::Water,level:0}));}if matches!(raw,11628..=11639){assert!(!prof.solid&&!prof.dynamic&&prof.may_hold&&!prof.container&&prof.washed&&prof.liquid.is_none());assert_eq!(prof.shape,98+raw-11628);assert_eq!(prof.holds,(1u64<<33)-1);}assert!(data.raw[raw].replace(prof).is_none());states+=1;},
            "S"=>{assert_eq!(n(1),data.shapes.len());let boxes=v[4..4+n(3)].iter().map(|s|s.split(',').map(|x|x.parse::<f64>().unwrap()).collect::<Vec<_>>().try_into().unwrap()).collect::<Vec<[f64;6]>>();assert_eq!(boxes.is_empty(),v[2]=="EMPTY");data.shapes.push(CollisionShape{full:v[2]=="FULL",boxes});},
            "P"=>{if verify{pending_dynamic.push((n(1)as u32,(v[2].parse().unwrap(),v[3].parse().unwrap(),v[4].parse().unwrap()),n(5)))}dyns+=1;},
            "W"=>{let d=direction(v[3]);assert_eq!(matrix,(n(1)*shape_count+n(2))*6+d as usize);let source=flag(4);data.wall_matrix.push(source);if verify&&flag(5){assert_eq!(source,flag(6));comps+=1}matrix+=1;},
            "END"=>{assert_eq!((n(1),n(2),n(3),n(4),n(5)),(match expected_states{1109=>1055,1055=>1022,1022=>1019,_=>1011},expected_states,21,shape_count,wall_count));end=true;},_=>panic!("Unexpected source fluid runtime profile row {l}")
        }}assert!(end);assert_eq!((states,inputs,dyns,data.shapes.len(),matrix),(expected_states,33,105,shape_count,wall_count));for raw in 17647..=17654{assert_eq!(data.raw[raw].is_some(),expected_states>=1019);}for raw in [2365,2368,2369]{assert_eq!(data.raw[raw].is_some(),expected_states>=1022);}for raw in [38,39,151,152,153].into_iter().chain(379..=406){assert_eq!(data.raw[raw].is_some(),expected_states>=1055);}for raw in [36,37].into_iter().chain(148..=150).chain(183..=185).chain(219..=221).chain(246..=248).chain(351..=378).chain(11628..=11639){assert_eq!(data.raw[raw].is_some(),expected_states==1109);}if verify{for(raw,p,shape)in pending_dynamic{let b=RuntimeBlock{native:crate::source_catalog::BLOCK_BASE+raw,raw};let actual=dynamic_collision(b,p);let expected=&data.shapes[shape].boxes;match actual{Some(a)=>{assert_eq!(expected.len(),1);for k in 0..6{assert!((a[0][k]-expected[0][k]).abs()<=1e-12,"Original dynamic collision {raw} {p:?} coord{k}: {} != {}",a[0][k],expected[0][k]);}},None=>assert!(expected.is_empty())}}assert_eq!(comps,comparable);println!("source_runtime_collision_profiles={expected_states} shape_dedup={shape_count} dynamic_positions=105 exact_merged_wall_pairs={wall_count} actual_source_wall_comparable={comparable}");}data
    }
    fn profile(&self,b:RuntimeBlock)->&RuntimeProfile{self.raw[b.raw as usize].as_ref().unwrap_or_else(||panic!("Original runtime fluid profile missing raw {} Native {}",b.raw,b.native))}
}
fn installed()->&'static ProfileSet{static SOURCE:std::sync::OnceLock<ProfileSet>=std::sync::OnceLock::new();SOURCE.get_or_init(||{
    use sha2::{Sha256,Digest};
    #[cfg(test)]let override_path=std::env::var_os("XYO_SOURCE_FLUID_RUNTIME_PROFILE").map(std::path::PathBuf::from);
    #[cfg(not(test))]let override_path:Option<std::path::PathBuf>=None;
    let p=override_path.unwrap_or_else(||std::env::current_exe().unwrap().parent().unwrap().join("source-data/fluid-runtime-2641/source-fluid-runtime-profile.tsv"));
    let raw=std::fs::read(p).expect("Exact source fluid runtime profile required");assert_eq!(format!("{:X}",Sha256::digest(&raw)),SHA);ProfileSet::parse(std::str::from_utf8(&raw).unwrap(),false,1109)
})}
pub fn profile(b:RuntimeBlock)->&'static RuntimeProfile{let p=installed().profile(b);assert_eq!(p.liquid,b.liquid(),"Original contained fluid state {}",b.raw);p}
// The original Shapes.mergedFaceOccludes checks shape identity, then actual
// discrete first/last SliceShape indices. Reconstructing those slices from
// occupied AABBs is not equivalent (internal grid padding can change a face).
// Use the exact original Java face signatures + source face-pair table. The
// independent source oracle additionally checked all662 unique signatures
// across all six directions (2,629,464 actual original source comparisons).
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]struct Signature{full:bool,faces:[usize;6]}
struct BoundarySet{statics:Vec<Signature>,dynamic:std::collections::BTreeMap<(u32,u8,u8),Signature>,pairs:Vec<bool>}
const LEGACY_BOUNDARY_SHA:&str="87DDF7ED13B955D5C2D0B26125D0F9E8A0D3C4BD1E8ACC225DBC62BAC2299C25";
const BOUNDARY_SHA:&str="711C3831CF9B91178117BCFD1BF61B623E877FFA9DEAED6CE9EFC62A7BAE2D45";
fn nibble(p:Pos)->(u8,u8){let h=crate::render::block_render_seed((p.0,0,p.2));((h&15)as u8,((h>>8)&15)as u8)}
impl BoundarySet{
    fn parse(raw:&str)->Self{
        let mut set=Self{statics:Vec::new(),dynamic:std::collections::BTreeMap::new(),pairs:Vec::new()};let mut faces=0;let mut unique=std::collections::BTreeSet::new();let mut end=false;
        for l in raw.lines(){let v=l.split('\t').collect::<Vec<_>>();let n=|i:usize|v[i].parse::<usize>().unwrap();let flag=|i:usize|v[i].parse::<bool>().unwrap();let sig=|i:usize|Signature{full:flag(i),faces:std::array::from_fn(|j|n(i+j+1))};match v[0]{
            "S"=>{assert_eq!(n(1),set.statics.len());assert_eq!(v.len(),9);let s=sig(2);unique.insert(s);set.statics.push(s);},
            "D"=>{assert_eq!(v.len(),13);let p=(v[4].parse().unwrap(),0,v[5].parse().unwrap());let nibbles=(n(2)as u8,n(3)as u8);assert!(nibbles.0<16&&nibbles.1<16);assert_eq!(nibble(p),nibbles,"Source dynamic exact position seed");let s=sig(6);unique.insert(s);assert!(set.dynamic.insert((n(1)as u32,nibbles.0,nibbles.1),s).is_none());},
            "F"=>{assert_eq!(n(1),faces);assert!(n(2)==0||v.len()==3+n(2));for b in &v[3..3+n(2)]{assert_eq!(b.split(',').map(|x|x.parse::<f64>().unwrap()).count(),6);}faces+=1;},
            "W"=>{assert_eq!(set.pairs.len(),n(1)*456+n(2));set.pairs.push(flag(3));},
            "END"=>{assert_eq!((n(1),n(2),n(3),n(4),n(5)),(110,5376,456,662,2629464));end=true;},_=>panic!("Unexpected source fluid boundary slice row {l}")
        }}assert!(end);assert_eq!((set.statics.len(),set.dynamic.len(),faces,unique.len(),set.pairs.len()),(110,5376,456,662,456*456));assert!(unique.iter().all(|s|s.faces.iter().all(|&f|f<faces)));set
    }
    fn signature(&self,b:RuntimeBlock,p:Pos,profile:&RuntimeProfile)->Signature{if profile.dynamic{let(x,z)=nibble(p);*self.dynamic.get(&(b.raw,x,z)).unwrap_or_else(||panic!("Exact source dynamic fluid collision absent {} {x} {z}",b.raw))}else{self.statics[profile.shape]}}
    fn pass(&self,a:Signature,b:Signature,d:Direction)->bool{!a.full&&!b.full&&self.pairs[a.faces[d as usize]*456+b.faces[d.opposite()as usize]]}
}
fn boundary_installed()->&'static BoundarySet{static SOURCE:std::sync::OnceLock<BoundarySet>=std::sync::OnceLock::new();SOURCE.get_or_init(||{
    use sha2::{Sha256,Digest};
    #[cfg(test)]let override_path=std::env::var_os("XYO_SOURCE_FLUID_BOUNDARY_SLICE").map(std::path::PathBuf::from);
    #[cfg(not(test))]let override_path:Option<std::path::PathBuf>=None;
    let p=override_path.unwrap_or_else(||std::env::current_exe().unwrap().parent().unwrap().join("source-data/fluid-runtime-2641/source-fluid-boundary-slice.tsv"));let raw=std::fs::read(p).expect("Exact original fluid boundary-slice source required");assert_eq!(format!("{:X}",Sha256::digest(&raw)),BOUNDARY_SHA);BoundarySet::parse(std::str::from_utf8(&raw).unwrap())
})}
pub fn wall(a:RuntimeBlock,p:Pos,b:RuntimeBlock,q:Pos,d:Direction)->bool{
    let source=installed();let boundary=boundary_installed();let(ap,bp)=(source.profile(a),source.profile(b));boundary.pass(boundary.signature(a,p,ap),boundary.signature(b,q,bp),d)
}
#[test]fn source_fluid_runtime_collision_profile_when_supplied(){let Ok(path)=std::env::var("XYO_SOURCE_FLUID_RUNTIME_PROFILE")else{return};use sha2::{Sha256,Digest};let data=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&data)),SHA);let source=std::str::from_utf8(&data).unwrap();let old=std::fs::read(std::env::var("XYO_SOURCE_FLUID_RUNTIME_PROFILE_LEGACY").expect("Exact historical original fluid profile required")).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&old)),LEGACY_SHA);let legacy=std::str::from_utf8(&old).unwrap();let mid=std::fs::read(std::env::var("XYO_SOURCE_FLUID_RUNTIME_PROFILE_1019").expect("Exact original1019 profile required")).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&mid)),LEGACY_1019_SHA);let previous=std::str::from_utf8(&mid).unwrap();let added=|line:&str|line.starts_with("B\t")&&line.split('\t').nth(1).and_then(|v|v.parse::<u32>().ok()).is_some_and(|raw|(17647..=17654).contains(&raw));assert_eq!(previous.lines().filter(|l|added(l)).count(),8);assert_eq!(previous.lines().filter(|l|!added(l)&&!l.starts_with("END\t")).collect::<Vec<_>>(),legacy.lines().filter(|l|!l.starts_with("END\t")).collect::<Vec<_>>());let _history=ProfileSet::parse(legacy,true,1011);let prior=ProfileSet::parse(previous,true,1019);assert!(prior.shapes[1].full);let dry=|line:&str|line.starts_with("B\t")&&line.split('\t').nth(1).and_then(|v|v.parse::<u32>().ok()).is_some_and(|raw|[2365,2368,2369].contains(&raw));let old1022=std::fs::read(std::env::var("XYO_SOURCE_FLUID_RUNTIME_PROFILE_1022").expect("Exact original1022 profile required")).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&old1022)),LEGACY_1022_SHA);let prior1022=std::str::from_utf8(&old1022).unwrap();assert_eq!(prior1022.lines().filter(|l|dry(l)).count(),3);assert_eq!(prior1022.lines().filter(|l|!dry(l)&&!l.starts_with("END\t")).collect::<Vec<_>>(),previous.lines().filter(|l|!l.starts_with("END\t")).collect::<Vec<_>>());let _prior1022=ProfileSet::parse(prior1022,true,1022);let acacia=|l:&str|l.starts_with("B\t")&&l.split('\t').nth(1).and_then(|v|v.parse::<u32>().ok()).is_some_and(|raw|matches!(raw,38|39|151..=153|379..=406));let old1055=std::fs::read(std::env::var("XYO_SOURCE_FLUID_RUNTIME_PROFILE_1055").expect("Exact original1055 profile required")).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&old1055)),LEGACY_1055_SHA);let prior1055=std::str::from_utf8(&old1055).unwrap();assert_eq!(prior1055.lines().filter(|l|acacia(l)).count(),33);assert_eq!(prior1055.lines().filter(|l|!acacia(l)&&!l.starts_with("END\t")).collect::<Vec<_>>(),prior1022.lines().filter(|l|!l.starts_with("END\t")).collect::<Vec<_>>());let b_rows=source.lines().filter(|l|l.starts_with("B\t")).map(|l|{let v=l.split('\t').collect::<Vec<_>>();(v[1].parse::<u32>().unwrap(),v)}).collect::<std::collections::BTreeMap<_,_>>();for raw in 379..=406{assert_eq!(&b_rows[&raw][4..],&b_rows[&(raw-112)][4..]);}let old_profile=ProfileSet::parse(prior1055,true,1055);let jungle=|raw:u32|matches!(raw,36|37|148..=150|183..=185|219..=221|246..=248|351..=378|11628..=11639);let old_subset=|l:&str|{let v=l.split('\t').collect::<Vec<_>>();match v[0]{"B"=>!jungle(v[1].parse().unwrap()),"S"=>v[1].parse::<usize>().unwrap()<98,"W"=>v[1].parse::<usize>().unwrap()<98&&v[2].parse::<usize>().unwrap()<98,"END"=>false,_=>true}};assert_eq!(source.lines().filter(|l|old_subset(l)).collect::<Vec<_>>(),prior1055.lines().filter(|l|!l.starts_with("END\t")).collect::<Vec<_>>());assert_eq!(b_rows.keys().filter(|&&raw|jungle(raw)).count(),54);for raw in 351..=378{assert_eq!(&b_rows[&raw][4..],&b_rows[&(raw-84)][4..]);}let data=ProfileSet::parse(source,true,1109);println!("source_fluid_runtime1109_historical1055_exact_new54_jungle_cocoa_shapes110_wall72600=true");assert!(data.shapes[1].full&&data.shapes[0].boxes.is_empty());println!("source_fluid_runtime1019_historical1011_rows_and98_shapes_57624_wall_pairs_exact_new8_cracking_ice_full_identity=true");println!("source_fluid_runtime1022_historical1019_and1011_exact_new3_dry_vegetation_empty_shape_washed=true");println!("source_fluid_runtime1055_historical1022_exact_new33_acacia_leaf28_oak_peer_and_sapling_wash_exact=true");let boundary=boundary_installed();let old_boundary=std::fs::read(std::env::var("XYO_SOURCE_FLUID_BOUNDARY_SLICE_1055").expect("Exact previous boundary source required")).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&old_boundary)),LEGACY_BOUNDARY_SHA);let new_boundary=std::fs::read(std::env::var("XYO_SOURCE_FLUID_BOUNDARY_SLICE").unwrap()).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&new_boundary)),BOUNDARY_SHA);assert_eq!(std::str::from_utf8(&new_boundary).unwrap().lines().filter(|l|!l.starts_with("END\t")&&!(l.starts_with("S\t")&&l.split('\t').nth(1).unwrap().parse::<usize>().unwrap()>=98)).collect::<Vec<_>>(),std::str::from_utf8(&old_boundary).unwrap().lines().filter(|l|!l.starts_with("END\t")).collect::<Vec<_>>());
    let dirs=[Direction::Down,Direction::Up,Direction::North,Direction::South,Direction::West,Direction::East];for a in 0..110{for b in 0..110{for d in dirs{if a<98&&b<98{assert_eq!(boundary.pass(boundary.statics[a],boundary.statics[b],d),old_profile.wall_matrix[(a*98+b)*6+d as usize]);}assert_eq!(boundary.pass(boundary.statics[a],boundary.statics[b],d),data.wall_matrix[(a*110+b)*6+d as usize],"Original static collision cross-source profile {a}/{b}/{d:?}")}}}
    // Verify exact original dynamic lookup at the independent profile anchor
    // and all sampled positions (not merely its geometric occupied AABBs).
    let p=std::env::var("XYO_SOURCE_FLUID_RUNTIME_PROFILE").unwrap();let src=std::fs::read_to_string(p).unwrap();let mut samples=0;
    for l in src.lines(){let v=l.split('\t').collect::<Vec<_>>();if v[0]!="P"{continue}let raw=v[1].parse::<u32>().unwrap();let b=RuntimeBlock{native:crate::source_catalog::BLOCK_BASE+raw,raw};let p=(v[2].parse().unwrap(),v[3].parse().unwrap(),v[4].parse().unwrap());let profile=data.profile(b);assert!(profile.dynamic);assert_eq!(boundary.signature(b,p,profile),boundary.statics[v[5].parse::<usize>().unwrap()],"Original dynamic boundary at {p:?} raw{raw}");samples+=1;}
    assert_eq!(samples,105);println!("source_fluid_boundary_static_crosscheck=72600 dynamic_position_samples=105 source_dynamic_nibbles=5376 exact_source_face_pairs=207936 unique_source_signatures=662");println!("source_fluid_boundary_static_crosscheck=57624 dynamic_position_samples=105 source_dynamic_nibbles=5376 exact_source_face_pairs=207936 unique_source_signatures=662");
}
pub fn installed_profile_counts()->(usize,usize,usize,usize){let p=installed();let b=boundary_installed();(p.raw.iter().filter(|v|v.is_some()).count(),p.shapes.len(),b.dynamic.len(),b.pairs.len())}

/// Exact original collision-shape extents for the already-supported static
/// fluid neighbourhood registry, with client-loaded fence/stair state aliases.
/// Unsupported dynamic source geometry is not reconstructed here.
pub fn client_fluid_collision_extents(w:&crate::world::World,p:Pos,b:crate::world::NativeId)->Option<([f64;3],[f64;3])>{use crate::{world,source_catalog,palette};let cat=source_catalog::installed().ok()?;let raw=if let Some((f,top))=world::stair_state(b){let s=palette::game_state(b);let mut props=s.properties.clone();props.insert("shape".into(),world::SHAPES[w.client_stair_shape(p,f,top)].into());cat.source_block_id(&palette::State::new(&s.name,props).ok()?)?-source_catalog::BLOCK_BASE}else if crate::wet_fence_stairs::is_fence(b){let s=palette::game_state(b);let mut props=s.properties.clone();let mask=w.client_fence_mask(p);for(i,d)in world::FACING.iter().enumerate(){props.insert((*d).into(),(mask&(1<<i)!=0).to_string());}cat.source_block_id(&palette::State::new(&s.name,props).ok()?)?-source_catalog::BLOCK_BASE}else if b>=source_catalog::BLOCK_BASE{b-source_catalog::BLOCK_BASE}else{cat.source_block_id(palette::game_state(b))?-source_catalog::BLOCK_BASE};let data=installed();let profile=data.raw.get(raw as usize)?.as_ref()?;let dynamic;let boxes=if profile.dynamic{dynamic=dynamic_collision(RuntimeBlock{native:b,raw},p)?;&dynamic[..]}else{&data.shapes[profile.shape].boxes[..]};let(mut min,mut max)=([f64::INFINITY;3],[f64::NEG_INFINITY;3]);for b in boxes{for i in 0..3{min[i]=min[i].min(b[i]);max[i]=max[i].max(b[i+3]);}}Some((min,max))}
