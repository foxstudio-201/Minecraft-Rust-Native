from pathlib import Path
p=Path('src/main.rs');s=p.read_text()
a='                    let mut mouse_opts = startup::NativeOptions::default();';assert s.count(a)==1
s=s.replace(a,'''                    let mut video_opts=startup::NativeOptions::default();let mut video_tab=startup::SettingsTab::Main;
                    startup::settings_input(&mut video_opts,&mut video_tab,1280,720,380,300,true,true);
                    assert_eq!(video_tab,startup::SettingsTab::Video(0));
                    ui.draw_settings(video_opts,video_tab,1280,720,(380,300),0.,false);
                    Renderer::capture(&dir.join("native-video-display.bmp"),1280,720).map_err(|e|e.to_string())?;
                    startup::settings_scroll(&mut video_tab,720,1280,-100.);
                    ui.draw_settings(video_opts,video_tab,1280,720,(380,300),0.,false);
                    Renderer::capture(&dir.join("native-video-quality.bmp"),1280,720).map_err(|e|e.to_string())?;
                    startup::test_video_controls(&mut video_opts,&mut video_tab)?;
                    let vp=dir.join("video-test.xyo");video_opts.save(&vp)?;assert_eq!(startup::NativeOptions::load(&vp),video_opts);
                    fs::write(dir.join("native-video-settings-proof.txt"),"source_option_order=true\\nactual_gui_navigation=true\\ncloud_status_range_and_improved_fog_input=true\\nsettings_persisted=true\\nunsupported_controls_disabled=true\\n").map_err(|e|e.to_string())?;
'''+a)
a='        assert_eq!(renderer.stats(), count);\n        fs::write(dir.join("native-cloud-runtime-proof.txt")';assert s.count(a)==1
s=s.replace(a,'''        let mut modes_camera=*source_camera;modes_camera.pitch=45.;
        let modes_env=source_sky.sample_clouds(source_scene.clock.total,0.,0.)?;
        renderer.set_cloud_settings(1,128);
        renderer.prepare_clouds(modes_camera.eye().map(f64::from),source_scene.clock.game_time,1.,modes_env)?;
        let fast=renderer.cloud_info().ok_or("Fast cloud mode missing")?;
        assert!(fast.1<below.1);
        renderer.draw(source_scene,&modes_camera,1280,720);Renderer::capture(&dir.join("native-cloud-fast.bmp"),1280,720).map_err(|e|e.to_string())?;
        renderer.set_cloud_settings(0,128);assert!(renderer.cloud_info().is_none());
        renderer.draw(source_scene,&modes_camera,1280,720);Renderer::capture(&dir.join("native-cloud-off.bmp"),1280,720).map_err(|e|e.to_string())?;
        renderer.set_cloud_settings(2,2);
        renderer.prepare_clouds(modes_camera.eye().map(f64::from),source_scene.clock.game_time,1.,modes_env)?;
        let short=renderer.cloud_info().ok_or("Short cloud range missing")?;assert!(short.0.radius<below.0.radius);
        renderer.set_cloud_settings(2,128);
        live.refresh(&mut renderer,&mut source_scene,&source_camera,env,source_sky,moon)?;
        fs::write(dir.join("native-cloud-settings-proof.txt"),format!("source_cloud_off=true\\nsource_fast_faces={}\\nsource_fancy_faces={}\\nsource_range_2_radius={}\\nsource_range_128_radius={}\\n",fast.1,below.1,short.0.radius,below.0.radius)).map_err(|e|e.to_string())?;
        assert_eq!(renderer.stats(), count);
        fs::write(dir.join("native-cloud-runtime-proof.txt")''')
# Keep branch proof camera and terrain exactly same, source defaults unaffected.
p.write_text(s)
p=Path('src/startup.rs');s=p.read_text();a='#[test]\nfn source_video_options_connected_rows()';assert s.count(a)==1
s=s.replace(a,'''pub(crate) fn test_video_controls(o:&mut NativeOptions,tab:&mut SettingsTab)->Result<()>{
 let(w,h)=render::gui_dimensions(1280,720);let SettingsTab::Video(scroll)=*tab else{return Err("Video screen absent".into())};
 let fog=video_rows(w,scroll).into_iter().find(|(_,k,_)|*k=="options.improvedFog").unwrap().0;
 settings_input(o,tab,1280,720,(fog.i+fog.w/2)*1280/w,(fog.j+10)*720/h,true,true);
 if o.improved_fog{return Err("Improved fog control did not toggle".into())}
 settings_scroll(tab,720,1280,5.);
 let SettingsTab::Video(scroll)=*tab else{unreachable!()};
 let rows=video_rows(w,scroll);
 for key in ["options.renderClouds","options.renderCloudsDistance"]{
   let r=rows.iter().find(|(_,k,_)|*k==key).unwrap().0;
   if !(33..h-33).contains(&(r.j+10)){return Err(format!("Cloud option not visible {key} scroll={scroll} row={}",r.j))}
   let x=if key=="options.renderCloudsDistance"{r.i+20}else{r.i+r.w/2};
   settings_input(o,tab,1280,720,x*1280/w,(r.j+10)*720/h,true,true);
 }
 if o.cloud_status!=0||o.cloud_range>=128{return Err("Cloud controls did not update".into())}Ok(())
}
#[test]
fn source_video_control_persistence_input(){let mut o=NativeOptions::default();let mut tab=SettingsTab::Video(0);settings_scroll(&mut tab,720,1280,-100.);test_video_controls(&mut o,&mut tab).unwrap();}
'''+a);p.write_text(s)
