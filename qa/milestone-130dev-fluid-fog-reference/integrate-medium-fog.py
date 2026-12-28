from pathlib import Path
import shutil,re
q=Path('qa/milestone-130dev-fluid-fog-reference')
for a,b in [('fluid-fog-stage.rs','fluid_fog.rs'),('water-biome-stage.rs','water_biome.rs'),('fluid-visual-stage.rs','fluid_visual.rs')]:shutil.copyfile(q/a,Path('src')/b)
def edit(path,pairs):
 p=Path(path);s=p.read_text()
 for a,b,count in pairs:
  if s.count(a)!=count:raise Exception((str(p),a[:110],s.count(a),count))
  s=s.replace(a,b)
 p.write_text(s)
edit('src/main.rs',[
 ('mod fluid;','mod fluid;\nmod fluid_fog;\nmod fluid_visual;\nmod water_biome;',1),
 ('    rain_fog: atmosphere::RainFog,','    rain_fog: atmosphere::RainFog,\n    water_probe:water_biome::Probe,\n    water_cache:water_biome::WaterFogCache,',1),
 ('rain_fog: atmosphere::RainFog { multiplier: 0. },','rain_fog: atmosphere::RainFog { multiplier: 0. },water_probe:water_biome::Probe::new(),water_cache:water_biome::WaterFogCache::new(),',1),
 ('self.cloud_probe = cloud::CloudProbe::new();','self.cloud_probe = cloud::CloudProbe::new();self.water_probe=water_biome::Probe::new();',1),
 ('                        runtime.refresh_camera_at(\n','                        renderer.set_camera_aspect(width,height);\n                        runtime.refresh_camera_at(\n',1)])
# Actual player vision is transient client state, reset on spawn/reload as source LocalPlayer.
for p in Path('src').glob('*.rs'):
 s=p.read_text();inserts=[]
 for m in re.finditer(r'\bPlayer\s*\{',s):
  i=m.end()-1;depth=0;j=i
  while j<len(s):
   if s[j]=='{':depth+=1
   elif s[j]=='}':
    depth-=1
    if depth==0:break
   j+=1
  seg=s[i:j]
  if not re.match(r'\{\s*(?:[a-zA-Z_]\w*\s*:|\.\.)',seg):continue
  a=re.search(r'^(\s*)eye_water\s*:\s*[^,\n]+,|^(\s*)eye_water,',seg,re.M)
  if a and 'motion_position:' in seg and 'water_vision_ticks' not in seg:
    inserts.append((i+a.end(),'\n'+(a.group(1) or a.group(2))+'water_vision_ticks:0,'))
 for i,v in sorted(inserts,reverse=True):s=s[:i]+v+s[i:]
 p.write_text(s)
edit('src/world.rs',[
 ('    pub eye_water: bool,','    pub eye_water: bool,\n    // Original LocalPlayer transient water vision timing, intentionally not saved.\n    pub water_vision_ticks:u16,',1),
 ('        p.eye_water = pre.eye_water;','        p.eye_water = pre.eye_water;\n        p.water_vision_ticks=crate::fluid_fog::water_vision_tick(p.water_vision_ticks,pre.eye_water,false);',1)])
edit('src/environment.rs',[
 ('    biome_profiles: crate::biome_visual::BiomeVisualProfiles,','    biome_profiles: crate::biome_visual::BiomeVisualProfiles,\n    water_profiles:crate::water_biome::WaterFogProfiles,',1),
 ('            biome_profiles: crate::biome_visual::BiomeVisualProfiles::load(r)?,','            biome_profiles: crate::biome_visual::BiomeVisualProfiles::load(r)?,\n            water_profiles:crate::water_biome::WaterFogProfiles::load(r)?,',1),
 ('    pub fn sample_world(\n','    pub fn sample_water_fog(&self,w:&crate::world::World,cache:&mut crate::water_biome::WaterFogCache,camera:[f64;3])->Result<crate::water_biome::WaterProfile>{cache.sample(w,camera,&self.water_profiles)}\n    pub fn sample_world(\n',1)])
