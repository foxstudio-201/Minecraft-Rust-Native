from pathlib import Path
import sys
q=Path(sys.argv[1]);p=q/'native-run/src/world.rs';s=p.read_text(encoding='utf8')
def once(a,b):
 global s
 assert s.count(a)==1,(a[:100],s.count(a));s=s.replace(a,b)
once('    drop_sequence: u64,','    drop_sequence: u64,\n    /// None is legacy/demo save policy (retain inventory); explicit source Survival rule for new worlds.\n    pub survival_death: Option<crate::death_source::DeathRules>,')
once('            drop_sequence: 0,','            drop_sequence: 0,\n            survival_death: None,')
once('    pub fn spawn_survival(&self)->Player {','''    pub fn initialize_new_survival(&mut self)->Player {
        use std::sync::atomic::{AtomicU64,Ordering};static NONCE:AtomicU64=AtomicU64::new(8682522807148012);
        let nanos=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0,|v|v.as_nanos()as u64);
        let seed=NONCE.fetch_add(0x9e3779b97f4a7c15,Ordering::Relaxed)^nanos;
        self.configure_survival_death(false,seed);self.spawn_survival()
    }
    pub fn configure_survival_death(&mut self,keep_inventory:bool,seed:u64){self.survival_death=Some(crate::death_source::DeathRules{keep_inventory,random:crate::farm::FarmRandom::new(seed)});}
    pub fn spawn_survival(&self)->Player {''')
# Live new-world rule is not retroactive to legacy save files. All edited inventories are validated before any drop/reset.
a='    pub fn spawn_drop(&mut self, pos: Pos, stack: ItemStack) {';assert s.count(a)==1;s=s.replace(a,'''    /// Original death equipment removal for the currently implemented Survival main/offhand slots.
    /// Vanishing, armor, XP entities and other game modes require independent native feature support.
    pub fn process_survival_death(&mut self,p:&mut Player)->Result<usize,String>{
        if p.health>0. {return Ok(0)}let Some(rules)=self.survival_death else{return Ok(0)};if rules.keep_inventory{return Ok(0)}
        let ordered=(27..36).chain(0..27).chain(std::iter::once(36));let stacks=ordered.filter_map(|i|{let s=p.inventory_stack(i);(s.id!=AIR&&s.count>0).then_some((i,s))}).collect::<Vec<_>>();
        if stacks.iter().any(|(_,s)|!crate::drops::supported_item(s.id)){return Err("Death contains unsupported item; inventory preserved".into())}
        for (slot,stack) in &stacks {self.spawn_survival_death_drop(p,*stack,true)?;p.set_inventory_stack(*slot,ItemStack::EMPTY);}
        Ok(stacks.len())
    }
    /// Original Player.remove closes carried/crafting slots separately using normal toss, regardless of keepInventory.
    pub fn remove_dead_survival_menu(&mut self,p:&mut Player)->Result<usize,String>{
        if p.health>0.||self.survival_death.is_none(){return Ok(0)}let stacks=std::iter::once(p.carried).chain(p.crafting).chain(p.table_crafting).filter(|s|s.id!=AIR&&s.count>0).collect::<Vec<_>>();
        if stacks.iter().any(|s|!crate::drops::supported_item(s.id)){return Err("Removed menu contains unsupported item; menu preserved".into())}
        for stack in &stacks {self.spawn_survival_death_drop(p,*stack,false)?;}
        p.carried=ItemStack::EMPTY;p.crafting=[ItemStack::EMPTY;4];p.table_crafting=[ItemStack::EMPTY;9];Ok(stacks.len())
    }
    fn spawn_survival_death_drop(&mut self,p:&Player,stack:ItemStack,scatter:bool)->Result<(),String>{
        let r=&mut self.survival_death.as_mut().ok_or("Missing explicit Survival death rule")?.random;
        let velocity=if scatter{crate::death_source::death_scatter(r)}else{crate::death_source::normal_menu_toss(r,(p.yaw+180.).rem_euclid(360.),-p.pitch)};
        let [x,y,z]=p.physical_position();self.drop_sequence=self.drop_sequence.wrapping_add(1);
        let mut drop=crate::drops::spawn_block((x.floor()as i32,y.floor()as i32,z.floor()as i32),stack,self.drop_sequence,self.seed);
        drop.body.pos=crate::death_source::death_position(x,y,z,p.pose.eye());drop.body.velocity=velocity;drop.body.delay=crate::death_source::PICKUP_DELAY;
        self.drops.push(drop);Ok(())
    }
'''+a)
# Spawn reset preserves exact source keepInventory retained stacks, including durability. Legacy saves remain historical retention rather than silently switching.
once('''        let items = p.hotbar;
        let counts = p.hotbar_counts;''','''        let keep=self.survival_death.map_or(true,|r|r.keep_inventory);
        if !keep{*p=self.spawn_survival();return;}
        let items = p.hotbar;
        let counts = p.hotbar_counts;
        let damage = p.hotbar_damage;''')
