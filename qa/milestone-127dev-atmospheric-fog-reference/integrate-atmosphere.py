from pathlib import Path
import shutil
q=Path('qa/milestone-127dev-atmospheric-fog-reference')
for a,b in [('atmospheric-math-stage.rs','atmosphere.rs'),('fog-gl-stage.rs','fog_gl.rs'),('fog-shader-qa-stage.rs','fog_shader_qa.rs')]:
 shutil.copyfile(q/a,Path('src')/b)
def edit(path, pairs):
 p=Path(path);s=p.read_text(encoding='utf-8')
 for a,b in pairs:
  if s.count(a)!=1:raise Exception((path,a[:150],s.count(a)))
  s=s.replace(a,b)
 p.write_text(s,encoding='utf-8')
edit('src/main.rs',[
 ('mod cloud_gl;','mod cloud_gl;\nmod atmosphere;\nmod fog_gl;\nmod fog_shader_qa;'),
 ('report = reference.inventory()?;','report = reference.inventory()?;\n            if let Some(dir)=cfg.proof.as_ref(){fog_shader_qa::verify(&mut reference,dir)?;}'),
 ('renderer.load_clouds(assets)?;','renderer.load_clouds(assets)?;\n            renderer.load_source_fog()?;'),
 ('renderer.fov = options.fov as f64;\n        // Focused','renderer.fov = options.fov as f64;\n        renderer.set_improved_fog(options.improved_fog);\n        // Focused'),
 ('    cloud_probe: cloud::CloudProbe,','    cloud_probe: cloud::CloudProbe,\n    rain_fog: atmosphere::RainFog,'),
 ('cloud_probe: cloud::CloudProbe::new(),','cloud_probe: cloud::CloudProbe::new(),\n            rain_fog: atmosphere::RainFog{multiplier:0.},'),
 ('self.refresh_camera_at(renderer, w, p, p, env, sky, moon, partial)','self.refresh_camera_at(renderer, w, p, p, env, sky, moon, partial, 1.)'),
 ('        camera: &Player,\n        env: &environment::Environment,\n        sky: &environment::SkyEnvironment,\n        moon: &stars::MoonTimeline,\n        partial: f32,','        camera: &Player,\n        env: &environment::Environment,\n        sky: &environment::SkyEnvironment,\n        moon: &stars::MoonTimeline,\n        partial: f32,\n        frame_delta_ticks:f32,'),
 ('                            (water_accumulator / 0.05).clamp(0., 1.) as f32,\n                        )?;', '                            (water_accumulator / 0.05).clamp(0., 1.) as f32,\n                            (elapsed*20.) as f32,\n                        )?;'),
 ('renderer.set_proof_sky(Some(visual), moon.phase(t), rain);','''renderer.set_proof_sky(Some(visual), moon.phase(t), rain);
        let eye=camera.eye();
        let cell=eye.map(|v|v.floor() as i32);
        let b=w.get(cell[0],cell[1],cell[2]);
        let light=renderer.proof_levels((cell[0],cell[1],cell[2])).map(|(_,s)|s).unwrap_or(15);
        let precip=renderer.source_has_precipitation(w,cell)?;
        self.rain_fog.update(rain,light,precip,frame_delta_ticks);
        if world::fluid_state(b).is_none() && b!=POWDER_SNOW {
            let ranges=self.rain_fog.ranges(3,128,0.,1024.,512.,2048.,false);
            let input=atmosphere::AtmosphericInput{fog:visual.fog,sky:visual.sky,sunset:visual.sunset,angle:visual.angles[0],forward_x:camera.direction()[0],sky_end:512.,render_chunks:3,rain,thunder};
            let color=input.world_color(eye[1],w.min_y(),!w.has_source_terrain(),0.);
            renderer.set_atmosphere(Some(atmosphere::AtmosphericFrame{color,ranges,sky_occluder:if eye[1] < w.min_y() as f32{[15.,10.]}else{[-1.,-8.]}}));
        }else{renderer.set_atmosphere(None);}
''')])
edit('src/startup.rs',[
 ('    pub discrete_scroll: bool,','    pub discrete_scroll: bool,\n    pub improved_fog:bool,'),
 ('            discrete_scroll: false,','            discrete_scroll: false,\n            improved_fog:true,'),
 ('out.discrete_scroll = v["discrete_scroll"].as_bool().unwrap_or(false);','out.discrete_scroll = v["discrete_scroll"].as_bool().unwrap_or(false);\n            out.improved_fog = v["improved_fog"].as_bool().unwrap_or(true);'),
 ('"discrete_scroll":self.discrete_scroll}', '"discrete_scroll":self.discrete_scroll,"improved_fog":self.improved_fog}')])