edit('src/render.rs',[
 ('    atmospheric: Option<crate::atmosphere::AtmosphericFrame>,','    atmospheric: Option<crate::atmosphere::AtmosphericFrame>,\n    medium:crate::fluid_fog::Medium,\n    camera_aspect:f64,',1),
 ('                atmospheric: None,','                atmospheric: None,medium:crate::fluid_fog::Medium::None,camera_aspect:1280./720.,',1),
 ('    pub fn set_atmosphere(&mut self, frame: Option<crate::atmosphere::AtmosphericFrame>) {','''    pub fn set_camera_aspect(&mut self,w:i32,h:i32){self.camera_aspect=w.max(1)as f64/h.max(1)as f64;}
    pub fn camera_aspect(&self)->f64{self.camera_aspect}
    pub fn set_camera_medium(&mut self,medium:crate::fluid_fog::Medium){self.medium=medium}
    pub fn camera_medium(&self)->crate::fluid_fog::Medium{self.medium}
    pub fn set_atmosphere(&mut self, frame: Option<crate::atmosphere::AtmosphericFrame>) {''',1),
 ('self.proof_sky = sky;\n        self.atmospheric = None;','self.proof_sky = sky;\n        self.atmospheric = None;self.medium=crate::fluid_fog::Medium::None;',1)])
p=Path('src/render.rs');s=p.read_text()
a=s.index('            if let Some(sky) = self.proof_sky {');b=s.index('            let mut cloud_oit = None;',a)
part=s[a:b];part=part.replace('if let Some(sky) = self.proof_sky {','if let Some(sky)=self.proof_sky.filter(|_|!matches!(self.medium,crate::fluid_fog::Medium::Lava|crate::fluid_fog::Medium::PowderSnow)){')
part=part.replace('''                    if self.improved_fog {
                        gl.capture_sky(width, height);
                    }
''','')
part+='''            if let (Some(_),Some(gl))=(frame,&self.fog_gl){if self.improved_fog{gl.capture_sky(width,height);}}
'''
s=s[:a]+part+s[b:];p.write_text(s)
# Source medium fog uses exactly the camera near-plane and current transient water vision.
p=Path('src/main.rs');s=p.read_text()
a=s.index('        let eye = camera.eye();',s.index('impl LiveEnvironment'));b=s.index('        Ok(())\n    }\n}',a)
part=s[a:b]
part=part.replace('        let b = w.get(cell[0], cell[1], cell[2]);','''        use fluid_fog::{Medium,FogCell};
        let medium=fluid_fog::camera_medium(eye.map(f64::from),camera.yaw,camera.pitch,renderer.fov as f32,renderer.camera_aspect(),|p|{
           let b=w.get(p[0],p[1],p[2]);let (medium,level)=if let Some((k,l))=world::contained_fluid(b){(if k==fluid::FluidKind::Water{Medium::Water}else{Medium::Lava},l)}else if b==POWDER_SNOW{(Medium::PowderSnow,0)}else{(Medium::None,0)};
           FogCell{medium,level,bottom_sturdy: w.occupied_mask((p[0],p[1],p[2]))&15==15}
        });
        renderer.set_camera_medium(medium);''')
part=part.replace('self.rain_fog.update(rain, light, precip, frame_delta_ticks);\n        if world::fluid_state(b).is_none() && b != POWDER_SNOW {','if medium==Medium::None{\n            self.rain_fog.update(rain,light,precip,frame_delta_ticks);')
part=part.replace('''        } else {
            renderer.set_atmosphere(None);
        }

        let cloud_environment = self''','''        }else{
            let v=if medium==Medium::Water{self.water_probe.sample(gt,partial,||sky.sample_water_fog(w,&mut self.water_cache,eye.map(f64::from)))?}else{water_biome::DEFAULT};
            let vision=fluid_fog::water_vision(p.water_vision_ticks,p.eye_water);
            let m=fluid_fog::medium_fog(medium,eye[1],w.min_y(),!w.has_source_terrain(),3,vision,false,false,v.color,v.start,v.end).ok_or("Source medium fog missing")?;
            let[a,b,c,d,e,f]=m.ranges;
            renderer.set_atmosphere(Some(atmosphere::AtmosphericFrame{color:m.color,ranges:atmosphere::FogRanges{environmental_start:a,environmental_end:b,distance_start:c,distance_end:d,sky_end:e,cloud_end:f},sky_occluder:if eye[1]<w.min_y()as f32{[15.,10.]}else if medium==Medium::Water{[40.,20.]}else{[-1.,-8.]}}));
        }

        let mut cloud_environment = self''')
part=part.replace('''        renderer.prepare_clouds(camera.eye().map(f64::from), gt, partial, cloud_environment)?;''','''        if let Some(f)=renderer.atmosphere_info(){cloud_environment[5]=f.ranges.cloud_end;}
        renderer.prepare_clouds(camera.eye().map(f64::from),gt,partial,cloud_environment)?;''')
assert 'Medium::None' in part and 'renderer.set_atmosphere(None)' not in part,s[a:b]
s=s[:a]+part+s[b:];p.write_text(s)
