from pathlib import Path
p=Path("src/weather.rs");s=p.read_text(encoding="utf-8")
a="    pub fn frame(&self, w: &crate::world::World, camera: [f32; 3], partial: f32) -> WeatherFrame {"
assert a in s
s=s.replace(a,'''    pub fn roof_fixture_target(&self,w:&crate::world::World)->Option<crate::world::Pos>{
        self.columns.iter().find_map(|c|{
            let p=(c.x,c.top+1,c.z);
            (p.1<w.max_y()&&w.get(p.0,p.1,p.2)==crate::world::AIR).then_some(p)
        })
    }
'''+a,1)
p.write_text(s,encoding="utf-8")
p=Path("src/render.rs");s=p.read_text(encoding="utf-8")
a="    pub fn weather_fingerprint(&self)"
assert a in s
s=s.replace(a,'''    pub fn weather_roof_fixture_target(&self,w:&World)->Option<Pos>{self.weather_cache.as_ref()?.roof_fixture_target(w)}
'''+a,1);p.write_text(s,encoding="utf-8")
p=Path("src/main.rs");s=p.read_text(encoding="utf-8")
assert "        let roof = (2, 90, 0);" in s
s=s.replace("        let roof = (2, 90, 0);","        let roof=renderer.weather_roof_fixture_target(&rain_scene).ok_or(\"Missing actual source exposed weather column\")?;")
s=s.replace("roof_counts={covered:?}\\n","roof_counts={covered:?}\\nroof_position={roof:?}\\n")
p.write_text(s,encoding="utf-8")
