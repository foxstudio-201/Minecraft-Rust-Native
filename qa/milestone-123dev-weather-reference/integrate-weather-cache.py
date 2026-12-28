from pathlib import Path
def read(f):return Path(f).read_text(encoding="utf-8")
def write(f,s):Path(f).write_text(s,encoding="utf-8")
f="src/weather.rs";s=read(f)
a=s.index("pub fn world_frame(");b=s.index("impl Weather {",a)
s=s[:a]+'''#[derive(Clone,Copy)]
struct WeatherColumnContext{kind:usize,x:i32,z:i32,bottom:i32,top:i32,light:u32}
pub struct WeatherColumnCache{
    camera_block:[i32;3],revision:u64,radius:i32,columns:Vec<WeatherColumnContext>,
    counts:[usize;2],skipped_none:usize,roof_skipped:usize
}
impl WeatherColumnCache{
    pub fn valid(&self,w:&crate::world::World,camera:[f32;3],radius:i32)->bool{
        self.camera_block==camera.map(|v|v.floor() as i32)&&self.revision==w.revision&&self.radius==radius
    }
    pub fn build(w:&crate::world::World,camera:[f32;3],radius:i32,assets:&crate::worldgen::PrecipitationProfiles,motion:&[bool],light:&crate::lightblocks::ProofLighting)->Result<Self,String>{
        use crate::worldgen::Precipitation;
        let camera_block=camera.map(|v|v.floor() as i32);let [cx,cy,cz]=camera_block;
        let mut cache=Self{camera_block,revision:w.revision,radius,columns:Vec::new(),counts:[0,0],skipped_none:0,roof_skipped:0};
        // Context is invariant until a block/eye voxel or light volume changes; UV,
        // positions and alpha still use the original source formulas every frame.
        for z in cz-radius..=cz+radius{for x in cx-radius..=cx+radius{
           let h=(w.min_y()..w.max_y()).rev().find(|&y|motion[w.get(x,y,z) as usize]).map_or(w.min_y(),|y|y+1);
           let bottom=(cy-radius).max(h);let top=(cy+radius).max(h);
           if top==bottom{cache.roof_skipped+=1;continue}
           let biome=w.source_biome(x,cy,z).unwrap_or_else(||"minecraft:plains".to_string());
           let (_,kind)=assets.sample(&biome,[x,cy,z])?;
           let kind=match kind{Precipitation::None=>{cache.skipped_none+=1;continue},Precipitation::Rain=>0,Precipitation::Snow=>1};
           let (b,s)=light.levels((x,cy.max(h),z));
           let packed=crate::lightdata::pack(b as u32,s as u32);
           cache.counts[kind]+=1;cache.columns.push(WeatherColumnContext{kind,x,z,bottom,top,light:packed});
        }}
        Ok(cache)
    }
    pub fn frame(&self,w:&crate::world::World,camera:[f32;3],partial:f32)->WeatherFrame{
        let (intensity,_)=w.weather.sample(partial);
        let mut frame=WeatherFrame{meshes:std::array::from_fn(|i|Vec::with_capacity(self.counts[i]*4)),counts:self.counts,skipped_none:self.skipped_none,roof_skipped:self.roof_skipped};
        let camera=camera.map(f64::from);
        for ctx in &self.columns{
            let (c,_)=column(ctx.kind==1,w.clock.game_time,ctx.x,ctx.z,ctx.bottom,ctx.top,ctx.light,partial);
            frame.meshes[ctx.kind].extend(c.mesh(camera,if ctx.kind==0{1.}else{0.8},self.radius,intensity));
        }
        frame
    }
}
impl WeatherFrame{
 pub fn fingerprint(&self)->u64{
    let mut hash=0xcbf29ce484222325u64;
    for m in &self.meshes{for v in m{
        for b in v.p.iter().chain(v.uv.iter()).map(|v|v.to_bits()).chain([v.color,v.light]){hash^=b as u64;hash=hash.wrapping_mul(0x100000001b3);}
    }}hash
 }
}
'''+s[b:]
write(f,s)
f="src/render.rs";s=read(f)
s=s.replace("    weather_frame: Option<crate::weather::WeatherFrame>,","    weather_frame: Option<crate::weather::WeatherFrame>,\n    weather_cache:Option<crate::weather::WeatherColumnCache>,")
s=s.replace("                weather_frame: None,","                weather_frame: None,\n                weather_cache:None,")
a=s.index("        self.weather_frame = Some(crate::weather::world_frame(");b=s.index("        Ok(())",a)
s=s[:a]+'''        let eye=p.eye();
        if self.weather_cache.as_ref().is_none_or(|c|!c.valid(w,eye,10)){
            self.weather_cache=Some(crate::weather::WeatherColumnCache::build(w,eye,10,&assets.profiles,&assets.motion_blocking,light)?);
        }
        self.weather_frame=Some(self.weather_cache.as_ref().unwrap().frame(w,eye,partial));
'''+s[b:]
s=s.replace("    pub fn weather_counts(&self)","    pub fn weather_fingerprint(&self)->Option<u64>{self.weather_frame.as_ref().map(|f|f.fingerprint())}\n    pub fn weather_counts(&self)")
s=s.replace("        self.proof_lighting = lights;\n        self.weather_frame = None;","        self.proof_lighting = lights;\n        self.weather_frame = None;\n        self.weather_cache=None;")
write(f,s)
f="src/main.rs";s=read(f)
a='''                        let rain_ms = start.elapsed().as_micros();
                        let wet = renderer.weather_counts();'''
b='''                        let rain_ms = start.elapsed().as_micros();
                        let wet = renderer.weather_counts();
                        let fingerprint=renderer.weather_fingerprint();
                        let start=Instant::now();
                        renderer.prepare_weather(&rain_scene,&rain_camera,0.37)?;
                        let cached_rain_us=start.elapsed().as_micros();
                        assert_eq!(renderer.weather_fingerprint(),fingerprint);'''
assert a in s;s=s.replace(a,b,1)
s=s.replace("rain_frame_us={rain_ms}\\n","rain_frame_us={rain_ms}\\ncached_rain_frame_us={cached_rain_us}\\nweather_cached_fingerprint_equal=true\\n")
write(f,s)
