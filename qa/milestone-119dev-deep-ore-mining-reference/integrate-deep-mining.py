from pathlib import Path
def get(p):return Path(p).read_text(encoding="utf-8")
def put(p,s):Path(p).write_text(s,encoding="utf-8")
def rep(a,b,n=1):
 global s
 assert s.count(a)>=n,(a,s.count(a))
 s=s.replace(a,b,n)
f="src/world.rs";s=get(f)
rep('pub const POWDER_SNOW_BUCKET: u8 = 222;','pub const POWDER_SNOW_BUCKET: u8 = 222;\npub const RAW_GOLD:u8=223;\npub const REDSTONE_DUST:u8=224;\npub const DIAMOND:u8=225;\npub const LAPIS_LAZULI:u8=226;')
rep('pub const CATALOG: [u8; 98]', 'pub const CATALOG: [u8; 110]')
rep('    POWDER_SNOW_BUCKET,\n];','    POWDER_SNOW_BUCKET,\n    GOLD_ORE,DEEPSLATE_GOLD_ORE,REDSTONE_ORE,DEEPSLATE_REDSTONE_ORE,DIAMOND_ORE,DEEPSLATE_DIAMOND_ORE,LAPIS_ORE,DEEPSLATE_LAPIS_ORE,RAW_GOLD,REDSTONE_DUST,DIAMOND,LAPIS_LAZULI,\n];')
put(f,s)
f="src/flat.rs";s=get(f)
rep('pub const NAMES: [&str; 23]','pub const NAMES: [&str; 27]')
rep('    "powder_snow_bucket",\n];','    "powder_snow_bucket",\n    "raw_gold","redstone","diamond","lapis_lazuli",\n];')
rep('(200..=222).contains(&id)','(200..=226).contains(&id)')
rep('        222 => Some(1154),','        222 => Some(1154),\n        223=>Some(1044),224=>Some(847),225=>Some(1035),226=>Some(1037),')
rep('    let expected = match source.len() {','    let expected = match source.len() {\n        4=>(134,142,16),')
put(f,s)
f="src/drops.rs";s=get(f)
rep('        145 => Some(110),','        145 => Some(110),\n        147=>Some(111),148=>Some(112),149=>Some(113),150=>Some(114),151=>Some(119),152=>Some(120),153=>Some(117),154=>Some(118),')
put(f,s)
f="src/craft.rs";s=get(f)
rep('        "raw_iron" => Some(RAW_IRON),','        "raw_iron" => Some(RAW_IRON),\n        "raw_gold"=>Some(RAW_GOLD),"redstone"=>Some(REDSTONE_DUST),"diamond"=>Some(DIAMOND),"lapis_lazuli"=>Some(LAPIS_LAZULI),')
put(f,s)
f="src/render.rs";s=get(f);rep('(RAW_COPPER..=POWDER_SNOW_BUCKET).contains(&b)','(RAW_COPPER..=LAPIS_LAZULI).contains(&b)');put(f,s)
f="src/tool.rs";s=get(f)
rep('        "iron_ore" | "deepslate_iron_ore" | "raw_iron_block" => Some((2., false)),','        "iron_ore" | "deepslate_iron_ore" | "raw_iron_block" => Some((2., false)),\n        "gold_ore"|"deepslate_gold_ore"|"redstone_ore"|"deepslate_redstone_ore"|"diamond_ore"|"deepslate_diamond_ore"|"lapis_ore"|"deepslate_lapis_ore"=>Some((2.,false)),')
rep('pub fn profile_for(id: u8, name: &str) -> Option<(f32, bool)> {','''pub fn profile_for(id: u8, name: &str) -> Option<(f32, bool)> {
    if matches!(name.strip_prefix("minecraft:").unwrap_or(name),"gold_ore"|"deepslate_gold_ore"|"redstone_ore"|"deepslate_redstone_ore"|"diamond_ore"|"deepslate_diamond_ore"|"lapis_ore"|"deepslate_lapis_ore"){
        return match id{
            WOODEN_PICKAXE=>Some((2.,false)),
            STONE_PICKAXE=>Some((4.,name.ends_with("lapis_ore"))),
            IRON_PICKAXE=>Some((6.,true)),
            WOODEN_HOE=>Some((1.,false)),
            _=>None,
        };
    }''')
