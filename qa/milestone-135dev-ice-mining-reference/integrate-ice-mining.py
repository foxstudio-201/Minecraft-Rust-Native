from pathlib import Path
def edit(p,pairs):
 p=Path(p);s=p.read_text()
 for a,b,n in pairs:
  assert s.count(a)==n,(p,a[:100],s.count(a),n);s=s.replace(a,b)
 p.write_text(s)
edit('src/world.rs',[
 ('pub const ICE_CRYSTAL_ITEM: u8 = 229;','''pub const ICE_CRYSTAL_ITEM: u8 = 229;pub const SNOWBALL:u8=230;
pub const WOODEN_SHOVEL:u8=231;pub const STONE_SHOVEL:u8=232;pub const IRON_SHOVEL:u8=233;
pub const GOLDEN_SHOVEL:u8=234;pub const DIAMOND_SHOVEL:u8=235;pub const NETHERITE_SHOVEL:u8=236;
pub fn shovel(id:u8)->bool{(WOODEN_SHOVEL..=NETHERITE_SHOVEL).contains(&id)}''',1),
 ('pub fn tool_item(id: u8) -> bool {\n    matches!(', 'pub fn tool_item(id: u8)->bool{shovel(id)||matches!(',1),
 ('        WOODEN_PICKAXE | WOODEN_HOE => 59,','        WOODEN_PICKAXE | WOODEN_HOE | WOODEN_SHOVEL => 59,',1),
 ('        STONE_PICKAXE => 131,','        STONE_PICKAXE | STONE_SHOVEL => 131,',1),
 ('        IRON_PICKAXE => 250,','        IRON_PICKAXE | IRON_SHOVEL => 250,\n        GOLDEN_SHOVEL=>32,DIAMOND_SHOVEL=>1561,NETHERITE_SHOVEL=>2031,',1),
 ('pub const CATALOG: [u8; 117]','pub const CATALOG: [u8; 125]',1),
 ('    ICE_CRYSTAL_ITEM,\n];','    ICE_CRYSTAL_ITEM,\n    SNOW_START,SNOWBALL,WOODEN_SHOVEL,STONE_SHOVEL,IRON_SHOVEL,GOLDEN_SHOVEL,DIAMOND_SHOVEL,NETHERITE_SHOVEL,\n];',1),
 ('        BUCKET => 16,','        BUCKET | SNOWBALL => 16,\n        b if shovel(b)=>1,',1),
 ])
edit('src/flat.rs',[('pub const NAMES: [&str; 30]','pub const NAMES: [&str; 37]',1),('    "ice_crystal",\n];','    "ice_crystal",\n    "snowball","wooden_shovel","stone_shovel","iron_shovel","golden_shovel","diamond_shovel","netherite_shovel",\n];',1),('(200..=229).contains(&id)','(200..=236).contains(&id)',1)])
edit('src/flat.rs',[('        229 => Some(1597),','        229 => Some(1597),\n        230=>Some(1155),231=>Some(1049),232=>Some(1059),233=>Some(1069),234=>Some(1064),235=>Some(1074),236=>Some(1079),',1)])
edit('src/drops.rs',[
 ('        160 => Some(116),','        160=>Some(116),\n        SNOW_START=>Some(422),',1),
 # Snow block item source is drawn through its exact snow layer model, not a full cube.
 ('            || generic_cube_key(id).is_some())','            || id==SNOW_START\n            || generic_cube_key(id).is_some())',1)
 ])
edit('src/craft.rs',[
 ('        "ice_crystal" => Some(ICE_CRYSTAL_ITEM),','''        "ice_crystal"=>Some(ICE_CRYSTAL_ITEM),
        "snow"=>Some(SNOW_START),"snowball"=>Some(SNOWBALL),
        "wooden_shovel"=>Some(WOODEN_SHOVEL),"stone_shovel"=>Some(STONE_SHOVEL),"iron_shovel"=>Some(IRON_SHOVEL),"golden_shovel"=>Some(GOLDEN_SHOVEL),"diamond_shovel"=>Some(DIAMOND_SHOVEL),"netherite_shovel"=>Some(NETHERITE_SHOVEL),''',1),
 ('            "clay",\n        ] {','            "clay","wooden_shovel","stone_shovel","iron_shovel","diamond_shovel","snow_block","snow",\n        ] {',1)
 ])