edit('src/render.rs',[
 ('    clouds: Option<crate::cloud::CloudRuntime>,','    clouds: Option<crate::cloud::CloudRuntime>,\n    fog_gl:Option<crate::fog_gl::FogGl>,\n    atmospheric:Option<crate::atmosphere::AtmosphericFrame>,\n    improved_fog:bool,'),
 ('                clouds: None,','                clouds: None,\n                fog_gl:None, atmospheric:None, improved_fog:true,'),
 ('    pub unsafe fn load_clouds(','''    pub unsafe fn load_source_fog(&mut self)->Result<(),String>{self.fog_gl=Some(unsafe{crate::fog_gl::FogGl::new()?});Ok(())}
    pub fn set_atmosphere(&mut self,frame:Option<crate::atmosphere::AtmosphericFrame>){self.atmospheric=frame}
    pub fn set_improved_fog(&mut self,on:bool){self.improved_fog=on}
    pub fn source_has_precipitation(&self,w:&World,p:[i32;3])->Result<bool,String>{
       let Some(a)=self.weather_assets.as_ref() else{return Ok(false)};
       let name=w.source_biome(p[0],p[1],p[2]).unwrap_or_else(||"minecraft:plains".to_owned());
       Ok(!matches!(a.profiles.sample(&name,p)?.1, crate::worldgen::Precipitation::None))
    }
    pub unsafe fn load_clouds('''),
 ('        self.proof_lighting = lights;','        self.proof_lighting = lights;\n        self.atmospheric=None;'),
 ('let bg = self.proof_sky.map(|s| s.sky).unwrap_or([0.51, 0.73, 0.94]);','let frame=self.atmospheric;\n            let bg = frame.map(|f|[f.color[0],f.color[1],f.color[2]]).or_else(||self.proof_sky.map(|s|s.sky)).unwrap_or([0.51,0.73,0.94]);'),
 ('let fog = self\n                .proof_sky','let fog = self\n                .proof_sky'),
 ('if self.clouds.as_ref().is_some_and(|c| c.position.is_some()) {','let projection=crate::cloud::source_gl_projection(3,128,self.fov as f32,width,height);\n            if frame.is_some() || self.clouds.as_ref().is_some_and(|c| c.position.is_some()) {'),
 ('let m = crate::cloud::source_gl_projection(3, 128, self.fov as f32, width, height);\n                glLoadMatrixf(m.as_ptr());','glLoadMatrixf(projection.as_ptr());'),
 ('self.draw_celestials(sky);','''if let (Some(f),Some(gl))=(frame,&self.fog_gl){gl.sky_disc(f,sky.sky);}
                self.draw_celestials(sky);
                if let (Some(f),Some(gl))=(frame,&self.fog_gl){gl.sky_occluder(f,projection,p.pitch,p.yaw);if self.improved_fog{gl.capture_sky(width,height);}}
'''),
 ('// Native terrain quads are wound clockwise as seen from the exterior.','if let (Some(f),Some(gl))=(frame,&self.fog_gl){gl.terrain_begin(f,eye,self.improved_fog);}\n            // Native terrain quads are wound clockwise as seen from the exterior.'),
 ('            glDisableClientState(GL_VERTEX_ARRAY);\n            glDisableClientState(GL_TEXTURE_COORD_ARRAY);','            if let (Some(_),Some(gl))=(frame,&self.fog_gl){gl.terrain_end();glEnable(GL_FOG);}\n            glDisableClientState(GL_VERTEX_ARRAY);\n            glDisableClientState(GL_TEXTURE_COORD_ARRAY);'),
 ('                if !cells.is_empty() {\n                    let _ = Self::render_fluid_cells(','                if !cells.is_empty() {\n                    if let (Some(f),Some(gl))=(frame,&self.fog_gl){gl.terrain_begin(f,eye,self.improved_fog);}\n                    let _ = Self::render_fluid_cells('),
 ('                        Some(w),\n                    );\n                }\n            }\n            // Source executeClassicTransparency','                        Some(w),\n                    );\n                    if let (Some(_),Some(gl))=(frame,&self.fog_gl){gl.terrain_end();}\n                }\n            }\n            // Source executeClassicTransparency'),
 ('glScalef(0.4, 0.4, 0.4 * sky.sunset[3]);','let scale=if self.atmospheric.is_some(){1.}else{0.4};glScalef(scale,scale,scale*sky.sunset[3]);'),
 ('glTranslatef(0., 40., 0.);\n                    glScalef(size, size, size);','let scale=if self.atmospheric.is_some(){2.5}else{1.};glTranslatef(0.,40.*scale,0.);glScalef(size*scale,size*scale,size*scale);'),
 ('glScalef(0.4, 0.4, 0.4);','let scale=if self.atmospheric.is_some(){1.}else{0.4};glScalef(scale,scale,scale);')])
