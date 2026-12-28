from pathlib import Path
p=Path('src/render.rs');s=p.read_text()
s=s.replace('f.normal == "up"','f.normal == "UP"').replace('f.normal == "east"','f.normal == "EAST"')
a='    fluid_clock: std::time::Instant,';assert s.count(a)==1
s=s.replace(a,'    fluid_mesh_rebuilds:std::cell::Cell<usize>,\n'+a)
a='                fluid_clock: std::time::Instant::now(),';assert s.count(a)==1
s=s.replace(a,'                fluid_mesh_rebuilds:std::cell::Cell::new(0),\n'+a)
a='*self.fluid_cells_cache.borrow_mut() = Some((key, mesh));';assert s.count(a)==1
s=s.replace(a,a+'self.fluid_mesh_rebuilds.set(self.fluid_mesh_rebuilds.get()+1);')
a='    fn live_fluid_geometry(';assert s.count(a)==1
s=s.replace(a,'    pub fn fluid_geometry_rebuild_count(&self)->usize{self.fluid_mesh_rebuilds.get()}\n'+a)
p.write_text(s)
p=Path('src/startup.rs');s=p.read_text();a='    settings_scroll(tab, 720, 1280, 10.);';assert s.count(a)==1
s=s.replace(a,'''    let trans=video_rows(w,scroll).into_iter().find(|(_,k,_)|*k=="options.improvedTransparency").unwrap().0;
    settings_input(o,tab,1280,720,(trans.i+trans.w/2)*1280/w,(trans.j+10)*720/h,true,true);
    if !o.improved_transparency{return Err("Improved transparency source UI did not toggle".into())}
'''+a)
p.write_text(s)
p=Path('src/main.rs');s=p.read_text();a='                    startup::test_video_controls(&mut video_opts, &mut video_tab)?;';assert s.count(a)==1
s=s.replace(a,a+'''
                    startup::settings_scroll(&mut video_tab,720,1280,-100.);
                    ui.draw_settings(video_opts,video_tab,1280,720,(800,340),0.,false);
                    Renderer::capture(&dir.join("native-video-oit-on.bmp"),1280,720).map_err(|e|e.to_string())?;
''')
a='cloud_status_range_and_improved_fog_input=true\\nsettings_persisted=true';assert s.count(a)==1
s=s.replace(a,'cloud_status_range_and_improved_fog_input=true\\nimproved_transparency_input=true\\nsettings_persisted=true')
a='                        // Actual Normal Ice Caves world, not a Flat fixture or copied Java mesh.';assert s.count(a)==1
s=s.replace(a,'''                        oit_horizon_proof(&cfg,&mut renderer,dir,env,source_sky,moon)?;
'''+a)
a='renderer.draw(&wet, &p, 1280, 720);\n        Renderer::capture(&dir.join("native-oit-ocean-classic.bmp")';assert s.count(a)==1
s=s.replace(a,'renderer.draw(&wet,&p,1280,720);\n        let fluid_rebuilds=renderer.fluid_geometry_rebuild_count();\n        Renderer::capture(&dir.join("native-oit-ocean-classic.bmp")')
a='let wd = renderer.source_oit_diagnostics()?;';assert s.count(a)==1
s=s.replace(a,a+'\n        assert_eq!(fluid_rebuilds,renderer.fluid_geometry_rebuild_count(),"OIT passes reused source fluid mesh");')
a='source_oit_targets={wd:?}\\n';assert s.count(a)==1
s=s.replace(a,'source_oit_targets={wd:?}\\nsource_fluid_same_mesh_across_classic_and_all_oit_passes=true\\n')
p.write_text(s)
