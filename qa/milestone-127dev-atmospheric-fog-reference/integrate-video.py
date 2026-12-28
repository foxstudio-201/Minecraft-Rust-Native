from pathlib import Path
def edit(path,pairs):
 p=Path(path);s=p.read_text()
 for a,b,count in pairs:
  if s.count(a)!=count:raise Exception((path,a[:120],s.count(a),count))
  s=s.replace(a,b)
 p.write_text(s)
edit('src/startup.rs',[
 ('    pub improved_fog: bool,','    pub improved_fog: bool,\n    pub cloud_status:u8,\n    pub cloud_range:i32,',1),
 ('            improved_fog: true,','            improved_fog: true,cloud_status:2,cloud_range:128,',1),
 ('out.improved_fog = v["improved_fog"].as_bool().unwrap_or(true);','out.improved_fog = v["improved_fog"].as_bool().unwrap_or(true);\n            out.cloud_status=v["cloud_status"].as_u64().filter(|v|*v<=2).unwrap_or(2) as u8;\n            out.cloud_range=v["cloud_range"].as_i64().filter(|v|(2..=128).contains(v)).unwrap_or(128) as i32;',1),
 ('"improved_fog":self.improved_fog}', '"improved_fog":self.improved_fog,"cloud_status":self.cloud_status,"cloud_range":self.cloud_range}',1),
 ('    Mouse,\n}', '    Mouse,\n    Video(i32),\n}',1),
 ('SettingsTab::Controls => *tab = SettingsTab::Main,','SettingsTab::Controls | SettingsTab::Video(_) => *tab = SettingsTab::Main,',1),
 ('*tab = SettingsTab::Controls;\n            } else if held {','*tab = SettingsTab::Controls;\n            } else if edge && (Rect{i:w/2-154,j:90,w:150,h:20}).contains(mx,my){*tab=SettingsTab::Video(0);}\n            else if held {',1),
 ('        SettingsTab::Mouse => {\n            let s = Rect {','''        SettingsTab::Video(scroll)=>{
            let bottom=h-33;
            if my>=33&&my<bottom{
                for (r,key,_header) in video_rows(w,*scroll){
                    if !r.contains(mx,my){continue}
                    match key {
                        "options.improvedFog" if edge=>opt.improved_fog=!opt.improved_fog,
                        "options.renderClouds" if edge=>opt.cloud_status=(opt.cloud_status+1)%3,
                        "options.renderCloudsDistance" if held=>opt.cloud_range=2+(((mx-r.i-4)as f32/(r.w-8)as f32).clamp(0.,1.)*126.).round()as i32,
                        _=>{}
                    }
                }
            }
        }
        SettingsTab::Mouse => {
            let s = Rect {''',1),
 ('#[derive(Default)]\npub struct WheelState {','''// Source OptionsList rows, 25px item height; unsupported controls stay disabled.
const VIDEO_ROWS:[(&str,&str);20]=[
 ("options.video.display.header",""),
 ("options.fullscreen.exclusive.mode",""),
 ("options.framerateLimit","options.vsync"),
 ("options.inactivityFpsLimit","options.guiScale"),
 ("options.fullscreen","options.exclusiveFullscreen"),
 ("options.gamma","options.graphicsApi"),
 ("options.preferDXGIPresent.experimental",""),
 ("options.video.quality.header",""),
 ("options.graphics.preset",""),
 ("options.biomeBlendRadius","options.renderDistance"),
 ("options.prioritizeChunkUpdates","options.simulationDistance"),
 ("options.ao","options.renderClouds"),
 ("options.particles","options.mipmapLevels"),
 ("options.entityShadows","options.entityDistanceScaling"),
 ("options.accessibility.menu_background_blurriness","options.renderCloudsDistance"),
 ("options.cutoutLeaves","options.weatherRadius"),
 ("options.textureFiltering","options.maxAnisotropy"),
 ("options.improvedFog","options.improvedTransparency"),
 ("options.video.preferences.header",""),
 ("options.autosaveIndicator","options.vignette"),
];
fn video_rows(w:i32,scroll:i32)->Vec<(Rect,&'static str,bool)>{
 let mut rows=Vec::new();
 for(i,(a,b))in VIDEO_ROWS.into_iter().chain([("options.attackIndicator","options.chunkFade")]).enumerate(){
 let j=37+i as i32*25-scroll;
 let header=a.ends_with(".header");
 if header||b.is_empty()&&[1usize,8].contains(&i){rows.push((Rect{i:w/2-155,j,w:310,h:20},a,header));}
 else{rows.push((Rect{i:w/2-155,j,w:150,h:20},a,false));if !b.is_empty(){rows.push((Rect{i:w/2+5,j,w:150,h:20},b,false));}}
 }
 rows
}
pub fn settings_scroll(tab:&mut SettingsTab,height:i32,width:i32,delta:f64){
 if let SettingsTab::Video(scroll)=tab {
   let(_,h)=render::gui_dimensions(width,height);let max=(21*25+8-(h-66)).max(0);
   *scroll=(*scroll-(delta*12.5).round()as i32).clamp(0,max);
 }
}
#[test]fn source_video_options_connected_rows(){let mut o=NativeOptions::default();let mut tab=SettingsTab::Main;
 assert!(!settings_input(&mut o,&mut tab,1280,720,380,300,true,true));
 assert_eq!(tab,SettingsTab::Video(0));
 let(w,h)=render::gui_dimensions(1280,720);settings_scroll(&mut tab,720,1280,-100.);
 let SettingsTab::Video(s)=tab else{panic!()};
 let(r,_,_)=video_rows(w,s).into_iter().find(|(_,k,_)|*k=="options.improvedFog").unwrap();assert!(r.j>=33&&r.j+20<h-33);
 assert!(!settings_input(&mut o,&mut tab,1280,720,(r.i+r.w/2)*1280/w,(r.j+10)*720/h,true,true));assert!(!o.improved_fog);
}
#[derive(Default)]
pub struct WheelState {''',1),
 ('self.button(b, self.tr(k), i == 3, b.contains(mx, my));','self.button(b, self.tr(k), i == 2 || i == 3, b.contains(mx, my));',1),
 ('        if tab == SettingsTab::Main {','''        if let SettingsTab::Video(scroll)=tab {
           unsafe{self.draw_video_settings(opt,scroll,width,height,mouse,spin,in_game);}
           return;
        }
        if tab == SettingsTab::Main {''',1),
 ('    pub unsafe fn dispose(&self) {','''    unsafe fn draw_video_settings(&self,opt:NativeOptions,scroll:i32,width:i32,height:i32,mouse:(i32,i32),spin:f32,in_game:bool){
        unsafe{
        let(w,h)=render::gui_dimensions(width,height);let(mx,my)=(mouse.0*w/width.max(1),mouse.1*h/height.max(1));
        if !in_game{self.panorama(width,height,spin)}else{ortho(w,h);fill(Rect{i:0,j:0,w,h},[0.,0.,0.,0.65]);}
        menu_tile(self.background,Rect{i:0,j:0,w,h});
        self.font.centered(self.tr("options.videoTitle"),w/2,16,WHITE);
        glEnable(GL_SCISSOR_TEST);glScissor(0,33*height/h,width,((h-66)*height/h).max(1));
        for(r,key,header)in video_rows(w,scroll){
           if header{self.font.centered(self.tr(key),w/2,r.j+6,WHITE);continue}
           let enabled=matches!(key,"options.improvedFog"|"options.renderClouds"|"options.renderCloudsDistance");
           let hover=r.contains(mx,my)&&my>=33&&my<h-33;
           if key=="options.renderCloudsDistance"{
              slice(self.sliders[usize::from(hover)],r,3);let x=r.i+((r.w-8)as f32*(opt.cloud_range-2)as f32/126.).round()as i32;
              slice(self.sliders[2+usize::from(hover)],Rect{i:x,j:r.j,w:8,h:20},2);
              self.font.centered(&format!("{}: {}",self.tr(key),opt.cloud_range),r.i+r.w/2,r.j+6,WHITE);continue;
           }
           let label=match key{
             "options.improvedFog"=>format!("{}: {}",self.tr(key),self.tr(if opt.improved_fog{"options.on"}else{"options.off"})),
             "options.renderClouds"=>format!("{}: {}",self.tr(key),self.tr(["options.off","options.clouds.fast","options.clouds.fancy"][opt.cloud_status as usize])),
             "options.improvedTransparency"=>format!("{}: {}",self.tr(key),self.tr("options.off")),
             _=>self.tr(key).to_owned(),
           };
           self.button(r,&label,enabled,hover);
        }
        glDisable(GL_SCISSOR_TEST);
        whole(self.header,0.,31.,w as f32,2.);whole(self.footer,0.,(h-33)as f32,w as f32,2.);
        let done=option_done(w,h);self.button(done,self.tr("gui.done"),true,done.contains(mx,my));glFinish();
        }
    }
    pub unsafe fn dispose(&self) {''',1)])
