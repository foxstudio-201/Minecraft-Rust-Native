from pathlib import Path
import re
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-511dev-fluid-survival-prestage\native-run\src')
for p in q.rglob('*.rs'):
 s=p.read_text(encoding='utf8');old=s
 if p.name=='world.rs':
  a='    pub void_damage: crate::void_source::IsolatedVoidCooldown,';assert s.count(a)==1;s=s.replace(a,'    pub fire_ticks: i16,\n'+a)
 # All explicit Player literals with old shared damage field, leaving struct field alone.
 s=re.sub(r'(?<!pub )\bvoid_damage\s*:', 'fire_ticks:0,void_damage:',s)
 if s!=old:p.write_text(s,encoding='utf8')
p=q/'world.rs';s=p.read_text(encoding='utf8');a='let y=p.physical_position()[1];let with_void_state=with_mixed_fluid||';assert s.count(a)==1;s=s.replace(a,'let with_player_fire=p.fire_ticks!=0;let y=p.physical_position()[1];let with_void_state=with_player_fire||with_mixed_fluid||');a='''        let mut s = format!(
            "XYO_VOXEL_WORLD {}\\nseed {}\\n",
            if with_mixed_fluid''';assert s.count(a)==1;s=s.replace(a,'''        let base_version=if with_mixed_fluid''');a='''            },
            self.seed
        );
        if let Some(rule)=self.death_rule''';assert s.count(a)==1;s=s.replace(a,'''            };
        // v96/97 wraps exactly one original fluid storage schema (90..95), so
        // adding the signed source Fire tag never changes active/empty or mixed queue semantics.
        let mut s=if with_player_fire{format!("XYO_VOXEL_WORLD {}\\nfluid_survival_base {}\\nseed {}\\n",if self.flat.is_some(){97}else{96},base_version,self.seed)}else{format!("XYO_VOXEL_WORLD {}\\nseed {}\\n",base_version,self.seed)};
        if let Some(rule)=self.death_rule''');a='if with_void_state{s.push_str(&format!("void_hurt {}\\n",p.void_damage.hurt));}';assert s.count(a)==1;s=s.replace(a,a+'\n        if with_player_fire{s.push_str(&format!("player_fire {}\\n",p.fire_ticks));}');a='''        let raw_header = it.next();
        let explicit_empty_initial_fluid=''';assert s.count(a)==1;s=s.replace(a,'''        let actual_header=it.next();
        let with_player_fire=matches!(actual_header,Some("XYO_VOXEL_WORLD 96")|Some("XYO_VOXEL_WORLD 97"));
        let raw_header=if with_player_fire{match(actual_header,it.next()){
            (Some("XYO_VOXEL_WORLD 96"),Some("fluid_survival_base 90"))=>Some("XYO_VOXEL_WORLD 90"),
            (Some("XYO_VOXEL_WORLD 96"),Some("fluid_survival_base 92"))=>Some("XYO_VOXEL_WORLD 92"),
            (Some("XYO_VOXEL_WORLD 96"),Some("fluid_survival_base 94"))=>Some("XYO_VOXEL_WORLD 94"),
            (Some("XYO_VOXEL_WORLD 97"),Some("fluid_survival_base 91"))=>Some("XYO_VOXEL_WORLD 91"),
            (Some("XYO_VOXEL_WORLD 97"),Some("fluid_survival_base 93"))=>Some("XYO_VOXEL_WORLD 93"),
            (Some("XYO_VOXEL_WORLD 97"),Some("fluid_survival_base 95"))=>Some("XYO_VOXEL_WORLD 95"),_=>return Err(invalid())}}else{actual_header};
        let explicit_empty_initial_fluid=''');a='let void_hurt=if with_void_state{let n=it.next().ok_or_else(invalid)?.strip_prefix("void_hurt ").ok_or_else(invalid)?.parse::<u32>().map_err(|_|invalid())?;if n>10{return Err(invalid())}n}else{0};';assert s.count(a)==1;s=s.replace(a,a+'\n        let player_fire=if with_player_fire{it.next().ok_or_else(invalid)?.strip_prefix("player_fire ").ok_or_else(invalid)?.parse::<i16>().map_err(|_|invalid())?}else{0};');a='fire_ticks:0,void_damage: crate::void_source::IsolatedVoidCooldown::load_hurt_only(void_hurt),';assert s.count(a)==1;s=s.replace(a,'fire_ticks:player_fire,void_damage: crate::void_source::IsolatedVoidCooldown::load_hurt_only(void_hurt),');a='''                eye_water,
                pose,
                swimming,
                snow,''';assert s.count(a)==1;s=s.replace(a,'''                // Original fresh loaded entity fluid tracker is empty until its next update.
                eye_water:if with_player_fire{false}else{eye_water},
                pose,
                swimming,
                snow,''');p.write_text(s,encoding='utf8')
