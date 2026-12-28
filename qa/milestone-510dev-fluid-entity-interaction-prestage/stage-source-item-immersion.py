from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-510dev-fluid-entity-interaction-prestage\native-run\src');p=q/'drops.rs';s=p.read_text(encoding='utf8');needle='    // Exact dry full-block source fixture;';i=s.index(needle);s=s[:i]+'''    /// Original ItemEntity eye height is 0.2125f32 (body width/height .25).
    pub fn immersion(&self,w:&World)->crate::travel::Immersion{
        crate::travel::immersion_bounds(w,self.pos,self.velocity,self.bounds(),0.2125f32 as f64,true)
    }
'''+s[i:];a='''crate::travel::immersion_bounds(w, self.pos, self.velocity, self.bounds(), 0.125, true)''';assert s.count(a)==2;s=s.replace(a,'self.immersion(w)');a='''crate::travel::immersion_bounds(
            w,
            self.body.pos,
            self.body.velocity,
            self.body.bounds(),
            0.125,
            true,
        )''';assert s.count(a)==1;s=s.replace(a,'self.body.immersion(w)');p.write_text(s,encoding='utf8')