edit('src/render.rs',[
 ('    improved_fog: bool,','    improved_fog: bool,\n    cloud_status:u8,\n    cloud_range:i32,',1),
 ('                improved_fog: true,','                improved_fog:true,cloud_status:2,cloud_range:128,',1),
 ('    pub fn set_improved_fog(&mut self, on: bool) {','''    pub fn set_cloud_settings(&mut self,status:u8,range:i32){self.cloud_status=status;self.cloud_range=range;if status==0{if let Some(c)=self.clouds.as_mut(){c.clear();}}}
    pub fn cloud_range(&self)->i32{self.cloud_range}
    pub fn set_improved_fog(&mut self, on: bool) {''',1),
 ('c.prepare(camera, game_time, partial, environment, 128, true)?;','if self.cloud_status==0{c.clear();}else{c.prepare(camera,game_time,partial,environment,self.cloud_range,self.cloud_status==2)?;}',1),
 ('crate::cloud::source_gl_projection(3, 128, self.fov as f32, width, height);','crate::cloud::source_gl_projection(3, self.cloud_range, self.fov as f32, width, height);',1)])
edit('src/main.rs',[
 ('renderer.fov = options.fov as f64;','renderer.fov=options.fov as f64;renderer.set_cloud_settings(options.cloud_status,options.cloud_range);renderer.set_improved_fog(options.improved_fog);',3),
 ('startup::SettingsTab::Controls => {\n                                        settings_tab = startup::SettingsTab::Main','startup::SettingsTab::Controls | startup::SettingsTab::Video(_) => {\n                                        settings_tab = startup::SettingsTab::Main',1),
 ('startup::SettingsTab::Controls => {\n                                    settings_tab = startup::SettingsTab::Main','startup::SettingsTab::Controls | startup::SettingsTab::Video(_) => {\n                                    settings_tab = startup::SettingsTab::Main',1),
 ('if page == startup::Page::Create && msg.message == WM_CHAR {','''if page==startup::Page::Options && msg.message==WM_MOUSEWHEEL{
                                let mut r=RECT::default();GetClientRect(hwnd,&mut r);
                                let delta=((msg.wParam>>16)as u16 as i16)as f64/120.;
                                startup::settings_scroll(&mut settings_tab,r.bottom-r.top,r.right-r.left,delta);
                            }
                            if page == startup::Page::Create && msg.message == WM_CHAR {''',1),
 ('if paused && options_open && l {','if paused&&options_open{for&(_,y)in &wheel_events{startup::settings_scroll(&mut settings_tab,height,width,y);}}\n                    if paused && options_open && l {',1),
 ('self.rain_fog.ranges(3, 128, 0., 1024., 512., 2048., false);','self.rain_fog.ranges(3, renderer.cloud_range(), 0., 1024., 512., 2048., false);',1),
 ('                        cloud_gpu_proof(\n                            &mut renderer,','''                        // Same world, camera and tick for actual source fog branches.
                        atmosphere_gpu_proof(&mut renderer,dir,&source_scene,&source_camera)?;
                        cloud_gpu_proof(
                            &mut renderer,''',1)])
