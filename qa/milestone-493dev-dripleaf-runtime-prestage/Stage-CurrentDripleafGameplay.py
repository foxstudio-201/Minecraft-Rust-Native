from pathlib import Path
p=Path('qa/milestone-493dev-dripleaf-runtime-prestage/native-run/src')
def one(s,a,b):
 assert s.count(a)==1,(a[:120],s.count(a));return s.replace(a,b)
def edit(n,f):
 a=p/n;s=a.read_text(encoding='utf8');a.write_text(f(s),encoding='utf8')
def mining(s):
 s=one(s,'"hanging_roots" | "spore_blossom" | "cave_vines"','"big_dripleaf"|"big_dripleaf_stem"=>Some((0.1,true)),\n        "small_dripleaf"|"hanging_roots" | "spore_blossom" | "cave_vines"')
 s=one(s,'"gold_ore" | "redstone_ore" | "diamond_ore"','"redstone_block"=>Some((5.,false)),\n        "gold_ore" | "redstone_ore" | "diamond_ore"')
 s=one(s,'    hanging_roots:bool,','    hanging_roots:bool,\n    dripleaf:bool,')
 s=one(s,'            hanging_roots:crate::hanging_roots::verify_loot(r),','            hanging_roots:crate::hanging_roots::verify_loot(r),\n            dripleaf:crate::dripleaf_runtime::verify(r),')
 s=one(s,'        let roots=crate::hanging_roots::is_root(state)','        let dripleaf=crate::dripleaf_runtime::is(state);if dripleaf&&!loot.dripleaf{self.abort();return false}let roots=crate::hanging_roots::is_root(state)')
 s=one(s,'let Some(items) = (if roots || spore','let Some(items) = (if dripleaf || roots || spore')
 s=one(s,'||crate::hanging_roots::wet(state)\n','||crate::hanging_roots::wet(state)||crate::dripleaf_runtime::wet(state)\n')
 s=one(s,'            if roots{let drop=','            if dripleaf{let drop=crate::dripleaf_runtime::loot(state,selected.id==crate::lichen::SHEARS);if drop.id!=AIR{w.spawn_drop(pos,drop);}}\n            if roots{let drop=')
 s=one(s,'for b in (1..=MAX_STATE)\n            .chain([crate::dripstone::BLOCK])','for b in (1..=MAX_STATE)\n            .chain([crate::dripstone::BLOCK,crate::redstone_power::BLOCK])')
 s=one(s,'crate::dripstone::BLOCK | IRON_ORE | DIAMOND_ORE | DEEPSLATE_DIAMOND_ORE','crate::dripstone::BLOCK | crate::redstone_power::BLOCK | IRON_ORE | DIAMOND_ORE | DEEPSLATE_DIAMOND_ORE')
 return s
edit('mining.rs',mining)
edit('tool.rs',lambda s:one(s,'if local=="hanging_roots"{return Some((1.,true))}','if local=="redstone_block"{return Some(match id{WOODEN_PICKAXE=>(2.,true),STONE_PICKAXE=>(4.,true),IRON_PICKAXE=>(6.,true),_=>(1.,false)})}if matches!(local,"small_dripleaf"|"big_dripleaf"|"big_dripleaf_stem"|"hanging_roots"){return Some((1.,true))}'))
edit('craft.rs',lambda s:one(one(s,'"redstone" => Some(REDSTONE_DUST),','"redstone" => Some(REDSTONE_DUST),"redstone_block"=>Some(crate::redstone_power::BLOCK),"small_dripleaf"=>Some(crate::small_dripleaf::ITEM),"big_dripleaf"=>Some(crate::big_dripleaf::ITEM),'),'            "iron_pickaxe",','            "iron_pickaxe","redstone_block","redstone",'))
edit('render.rs',lambda s:one(s,'pub fn source_model_offset(b: NativeId, p: Pos) -> [f64; 3] {','pub fn source_model_offset(b: NativeId, p: Pos) -> [f64; 3] {\n    if crate::small_dripleaf::Small::decode(b).is_some(){return crate::small_dripleaf::offset(p)}'))
edit('main.rs',lambda s:one(s,'                            w.advance_leaf_tick();\n                            w.advance_falling_tick();\n                            renderer.tick_spore_particles','                            dripleaf_runtime::contact(&mut w,&p);\n                            w.advance_leaf_tick();\n                            w.advance_falling_tick();\n                            renderer.tick_spore_particles'))
print('DRIPLEAF_AND_DIRECT_POWER_GAMEPLAY_STAGED')