once('''        p.hotbar_counts = counts;
        p.backpack = backpack;''','''        p.hotbar_counts = counts;
        p.hotbar_damage = damage;
        p.backpack = backpack;''')
# New explicit death-rule saves use v86/87 with all existing sections; legacy world formats remain byte-compatible.
once('        let with_farmland = self.leaf_queue.has_farmland_pending();','        let with_death_rules=self.survival_death.is_some();\n        let with_farmland = with_death_rules||self.leaf_queue.has_farmland_pending();')
once('''            if with_farmland {
                if self.flat.is_some() { 85 } else { 84 }''','''            if with_death_rules {if self.flat.is_some(){87}else{86}}
            else if with_farmland {
                if self.flat.is_some() { 85 } else { 84 }''')
once('''        if with_hive {
            s.push_str(&self.generated_hives.encode());
        }
        let mut palette''','''        if with_hive {
            s.push_str(&self.generated_hives.encode());
        }
        if let Some(r)=self.survival_death {s.push_str(&format!("survival_death_rule {} {} {}\\n",u8::from(r.keep_inventory),r.random.selector,r.random.random));}
        let mut palette''')
once('''        let with_farmland = matches!(
            raw_header,
            Some("XYO_VOXEL_WORLD 84") | Some("XYO_VOXEL_WORLD 85")
        );''','''        let with_death_rules=matches!(raw_header,Some("XYO_VOXEL_WORLD 86")|Some("XYO_VOXEL_WORLD 87"));
        let with_farmland = with_death_rules||matches!(
            raw_header,
            Some("XYO_VOXEL_WORLD 84") | Some("XYO_VOXEL_WORLD 85")
        );''')
once('            | Some("XYO_VOXEL_WORLD 84") => Some("XYO_VOXEL_WORLD 40"),','            | Some("XYO_VOXEL_WORLD 84")\n            | Some("XYO_VOXEL_WORLD 86") => Some("XYO_VOXEL_WORLD 40"),')
once('            | Some("XYO_VOXEL_WORLD 85") => Some("XYO_VOXEL_WORLD 41"),','            | Some("XYO_VOXEL_WORLD 85")\n            | Some("XYO_VOXEL_WORLD 87") => Some("XYO_VOXEL_WORLD 41"),')
once('''        let mut palette = Vec::new();
        let mut expected = BTreeMap::new();''','''        if with_death_rules{let line=it.next().ok_or_else(invalid)?.split_whitespace().collect::<Vec<_>>();if line.len()!=4||line[0]!="survival_death_rule"{return Err(invalid())}let keep=match line[1]{"0"=>false,"1"=>true,_=>return Err(invalid())};let selector=line[2].parse::<i32>().map_err(|_|invalid())?;let random=line[3].parse::<u64>().map_err(|_|invalid())?;if random>=1u64<<48{return Err(invalid())}w.survival_death=Some(crate::death_source::DeathRules{keep_inventory:keep,random:crate::farm::FarmRandom{selector,random}});}
        let mut palette = Vec::new();
        let mut expected = BTreeMap::new();''')
p.write_text(s,encoding='utf8')
p=q/'native-run/src/main.rs';s=p.read_text(encoding='utf8')
# Existing source proof fixtures retain their explicit previous setup; actual title creation/direct creation configure source rule.
once('''                                    let fresh = if form.flat {''','''                                    let mut fresh = if form.flat {''')
once('''                                    let player = if cfg.prototype{fresh.spawn()}else{fresh.spawn_survival()};''','''                                    let player = if cfg.prototype{fresh.spawn()}else{fresh.initialize_new_survival()};''')
once('''                let w = if is_proof || cfg.prototype {
                    World::new(cfg.seed)''','''                let mut w = if is_proof || cfg.prototype {
                    World::new(cfg.seed)''')
once('''                let p = if is_proof||cfg.prototype{w.spawn()}else{w.spawn_survival()};''','''                let p = if is_proof||cfg.prototype{w.spawn()}else{w.initialize_new_survival()};''')
# Same actual existing death screen event handlers; no new death UI, no legacy drop behavior change.
once('''                            death_clock = 0.;
                            dead_last = true;''','''                            death_clock = 0.;
                            w.process_survival_death(&mut p)?;
                            dead_last = true;''')
once('''                            w.advance_water_tick();
                        }
                        let mut mouse = POINT::default();''','''                            w.advance_water_tick();
                            if w.survival_death.is_some(){w.tick_drops(&mut p);}
                        }
                        let mut mouse = POINT::default();''')
once('''                                startup::DeathAction::Title => {
                                    return_title = true;''','''                                startup::DeathAction::Title => {
                                    w.remove_dead_survival_menu(&mut p)?;
                                    return_title = true;''')
once('''                                startup::DeathAction::Respawn => {
                                    w.respawn(&mut p);''','''                                startup::DeathAction::Respawn => {
                                    w.remove_dead_survival_menu(&mut p)?;
                                    w.respawn(&mut p);''')
p.write_text(s,encoding='utf8')
