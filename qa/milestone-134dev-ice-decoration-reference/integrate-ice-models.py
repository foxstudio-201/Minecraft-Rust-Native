from pathlib import Path
import shutil
q=Path(__file__).resolve().parent
def edit(p,pairs):
 p=Path(p);s=p.read_text()
 for a,b,n in pairs:
  assert s.count(a)==n,(p,a[:120],s.count(a),n);s=s.replace(a,b)
 p.write_text(s)
shutil.copyfile(q/'ice-stage.rs',Path('src/ice_decor.rs'))
edit('src/main.rs',[('mod springs;', 'mod springs;\nmod ice_decor;',1),('source_profiles=301','source_profiles=321',1)])
edit('src/world.rs',[
 ('pub const MAX_STATE: u8 = 160;', '''pub const SNOW_START:u8=161;pub const SNOW_END:u8=168;
pub const CRYSTAL_START:u8=169;pub const CRYSTAL_END:u8=180;
pub const MAX_STATE:u8=180;
pub const CRYSTAL_FACING:[&str;6]=["north","east","south","west","up","down"];
pub fn snow_layer(b:u8)->Option<u8>{(SNOW_START..=SNOW_END).contains(&b).then(||b-SNOW_START+1)}
pub fn crystal_id(f:usize,wet:bool)->u8{CRYSTAL_START+(f as u8)*2+u8::from(wet)}
pub fn crystal_state(b:u8)->Option<(usize,bool)>{(CRYSTAL_START..=CRYSTAL_END).contains(&b).then(||(((b-CRYSTAL_START)/2)as usize,(b-CRYSTAL_START)%2!=0))}
pub fn ice_decor_state(b:u8)->bool{snow_layer(b).is_some()||crystal_state(b).is_some()}
pub fn crystal_box(f:usize)->Box3{match f {
 0=>([0.1875,0.1875,0.5625],[0.8125,0.8125,1.]),
 1=>([0.,0.1875,0.1875],[0.4375,0.8125,0.8125]),
 2=>([0.1875,0.1875,0.],[0.8125,0.8125,0.4375]),
 3=>([0.5625,0.1875,0.1875],[1.,0.8125,0.8125]),
 4=>([0.1875,0.,0.1875],[0.8125,0.4375,0.8125]),
 5=>([0.1875,0.5625,0.1875],[0.8125,1.,0.8125]),
 _=>unreachable!()
}}''',1),
 ('    if wet_slab(b) {\n        Some((crate::fluid::FluidKind::Water, 0))','    if wet_slab(b)||crystal_state(b).is_some_and(|(_,wet)|wet) {\n        Some((crate::fluid::FluidKind::Water, 0))',1),
 ('        b if farmland(b) => Some(([0.; 3], [1., 0.9375, 1.])),','        b if farmland(b) => Some(([0.; 3], [1., 0.9375, 1.])),\n        b if snow_layer(b).is_some()=>Some(([0.;3],[1.,snow_layer(b).unwrap()as f32/8.,1.])),\n        b if crystal_state(b).is_some()=>Some(crystal_box(crystal_state(b).unwrap().0)),',1),
 ('        || b == POWDER_SNOW\n        || b == FENCE','        || b == POWDER_SNOW\n        || crystal_state(b).is_some()\n        || b == FENCE',1),
 ('    match b {\n        b if farmland(b) => match face {','    match b {\n        b if snow_layer(b).is_some()=>match face{2=>snow_layer(b)==Some(8),3=>true,_=>range.1<=snow_layer(b).unwrap()as f32/8.},\n        b if farmland(b) => match face {',1),
 ('        match b {\n            FENCE => return Some(format!("oak_fence/{}", self.fence_mask(p))),','        match b {\n            b if snow_layer(b).is_some()=>return Some(format!("snow/{}",snow_layer(b).unwrap())),\n            b if crystal_state(b).is_some()=>{let(f,_)=crystal_state(b).unwrap();return Some(format!("ice_crystal/{}",CRYSTAL_FACING[f]))},\n            FENCE => return Some(format!("oak_fence/{}", self.fence_mask(p))),',1),
 ('    pub fn solid_body(&self, x: f32, y: f32, z: f32) -> bool {','''    pub fn collision_boxes(&self,p:Pos)->[Option<Box3>;8]{
       let b=self.get(p.0,p.1,p.2);
       if let Some(n)=snow_layer(b){let mut out=[None;8];if n>1{out[0]=Some(([0.;3],[1.,(n-1)as f32/8.,1.]))}out}else{self.boxes(p)}
    }
    pub fn solid_body(&self, x: f32, y: f32, z: f32) -> bool {''',1),
 ('self.boxes((bx, by, bz)).into_iter().flatten()', 'self.collision_boxes((bx, by, bz)).into_iter().flatten()',1),
 ])
edit('src/collision.rs',[('.boxes((x, y, z))','.collision_boxes((x,y,z))',1)])
edit('src/falling.rs',[('w.boxes((b.x, y, b.z))','w.collision_boxes((b.x,y,b.z))',1)])
edit('src/palette.rs',[
 ('                    POWDER_SNOW => ("powder_snow", props(&[])),','''                    POWDER_SNOW => ("powder_snow", props(&[])),
                    b if snow_layer(b).is_some()=>("snow",BTreeMap::from([("layers".into(),snow_layer(b).unwrap().to_string())])),
                    b if crystal_state(b).is_some()=>{let(f,wet)=crystal_state(b).unwrap();("ice_crystal",props(&[("facing",CRYSTAL_FACING[f]),("waterlogged",if wet{"true"}else{"false"})]))},''',1)
 ])
edit('src/assets.rs',[
 ('    let mut models = BTreeMap::new();\n    for (key, name, p) in cases {','''    for layers in 1..=8 {cases.push((format!("snow/{layers}"),"snow",BTreeMap::from([("layers".into(),layers.to_string())])));}
    for f in crate::world::CRYSTAL_FACING{cases.push((format!("ice_crystal/{f}"),"ice_crystal",props(&[("facing",f),("waterlogged","false")])));}
    let mut models = BTreeMap::new();
    for (key, name, p) in cases {''',1)
 ])
# Update exact runtime profile hashes only for new checkpoint; proof source data installed separately.
edit('src/lightblocks.rs',[
 ('16a42c5ae03ce2a53a06d4727973a8300095aacb3e3f1a7cdc998d66dc5f14a1','36337765f8447159f9468b3db6720a67b8198657070d48b2273866648c9324ce',1),
 ('9defd7d945a9d70dc8bad1aae5fea50da9f44ab88d96ef645d77a091ea7cf42e','3d3add1b15f43fd49eba175d544225641e44f6fb93d31d53d078f450453617d5',1),
 ])
edit('src/weather.rs',[
 ('3b1be73762d82e02c4d0080e4e2fbb733bfffee9f5494b2b923c3c053368d0b9','4a338fab55619800b6940a2f73276da22c541790a0bba18b3178d06c6f006a61',1),
 ('profiles.len() != 301','profiles.len() != 321',1),
 ('301 source predicates','321 source predicates',1)
 ])


