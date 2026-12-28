from pathlib import Path
p=Path(r'D:\dev\26.4.1 Rust\qa\milestone-511dev-fluid-survival-prestage\native-run\src\world.rs');s=p.read_text(encoding='utf8');a='''        p.eye_water = pre.eye_water;
        let (air, damage) = crate::travel::air_tick(p.air, pre.eye_water);
        p.air = air;
        let hp=p.health;p.health = (p.health - damage).max(0.);if hp>0.&&p.health<=0.{p.death_cause=crate::death_rule::Cause::Drown;}
''';assert s.count(a)==1;s=s.replace(a,'        p.eye_water = pre.eye_water;\n');a='''        state.snow.clock = state.snow.clock.wrapping_add(1);''';assert s.count(a)==1;s=s.replace(a,'''        // ServerPlayer doTick observes the resolved movement position, before
        // movement-inside lava/water effects. Client-only prediction keeps air
        // presentation without invoking a second server damage path.
        if authoritative {crate::fluid_survival::base_tick(p,after,pos);}else{p.eye_water=after.eye_water;p.air=crate::travel::air_tick(p.air,after.eye_water).0;}
        state.snow.clock = state.snow.clock.wrapping_add(1);''');a='''        if authoritative&&p.health>0. {let d=[state.pos[0]-pos[0],state.pos[1]-pos[1],state.pos[2]-pos[2]];crate::cactus::apply_player_contact(self,p,pos,state.pos,d[0].abs()<d[2].abs());}
        p.snow = state.snow;''';assert s.count(a)==1;s=s.replace(a,'''        p.snow = state.snow;
        if authoritative {let d=[state.pos[0]-pos[0],state.pos[1]-pos[1],state.pos[2]-pos[2]];crate::fluid_survival::apply_movement(self,p,pos,state.pos,state.pose,d[0].abs()<d[2].abs());if p.health>0.{crate::cactus::apply_player_contact(self,p,pos,state.pos,d[0].abs()<d[2].abs());}}''');p.write_text(s,encoding='utf8')