edit('src/tool.rs',[
 ('    let local = name.strip_prefix("minecraft:").unwrap_or(name);','''    let local = name.strip_prefix("minecraft:").unwrap_or(name);
    if shovel(id){
       let correct=matches!(local,"clay"|"coarse_dirt"|"dirt"|"farmland"|"grass_block"|"gravel"|"mud"|"mycelium"|"podzol"|"red_sand"|"sand"|"snow"|"snow_block"|"soul_soil");
       let speed=if correct{[2.,4.,6.,12.,8.,9.][(id-WOODEN_SHOVEL)as usize]}else{1.};
       return crate::mining::hardness(name).map(|(_,c)|(speed,correct||c));
    }''',1),
 ('pub fn bar_for(id: u8, damage: u16) -> (bool, u8, u32) {','''pub fn bar_for(id:u8,damage:u16)->(bool,u8,u32){
    if shovel(id){
      let max=max_damage(id)as f32;let d=damage as f32;
      let width=(13.-d*13./max).round().clamp(0.,13.)as u8;
      let h=(max-d).max(0.)/max/3.;let sector=(h*6.)as i32%6;let f=h*6.-sector as f32;
      let p=0.;let q=1.-f;let t=1.-(1.-f);
      let (r,g,b)=match sector{0=>(1.,t,p),1=>(q,1.,p),2=>(p,1.,t),3=>(p,q,1.),4=>(t,p,1.),_=>(1.,p,q)};
      let channel=|x:f32|(x*255.)as u32;let color=(channel(r)<<16)|(channel(g)<<8)|channel(b);
      return(damage!=0,width,color)
    }''',1)
 ])
edit('src/mining.rs',[
 ('    by_stone: BTreeMap<u8, Option<Vec<ItemStack>>>,','    by_stone: BTreeMap<u8, Option<Vec<ItemStack>>>,\n    by_shovel:BTreeMap<u8,Option<Vec<ItemStack>>>,',1),
 ('        "minecraft:survives_explosion" => Some(true),','        "minecraft:survives_explosion" => Some(true),\n        "minecraft:entity_properties" if v["entity"]=="this"&&v["predicate"].as_object().is_some_and(|p|p.is_empty())=>Some(true),',1),
 ('            if let Some(mods) = v["modifier"].as_array() {\n                for m in mods {','''            if let Some(mods)=v.get("modifier"){
                let mods=if let Some(a)=mods.as_array(){a.iter().collect::<Vec<_>>()}else{vec![mods]};
                for m in mods {''',1),
 ('        let mut by_stone = BTreeMap::new();','        let mut by_stone = BTreeMap::new();\n        let mut by_shovel=BTreeMap::new();',1),
 ('            if hard < 0. || (!correct && !tool_correct && !stone_correct) {','            let shovel_correct=crate::tool::profile_for(WOODEN_SHOVEL,name).is_some_and(|p|p.1);\n            if hard<0.||(!correct&&!tool_correct&&!stone_correct&&!shovel_correct){',1),
 ('                by_stone.insert(b, Some(vec![]));\n                continue;','                by_stone.insert(b, Some(vec![]));by_shovel.insert(b,Some(vec![]));\n                continue;',1),
 ('            by_stone.insert(b, if stone_correct { result } else { Some(vec![]) });','            by_shovel.insert(b,if shovel_correct{result.clone()}else{Some(vec![])});\n            by_stone.insert(b, if stone_correct { result } else { Some(vec![]) });',1),
 ('            by_stone,\n        }','            by_stone,\n            by_shovel,\n        }',1),
 ('        if id == WOODEN_HOE {\n            return self.drops(b);','        if shovel(id){return self.by_shovel.get(&b)?.as_deref()}\n        if id == WOODEN_HOE {\n            return self.drops(b);',1),
 ])
edit('src/render.rs',[('(RAW_COPPER..=ICE_CRYSTAL_ITEM).contains(&b)','(RAW_COPPER..=NETHERITE_SHOVEL).contains(&b)',1)])

