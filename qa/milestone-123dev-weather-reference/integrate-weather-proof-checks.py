from pathlib import Path
p=Path("src/render.rs");s=p.read_text(encoding="utf-8")
anchor="    pub fn weather_fingerprint(&self)"
assert anchor in s
s=s.replace(anchor,'''    pub fn clear_weather_frame(&mut self){self.weather_frame=None;}
    pub fn source_weather_environment_matches(&self,expected:crate::environment::SkyAttributes,table:[[u8;3];256])->bool{
        self.proof_sky.is_some_and(|s|s.sky==expected.sky&&s.fog==expected.fog&&s.star_brightness==expected.star_brightness&&s.angles==expected.angles&&s.sunset==expected.sunset)
        &&self.proof_lighting.as_ref().is_some_and(|l|l.table==table)
    }
'''+anchor,1)
p.write_text(s,encoding="utf-8")
p=Path("src/main.rs");s=p.read_text(encoding="utf-8")
a=s.index('Renderer::capture(&dir.join("native-weather-rain.bmp")')
b=s.index('                        let roof =',a)
add='''                        let (rain_level,thunder_level)=rain_scene.weather.sample(0.37);
                        let uniforms=env.sample(0,rain_scene.clock.total,rain_level,thunder_level)?.lightmap(0.,0.);
                        let mut weather_table=[[0u8;3];256];
                        for sk in 0..16{for b in 0..16{weather_table[sk*16+b]=lighting::sample(uniforms,b as u8,sk as u8).map(|v|(v*255.).round().clamp(0.,255.)as u8);}}
                        let state=source_sky.sample(0,rain_scene.clock.total,rain_level,thunder_level)?;
                        assert!(renderer.source_weather_environment_matches(state,weather_table));
                        // Exact same game tick/environment, with only precipitation geometry omitted.
                        renderer.clear_weather_frame();
                        renderer.draw(&rain_scene,&rain_camera,1280,720);
                        Renderer::capture(&dir.join("native-weather-rain-no-columns.bmp"),1280,720).map_err(|e|e.to_string())?;
                        assert_ne!(fs::read(dir.join("native-weather-rain.bmp")).map_err(|e|e.to_string())?,fs::read(dir.join("native-weather-rain-no-columns.bmp")).map_err(|e|e.to_string())?);
                        renderer.prepare_weather(&rain_scene,&rain_camera,0.37)?;
'''
s=s[:b]+add+s[b:]
a=s.index('Renderer::capture(&dir.join("native-weather-old-cave-dry.bmp")')
b=s.index('                        fs::write(',a)
add='''                        renderer.clear_weather_frame();
                        renderer.draw(&old_cave_reopen,&cave_eye,1280,720);
                        Renderer::capture(&dir.join("native-weather-old-cave-no-columns.bmp"),1280,720).map_err(|e|e.to_string())?;
                        assert_eq!(fs::read(dir.join("native-weather-old-cave-dry.bmp")).map_err(|e|e.to_string())?,fs::read(dir.join("native-weather-old-cave-no-columns.bmp")).map_err(|e|e.to_string())?);
'''
s=s[:b]+add+s[b:]
s=s.replace("actual_precipitation_columns=0\\nweather_global_intensity=1","actual_precipitation_columns=0\\nsame_tick_cave_pixels_unchanged=true\\nweather_global_intensity=1")
s=s.replace("source_biome_precipitation=true\\nsource_weather_save_reopen","source_biome_precipitation=true\\nsame_tick_weather_environment_table=true\\nactual_weather_pixels_changed=true\\nsource_weather_save_reopen")
p.write_text(s,encoding="utf-8")
p=Path("src/weather.rs");s=p.read_text(encoding="utf-8")+ "\n"+Path("qa/milestone-123dev-weather-reference/weather-prepare-test.rs").read_text(encoding="utf-8-sig");p.write_text(s,encoding="utf-8")
