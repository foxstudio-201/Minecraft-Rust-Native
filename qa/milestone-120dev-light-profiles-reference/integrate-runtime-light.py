from pathlib import Path
p=Path("src/lightblocks.rs");s=p.read_text(encoding="utf-8")
def rep(a,b,n=1):
 global s
 assert s.count(a)>=n,(a,s.count(a))
 s=s.replace(a,b,n)
rep('    min_x: i32,\n    min_z: i32,','    min_x: i32,\n    min_y: i32,\n    min_z: i32,')
rep('        let x = x - self.min_x;\n        let z = z - self.min_z;','        let x = x - self.min_x;\n        let y = y - self.min_y;\n        let z = z - self.min_z;')
rep('        let y = (i / (self.w * self.d)) as i32;','        let y = (i / (self.w * self.d)) as i32 + self.min_y;')
s=s.replace('        min_x: -16,','        min_x: -16,\n        min_y:0,')
rep('            min_x: 0,','            min_x: 0,\n            min_y:0,')
rep('''        let by_id = (0..=world::MAX_BLOCK)
            .map(|b| {
                by_state
                    .get(&palette::game_state(b).id)
                    .copied()
                    .ok_or_else(|| format!("Missing light state id {b}"))
            })
            .collect::<Result<Vec<_>>>()?;''','''        let by_id=(0..=world::MAX_STATE).map(|b|by_state.get(&palette::game_state(b).id).copied().unwrap_or(usize::MAX)).collect::<Vec<_>>();
        for b in 0..=world::MAX_BLOCK{
            if by_id[b as usize]==usize::MAX{return Err(format!("Missing source light state id {b}"))}
        }''')
rep('            h: world::HEIGHT as usize,','            h: (w.max_y()-w.min_y()) as usize,\n            min_y:w.min_y(),')
rep('        for y in 0..v.h as i32 {\n            for z in v.min_z..v.min_z + v.d as i32 {\n                for x in v.min_x..v.min_x + v.w as i32 {\n                    let b = w.get(x, y, z);','        for y in v.min_y..v.min_y+v.h as i32 {\n            for z in v.min_z..v.min_z + v.d as i32 {\n                for x in v.min_x..v.min_x + v.w as i32 {\n                    let b = w.get(x, y, z);',2)
rep('''                        *by_id
                            .get(b as usize)
                            .ok_or("Source light profile for pure fluid not yet integrated")?''','''                        by_id.get(b as usize).copied().filter(|&i|i!=usize::MAX).ok_or_else(||format!("Missing exact light profile for {}",palette::game_state(b).name))?''')
rep('''                        self.by_id[b as usize]''','''                        self.by_id.get(b as usize).copied().filter(|&i|i!=usize::MAX).ok_or_else(||format!("Missing exact light profile for {}",palette::game_state(b).name))?''')
s=s.replace('p.1 >= world::HEIGHT','p.1 >= self.v.min_y+self.v.h as i32')
# All profile numbers tested through current exact source fixture; no fallback to guessed opaque/transparent values.
# New all-material data only selected when explicitly pointed at the verified private directory.
s+='''

#[test]
fn original_runtime_light_profiles_if_supplied(){
    let Ok(dir)=std::env::var("XYO_RUNTIME_LIGHT_PROFILES") else{return};
    let dir=std::path::PathBuf::from(dir);
    let output=std::env::temp_dir().join(format!("xyocraft-runtime-light-{}",std::process::id()));
    std::fs::create_dir_all(&output).unwrap();
    println!("{}",verify(&dir,&output).unwrap());
    let states=parse_table(&std::fs::read_to_string(dir.join("states.tsv")).unwrap()).unwrap();
    for b in 0..=world::MAX_STATE{
        let key=palette::game_state(b);
        assert!(states.iter().any(|s|s.state.id==key.id),"missing source profile {} {:?}",key.name,key.properties);
    }
    let mut w=world::World::new_flat(2641,world::FlatSpec{min:-64,height:384,layers:vec![world::STONE;65]});
    w.stream(8.,8.,3);
    let p=(15,-16,8);
    // Make a tiny cavity below sea level; check real full-height indices, not translated local y.
    for x in 12..=19{for z in 5..=11{for y in -19..=-13{w.set((x,y,z),world::AIR);}}}
    w.set(p,world::REDSTONE_ORE);
    let mut light=ProofLighting::build(&w,&dir,[[0;3];256],Some(&dir),(0,0)).unwrap();
    assert_eq!(light.levels((16,-16,8)).0,0);
    let oracle=std::fs::read_to_string(dir.join("source-negative-redstone-light.tsv")).unwrap();
    let check=|stage:i32,light:&ProofLighting|{
        let mut rows=0;
        for l in oracle.lines(){
            let v=l.split_whitespace().map(|s|s.parse::<i32>().unwrap()).collect::<Vec<_>>();
            if v[0]!=stage{continue}
            assert_eq!(light.levels((v[1],v[2],v[3])).0,v[4] as u8,"actual source negative-Y redstone {l}");
            rows+=1;
        }
        assert_eq!(rows,392);
    };
    check(0,&light);
    w.activate_redstone(p);
    let (_dirty,_,_)=light.update(&w,true).unwrap();
    assert_eq!(light.levels(p).0,9);
    assert_eq!(light.levels((16,-16,8)).0,8);
    assert_eq!(light.levels((17,-16,8)).0,7);check(1,&light);
    w.set(p,world::REDSTONE_ORE);
    light.update(&w,true).unwrap();
    assert_eq!(light.levels((16,-16,8)).0,0);check(2,&light);
    std::fs::remove_file(output.join("bounded-light-propagation.json")).unwrap();
    std::fs::remove_dir(output).unwrap();
}
'''
p.write_text(s,encoding="utf-8")
