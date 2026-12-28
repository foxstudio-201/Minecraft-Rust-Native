from pathlib import Path
import re
for p in Path("src").glob("*.rs"):
 s=p.read_text()
 if p.name=="world.rs":
  s=s.replace("    pub camera_eye_override: Option<f32>,","    pub snow:crate::powder::SnowState,\n    pub camera_eye_override: Option<f32>,",1)
 s=re.sub(r"(?m)^( +)camera_eye_override: None,",r"\1snow:Default::default(),\n\1camera_eye_override: None,",s)
 if p.name=="travel.rs":
  s=s.replace("    pub fall_distance: f64,","    pub fall_distance: f64,\n    pub snow:crate::powder::SnowState,",1)
  # Only Travel literals (Player literals get snow via camera_eye_override).
  s=re.sub(r"(?m)^( +)fall_distance: 0\.,(?=\n\s*\};)",r"\1fall_distance: 0.,\n\1snow:Default::default(),",s)
 if p.name=="world.rs":
  s=s.replace("            fall_distance: p.fall_distance,","            fall_distance: p.fall_distance,\n            snow:p.snow,",1)
 p.write_text(s)
p=Path("src/travel.rs");s=p.read_text()
s=s.replace('let speed = if sprint { 0.13000001f32 } else { 0.1f32 };','''let speed=if state.snow.frozen==0{if sprint{0.13000001f32}else{0.1f32}}else{
        let base=0.1f64+(-0.05f32*state.snow.percent())as f64;
        (base*if sprint{1.3}else{1.})as f32
    };''',1)
s=s.replace('''    let d = crate::collision::sneak_backoff(
        w,
        state.pos,
        state.pose,
        state.velocity,''','''    let mut input=state.velocity;
    if state.snow.stuck{
        for i in 0..3{input[i]*=crate::powder::STUCK[i];}
        state.velocity=[0.;3];state.snow.stuck=false;
    }
    let d=crate::collision::sneak_backoff(
        w,state.pos,state.pose,input,''',1)
s=s.replace('''    let moved = crate::collision::resolve(
        w,
        crate::collision::Bounds::player_pose(state.pos[0], state.pos[1], state.pos[2], state.pose),
        d,
        state.grounded,
        0.6,
    );''','''    let moved=crate::collision::resolve_snow(w,
        crate::collision::Bounds::player_pose(state.pos[0],state.pos[1],state.pos[2],state.pose),
        d,state.grounded,0.6,Some((state.pos[1],state.fall_distance,state.snow.walks,shift)));''',1)
p.write_text(s)
p=Path("src/world.rs");s=p.read_text()
a='''            p.health = (p.health - crate::travel::fall_damage(distance, 1.).max(0) as f32).max(0.);'''
b='''            let below=self.get(state.pos[0].floor()as i32,(state.pos[1]-1e-5).floor()as i32,state.pos[2].floor()as i32);
            if below!=POWDER_SNOW{p.health=(p.health-crate::travel::fall_damage(distance,1.).max(0)as f32).max(0.);}
'''
assert a in s;s=s.replace(a,b,1)
a='''        state.pose = crate::travel::choose_pose(self, state.pos, state.pose, state.swimming, shift);'''
b='''        state.snow.clock=state.snow.clock.wrapping_add(1);
        state.snow.inside=crate::powder::touches(self,pos,state.pos,state.pose,p.fall_distance,state.snow.walks,shift);
        if state.snow.inside && self.get(state.pos[0].floor()as i32,state.pos[1].floor()as i32,state.pos[2].floor()as i32)==POWDER_SNOW{
            state.snow.stuck=true;p.fall_distance=0.;
        }
        state.snow.frozen=crate::powder::freeze(state.snow.frozen,state.snow.inside,!state.snow.walks);
        p.health=(p.health-crate::powder::freeze_damage(state.snow.frozen,state.snow.clock,!state.snow.walks)).max(0.);
        p.snow=state.snow;
        state.pose = crate::travel::choose_pose(self, state.pos, state.pose, state.swimming, shift);'''
