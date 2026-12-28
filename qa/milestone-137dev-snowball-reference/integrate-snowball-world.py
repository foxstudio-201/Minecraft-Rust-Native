from pathlib import Path
p=Path('src/world.rs');s=p.read_text()
def rep(a,b):
 global s
 assert s.count(a)==1,(a[:120],s.count(a));s=s.replace(a,b)
rep('    pub drops: Vec<crate::drops::DropEntity>,','    pub drops: Vec<crate::drops::DropEntity>,\n    pub snowballs:Vec<crate::snowball::Snowball>,')
rep('            drops: Vec::new(),','            drops:vec![],\n            snowballs:vec![],')
rep('        if !bucket_item(item) {\n            if p.hotbar_counts','''        if item==SNOWBALL{
            if p.hotbar_counts[p.selected]==0{return false}
            let stack=p.inventory_stack(27+p.selected);
            self.snowballs.push(crate::snowball::spawn_from_player(p,crate::snowball::unique_seed()));
            p.set_inventory_stack(27+p.selected,stack.with_count(stack.count-1));
            return true
        }
        if !bucket_item(item) {
            if p.hotbar_counts''')
rep('    pub fn tick_drops(&mut self, p: &mut Player) {','''    pub fn tick_snowballs(&mut self){
        let mut bodies=std::mem::take(&mut self.snowballs);
        for ball in &mut bodies{ball.tick_world(self);}
        bodies.retain(|ball|!ball.removed&&ball.pos[1]>=self.min_y()as f64-64.);
        self.snowballs=bodies;
    }
    pub fn tick_drops(&mut self, p: &mut Player) {''')
rep('        let with_weather = self.weather != crate::weather::Weather::default();','        let with_projectiles=!self.snowballs.is_empty();\n        let with_weather=with_projectiles||self.weather!=crate::weather::Weather::default();')
rep('            if with_weather {\n                if self.flat.is_some() { 75 } else { 74 }','            if with_projectiles{if self.flat.is_some(){77}else{76}} else if with_weather {\n                if self.flat.is_some() { 75 } else { 74 }')
rep('''        if with_powder
            || !self.furnaces.is_empty()
            || self.falling.active()
            || self.farm_random.is_some()
            || !self.random_loot.is_empty()
        {
            s.push_str''','''        if with_projectiles{
            s.push_str(&format!("snowballs {}\\n",self.snowballs.len()));
            for ball in &self.snowballs{s.push_str(&ball.encode());s.push('\\n');}
        }
        if with_powder
            || !self.furnaces.is_empty()
            || self.falling.active()
            || self.farm_random.is_some()
            || !self.random_loot.is_empty()
        {
            s.push_str''')
rep('''        let with_weather = matches!(
            raw_header,
            Some("XYO_VOXEL_WORLD 74") | Some("XYO_VOXEL_WORLD 75")
        );''','''        let with_projectiles=matches!(raw_header,Some("XYO_VOXEL_WORLD 76")|Some("XYO_VOXEL_WORLD 77"));
        let with_weather=with_projectiles||matches!(raw_header,Some("XYO_VOXEL_WORLD 74")|Some("XYO_VOXEL_WORLD 75"));''')
rep('            | Some("XYO_VOXEL_WORLD 74") => Some("XYO_VOXEL_WORLD 40"),','            | Some("XYO_VOXEL_WORLD 74") | Some("XYO_VOXEL_WORLD 76") => Some("XYO_VOXEL_WORLD 40"),')
rep('            | Some("XYO_VOXEL_WORLD 75") => Some("XYO_VOXEL_WORLD 41"),','            | Some("XYO_VOXEL_WORLD 75") | Some("XYO_VOXEL_WORLD 77") => Some("XYO_VOXEL_WORLD 41"),')
rep('''        if with_random {
            let row = it''','''        if with_projectiles{
            let row=it.next().ok_or_else(invalid)?.split_whitespace().collect::<Vec<_>>();
            if row.len()!=2||row[0]!="snowballs"{return Err(invalid())}
            let count=row[1].parse::<usize>().map_err(|_|invalid())?;
            if count>100000{return Err(invalid())}
            for _ in 0..count{w.snowballs.push(crate::snowball::Snowball::decode(it.next().ok_or_else(invalid)?).ok_or_else(invalid)?);}
        }
        if with_random {
            let row = it''')
p.write_text(s)
p=Path('src/main.rs');s=p.read_text();a='''                            w.tick_drops(&mut p);
                            if let Some(loot)''';assert s.count(a)==1;p.write_text(s.replace(a,'''                            w.tick_drops(&mut p);
                            w.tick_snowballs();
                            if let Some(loot)'''))

