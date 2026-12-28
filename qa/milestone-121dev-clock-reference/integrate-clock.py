from pathlib import Path
def read(f):return Path(f).read_text(encoding="utf-8")
def write(f,s):Path(f).write_text(s,encoding="utf-8")
def rep(a,b,n=1):
 global s
 assert s.count(a)>=n,(a,s.count(a))
 s=s.replace(a,b,n)
write("src/clock.rs",read("qa/milestone-121dev-clock-reference/clock-stage.rs").lstrip("\ufeff"))
f="src/world.rs";s=read(f)
rep('    pub seed: u64,\n','    pub seed: u64,\n    pub clock:crate::clock::Clock,\n    pub revision:u64,\n')
# locate World initialization by explicit field immediately preceding seed
idx=s.index('impl World {')
a=s.index('        Self {',idx)
# World::new begins before later Self constructors; add after seed field only.
i=s.index('            seed,',a)
s=s[:i]+s[i:].replace('            seed,','            seed,\n            clock:Default::default(),\n            revision:0,',1)
rep('        let old = self.get(x, y, z);\n        if furnace(b)','        let old = self.get(x, y, z);\n        self.revision=self.revision.wrapping_add(1);\n        if furnace(b)')
rep('''        let with_powder = p.snow.active();''','''        let with_clock=self.clock!=crate::clock::Clock::default();
        let with_powder = p.snow.active() || with_clock;''')
rep('''            if with_powder {
                if self.flat.is_some() { 71 } else { 70 }''','''            if with_clock {
                if self.flat.is_some(){73}else{72}
            } else if with_powder {
                if self.flat.is_some() { 71 } else { 70 }''')
rep('''        let mut palette = BTreeMap::new();
        let mut cells = Vec::new();''','''        if with_clock {s.push_str(&self.clock.encode());}
        let mut palette = BTreeMap::new();
        let mut cells = Vec::new();''')
rep('''        let with_powder = matches!(
            raw_header,
            Some("XYO_VOXEL_WORLD 70") | Some("XYO_VOXEL_WORLD 71")
        );''','''        let with_clock=matches!(raw_header,Some("XYO_VOXEL_WORLD 72")|Some("XYO_VOXEL_WORLD 73"));
        let with_powder = with_clock || matches!(
            raw_header,
            Some("XYO_VOXEL_WORLD 70") | Some("XYO_VOXEL_WORLD 71")
        );''')
rep('''            | Some("XYO_VOXEL_WORLD 70") => Some("XYO_VOXEL_WORLD 40"),''','''            | Some("XYO_VOXEL_WORLD 70") | Some("XYO_VOXEL_WORLD 72") => Some("XYO_VOXEL_WORLD 40"),''')
rep('''            | Some("XYO_VOXEL_WORLD 71") => Some("XYO_VOXEL_WORLD 41"),''','''            | Some("XYO_VOXEL_WORLD 71") | Some("XYO_VOXEL_WORLD 73") => Some("XYO_VOXEL_WORLD 41"),''')
rep('''        let mut palette = Vec::new();
        let mut expected = BTreeMap::new();''','''        if with_clock {w.clock=crate::clock::Clock::decode(it.next().ok_or_else(invalid)?).ok_or_else(invalid)?;}
        let mut palette = Vec::new();
        let mut expected = BTreeMap::new();''')
s+='''

#[test]
fn source_clock_save_preserves_playable_state(){
    let mut w=World::new(2641);
    w.set((4,58,4),STONE);
    w.clock.total=23995;w.clock.partial=0.37;w.clock.rate=0.7;
    for _ in 0..17{w.clock.tick();}
    let p=w.spawn();
    let path=std::env::temp_dir().join(format!("xyocraft-source-clock-{}.xyo",std::process::id()));
    w.save(&path,&p).unwrap();
    let (mut restored,_)=World::restore(&path).unwrap();
    assert_eq!(restored.clock,w.clock);
    assert_eq!(restored.edits,w.edits);
    for _ in 0..400{
        w.clock.tick();restored.clock.tick();
        assert_eq!(restored.clock,w.clock);
    }
    std::fs::remove_file(path).unwrap();
}
'''
write(f,s)
f="src/main.rs";s=read(f)
rep('mod carver;','mod carver;\nmod clock;')
rep('''                            death_flow.tick();
                            w.advance_water_tick();''','''                            death_flow.tick();
                            w.clock.tick();
                            w.advance_water_tick();''')
rep('''                            w.advance_water_tick();
                            w.advance_farm_tick();''','''                            w.clock.tick();
                            w.advance_water_tick();
                            w.advance_farm_tick();''')
write(f,s)