put(f,s)
f="src/mining.rs";s=get(f)
rep('        "deepslate_iron_ore" => Some((4.5, false)),','        "deepslate_iron_ore" => Some((4.5, false)),\n        "gold_ore"|"redstone_ore"|"diamond_ore"|"lapis_ore"=>Some((3.,false)),\n        "deepslate_gold_ore"|"deepslate_redstone_ore"|"deepslate_diamond_ore"|"deepslate_lapis_ore"=>Some((4.5,false)),')
rep('        DEEPSLATE_COPPER_ORE => Some("minecraft:blocks/deepslate_copper_ore"),','''        DEEPSLATE_COPPER_ORE => Some("minecraft:blocks/deepslate_copper_ore"),
        GOLD_ORE=>Some("minecraft:blocks/gold_ore"),
        DEEPSLATE_GOLD_ORE=>Some("minecraft:blocks/deepslate_gold_ore"),
        REDSTONE_ORE=>Some("minecraft:blocks/redstone_ore"),
        DEEPSLATE_REDSTONE_ORE=>Some("minecraft:blocks/deepslate_redstone_ore"),
        DIAMOND_ORE=>Some("minecraft:blocks/diamond_ore"),
        DEEPSLATE_DIAMOND_ORE=>Some("minecraft:blocks/deepslate_diamond_ore"),
        LAPIS_ORE=>Some("minecraft:blocks/lapis_ore"),
        DEEPSLATE_LAPIS_ORE=>Some("minecraft:blocks/deepslate_lapis_ore"),''')
rep('        DEEPSLATE_COPPER_ORE => ItemStack::new(RAW_COPPER, (rng.next_int(4) + 2) as u8),','''        DEEPSLATE_COPPER_ORE => ItemStack::new(RAW_COPPER, (rng.next_int(4) + 2) as u8),
        GOLD_ORE|DEEPSLATE_GOLD_ORE=>ItemStack::new(RAW_GOLD,1),
        REDSTONE_ORE|DEEPSLATE_REDSTONE_ORE=>ItemStack::new(REDSTONE_DUST,(4+rng.next_int(2)) as u8),
        DIAMOND_ORE|DEEPSLATE_DIAMOND_ORE=>ItemStack::new(DIAMOND,1),
        LAPIS_ORE|DEEPSLATE_LAPIS_ORE=>ItemStack::new(LAPIS_LAZULI,(4+rng.next_int(6)) as u8),''')
rep('''                DEEPSLATE_COPPER_ORE => {
                    a["children"][0]["condition"]''','''                b if deep_ore_name(b).is_some()=>{
                    let (item,count,formula)=match b {
                        GOLD_ORE|DEEPSLATE_GOLD_ORE=>("raw_gold",None,"ore_drops"),
                        REDSTONE_ORE|DEEPSLATE_REDSTONE_ORE=>("redstone",Some((4,5)),"uniform_bonus_count"),
                        DIAMOND_ORE|DEEPSLATE_DIAMOND_ORE=>("diamond",None,"ore_drops"),
                        LAPIS_ORE|DEEPSLATE_LAPIS_ORE=>("lapis_lazuli",Some((4,9)),"ore_drops"),
                        _=>unreachable!(),
                    };
                    let i=usize::from(count.is_some());
                    a["children"][0]["condition"]=="minecraft:tool/can_silk_touch"
                    && a["children"][0]["name"]==format!("minecraft:{}",deep_ore_name(b).unwrap())
                    && x["name"]==format!("minecraft:{item}")
                    && m.as_array()?.len()==i+2
                    && count.is_none_or(|(lo,hi)|m[0]["type"]=="minecraft:set_count" && m[0]["count"]["type"]=="minecraft:uniform" && m[0]["count"]["min"]==lo && m[0]["count"]["max"]==hi)
                    && m[i]["type"]=="minecraft:apply_bonus" && m[i]["enchantment"]=="minecraft:fortune" && m[i]["formula"]==formula
                    && (formula!="uniform_bonus_count" || m[i]["parameters"]["bonusMultiplier"]==1)
                    && m[i+1]["type"]=="minecraft:explosion_decay"
                }
                DEEPSLATE_COPPER_ORE => {
                    a["children"][0]["condition"]''')
rep('''        let random = [GRAVEL, GLOWSTONE, SHORT_GRASS, DEEPSLATE_COPPER_ORE]
            .into_iter()''','''        let random = [GRAVEL, GLOWSTONE, SHORT_GRASS, DEEPSLATE_COPPER_ORE]
            .into_iter().chain(GOLD_ORE..=DEEPSLATE_LAPIS_ORE)''')
rep('''        let random = loot.random.contains(&state)
            && (state != DEEPSLATE_COPPER_ORE
                || matches!(selected.id, STONE_PICKAXE | IRON_PICKAXE));''','''        let correct_deep=deep_ore_name(state).is_some() && crate::tool::profile_for(selected.id,name).is_some_and(|p|p.1);
        if correct_deep && !loot.random.contains(&state){self.abort();return false}
        let random = loot.random.contains(&state)
            && (if deep_ore_name(state).is_some(){correct_deep}else{state != DEEPSLATE_COPPER_ORE || matches!(selected.id, STONE_PICKAXE | IRON_PICKAXE)});''')
put(f,s)
