from pathlib import Path
def edit(p,pairs):
 p=Path(p);s=p.read_text()
 for a,b,n in pairs:
  assert s.count(a)==n,(p,a[:100],s.count(a),n);s=s.replace(a,b)
 p.write_text(s)
edit('src/world.rs',[
 ('pub const EMERALD: u8 = 228;','pub const EMERALD: u8 = 228;\npub const ICE_CRYSTAL_ITEM:u8=229;',1),
 ('pub const CATALOG: [u8; 116]','pub const CATALOG: [u8; 117]',1),
 ('    EMERALD,\n];','    EMERALD,\n    ICE_CRYSTAL_ITEM,\n];',1)
 ])
edit('src/flat.rs',[('pub const NAMES: [&str; 29]','pub const NAMES: [&str; 30]',1),('    "emerald",\n];','    "emerald",\n    "ice_crystal",\n];',1),('(200..=228).contains(&id)','(200..=229).contains(&id)',1)])
edit('src/flat.rs',[('        228 => Some(1036),','        228 => Some(1036),\n        229=>Some(1597),',1)])
edit('src/craft.rs',[('        "emerald" => Some(EMERALD),','        "emerald" => Some(EMERALD),\n        "ice_crystal"=>Some(ICE_CRYSTAL_ITEM),',1)])
edit('src/tool.rs',[('        "clay" => return Some((1., true)),','        "snow"=>return Some((1.,false)),\n        "ice_crystal"=>return Some((2.,true)),\n        "clay" => return Some((1., true)),',1),('    let local = name.strip_prefix("minecraft:").unwrap_or(name);','    let local = name.strip_prefix("minecraft:").unwrap_or(name);\n    if local=="snow"{return Some((1.,false))}\n    if local=="ice_crystal"{return Some((match id{WOODEN_PICKAXE=>2.,STONE_PICKAXE=>4.,IRON_PICKAXE=>6.,WOODEN_HOE=>1.,_=>return None},true))}',1)])
edit('src/mining.rs',[
 ('        "clay" => Some((0.6, true)),','        "snow"=>Some((0.1,false)),\n        "ice_crystal"=>Some((1.5,true)),\n        "clay" => Some((0.6, true)),',1),
 ('let done = w.set(pos, if wet_slab(state) { WATER_START } else { AIR });','let done=w.set(pos,if wet_slab(state)||crystal_state(state).is_some_and(|(_,wet)|wet){WATER_START}else{AIR});',1)
 ])
edit('src/render.rs',[('(RAW_COPPER..=EMERALD).contains(&b)','(RAW_COPPER..=ICE_CRYSTAL_ITEM).contains(&b)',1)])



edit('src/flat.rs',[('        2 => (60, 64, 8),','        1 => (32, 34, 4),\n        2 => (60, 64, 8),',1)])

