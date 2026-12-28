from pathlib import Path
def read(f):return Path(f).read_text(encoding="utf-8")
def write(f,s):Path(f).write_text(s,encoding="utf-8")
def rep(a,b,n=1):
 global s
 assert s.count(a)>=n,(a,s.count(a))
 s=s.replace(a,b,n)
f="src/world.rs";s=read(f)
rep('pub const MAX_STATE: u8 = 154;','''pub const REDSTONE_ORE_LIT:u8=155;
pub const DEEPSLATE_REDSTONE_ORE_LIT:u8=156;
pub const MAX_STATE:u8=156;
pub fn redstone_unlit(b:u8)->u8{match b{REDSTONE_ORE_LIT=>REDSTONE_ORE,DEEPSLATE_REDSTONE_ORE_LIT=>DEEPSLATE_REDSTONE_ORE,_=>b}}
pub fn redstone_lit(b:u8)->bool{matches!(b,REDSTONE_ORE_LIT|DEEPSLATE_REDSTONE_ORE_LIT)}
pub fn redstone_state(b:u8)->bool{matches!(redstone_unlit(b),REDSTONE_ORE|DEEPSLATE_REDSTONE_ORE)}
pub fn redstone_emission(b:u8)->u8{if redstone_lit(b){9}else{0}}
''')
rep('pub fn deep_ore_name(b: u8) -> Option<&\'static str> {','pub fn deep_ore_name(b: u8) -> Option<&\'static str> {\n    let b=redstone_unlit(b);')
rep('    pub fn interact_item(&mut self, p: &mut Player, place: bool) -> bool {','''    pub fn activate_redstone(&mut self,p:Pos)->bool{
        let b=self.get(p.0,p.1,p.2);
        match b{
            REDSTONE_ORE=>self.set(p,REDSTONE_ORE_LIT),
            DEEPSLATE_REDSTONE_ORE=>self.set(p,DEEPSLATE_REDSTONE_ORE_LIT),
            _=>false,
        }
    }
    pub fn redstone_step(&mut self,p:&Player)->bool{
        if !p.grounded || p.pose==PlayerPose::Crouching{return false}
        let pos=p.physical_position();
        self.activate_redstone((pos[0].floor() as i32,(pos[1]-0.2).floor() as i32,pos[2].floor() as i32))
    }
    pub fn interact_item(&mut self, p: &mut Player, place: bool) -> bool {''')
rep('''        if !place {
            return self.interact(p, false);
        }
        if matches!(item, WOODEN_HOE | WHEAT_SEEDS) {''','''        if !place {
            return self.interact(p, false);
        }
        let mut lit_changed=false;
        if p.pose!=PlayerPose::Crouching || item==AIR {
            if let Some(h)=self.hit(p.eye(),p.direction(),4.5){
                if redstone_state(self.get(h.block.0,h.block.1,h.block.2)){
                    lit_changed=self.activate_redstone(h.block);
                    // Source useItemOn returns SUCCESS for non-BlockItem; valid block
                    // placement passes through to normal right-click placement.
                    if item==AIR || item>=200 && item!=OAK_SAPLING_ITEM{return true}
                }
            }
        }
        if matches!(item, WOODEN_HOE | WHEAT_SEEDS) {''')
rep('''            if !self.interact(p, true) {
                return false;
            }
            let count = crate::mining::consume_placement''','''            if !self.interact(p, true) {
                return lit_changed;
            }
            let count = crate::mining::consume_placement''')
rep('''                (farmland(b) || wheat(b)) && self.chunks.contains_key(&Self::key(x, z))''','''                (farmland(b) || wheat(b) || redstone_lit(b)) && self.chunks.contains_key(&Self::key(x, z))''')
rep('''                if let Some(b) = crate::farm::cell_tick(self, p, &mut rng) {''','''                if let Some(b) = crate::farm::cell_tick(self, p, &mut rng) {''') 
rep('''    pub fn random_loot(&mut self, b: u8) -> ItemStack {
        let seed''','''    pub fn random_loot(&mut self, b: u8) -> ItemStack {
        let b=redstone_unlit(b);
        let seed''')
write(f,s)
f="src/mining.rs";s=read(f)
rep('''        let pos = hit.block;
        let state = w.get(pos.0, pos.1, pos.2);''','''        let pos = hit.block;
        w.activate_redstone(pos);
        let state = w.get(pos.0, pos.1, pos.2);''')
rep('''        let correct_deep = deep_ore_name(state).is_some()''','''        let canonical_state=redstone_unlit(state);
        let correct_deep = deep_ore_name(state).is_some()''')
rep('correct_deep && !loot.random.contains(&state)','correct_deep && !loot.random.contains(&canonical_state)')
rep('let random = loot.random.contains(&state)','let random = loot.random.contains(&canonical_state)')
# source RNG canonical state already remapped by World.random_loot
write(f,s)
f="src/palette.rs";s=read(f)
rep('matches!(b, REDSTONE_ORE | DEEPSLATE_REDSTONE_ORE)','redstone_state(b)')
rep('props(&[("lit", "false")])','props(&[("lit", if redstone_lit(b){"true"}else{"false"})])')
write(f,s)
f="src/farm.rs";s=read(f)
rep('''    let b = w.get(p.0, p.1, p.2);
    if farmland(b) {''','''    let b = w.get(p.0, p.1, p.2);
    if redstone_lit(b){return Some(redstone_unlit(b));}
    if farmland(b) {''')
write(f,s)
f="src/worldgen.rs";s=read(f)
rep('self.deep_ores.is_some() && deep_ore_name(*b).is_some()','self.deep_ores.is_some() && (GOLD_ORE..=DEEPSLATE_LAPIS_ORE).contains(b)')
write(f,s)
f="src/main.rs";s=read(f)
rep('''                            camera_eye_old = camera_eye;''','''                            let redstone_stepped=w.redstone_step(&p);
                            if redstone_stepped && live_table.is_some(){renderer.update_proof_lighting(&w,false)?;}
                            camera_eye_old = camera_eye;''')
# when miner activates ore during an ongoing attack, source light changed even before block breaks
# refresh source proof lighting whenever changed state marks dirty (actual source live lighting remains opt-in).
# separate full-volume source lighting checkpoint will dispatch only after verified profiles.
write(f,s)
