from pathlib import Path
def edit(path,pairs):
 p=Path(path);s=p.read_text()
 for a,b,c in pairs:
  assert s.count(a)==c,(path,a[:90],s.count(a),c);s=s.replace(a,b)
 p.write_text(s)
edit('src/world.rs',[
 ('pub const LAPIS_LAZULI: u8 = 226;','pub const LAPIS_LAZULI: u8 = 226;\npub const CLAY_BALL:u8=227;\npub const EMERALD:u8=228;',1),
 ('pub const CATALOG: [u8; 110]','pub const CATALOG: [u8; 116]',1),
 ('    LAPIS_LAZULI,\n];','    LAPIS_LAZULI,\n    CLAY,MAGMA_BLOCK,EMERALD_ORE,DEEPSLATE_EMERALD_ORE,CLAY_BALL,EMERALD,\n];',1),
 ('    let b = redstone_unlit(b);\n    (GOLD_ORE..=DEEPSLATE_LAPIS_ORE)','    let b = redstone_unlit(b);\n    if b==EMERALD_ORE{return Some("emerald_ore")}if b==DEEPSLATE_EMERALD_ORE{return Some("deepslate_emerald_ore")}\n    (GOLD_ORE..=DEEPSLATE_LAPIS_ORE)',1)])
edit('src/craft.rs',[('        "lapis_lazuli" => Some(LAPIS_LAZULI),','        "lapis_lazuli" => Some(LAPIS_LAZULI),\n        "clay_ball"=>Some(CLAY_BALL),\n        "emerald"=>Some(EMERALD),',1)])
edit('src/flat.rs',[
 ('pub const NAMES: [&str; 27]','pub const NAMES: [&str; 29]',1),('    "lapis_lazuli",\n];','    "lapis_lazuli",\n    "clay_ball",\n    "emerald",\n];',1),
 ('(200..=226).contains(&id)','(200..=228).contains(&id)',1),('        226 => Some(1037),','        226 => Some(1037),\n        227=>Some(1167),\n        228=>Some(1036),',1),
 ('    let expected = match source.len() {','    let expected = match source.len() {\n        2=>(60,64,8),',1)])
edit('src/drops.rs',[('        154 => Some(118),','        154 => Some(118),\n        157=>Some(431),\n        158=>Some(672),\n        159=>Some(115),\n        160=>Some(116),',1)])
edit('src/render.rs',[('(RAW_COPPER..=LAPIS_LAZULI).contains(&b)','(RAW_COPPER..=EMERALD).contains(&b)',1)])
edit('src/tool.rs',[
 ('pub fn profile(name: &str) -> Option<(f32, bool)> {','''pub fn profile(name: &str) -> Option<(f32, bool)> {
    match name.strip_prefix("minecraft:").unwrap_or(name){
      "clay"=>return Some((1.,true)), "magma_block"=>return Some((2.,true)),
      "emerald_ore"|"deepslate_emerald_ore"=>return Some((2.,false)), _=>{}
    }''',1),
 ('pub fn profile_for(id: u8, name: &str) -> Option<(f32, bool)> {','''pub fn profile_for(id: u8, name: &str) -> Option<(f32, bool)> {
    let local=name.strip_prefix("minecraft:").unwrap_or(name);
    if matches!(local,"clay"|"magma_block"|"emerald_ore"|"deepslate_emerald_ore"){
       let speed=match id{WOODEN_PICKAXE=>2.,STONE_PICKAXE=>4.,IRON_PICKAXE=>6.,WOODEN_HOE=>1.,_=>return None};
       return Some(match local{"clay"=>(1.,true),"magma_block"=>(speed,id!=WOODEN_HOE),_=>(speed,id==IRON_PICKAXE)})
    }''',1)])
edit('src/mining.rs',[
 ('    match name.strip_prefix("minecraft:").unwrap_or(name) {','''    match name.strip_prefix("minecraft:").unwrap_or(name) {
        "clay"=>Some((0.6,true)),
        "magma_block"=>Some((0.5,false)),
        "emerald_ore"=>Some((3.,false)),
        "deepslate_emerald_ore"=>Some((4.5,false)),''',1),
 ('        DEEPSLATE_LAPIS_ORE => Some("minecraft:blocks/deepslate_lapis_ore"),','        DEEPSLATE_LAPIS_ORE => Some("minecraft:blocks/deepslate_lapis_ore"),\n        EMERALD_ORE=>Some("minecraft:blocks/emerald_ore"),\n        DEEPSLATE_EMERALD_ORE=>Some("minecraft:blocks/deepslate_emerald_ore"),',1),
 ('        GOLD_ORE | DEEPSLATE_GOLD_ORE => ItemStack::new(RAW_GOLD, 1),','        GOLD_ORE | DEEPSLATE_GOLD_ORE => ItemStack::new(RAW_GOLD, 1),\n        EMERALD_ORE|DEEPSLATE_EMERALD_ORE=>ItemStack::new(EMERALD,1),',1),
 ('                        DIAMOND_ORE | DEEPSLATE_DIAMOND_ORE => {','                        EMERALD_ORE|DEEPSLATE_EMERALD_ORE=>("emerald",None,"minecraft:ore_drops"),\n                        DIAMOND_ORE | DEEPSLATE_DIAMOND_ORE => {',1),
 ('            .chain(GOLD_ORE..=DEEPSLATE_LAPIS_ORE)','            .chain(GOLD_ORE..=DEEPSLATE_LAPIS_ORE)\n            .chain([EMERALD_ORE,DEEPSLATE_EMERALD_ORE])',1),
 ('            || self.random.len() != 12','            || self.random.len() != 14',1),
 ('            || !(GOLD_ORE..=DEEPSLATE_LAPIS_ORE).all(|b| self.random.contains(&b))','            || !(GOLD_ORE..=DEEPSLATE_LAPIS_ORE).all(|b| self.random.contains(&b))\n            || ![EMERALD_ORE,DEEPSLATE_EMERALD_ORE].into_iter().all(|b|self.random.contains(&b))',1)])
# The source new blocks are generated, interactable and saveable; no unsupported enchantment semantics added.
# Direct original 2x2 clay recipe; existing loader resolves original JSON.
edit('src/craft.rs',[('            "iron_pickaxe",\n        ] {','            "iron_pickaxe",\n            "clay",\n        ] {',1)])
