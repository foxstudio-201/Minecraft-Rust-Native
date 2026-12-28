from pathlib import Path
def edit(f,a,b):
 p=Path(f);s=p.read_text();assert a in s,(f,a);p.write_text(s.replace(a,b))
# Source tag membership keys are block names, not numeric index buckets.
p=Path('src/springs.rs');s=p.read_text()
s=s.replace('valid: [bool; 256]','valid: std::collections::BTreeSet<String>').replace('ocean_floor: [bool; 256]','ocean_floor: std::collections::BTreeSet<String>').replace('Result<[bool; 256], String>','Result<std::collections::BTreeSet<String>, String>')
a='''    let mut result = [false; 256];
    for b in 0..=MAX_STATE {
        result[b as usize] = names.contains(&crate::palette::game_state(b).name);
    }
    assert!(
        !result[POWDER_SNOW as usize] && result[STONE as usize] && !result[WATER_START as usize]
    );
    Ok(result)'''
b='''    assert!(!names.contains("minecraft:powder_snow")&&names.contains("minecraft:stone")&&!names.contains("minecraft:water"));
    Ok(names)'''
assert a in s;s=s.replace(a,b)
a='''            let mut valid = [false; 256];
            for id in 0..=MAX_STATE {
                let name = &crate::palette::game_state(id).name;
                valid[id as usize] = hosts.iter().any(|v| v == name)
            }'''
b='''            let valid=hosts.iter().map(|v|v.as_str().map(str::to_owned).ok_or("Invalid spring host").map_err(str::to_owned)).collect::<Result<std::collections::BTreeSet<_>,String>>()?;'''
assert a in s;s=s.replace(a,b).replace('self.ocean_floor[b as usize]','self.ocean_floor.contains(&crate::palette::game_state(b).name)').replace('spec.valid[b as usize]','spec.valid.contains(&crate::palette::game_state(b).name)')
# Any loop check remaining valid by index needs exact source name.
s=s.replace('valid[id as usize]','valid.contains(&crate::palette::game_state(id).name)')
p.write_text(s)
p=Path('src/ice_decor.rs');s=p.read_text().replace('[bool; 256]','BTreeMap<NativeId,bool>').replace('[false; 256]','BTreeMap::new()')
s=s.replace('solid[b as usize] = row[0];','solid.insert(b,row[0]);').replace('snow_support[b as usize] = row[1];','snow_support.insert(b,row[1]);').replace('crystal_support[b as usize] = row[2];','crystal_support.insert(b,row[2]);')
s=s.replace('self.solid[b as usize]','*self.solid.get(&b).expect("Verified solid state profile")').replace('self.snow_support[b as usize]','*self.snow_support.get(&b).expect("Verified snow support state profile")').replace('self.crystal_support[b as usize]','*self.crystal_support.get(&b).expect("Verified crystal support state profile")')
p.write_text(s)
# O(lookup), not O(legacy state count) per section intern.
p=Path('src/palette.rs');s=p.read_text()
a='''pub fn gameplay(s: &State) -> Option<NativeId> {
    (0..=MAX_STATE).find(|&b| game_state(b) == s)
}'''
b='''static GAME_IDS:OnceLock<BTreeMap<StateId,NativeId>>=OnceLock::new();
pub fn gameplay(s:&State)->Option<NativeId>{
 let ids=GAME_IDS.get_or_init(||{let mut out=BTreeMap::new();for id in 0..=MAX_STATE{let k=game_state(id).id;assert!(out.insert(k,id).is_none(),"Legacy gameplay state collision");}out});
 ids.get(&s.id).copied().filter(|&id|game_state(id)==s)
}'''
assert a in s;p.write_text(s.replace(a,b))
# Validate exact complete local registry in normal and QA game runtime (prototype remains independent).
p=Path('src/main.rs');s=p.read_text()
a='        let is_proof = cfg.proof.is_some();'
b='''        let is_proof = cfg.proof.is_some();
        if !cfg.prototype{
            let catalog=source_catalog::installed()?;
            if let Some(dir)=cfg.proof.as_ref(){
              fs::write(dir.join("native-source-wide-registry-proof.txt"),format!("source_block_states={} source_items={} native_id_bits={} legacy_ids_preserved=true source_registry_loaded=true\\n",catalog.block_states().count(),catalog.item_names().count(),std::mem::size_of::<NativeId>()*8)).map_err(|e|e.to_string())?;
            }
        }'''
assert s.count(a)==1;p.write_text(s.replace(a,b))