assert a in s;s=s.replace(a,b,1)
# Save format 70/71 has the same sections as 68/69 and an explicit snow row
# following motion. Existing older save layouts are unchanged.
a='''        let has_motion = has_tools'''
s=s.replace(a,'''        let with_powder=p.snow.active();
        let has_tools=has_tools||with_powder;
        let has_motion = has_tools''',1)
s=s.replace('''            if !self.furnaces.is_empty() {
                if self.flat.is_some() { 69 } else { 68 }''','''            if with_powder{
                if self.flat.is_some(){71}else{70}
            }else if !self.furnaces.is_empty() {
                if self.flat.is_some() { 69 } else { 68 }''',1)
a='''        s.push_str(&format!(
            "hotbar {}\\n",'''
s=s.replace(a,'''        if with_powder{s.push_str(&format!("powder {} {} {} {}\\n",p.snow.frozen,p.snow.stuck,p.snow.inside,p.snow.clock));}
        s.push_str(&format!(
            "hotbar {}\\n",''',1)
s=s.replace('''        if !self.furnaces.is_empty()
            || self.falling.active()''','''        if with_powder || !self.furnaces.is_empty()
            || self.falling.active()''',1)
s=s.replace('''        } else if self.falling.active() || !self.furnaces.is_empty() {
            s.push_str("farm_random none\\n");''','''        } else if with_powder||self.falling.active() || !self.furnaces.is_empty() {
            s.push_str("farm_random none\\n");''',1)
s=s.replace('''        if self.falling.active() || !self.furnaces.is_empty() {
            let f = &self.falling;''','''        if with_powder||self.falling.active() || !self.furnaces.is_empty() {
            let f = &self.falling;''',1)
s=s.replace('''        if !self.furnaces.is_empty() {
            s.push_str(&format!("furnaces {}\\n", self.furnaces.len()));''','''        if with_powder||!self.furnaces.is_empty() {
            s.push_str(&format!("furnaces {}\\n", self.furnaces.len()));''',1)
s=s.replace('''        let with_furnaces = matches!(''','''        let with_powder=matches!(raw_header,Some("XYO_VOXEL_WORLD 70")|Some("XYO_VOXEL_WORLD 71"));
        let with_furnaces = with_powder||matches!(''',1)
s=s.replace('| Some("XYO_VOXEL_WORLD 68") => Some("XYO_VOXEL_WORLD 40"),','| Some("XYO_VOXEL_WORLD 68")|Some("XYO_VOXEL_WORLD 70") => Some("XYO_VOXEL_WORLD 40"),',1)
s=s.replace('| Some("XYO_VOXEL_WORLD 69") => Some("XYO_VOXEL_WORLD 41"),','| Some("XYO_VOXEL_WORLD 69")|Some("XYO_VOXEL_WORLD 71") => Some("XYO_VOXEL_WORLD 41"),',1)
a='''        let mut hotbar = HOTBAR;'''
b='''        let mut snow=crate::powder::SnowState::default();
        if with_powder{
            let row=it.next().ok_or_else(invalid)?.split_whitespace().collect::<Vec<_>>();
            if row.len()!=5||row[0]!="powder"{return Err(invalid())}
            snow.frozen=row[1].parse().map_err(|_|invalid())?;
            snow.stuck=row[2].parse().map_err(|_|invalid())?;
            snow.inside=row[3].parse().map_err(|_|invalid())?;
            snow.clock=row[4].parse().map_err(|_|invalid())?;
            if snow.frozen>crate::powder::FULL_FREEZE{return Err(invalid())}
        }
        let mut hotbar = HOTBAR;'''
# This anchor occurs within restore only? assert.
aidx=s.index("    pub fn restore_with_source");idx=s.index(a,aidx);s=s[:idx]+s[idx:].replace(a,b,1)
s=s.replace('''                motion_velocity,
                jump_delay,
                fall_distance,
                health,''','''                motion_velocity,
                jump_delay,
                fall_distance,
                health,''',1)
a='''                eye_water,
                pose,
                swimming,
                snow:Default::default(),
                camera_eye_override: None,'''
if a not in s:a='''                eye_water,
                pose,
                swimming,
                snow:Default::default(),
                camera_eye_override: None,'''
assert a in s;s=s.replace(a,'''                eye_water,pose,swimming,snow,camera_eye_override:None,''',1)
p.write_text(s)
