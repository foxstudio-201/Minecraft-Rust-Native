use crate::{
    collision::{Bounds, sweep},
    world::*,
};
use std::path::Path;
#[derive(Debug, Clone, Copy)]
pub struct DropBody {
    pub pos: [f64; 3],
    pub velocity: [f64; 3],
    pub grounded: bool,
    pub fall_distance: f64,
    // Source Entity.stuckSpeedMultiplier is transient, not persisted in NBT.
    pub powder_stuck:bool,
    // Original finalMovementsThisTick is transient; skip cadence replays its effects.
    pub last_motion_start:Option<[f64;3]>,
    pub last_motion_z_first:bool,
    pub last_motion_axis_dependent:bool,
    pub no_physics:bool,
    pub escape_random:crate::farm::FarmRandom,
    pub age: u16,
    pub delay: u16,
    pub phase: u8,
}
impl DropBody {
    pub fn bounds(self) -> Bounds {
        let [x, y, z] = self.pos;
        Bounds {
            min: [x - 0.125, y, z - 0.125],
            max: [x + 0.125, y + 0.25, z + 0.125],
        }
    }
    /// Original ItemEntity eye height is 0.2125f32 (body width/height .25).
    pub fn immersion(&self,w:&World)->crate::travel::Immersion{
        crate::travel::immersion_bounds(w,self.pos,self.velocity,self.bounds(),0.2125f32 as f64,true)
    }
    // Exact dry full-block source fixture; liquids and arbitrary block interactions are not enabled here.
    pub fn dry_tick(&mut self, shapes: &[Bounds], friction: f32) {
        let old=self.pos[1];if self.motion_tick(shapes, friction, None,None,false,&mut |_,_|{}){self.finish_fall(old,false,false,1.);}else if let Some(start)=self.last_motion_start{self.finish_fall(start[1],false,false,1.);}
    }
    fn motion_tick(&mut self, shapes: &[Bounds], friction: f32, fluid: Option<f64>,world:Option<&World>,no_gravity:bool,effects_callback:&mut impl FnMut(&Self,Option<([f64;3],[f64;3])>)) -> bool {
        if self.delay > 0 && self.delay != 32767 {
            self.delay -= 1;
        }
        if let Some(drag) = fluid {
            self.velocity[0] *= drag;
            self.velocity[2] *= drag;
            if self.velocity[1] < 0.05999999865889549 {
                self.velocity[1] += 0.0005f32 as f64;
            }
        } else if !no_gravity {
            self.velocity[1] -= 0.04;
        }

        if let Some(w)=world{self.source_escape_collision(w);}else{self.no_physics=false;}
        let age = self.age + 1;
        let mut effects=false;
        if !self.grounded
            || self.velocity[0] * self.velocity[0] + self.velocity[2] * self.velocity[2]
                > 9.999999747378752e-6
            || (age + self.phase as u16) % 4 == 0
        {
            effects=true;self.last_motion_start=Some(self.pos);
            let mut requested=self.velocity;
            if !self.no_physics&&self.powder_stuck{for i in 0..3{requested[i]*=crate::powder::STUCK[i];}self.powder_stuck=false;self.velocity=[0.;3];}
            self.last_motion_z_first=requested[0].abs()<requested[2].abs();self.last_motion_axis_dependent=!self.no_physics;if self.no_physics{for i in 0..3{self.pos[i]+=requested[i];}}else{let mut moved = sweep(self.bounds(), requested, shapes);
            // Source shape collision skips the floor for horizontal sweeps when the
            // item bottom is at/above its top, even for sub-epsilon requested drift.
            let bottom = self.pos[1] + moved[1];
            if shapes.iter().all(|b| b.max[1] <= bottom + 1e-12) {
                moved[0] = requested[0];
                moved[2] = requested[2];
            }
            let len2 = |v: [f64; 3]| v.iter().map(|x| x * x).sum::<f64>();
            if len2(moved) > 1e-7 || len2(requested) - len2(moved) < 1e-7 {
                for i in 0..3 {
                    self.pos[i] += moved[i];
                }
            }
            self.grounded = requested[1] < 0. && moved[1] != requested[1];

            for i in 0..3 {
                if requested[i] != moved[i] {
                    self.velocity[i] = 0.;
                }
            }
            }
            effects_callback(self,Some((self.last_motion_start.unwrap(),requested)));
            let horizontal = if self.grounded {
                0.98f32 * friction
            } else {
                0.98f32
            };
            self.velocity[0] *= horizontal as f64;
            self.velocity[2] *= horizontal as f64;
            self.velocity[1] *= 0.98f32 as f64;
            if self.grounded && self.velocity[1] < 0. {
                self.velocity[1] *= -0.5;
            }
        }
        if !effects{effects_callback(self,None);} self.age = age;effects
    }
    // Original 26.4.1 server ItemEntity.tick noPhysics uses noCollision on its
    // deflated bounding box after gravity/buoyancy and before movement cadence.
    // Current Native block context only; full entity/world-border collision parity deferred.
    fn source_escape_collision(&mut self,w:&World){
        let mut bb=self.bounds();for i in 0..3{bb.min[i]+=1.0e-7;bb.max[i]-=1.0e-7;}
        let shapes=crate::collision::drop_groups(w,bb,self.pos[1],self.fall_distance);
        self.no_physics=shapes.iter().any(|b|(0..3).all(|i|bb.max[i]>b.min[i]&&bb.min[i]<b.max[i]));
        if !self.no_physics{return}
        // Original moveTowardsClosestSpace(x, centerY, z), NORTH/SOUTH/WEST/EAST/UP;
        // strict first nearest non-full neighbor, fallback UP. LegacyRandomSource state
        // is an independent transient native entity seed; original global allocator deferred.
        let p=[self.pos[0],self.pos[1]+0.125,self.pos[2]];let cell=p.map(|v|v.floor()as i32);let frac:[f64;3]=std::array::from_fn(|i|p[i]-cell[i]as f64);let dirs=[(2usize,-1i32),(2,1),(0,-1),(0,1),(1,1)];let(mut chosen,mut nearest)=((1usize,1i32),f64::MAX);
        for (axis,sign) in dirs{let mut n=cell;n[axis]+=sign;let boxes=w.collision_boxes((n[0],n[1],n[2]));if source_no_context_full_collision(&boxes){continue}let dist=if sign>0{1.-frac[axis]}else{frac[axis]};if dist<nearest{nearest=dist;chosen=(axis,sign);}}
        let speed=crate::ore_feature::OreRandom::next_float(&mut self.escape_random)*0.2f32+0.1f32;for v in &mut self.velocity{*v*=0.75;}self.velocity[chosen.0]=(chosen.1 as f32*speed)as f64;
    }
    fn finish_fall(&mut self,old_y:f64,powder:bool,reset:bool,multiplier:f64){
        // Source PowderSnowBlock.makeStuckInBlock resets fall distance before
        // Entity.applyEffectsFromBlocks sums actual Movement Y, then fluid multiplier.
        if powder||reset{self.fall_distance=0.;}if powder{self.powder_stuck=true;}
        if self.pos[1]<old_y{self.fall_distance+=old_y-self.pos[1];}
        self.fall_distance*=multiplier;if self.grounded{self.fall_distance=0.;}
    }
    pub fn fluid_tick(&mut self, w: &World) -> crate::travel::Immersion {self.fluid_tick_with_entry(w,false,&mut |_,_,_|{})}
    fn fluid_tick_with_entry(&mut self,w:&World,no_gravity:bool,effects_callback:&mut impl FnMut(&Self,Option<([f64;3],[f64;3])>,Option<crate::travel::Immersion>))->crate::travel::Immersion{
        let info =
            self.immersion(w);
        for i in 0..3 {
            self.velocity[i] += info.impulse[i]
        }
        let fluid = if info.water_height > 0.10000000149011612 {
            Some(0.99f32 as f64)
        } else if info.lava_height > 0.10000000149011612 {
            Some(0.95f32 as f64)
        } else {
            None
        };
        let old=self.pos;let old_bounds=self.bounds();let old_fall=self.fall_distance;
        let [x, y, z] = self.pos;
        let friction = crate::world::block_friction(w.get(
            x.floor() as i32,
            (y - 0.2).floor() as i32,
            z.floor() as i32,
        ));
        let mut displacement = self.velocity;
        if fluid.is_none() && !no_gravity {
            displacement[1] -= 0.04;
        } else {
            displacement[1] += 0.001;
        }
        if self.powder_stuck{for i in 0..3{displacement[i]*=crate::powder::STUCK[i];}}
        let shapes = crate::collision::drop_groups(w, self.bounds().expanded(displacement), self.pos[1], self.fall_distance);
        let effects=self.motion_tick(&shapes, friction, fluid,Some(w),no_gravity,&mut |body,movement|effects_callback(body,movement,None));
        // Original ItemEntity.tick branch without motion also calls
        // applyEffectsFromBlocksForLastMovements. A grounded powder item can acquire
        // stuckSpeedMultiplier during skipped ticks before its scheduled movement.
        let last=if effects{Some((old,old_bounds))}else{self.last_motion_start.map(|start|(start,Bounds{min:[start[0]-0.125,start[1],start[2]-0.125],max:[start[0]+0.125,start[1]+0.25,start[2]+0.125]}))};
        if !self.no_physics{if let Some((start,bounds))=last{let (powder,water,reset)=source_inside_contacts(w,bounds,start,self.pos,old_fall,self.last_motion_z_first,self.last_motion_axis_dependent);let factor=if water||info.water{0.}else if info.lava{0.5}else{1.};self.finish_fall(start[1],powder,reset,factor);}}
        let info =
            self.immersion(w);
        effects_callback(self,None,Some(info));
        for i in 0..3 {
            self.velocity[i] += info.impulse[i]
        }
        info
    }
}
fn source_no_context_full_collision(boxes:&[Option<Box3>])->bool{
 let v=boxes.iter().flatten().collect::<Vec<_>>();if v.is_empty(){return false}if v.iter().any(|(a,b)|(0..3).any(|i|a[i]<0.||b[i]>1.)){return false}let axes:[Vec<f32>;3]=std::array::from_fn(|i|{let mut points=vec![0.,1.];for (a,b) in &v{points.extend([a[i],b[i]]);}points.sort_by(f32::total_cmp);points.dedup();points});for x in axes[0].windows(2){for y in axes[1].windows(2){for z in axes[2].windows(2){let pt=[(x[0]+x[1])*0.5,(y[0]+y[1])*0.5,(z[0]+z[1])*0.5];if !v.iter().any(|(a,b)|(0..3).all(|i|a[i]<=pt[i]&&b[i]>=pt[i])){return false}}}}true
}
fn source_is_resetting_block(id:NativeId)->bool{crate::decorators::vine(id).is_some()||crate::cave_vines::decode(id).is_some()}
// Source Entity.onInsideBlock FALL_DAMAGE_RESETTING uses VoxelShape.clip on Movement.from/to,
// not entity AABB contact. Source VoxelShape::clip and AABB::clipPoint use these strict
// thresholds (including starting point + .001 * delta). The block's inside shape is full.
fn source_full_shape_ray_clip(from:[f64;3],to:[f64;3],at:[f64;3])->bool{
 let d:[f64;3]=std::array::from_fn(|i|to[i]-from[i]);if d.iter().map(|v|v*v).sum::<f64>()<1.0e-7{return false;}
 let inside=(0..3).all(|i|{let v=from[i]+d[i]*0.001-at[i];v>=0.&&v<1.});if inside{return true;}
 for axis in 0..3{let v=d[axis];if v.abs()<=1.0e-7{continue}let face=if v>0.{at[axis]}else{at[axis]+1.};let t=(face-from[axis])/v;if !(t>0.&&t<1.){continue}if (0..3).filter(|&i|i!=axis).all(|i|{let x=from[i]+d[i]*t;x>at[i]-1.0e-7&&x<at[i]+1.+1.0e-7}){return true}}
 false
}
// Source Entity.checkInsideBlocks splits the actual Movement by requested axis order
// (Y first, then XZ or ZX). A full inside-shape candidate is visited once per movement;
// only its first segment can invoke onInsideBlock. Source endpoint AABB deflation
// is exactly the promoted 1e-5f; axis-swept rectangle covers the ordinary item path.
fn source_resetting_tag_ray(w:&World,old:[f64;3],now:[f64;3],z_first:bool)->bool{source_resetting_tag_motion(w,old,now,z_first,true)}
fn source_resetting_tag_motion(w:&World,old:[f64;3],now:[f64;3],z_first:bool,axis_dependent:bool)->bool{
 let mut from=old;let mut visited=std::collections::HashSet::new();let order=if z_first{[1,2,0]}else{[1,0,2]};let eps=9.999999747378752e-6f64;
 let steps=if axis_dependent{3}else{1};for step in 0..steps{let mut to=from;if axis_dependent{let axis=order[step];to[axis]=now[axis];}else{to=now;}if from==to{continue}let low=[from[0].min(to[0])-0.125+eps,from[1].min(to[1])+eps,from[2].min(to[2])-0.125+eps];let high=[from[0].max(to[0])+0.125-eps,from[1].max(to[1])+0.25-eps,from[2].max(to[2])+0.125-eps];
  for x in low[0].floor()as i32..=high[0].floor()as i32{for y in low[1].floor()as i32..=high[1].floor()as i32{for z in low[2].floor()as i32..=high[2].floor()as i32{let id=w.get(x,y,z);if source_is_resetting_block(id)&&visited.insert((x,y,z))&&source_full_shape_ray_clip(from,to,[x as f64,y as f64,z as f64]){return true}}}}from=to;
 }false
}
// Original Entity.collidedWithShapeMovingFrom / AABB.collidedAlongVector: test the
// swept entity bounds against inside fluid/powder shape. Collision contact itself
// at the powder fall-height top is not an inside-volume overlap.
fn source_inside_contacts(w:&World,old_bounds:Bounds,old:[f64;3],now:[f64;3],old_fall:f64,z_first:bool,axis_dependent:bool)->(bool,bool,bool){
 let delta:[f64;3]=std::array::from_fn(|i|now[i]-old[i]);let broad=old_bounds.expanded(delta);let mut powder=false;let mut water=false;let reset=source_resetting_tag_motion(w,old,now,z_first,axis_dependent);
 let overlaps=|b:Bounds|{let(mut lo,mut hi)=(0f64,1f64);for i in 0..3{if delta[i]==0.{if old_bounds.max[i]<=b.min[i]||old_bounds.min[i]>=b.max[i]{return false;}}else{let a=(b.min[i]-old_bounds.max[i])/delta[i];let z=(b.max[i]-old_bounds.min[i])/delta[i];lo=lo.max(a.min(z));hi=hi.min(a.max(z));if lo>=hi{return false;}}}lo<hi};
 for x in broad.min[0].floor()as i32..=broad.max[0].floor()as i32{for y in broad.min[1].floor()as i32..=broad.max[1].floor()as i32{for z in broad.min[2].floor()as i32..=broad.max[2].floor()as i32{let id=w.get(x,y,z);let at=[x as f64,y as f64,z as f64];
  if id==POWDER_SNOW{let h=crate::powder::collision_height(old_fall,now[1]-y as f64,false,false,false,false);let h=if h==0.{1.}else{h};powder|=overlaps(Bounds{min:at,max:[at[0]+1.,at[1]+h,at[2]+1.]});}
  // Original fall_damage_resetting tag includes climbable vine. Its original inside shape is full, not the thin selection plane.
  // Fall reset tag uses the separate source centerline clip above, not AABB contact.
  if let Some((k,l))=contained_fluid(id){if k==crate::fluid::FluidKind::Water{let h=if contained_fluid(w.get(x,y+1,z)).is_some_and(|(b,_)|b==k){1.}else{crate::fluid::own_height(l)as f64};water|=overlaps(Bounds{min:at,max:[at[0]+1.,at[1]+h,at[2]+1.]});}}
 }}}(powder,water,reset)
}
#[derive(Debug, Clone, Copy)]
pub struct DropEntity {
    pub body: DropBody,
    pub stack: ItemStack,
    pub bob: f32,
    pub health: i8,
    pub fire_ticks: u16,
    pub tick_count: u32,
    pub water_entry:crate::water_motion_effects::EntryTracker,
    pub water_effect_random:Option<crate::weather::LegacyWeatherRng>,pub extinguish_sound_cooldown:i32,
}
pub fn supported_item(id: NativeId) -> bool { id!=AIR && item_valid(id) }

pub fn spawn_block(pos: Pos, stack: ItemStack, sequence: u64, seed: u64) -> DropEntity {
    // Block.popResource position and ItemEntity constructor velocity distributions.
    // Native RNG stream is isolated; Java's world-wide RNG sequence is not yet reproduced.
    let mut random = seed ^ sequence.wrapping_mul(0x9e3779b97f4a7c15);
    let mut next = || {
        random = random.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = random;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((x ^ (x >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    };
    let [x, y, z] = [
        pos.0 as f64 + 0.25 + next() * 0.5,
        pos.1 as f64 + 0.125 + next() * 0.5,
        pos.2 as f64 + 0.25 + next() * 0.5,
    ];
    DropEntity {
        body: DropBody {
            pos: [x, y, z],
            velocity: [next() * 0.2 - 0.1, 0.2, next() * 0.2 - 0.1],
            grounded: false,
            fall_distance: 0.,
            powder_stuck:false,
            last_motion_start:None,last_motion_z_first:false,last_motion_axis_dependent:true,no_physics:false,escape_random:crate::farm::FarmRandom::new(seed ^ sequence.wrapping_mul(0x9e3779b97f4a7c15)),
            age: 0,
            delay: 10,
            phase: (sequence % 4) as u8,
        },
        stack,
        bob: next() as f32 * std::f32::consts::TAU,
        health: 5,
        fire_ticks: 0,
        tick_count: 0,
        water_entry:Default::default(),water_effect_random:None,extinguish_sound_cooldown:0,
    }
}
#[derive(Debug,Clone,Copy)]enum ItemTickObservation{Move([f64;3],[f64;3]),Effect(&'static str,i8,u16,i32,bool,[f64;3],[f64;3])}
fn observe_item(out:&mut Option<&mut Vec<ItemTickObservation>>,tag:&'static str,health:i8,fire:u16,cd:i32,removed:bool,body:&DropBody){if let Some(out)=out.as_deref_mut(){out.push(ItemTickObservation::Effect(tag,health,fire,cd,removed,body.pos,body.velocity));}}
impl DropEntity {
    /// Source baseTick fire damage precedes ItemEntity movement; contact with lava
    /// after movement ignites 300 ticks and deals 4 damage. Water extinguishes
    /// surviving items. Only supported current items (none is fireproof) use this live.
    pub fn life_tick(&mut self,w:&World,fireproof:bool){self.life_tick_with_entries(w,fireproof,&mut Vec::new())}
    fn life_tick_with_entries(&mut self, w: &World, fireproof: bool,entries:&mut Vec<crate::water_motion_effects::EntryEvent>) {self.life_tick_control(w,fireproof,entries,false,None,|_|Ok(false)).expect("No-rain item route")}
    fn life_tick_control(&mut self,w:&World,fireproof:bool,entries:&mut Vec<crate::water_motion_effects::EntryEvent>,no_gravity:bool,mut observation:Option<&mut Vec<ItemTickObservation>>,rain:impl Fn(&DropBody)->Result<bool,String>)->Result<(),String>{
        self.extinguish_sound_cooldown=self.extinguish_sound_cooldown.wrapping_sub(1);
        let old = self.body.immersion(w);
        let rng=self.water_effect_random.get_or_insert_with(crate::wet_effects::independent_effect_rng);
        if let Some(event)=self.water_entry.update(crate::water_motion_effects::WaterActor::Item,self.body.pos,self.body.velocity,old,rng){entries.push(event);}
        self.water_entry.finish_first_tick();
        if self.fire_ticks > 0 {
            if fireproof {
                self.fire_ticks = 0;
            } else {
                if self.fire_ticks % 20 == 0 && !old.lava {
                    self.health -= 1;observe_item(&mut observation,"damage",self.health,self.fire_ticks,self.extinguish_sound_cooldown,false,&self.body);
                }
                self.fire_ticks -= 1;
            }
        }
        let phase = self.body.phase;
        self.body.phase =
            ((phase as u32 + self.tick_count % 4 + 4 - self.body.age as u32 % 4) % 4) as u8;
        let health=&mut self.health;let fire=&mut self.fire_ticks;let tracker=&mut self.water_entry;let cd=&mut self.extinguish_sound_cooldown;let tick=self.tick_count.wrapping_add(1);let mut rain_error=None;
        self.body.fluid_tick_with_entry(w,no_gravity,&mut |body,movement,post|{
            if let Some(info)=post{if let Some(event)=tracker.update(crate::water_motion_effects::WaterActor::Item,body.pos,body.velocity,info,rng){entries.push(event);}return}
            if let Some((start,requested))=movement{if let Some(out)=observation.as_deref_mut(){out.push(ItemTickObservation::Move(start,requested));}observe_item(&mut observation,"move_after",*health,*fire,*cd,*health<=0,body);}
            if body.no_physics||*health<=0{return}let pre_fire=*fire; if let Some(start)=body.last_motion_start{
            let bounds=Bounds{min:[start[0]-0.125,start[1],start[2]-0.125],max:[start[0]+0.125,start[1]+0.25,start[2]+0.125]};
            let delta=std::array::from_fn(|i|body.pos[i]-start[i]);
            let cactus=crate::cactus::contact_blocks(w,bounds,delta,body.last_motion_z_first,body.last_motion_axis_dependent);
            *health=(*health as i32-cactus as i32).max(0)as i8;
            if !fireproof{for step in crate::fluid_survival::contact_steps_bounds(w,bounds,start,body.pos,body.last_motion_z_first){
                if *health<=0{break}if step.lava>0{observe_item(&mut observation,"ignite_before_300",*health,*fire,*cd,false,body);*fire=(*fire).max(300);observe_item(&mut observation,"ignite_after_300",*health,*fire,*cd,false,body);for _ in 0..step.lava{if *health<=0{break}observe_item(&mut observation,"lava_before",*health,*fire,*cd,false,body);*health-=4;observe_item(&mut observation,"damage",*health,*fire,*cd,false,body);if *health<=0||tick%10==0{let pitch=2f32+rng.next_float()*0.4;entries.push(crate::water_motion_effects::EntryEvent{cue:crate::water_motion_effects::MotionCue{sound:crate::water_motion_effects::MotionSound::ItemBurn,position:body.pos,volume:0.4,pitch},particles:Vec::new()});}observe_item(&mut observation,"lava_after",*health,*fire,*cd,*health<=0,body);}}
                if *health>0&&step.water{observe_item(&mut observation,"clear_before",*health,*fire,*cd,false,body);*fire=0;observe_item(&mut observation,"clear_after",*health,*fire,*cd,false,body);}
            }}}
            // Entity.applyEffectsFromBlocks evaluates precipitation after all
            // collected contacts, including an empty last-movement list.
            match rain(body){Ok(true)=>{observe_item(&mut observation,"clear_before",*health,*fire,*cd,*health<=0,body);*fire=0;observe_item(&mut observation,"clear_after",*health,*fire,*cd,*health<=0,body);},Ok(false)=>{},Err(e)=>{rain_error=Some(e);return}}
            if pre_fire>0&&*fire==0{observe_item(&mut observation,"fizz_before",*health,*fire,*cd,*health<=0,body);if let Some(a)=crate::wet_effects::extinguish_cue(cd,rng){entries.push(crate::water_motion_effects::EntryEvent{cue:crate::water_motion_effects::MotionCue{sound:crate::water_motion_effects::MotionSound::ItemExtinguish,position:body.pos,volume:a.volume,pitch:a.pitch},particles:Vec::new()});}observe_item(&mut observation,"fizz_after",*health,*fire,*cd,*health<=0,body);}
        });
        self.body.phase = phase;
        self.tick_count = self.tick_count.wrapping_add(1);if let Some(e)=rain_error{Err(e)}else{Ok(())}
    }
    /// QA-only controlled non-gravity source fixture; ordinary gameplay always uses gravity.
    pub(crate) fn qa_source_sweep_tick(&mut self,w:&World)->(Vec<crate::water_motion_effects::EntryEvent>,String){let mut entries=Vec::new();let mut trace=Vec::new();self.life_tick_control(w,false,&mut entries,true,Some(&mut trace),|_|Ok(false)).expect("Controlled dry sweep");(entries,format!("{trace:?}"))}
    pub fn encode(self) -> String {
        let b = self.body;
        let base = format!(
            "drop {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
            self.stack.id,
            self.stack.count,
            b.pos[0],
            b.pos[1],
            b.pos[2],
            b.velocity[0],
            b.velocity[1],
            b.velocity[2],
            b.grounded,
            b.age,
            b.delay,
            b.phase,
            self.bob,
            self.health,
            self.fire_ticks,
            self.tick_count
        );
        if b.fall_distance != 0. {
            format!("{base} {} {}", self.stack.damage, b.fall_distance)
        } else if self.stack.damage > 0 {
            format!("{base} {}", self.stack.damage)
        } else {
            base
        }
    }
    pub fn decode(line: &str) -> Option<Self> {
        let v: Vec<_> = line.split_whitespace().collect();
        if !matches!(v.len(), 14 | 16 | 17 | 18 | 19) || v[0] != "drop" {
            return None;
        }
        let id = v[1].parse::<NativeId>().ok()?;
        let count = v[2].parse::<u8>().ok()?;
        if !supported_item(id) || count == 0 || count > max_stack(id) {
            return None;
        }
        let n = |i: usize| v[i].parse::<f64>().ok().filter(|x| x.is_finite());
        let pos = [n(3)?, n(4)?, n(5)?];
        let velocity = [n(6)?, n(7)?, n(8)?];
        let grounded = v[9].parse().ok()?;
        let age = v[10].parse().ok()?;
        let delay = v[11].parse().ok()?;
        let phase = v[12].parse().ok()?;
        let bob = v[13].parse::<f32>().ok()?;
        let health = if v.len() >= 16 {
            v[14].parse::<i8>().ok()?
        } else {
            5
        };
        let fire_ticks = if v.len() >= 16 {
            v[15].parse::<u16>().ok()?
        } else {
            0
        };
        let tick_count = if v.len() >= 17 {
            v[16].parse::<u32>().ok()?
        } else {
            age as u32
        };
        let damage = if v.len() >= 18 {
            v[17].parse::<u16>().ok()?
        } else {
            0
        };
        let fall_distance = if v.len() == 19 { n(18)?.max(0.) } else { 0. };
        if v.len() == 19 && n(18)? < 0. { return None; }
        if damage > 0 && (!tool_item(id) || damage >= max_damage(id)) {
            return None;
        }
        if !(1..=5).contains(&health) || fire_ticks > 300 {
            return None;
        }
        if pos.iter().any(|x| x.abs() > 30_000_000.)
            || velocity.iter().any(|x| x.abs() > 1000.)
            || age >= 6000
            || delay > 40
            || phase > 3
            || !bob.is_finite()
        {
            return None;
        }
        Some(Self {
            body: DropBody {
                pos,
                velocity,
                grounded,
                fall_distance,
                powder_stuck:false,
                last_motion_start:None,last_motion_z_first:false,last_motion_axis_dependent:true,no_physics:false,escape_random:crate::farm::FarmRandom::new(0),
                age,
                delay,
                phase,
            },
            stack: ItemStack::new(id, count).with_damage(damage),
            bob,
            health,
            fire_ticks,
            tick_count,
            water_entry:Default::default(),water_effect_random:None,extinguish_sound_cooldown:0,
        })
    }
}
// Runtime allocation for currently implemented dropped items, separate from persisted
// spawn sequence. Full Java global Entity-ID allocator (players/mobs/all entities) deferred.
pub(crate) fn reset_reopened_runtime(drops:&mut[DropEntity])->u64{
 static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
 let first=NEXT.fetch_add(drops.len()as u64,std::sync::atomic::Ordering::Relaxed);
 for(i,d)in drops.iter_mut().enumerate(){d.tick_count=0;d.water_entry=Default::default();d.water_effect_random=None;d.extinguish_sound_cooldown=0;d.body.phase=((first+i as u64)%4)as u8;d.body.powder_stuck=false;d.body.last_motion_start=None;d.body.last_motion_z_first=false;d.body.last_motion_axis_dependent=true;d.body.no_physics=false;d.body.escape_random=crate::farm::FarmRandom::new((first+i as u64)^0x9e3779b97f4a7c15);}first
}
pub fn try_pickup(body: DropBody, p: &mut Player, stack: ItemStack) -> ItemStack {
    if body.delay != 0 || p.health <= 0. {
        return stack;
    }
    let [x, y, z] = p.physical_position();
    let mut a = Bounds::player_pose(x, y, z, p.pose);
    for (i, f) in [1., 0.5, 1.].into_iter().enumerate() {
        a.min[i] -= f;
        a.max[i] += f;
    }
    let b = body.bounds();
    if (0..3).all(|i| a.min[i] < b.max[i] && a.max[i] > b.min[i]) {
        insert_stack(p, stack)
    } else {
        stack
    }
}
pub fn insert_stack(p: &mut Player, mut stack: ItemStack) -> ItemStack {
    // Source Inventory#getSlotWithRemainingSpace: selected, compatible offhand, then inventory order.
    for i in std::iter::once(27 + p.selected)
        .chain(std::iter::once(36))
        .chain(27..36)
        .chain(0..27)
    {
        let mut a = p.inventory_stack(i);
        if a.same_item(stack) && stack.id != AIR {
            let n = (max_stack(a.id) - a.count).min(stack.count);
            a.count += n;
            stack.count -= n;
            p.set_inventory_stack(i, a);
            if stack.count == 0 {
                return ItemStack::EMPTY;
            }
        }
    }
    for i in (27..36).chain(0..27) {
        if p.inventory_stack(i).id == AIR {
            let n = max_stack(stack.id).min(stack.count);
            p.set_inventory_stack(i, stack.with_count(n));
            stack.count -= n;
            if stack.count == 0 {
                return ItemStack::EMPTY;
            }
        }
    }
    stack
}
pub fn verify(path: &Path) -> Result<String, String> {
    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let ids = [AIR, DIRT, APPLE, BUCKET, WATER_BUCKET];
    let mut p = World::new(2641).spawn();
    let mut state = DropBody {
        pos: [0.; 3],
        velocity: [0.; 3],
        grounded: false,
        fall_distance: 0.,
        powder_stuck:false,
        last_motion_start:None,last_motion_z_first:false,last_motion_axis_dependent:true,no_physics:false,escape_random:crate::farm::FarmRandom::new(0),
        age: 0,
        delay: 10,
        phase: 0,
    };
    let mut plane = 0usize;
    let mut cases = 0;
    let mut ticks = 0;
    let mut pickup = 0;
    let mut diff = 0f64;
    let shapes = [Bounds {
        min: [1., 100., 1.],
        max: [15., 101., 15.],
    }];
    for line in source.lines() {
        let f: Vec<_> = line.split('\t').collect();
        let n = |i: usize| {
            f.get(i)
                .ok_or("missing row")?
                .parse::<f64>()
                .map_err(|_| "number")
        };
        let ix = |i| n(i).map(|x| x as usize);
        match f[0] {
            "H" => {
                if n(1)? != 0.25 || n(2)? != 0.25 {
                    return Err("Item bounds mismatch".into());
                }
            }
            "I" => {
                plane = ix(1)?;
                state = DropBody {
                    phase: ix(2)? as u8,
                    pos: [n(3)?, n(4)?, n(5)?],
                    velocity: [n(6)?, n(7)?, n(8)?],
                    grounded: false,
                    fall_distance: 0.,
                    powder_stuck:false,
                    last_motion_start:None,last_motion_z_first:false,last_motion_axis_dependent:true,no_physics:false,escape_random:crate::farm::FarmRandom::new(0),
                    age: 0,
                    delay: 10,
                };
                cases += 1;
            }
            "T" => {
                state.dry_tick(&shapes, if plane >= 4 { 0.989f32 } else { 0.6f32 });
                let mut d = 0f64;
                for i in 0..3 {
                    d = d
                        .max((state.pos[i] - n(3 + i)?).abs())
                        .max((state.velocity[i] - n(6 + i)?).abs());
                }
                diff = diff.max(d);
                if d > 1e-9
                    || state.grounded != (f[9] == "true")
                    || state.delay as usize != ix(10)?
                    || state.age as usize != ix(11)?
                {
                    return Err(format!(
                        "Drop mismatch {plane}:{} {d} {state:?} source {line}",
                        ix(2)?
                    ));
                }
                ticks += 1;
            }
            "P" => {
                p.selected = ix(1)?;
                let decode = |f: &str| -> Result<ItemStack, String> {
                    let (i, c) = f.split_once(':').ok_or("slot")?;
                    Ok(ItemStack::new(
                        ids[i.parse::<usize>().map_err(|_| "id")?],
                        c.parse().map_err(|_| "count")?,
                    ))
                };
                for i in 0..37 {
                    p.set_inventory_stack(i, decode(f[4 + i])?);
                }
                let rem = insert_stack(&mut p, ItemStack::new(ids[ix(2)?], ix(3)? as u8));
                for i in 0..37 {
                    if p.inventory_stack(i) != decode(f[41 + i])? {
                        return Err(format!(
                            "Pickup mismatch {pickup} slot {i} actual {:?} expected {}",
                            p.inventory_stack(i),
                            f[41 + i]
                        ));
                    }
                }
                if rem != ItemStack::new(ids[ix(78)?], ix(79)? as u8) {
                    return Err(format!("Pickup remainder mismatch {pickup}"));
                }
                pickup += 1;
            }
            _ => return Err("Invalid drop oracle row".into()),
        }
    }
    if cases != 8 || ticks != 960 || pickup != 512 {
        return Err("Incomplete drop oracle".into());
    }
    Ok(format!(
        "source_item_entity_dry_trajectories={cases}\nsource_item_entity_ticks={ticks}\nsource_inventory_add_cases={pickup}\nsource_inventory_slots_compared={}\nsource_drop_mismatches=0\nmax_position_velocity_error={diff}\nlive_world_drops=false\nwet_physics=false\n",
        pickup * 37
    ))
}

/// Exact source ItemEntity 26.4.1 trajectories, including first surface entry,
/// still water, both horizontal currents, and lava motion isolated with fireproof source items.
/// The burning ordinary dirt case remains a separately named unimplemented damage check.
pub fn verify_wet(path: &Path) -> Result<String, String> {
    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut world = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 165],
        },
    );
    let mut state = DropBody {
        pos: [0.; 3],
        velocity: [0.; 3],
        grounded: false,
        fall_distance: 0.,
        powder_stuck:false,
        last_motion_start:None,last_motion_z_first:false,last_motion_axis_dependent:true,no_physics:false,escape_random:crate::farm::FarmRandom::new(0),
        age: 0,
        delay: 10,
        phase: 0,
    };
    let mut case = 0;
    let mut samples = 0;
    let mut max_err = 0f64;
    let mut skipped = 0;
    for line in source.lines() {
        let f = line.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| f[i].parse::<f64>().map_err(|e| e.to_string());
        match f[0] {
            "I" => {
                case = n(1)? as usize;
                world = World::new_flat(
                    2641,
                    FlatSpec {
                        min: -64,
                        height: 384,
                        layers: vec![STONE; 165],
                    },
                );
                let level = if matches!(case, 1 | 3 | 7) { 101 } else { 103 };
                for x in 1..=14 {
                    for z in 1..=14 {
                        for y in 101..=108 {
                            let l = match case {
                                2 => x % 8,
                                3 => 4,
                                4 => 1,
                                5 => z % 6,
                                7 => 3,
                                _ => 0,
                            };
                            world.set(
                                (x, y, z),
                                if y <= level {
                                    fluid_id(
                                        if case >= 6 {
                                            crate::fluid::FluidKind::Lava
                                        } else {
                                            crate::fluid::FluidKind::Water
                                        },
                                        l as u8,
                                    )
                                } else {
                                    AIR
                                },
                            );
                        }
                    }
                }
                state = DropBody {
                    phase: n(2)? as u8,
                    pos: [n(3)?, n(4)?, n(5)?],
                    velocity: [n(6)?, n(7)?, n(8)?],
                    grounded: false,
                    fall_distance: 0.,
                    powder_stuck:false,
                    last_motion_start:None,last_motion_z_first:false,last_motion_axis_dependent:true,no_physics:false,escape_random:crate::farm::FarmRandom::new(0),
                    age: 0,
                    delay: 10,
                };
            }
            "T" => {
                if case == 8 {
                    skipped += 1;
                    continue;
                }
                let info = state.fluid_tick(&world);
                let mut err = 0f64;
                for i in 0..3 {
                    err = err
                        .max((state.pos[i] - n(3 + i)?).abs())
                        .max((state.velocity[i] - n(6 + i)?).abs());
                }
                err = err
                    .max((info.water_height - n(12)?).abs())
                    .max((info.lava_height - n(13)?).abs());
                max_err = max_err.max(err);
                if err > 1e-8
                    || state.grounded != (f[9] == "true")
                    || state.delay != n(10)? as u16
                    || state.age != n(11)? as u16
                {
                    return Err(format!(
                        "Wet drop mismatch {case}:{} error {err} actual {state:?}; source {line}; water {} lava {}",
                        f[2], info.water_height, info.lava_height
                    ));
                }
                samples += 1;
            }
            _ => return Err("Unknown wet drop row".into()),
        }
    }
    if samples != 800 || skipped != 2 {
        return Err("Incomplete wet data".into());
    }
    Ok(format!(
        "source_wet_trajectories=8\nsource_wet_ticks={samples}\nmax_error={max_err}\nsource_wet_mismatches=0\nsource_lava_damage_rows_deferred={skipped}\n"
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn cluster_oracle_when_supplied() {
        if let Ok(path) = std::env::var("XYO_CLUSTER_PATH") {
            println!(
                "{}",
                super::verify_cluster(std::path::Path::new(&path)).unwrap()
            );
        }
    }
    #[test]
    fn life_oracle_when_supplied() {
        if let Ok(path) = std::env::var("XYO_DROP_LIFE_PATH") {
            println!(
                "{}",
                super::verify_life(std::path::Path::new(&path)).unwrap()
            );
        }
    }
    #[test]
    fn wet_oracle_when_supplied() {
        if let Ok(path) = std::env::var("XYO_WET_ORACLE_PATH") {
            println!(
                "{}",
                super::verify_wet(std::path::Path::new(&path)).unwrap()
            );
        }
    }
}

pub fn verify_life(path: &Path) -> Result<String, String> {
    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut world = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 165],
        },
    );
    let mut e = spawn_block((8, 101, 8), ItemStack::new(DIRT, 1), 0, 2641);
    let mut case = 0usize;
    let mut samples = 0;
    let mut merges = 0;
    let mut max_err = 0f64;
    for line in source.lines() {
        let f = line.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| f[i].parse::<f64>().map_err(|e| e.to_string());
        match f[0] {
            "I" => {
                case = n(1)? as usize;
                world = World::new_flat(
                    2641,
                    FlatSpec {
                        min: -64,
                        height: 384,
                        layers: vec![STONE; 165],
                    },
                );
                for x in 2..=13 {
                    for z in 2..=13 {
                        for y in 101..=103 {
                            world.set((x, y, z), LAVA_START);
                        }
                    }
                }
                e = spawn_block((8, 101, 8), ItemStack::new(DIRT, 1), 0, 2641);
                e.body.pos = [8.5, 101.25, 8.5];
                e.body.velocity = [0.; 3];
                e.body.phase = n(2)? as u8;
            }
            "T" => {
                if n(2)? == 1. && matches!(case, 1 | 2) {
                    for x in 2..=13 {
                        for z in 2..=13 {
                            for y in 101..=103 {
                                // Source fixture uses direct chunk writes, no mixing.
                                world
                                    .edits
                                    .insert((x, y, z), if case == 1 { AIR } else { WATER_START });
                            }
                        }
                    }
                }
                e.life_tick(&world, case == 3);
                let mut err = 0f64;
                for i in 0..3 {
                    err = err
                        .max((e.body.pos[i] - n(3 + i)?).abs())
                        .max((e.body.velocity[i] - n(6 + i)?).abs());
                }
                max_err = max_err.max(err);
                if err > 1e-8
                    || e.body.grounded != (f[9] == "true")
                    || e.body.delay != n(10)? as u16
                    || e.body.age != n(11)? as u16
                    || e.health != n(12)? as i8
                    || e.fire_ticks != n(13)? as u16
                    || (e.health <= 0) != (f[14] == "true")
                {
                    return Err(format!(
                        "Drop life mismatch {case}:{} actual {e:?}; source {line}",
                        f[2]
                    ));
                }
                samples += 1;
            }
            "M" => {
                let mut a = spawn_block(
                    (0, 0, 0),
                    ItemStack::new(if n(8)? == 0. { DIRT } else { STONE }, n(2)? as u8),
                    1,
                    2641,
                );
                let mut b = spawn_block(
                    (0, 0, 0),
                    ItemStack::new(if n(9)? == 0. { DIRT } else { STONE }, n(3)? as u8),
                    2,
                    2641,
                );
                a.body.age = n(4)? as u16;
                b.body.age = n(5)? as u16;
                a.body.delay = n(6)? as u16;
                b.body.delay = n(7)? as u16;
                merge_pair(&mut a, &mut b, n(10)? == n(11)?);
                for (d, i) in [(a, 12), (b, 16)] {
                    if d.stack.count != n(i)? as u8
                        || d.body.age != n(i + 1)? as u16
                        || d.body.delay != n(i + 2)? as u16
                        || (d.stack.id == AIR) != (f[i + 3] == "true")
                    {
                        return Err(format!(
                            "Merge source mismatch {} actual {d:?}: {line}",
                            merges
                        ));
                    }
                }
                merges += 1;
            }
            _ => return Err("Invalid lifecycle oracle row".into()),
        }
    }
    if samples != 51 || merges != 512 {
        return Err(format!("Incomplete life data {samples} {merges}"));
    }
    Ok(format!(
        "source_life_ticks={samples}\nsource_life_max_error={max_err}\nsource_life_mismatches=0\nsource_merge_pairs={merges}\nsource_merge_mismatches=0\n"
    ))
}
pub fn merge_pair(a: &mut DropEntity, b: &mut DropEntity, owner_equal: bool) {
    let can = |d: &DropEntity| {
        d.health > 0
            && d.stack.id != AIR
            && d.stack.count < max_stack(d.stack.id)
            && d.body.age < 6000
            && d.body.delay != 32767
    };
    if !can(a)
        || !can(b)
        || !owner_equal
        || !a.stack.same_item(b.stack)
        || a.stack.count as u16 + b.stack.count as u16 > max_stack(a.stack.id) as u16
    {
        return;
    }
    let (to, from) = if a.stack.count > b.stack.count {
        (a, b)
    } else {
        (b, a)
    };
    to.stack.count += from.stack.count;
    to.body.delay = to.body.delay.max(from.body.delay);
    to.body.age = to.body.age.min(from.body.age);
    from.stack = ItemStack::EMPTY;
}

/// Source 26.4.1 ItemClusterRenderState seed for unmodified supported cube stacks.
/// IDs independently queried through the source item registry, no model or texture copied.
pub fn cluster_seed_for_check(id: NativeId) -> Option<u64> {
    cluster_seed(id)
}
fn cluster_seed(id: NativeId) -> Option<u64> {
    match id {
        1 => Some(66),
        2 => Some(67),
        3 => Some(1),
        4 => Some(175),
        5 => Some(227),
        6 => Some(100),
        7 => Some(75),
        8 => Some(99),
        25 => Some(74),
        26 => Some(405),
        27 => Some(2),
        28 => Some(3),
        29 => Some(4),
        30 => Some(5),
        31 => Some(6),
        32 => Some(7),
        33 => Some(246),
        34 => Some(666),
        35 => Some(388),
        36 => Some(465),
        37 => Some(466),
        38 => Some(467),
        39 => Some(468),
        40 => Some(76),
        41 => Some(77),
        42 => Some(78),
        43 => Some(79),
        44 => Some(81),
        45 => Some(83),
        46 => Some(80),
        47 => Some(85),
        48 => Some(82),
        49 => Some(406),
        50 => Some(124),
        51 => Some(131),
        52 => Some(457),
        53 => Some(8),
        54 => Some(104),
        55 => Some(109),
        56 => Some(126),
        89 => Some(452),
        90 => Some(451),
        91 => Some(808),
        95 => Some(9),
        94 => Some(417),
        122 => Some(105),
        123 => Some(106),
        124 => Some(107),
        125 => Some(108),
        126 => Some(125),
        127 => Some(24),
        128 => Some(11),
        129 => Some(52),
        130 => Some(68),
        131 => Some(71),
        132 => Some(512),
        133 => Some(614),
        134 => Some(69),
        135 => Some(103),
        136 => Some(424),
        137 => Some(38),
        138 => Some(613),
        139 => Some(579),
        140 => Some(582),
        141 => Some(590),
        142 => Some(592),
        143 => Some(578),
        144 => Some(586),
        145 => Some(110),
        147 => Some(111),
        148 => Some(112),
        149 => Some(113),
        150 => Some(114),
        151 => Some(119),
        152 => Some(120),
        153 => Some(117),
        154 => Some(118),
        157 => Some(431),
        158 => Some(672),
        159 => Some(115),
        160=>Some(116),
        SNOW_START=>Some(422),

        _ => None,
    }
}
pub fn rendered_amount(count: u8) -> usize {
    match count {
        0 | 1 => 1,
        2..=16 => 2,
        17..=32 => 3,
        33..=48 => 4,
        _ => 5,
    }
}
pub fn cluster_offsets(id: NativeId, count: u8) -> Vec<[f32; 3]> {
    let mut out = vec![[0.; 3]];
    let Some(seed) = cluster_seed(id) else {
        return out;
    };
    let mut state = (seed ^ 0x5deece66d) & ((1u64 << 48) - 1);
    let mut sample = || {
        state = state.wrapping_mul(0x5deece66d).wrapping_add(11) & ((1u64 << 48) - 1);
        let n = (state >> 24) as f32 / (1u32 << 24) as f32;
        (n * 2. - 1.) * 0.15f32
    };
    for _ in 1..rendered_amount(count) {
        out.push([sample(), sample(), sample()])
    }
    out
}
pub fn tick_entities(world:&World,list:&mut[DropEntity]){tick_entities_with_entries(world,list,&mut Vec::new())}
 pub fn tick_entities_with_entries(world:&World,list:&mut[DropEntity],entries:&mut Vec<crate::water_motion_effects::EntryEvent>){tick_entities_with_weather(world,list,entries,None).expect("No-rain compatibility item route")}
pub fn tick_entities_with_weather(world:&World,list:&mut[DropEntity],entries:&mut Vec<crate::water_motion_effects::EntryEvent>,weather:Option<(&crate::precipitation_tick::Runtime,&crate::lightblocks::LocalBlockLight)>)->Result<(),String>{
    for i in 0..list.len() {
        if list[i].stack.id == AIR || list[i].health <= 0 {
            continue;
        }
        // Original Entity.baseTick checks below-world at the pre-movement position and discards ItemEntity.
        // Mark this entity absent for later source-order merge queries; a crossing after movement survives this tick.
        if list[i].body.pos[1] < world.min_y() as f64-64. {list[i].health=0;list[i].stack=ItemStack::EMPTY;continue;}
        let old = list[i].body.pos.map(f64::floor);
        list[i].life_tick_control(world,false,entries,false,None,|body|{if let Some((runtime,light))=weather{runtime.item_in_rain(world,light,body.pos)}else{Ok(false)}})?;
        if list[i].health <= 0 {
            continue;
        }
        let changed = old != list[i].body.pos.map(f64::floor);
        let interval = if changed { 2 } else { 40 };
        if list[i].tick_count % interval == 0 {
            // Source merge is before incrementing the querying entity's age.
            list[i].body.age -= 1;
            let mut a = list[i].body.bounds();
            a.min[0] -= 0.5;
            a.min[2] -= 0.5;
            a.max[0] += 0.5;
            a.max[2] += 0.5;
            for j in 0..list.len() {
                if i == j || list[i].stack.id == AIR || list[j].stack.id == AIR {
                    continue;
                }
                let b = list[j].body.bounds();
                if !(0..3).all(|k| a.min[k] < b.max[k] && a.max[k] > b.min[k]) {
                    continue;
                }
                if i < j {
                    let (l, r) = list.split_at_mut(j);
                    merge_pair(&mut l[i], &mut r[0], true);
                } else {
                    let (l, r) = list.split_at_mut(i);
                    merge_pair(&mut r[0], &mut l[j], true);
                }
            }
            list[i].body.age += 1;
        }
    }
    Ok(())
}
pub fn verify_cluster(dir: &Path) -> Result<String, String> {
    let source =
        std::fs::read_to_string(dir.join("source-cluster.tsv")).map_err(|e| e.to_string())?;
    let (mut ids, mut offsets, mut counts, mut max_error) = (0, 0, 0, 0f32);
    for line in source.lines() {
        let f = line.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| f[i].parse::<f64>().map_err(|e| e.to_string());
        match f[0] {
            "I" => {
                let id = n(1)? as NativeId;
                if cluster_seed(id) != Some(n(3)? as u64) {
                    return Err("Cluster seed mismatch".into());
                }
                ids += 1;
            }
            "V" => {
                let a = cluster_offsets(n(1)? as NativeId, 64)[n(2)? as usize];
                for i in 0..3 {
                    max_error = max_error.max((a[i] - n(3 + i)? as f32).abs());
                }
                offsets += 1;
            }
            "C" => {
                if rendered_amount(n(1)? as u8) != n(2)? as usize {
                    return Err("Cluster count mismatch".into());
                }
                counts += 1;
            }
            _ => return Err("Invalid cluster row".into()),
        }
    }
    let src =
        std::fs::read_to_string(dir.join("source-merge-cadence.tsv")).map_err(|e| e.to_string())?;
    let world = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 165],
        },
    );
    let mut pair = [
        spawn_block((8, 101, 8), ItemStack::new(DIRT, 2), 1, 2641),
        spawn_block((8, 101, 8), ItemStack::new(DIRT, 3), 2, 2641),
    ];
    let (mut checks, mut case) = (0, 0);
    for line in src.lines() {
        let f = line.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| f[i].parse::<f64>().map_err(|e| e.to_string());
        match f[0] {
            "I" => {
                case = n(1)? as usize;
                pair = [
                    spawn_block((8, 101, 8), ItemStack::new(DIRT, 2), 1, 2641),
                    spawn_block((8, 101, 8), ItemStack::new(DIRT, 3), 2, 2641),
                ];
                for i in 0..2 {
                    pair[i].body.pos = [n(4 + i)?, 101., 8.5];
                    pair[i].body.velocity = [if i == 0 { n(6)? } else { 0. }, 0., 0.];
                    pair[i].body.phase = n(2 + i)? as u8;
                }
            }
            "T" => {
                tick_entities(&world, &mut pair);
                for i in 0..2 {
                    let d = pair[i];
                    if d.stack.count != n(3 + i)? as u8
                        || d.body.age != n(5 + i)? as u16
                        || d.body.delay != n(7 + i)? as u16
                        || (d.stack.id == AIR) != (f[9 + i] == "true")
                    {
                        return Err(format!(
                            "Source cadence mismatch case {case} tick {}: {d:?} source {line}",
                            f[2]
                        ));
                    }
                }
                checks += 1;
            }
            _ => return Err("Invalid cadence row".into()),
        }
    }
    if ids != 44 || offsets != 176 || counts != 64 || checks != 135 || max_error > 1e-8 {
        return Err(format!(
            "Cluster data mismatch {ids}/{offsets}/{counts}/{checks} {max_error}"
        ));
    }
    Ok(format!(
        "source_cluster_item_seeds={ids}\nsource_cluster_offsets={offsets}\nsource_cluster_count_cases={counts}\nmax_offset_error={max_error}\nsource_merge_cadence_ticks={checks}\nsource_cluster_mismatches=0\n"
    ))
}

use crate::world::NativeId;

#[test]
fn exact_source_server_item_fall_and_cadence_when_supplied(){
 use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_ITEM_FALL_SERVER_REFERENCE")else{return};let bytes=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&bytes)),"5B45DAA3B2574A45F17FD4A8230B463DAE9097A013893714D6EA86FA189E8013");let vines=std::fs::read(std::env::var("XYO_ITEM_FALL_VINE_REFERENCE").expect("Exact supported source vine oracle required")).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&vines)),"AFCC058513C1F7733690F54C396BB0796CD219A7C07131F49F45C53BA9811C10");
 let new_world=||World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;175]});let mut w=new_world();let mut body=spawn_block((8,111,8),ItemStack::new(DIRT,1),0,2641);let(mut dry,mut fluid,mut vine_ticks,mut save,mut world_save,mut maxerr)=(0,0,0,0,0,0f64);let mut current=None::<(String,u8)>;
 for row in std::str::from_utf8(&bytes).unwrap().lines().chain(std::str::from_utf8(&vines).unwrap().lines()){let v=row.split('\t').collect::<Vec<_>>();let f=|i:usize|v[i].parse::<f64>().unwrap();match v[0]{
  "F"=>{assert!(matches!((v[1],f(2)),("water",0.)|("lava",0.5)));},"V"=>{assert_eq!(v[1],"Block{minecraft:vine}[east=false,north=true,south=false,up=false,west=false]");assert_eq!(v[2],"true");},
  "T"=>{assert_eq!(v.len(),16);let phase=v[9].parse::<u8>().unwrap();let t=v[3].parse::<u32>().unwrap();let vine_case=v[1]=="Block{minecraft:vine}_over_powder";let liquid=v[1].ends_with("_over_powder")&&!vine_case;if t==0{
   w=new_world();let (support,fluid_type)=match v[1]{"Block{minecraft:mud}"=>(MUD,AIR),"Block{minecraft:stone}"=>(STONE,AIR),"Block{minecraft:powder_snow}"=>(POWDER_SNOW,AIR),"Block{minecraft:water}_over_powder"=>(POWDER_SNOW,WATER_START),"Block{minecraft:lava}_over_powder"=>(POWDER_SNOW,LAVA_START),"Block{minecraft:vine}_over_powder"=>(POWDER_SNOW,AIR),_=>panic!("{row}")};for x in 7..=9{for z in 7..=9{w.edits.insert((x,111,z),support);w.edits.insert((x,114,z),fluid_type);}}if vine_case{w.edits.insert((8,114,7),STONE);w.edits.insert((8,114,8),crate::decorators::vine_id(8));}
   body=spawn_block((8,111,8),ItemStack::new(DIRT,1),phase as u64,2641);body.body.pos=[8.5,f(4),8.5];body.body.velocity=[0.,f(5),0.];body.body.delay=0;current=Some((v[1].to_string(),phase));
   if !liquid{let shapes=w.collision_boxes((8,111,8));let h=if support==POWDER_SNOW{0.}else{shapes[0].unwrap().1[1]};assert_eq!(h,if support==MUD{0.875}else if support==STONE{1.}else{0.});assert_eq!(w.boxes((8,111,8))[0].unwrap().1[1],1.);}
  }else{body.life_tick(&w,liquid);}
  assert_eq!(current.as_ref().unwrap(),&(v[1].to_string(),phase));assert_eq!(body.tick_count,t);assert_eq!(body.body.grounded,v[6]=="true","{row} native {:?}",body.body);for (got,want) in [(body.body.pos[1],f(4)),(body.body.velocity[1],f(5)),(body.body.fall_distance,f(7))]{let e=(got-want).abs();maxerr=maxerr.max(e);assert!(e<2e-8,"Source tick mismatch {row} native {:?} actual {got} expected {want}",body.body)}assert_eq!((t+phase as u32)%4,v[11].parse::<u32>().unwrap());assert_eq!(v[15],"false");if liquid{fluid+=1}else if vine_case{vine_ticks+=1}else{dry+=1}
  },"S"=>{assert_eq!(v.len(),21);let loaded=DropEntity::decode(&body.encode()).expect("Native isolated drop record reopen");for(got,want)in[(loaded.body.pos[1],f(5)),(loaded.body.velocity[1],f(7)),(loaded.body.fall_distance,f(11))]{assert!((got-want).abs()<2e-8,"Source persisted field mismatch {row} native {:?}",loaded.body);}assert_eq!(loaded.body.grounded,v[9]=="true");assert_eq!(f(10),f(11));assert!((f(12)-f(11)).abs()<2e-8);assert_eq!(v[19],"0","Source runtime tick counter intentionally not persisted");assert!(!loaded.body.powder_stuck);assert_eq!(loaded.stack,body.stack);save+=1;
   if world_save==0&&body.body.fall_distance>0.{let mut scene=new_world();scene.drops.push(body);let actor=scene.spawn();let path=std::env::temp_dir().join(format!("source-native-item-fall-{}-isolated.xyo",std::process::id()));scene.save(&path,&actor).unwrap();let text=std::fs::read_to_string(&path).unwrap();assert!(text.starts_with("XYO_VOXEL_WORLD 87\n"));let (restored,_)=World::restore(&path).unwrap();assert_eq!(restored.drops.len(),1);assert_eq!(restored.drops[0].body.fall_distance,body.body.fall_distance);assert_eq!(restored.drops[0].stack,body.stack);assert_eq!(restored.drops[0].tick_count,0);std::fs::remove_file(&path).unwrap();scene.drops[0].body.fall_distance=0.;scene.save(&path,&actor).unwrap();let legacy=std::fs::read_to_string(&path).unwrap();assert!(legacy.starts_with("XYO_VOXEL_WORLD 87\n"));std::fs::write(&path,legacy.replacen("XYO_VOXEL_WORLD 87\n","XYO_VOXEL_WORLD 85\n",1)).unwrap();let (old,_)=World::restore(&path).unwrap();assert_eq!(old.drops[0].tick_count,body.tick_count);assert_eq!(old.drops[0].body.fall_distance,0.);assert_eq!(old.drops[0].stack,body.stack);std::fs::remove_file(path).unwrap();world_save+=1;}
  },_=>panic!("Unexpected source row {row}")}}
 assert_eq!((dry,fluid,vine_ticks,save,world_save),(2928,976,488,192,1));println!("source_item_server_tick_dry={dry} fluid_powder={fluid} supported_vine_powder={vine_ticks} original_persisted_fields={save} native_v87_and_legacy_reopen={world_save} max_error={maxerr}; source transient tickCount reset in new marker; Java global runtime entity-ID allocator deferred");
}


#[test]
fn exact_source_supported_cave_vine_item_fall_primary_when_supplied(){
 use sha2::{Digest,Sha256};use crate::cave_vines::{self as vines,Vine};let Ok(dir)=std::env::var("XYO_CAVE_VINES_FALL_REFERENCE")else{return};let dir=std::path::Path::new(&dir);let cases=[("source-cave-vines-item-fall-clean.tsv","92C3B1D0F1B5535A452A43D8F97A9B8F813881627C5E850C25679B3354E21A1C",false)];let mut total=0;let mut maxerr=0f64;
 for (file,sha,ceiling_overlap) in cases{let buf=std::fs::read(dir.join(file)).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&buf)),sha);let mut rows=0;let mut source_valid=0;let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;175]});let mut entity=spawn_block((8,111,8),ItemStack::new(DIRT,1),0,2641);
  for row in std::str::from_utf8(&buf).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();let f=|i:usize|v[i].parse::<f64>().unwrap();match v[0]{"V"=>{assert_eq!(&v[3..6],&["true","true","true"]);assert_eq!(v[6],"AABB[0.0625, 0.0, 0.0625] -> [0.9375, 1.0, 0.9375]");assert_eq!(v[7],"true");source_valid+=1},"T"=>{assert_eq!(v.len(),16);let t=v[3].parse::<u32>().unwrap();let phase=v[9].parse::<u8>().unwrap();if t==0{w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;175]});for x in 6..=10{for z in 6..=10{w.edits.insert((x,110,z),STONE);w.edits.insert((x,111,z),POWDER_SNOW);for y in 112..=122{w.edits.insert((x,y,z),AIR);}}}let berries=v[1].contains("_berries_true_");let body=v[1].starts_with("body_");let head=vines::encode(Vine{age:Some(0),berries});let state=if body{vines::encode(Vine{age:None,berries})}else{head};assert!(vines::support(STONE).unwrap());w.edits.insert((8,115,8),STONE);w.edits.insert((8,114,8),state);if body{assert!(vines::support(state).unwrap());w.edits.insert((8,113,8),head);}assert_eq!(w.collision_boxes((8,114,8)),[None;8]);entity=spawn_block((8,111,8),ItemStack::new(DIRT,1),phase as u64,2641);entity.body.pos=[8.5,f(4),8.5];entity.body.velocity=[0.,f(5),0.];entity.body.fall_distance=f(7);entity.body.delay=0;assert_eq!(entity.body.phase,phase);}else{entity.life_tick(&w,false);}assert_eq!(entity.tick_count,t);assert_eq!(entity.body.grounded,v[6]=="true","{row} actual {:?}",entity.body);for(got,want)in [(entity.body.pos[1],f(4)),(entity.body.velocity[1],f(5)),(entity.body.fall_distance,f(7))]{let e=(got-want).abs();maxerr=maxerr.max(e);assert!(e<2e-8,"Actual source cave vine mismatch {row} native {:?}, got {got} expected {want}",entity.body);}assert_eq!((t+phase as u32)%4,v[11].parse::<u32>().unwrap());assert_eq!(v[15],"false");rows+=1},_=>panic!("Unexpected original source row {row}")}}
  assert_eq!((rows,source_valid),(3904,4));total+=rows;println!("source_actual_cave_vine_item_ticks={rows} source_hanging_valid_models={source_valid} ceiling_overlap_control={ceiling_overlap}");}
 assert_eq!(total,3904);println!("source_actual_cave_vines_clean_unseeded_no_overlap_ticks3904_exact=true max_error={maxerr}");
}
#[test]
fn source_original_inside_shape_centerline_ray_and_plain_vine_actual_when_supplied(){
 use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_ITEM_RAY_SOURCE_REFERENCE")else{return};let b=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&b)),"18A3B593911541FBF4A79D8C7C803B05D2A4A120B07F96B14FCB266278172535");let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;175]});for x in 5..=11{for z in 5..=11{w.edits.insert((x,110,z),STONE);for y in 111..=119{w.edits.insert((x,y,z),AIR);}}}w.edits.insert((8,114,7),STONE);w.edits.insert((8,114,8),crate::decorators::vine_id(8));let(mut raw,mut axial,mut diagonal,mut grazing)=(0,0,0,0);let mut max=0f64;
 for row in std::str::from_utf8(&b).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();if v[0]!="R"{continue}assert_eq!(v.len(),14);assert_eq!(v[12],"AABB[0.0, 0.0, 0.0] -> [1.0, 1.0, 1.0]");assert_eq!(v[13],"false");let f=|i:usize|v[i].parse::<f64>().unwrap();let from=[f(3),f(4),f(5)];let to=[f(6),f(7),f(8)];let clip=source_full_shape_ray_clip(from,to,[8.,114.,8.]);assert_eq!(clip,v[9]=="true","Original VoxelShape.clip source mismatch {row}");raw+=1;if v[1]!="vine"{continue}
  let axis=(0..3).filter(|&i|from[i]!=to[i]).count();let reset=if axis<=1{axial+=1;let got=source_resetting_tag_ray(&w,from,to,false);assert_eq!(got,clip,"Actual plain vine axial tag mismatch {row}");got}else{diagonal+=1;clip};let mut d=spawn_block((8,111,8),ItemStack::new(DIRT,1),0,2641);d.body.pos=to;d.body.fall_distance=3.;d.body.finish_fall(from[1],false,reset,1.);let err=(d.body.fall_distance-f(11)).abs();max=max.max(err);assert!(err<2e-8,"Original Entity.applyEffectsFromBlocks fall mismatch {row} actual {}",d.body.fall_distance);if !clip&&from[0]>=7.875&&from[0]<8.&&from[1]>114.{grazing+=1;assert!(d.body.fall_distance>=3.);}
 }assert_eq!((raw,axial,diagonal),(819,268,5));assert!(grazing>0);println!("source_original_full_shape_clip_rows819_plain_vine_axial268_direct_diagonal5_grazing_no_reset=true max_fall_error={max}");
}
#[test]
fn source_actual_item_no_physics_seeded_xyz_and_rng_when_supplied(){
 use sha2::{Digest,Sha256};use crate::cave_vines::{self as vines,Vine};use crate::ore_feature::OreRandom;let Ok(path)=std::env::var("XYO_ITEM_RAY_SOURCE_REFERENCE")else{return};let b=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&b)),"18A3B593911541FBF4A79D8C7C803B05D2A4A120B07F96B14FCB266278172535");let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;175]});let mut d=spawn_block((8,111,8),ItemStack::new(DIRT,1),0,2641);let mut scenario=String::new();let(mut ticks,mut rng_cases,mut overlap,mut maxerr)=(0,0,0,0f64);
 for row in std::str::from_utf8(&b).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();let f=|i:usize|v[i].parse::<f64>().unwrap();match v[0]{"R"=>continue,"N"=>{assert_eq!(v.len(),17);let phase=v[2].parse::<u8>().unwrap();let seed=v[3].parse::<u64>().unwrap();let t=v[5].parse::<u32>().unwrap();if t==0{w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;175]});for x in 5..=11{for z in 5..=11{w.edits.insert((x,110,z),STONE);for y in 111..=119{w.edits.insert((x,y,z),AIR);}}}let p=(8,114,8);if v[1].starts_with("ceiling"){w.edits.insert((8,115,8),STONE);w.edits.insert(p,vines::encode(Vine{age:Some(0),berries:false}));w.edits.insert((8,111,8),POWDER_SNOW);}else{if v[1]!="air"{w.edits.insert(p,STONE);}if matches!(v[1],"blocked"|"partial"){for (x,y,z)in [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]{w.edits.insert((8+x,114+y,8+z),STONE);}}if v[1]=="partial"{w.edits.insert((8,114,7),MUD);}}
 d=spawn_block((8,111,8),ItemStack::new(DIRT,1),phase as u64,2641);d.body.pos=[f(6),f(7),f(8)];d.body.velocity=[f(9),f(10),f(11)];d.body.fall_distance=f(12);d.body.delay=0;d.body.escape_random=crate::farm::FarmRandom::new(seed);scenario=v[1].into();}else{d.life_tick(&w,false);}assert_eq!(scenario,v[1]);assert_eq!(d.tick_count,t);assert_eq!(d.body.grounded,v[13]=="true","Ground state mismatch {row}");assert_eq!(d.body.no_physics,v[14]=="true","Source noPhysics mismatch {row} native {:?}",d.body);for i in 0..3{for(got,want)in [(d.body.pos[i],f(i+6)),(d.body.velocity[i],f(i+9))]{let e=(got-want).abs();maxerr=maxerr.max(e);assert!(e<2e-8,"Original seeded XYZ mismatch {row}, native {:?} index{i} got{got} expected{want}",d.body)}}let e=(d.body.fall_distance-f(12)).abs();maxerr=maxerr.max(e);assert!(e<2e-8,"Original seeded fallDistance mismatch {row} native {:?}",d.body);assert_eq!(v[16],"false");ticks+=1;overlap+=usize::from(d.body.no_physics);},"G"=>{assert_eq!(v.len(),8);assert_eq!(scenario,v[1]);assert!(v[5].ends_with("LegacyRandomSource"));let seed=v[3].parse::<u64>().unwrap();let calls=v[7].parse::<usize>().unwrap();let mut expect=crate::farm::FarmRandom::new(seed);for _ in 0..calls{expect.next_float();}assert_eq!(d.body.escape_random.random,expect.random,"Original escape RNG state mismatch {row}");let mut clone=d.body.escape_random;assert_eq!(clone.next_long()as i64,v[6].parse::<i64>().unwrap(),"Original nextLong mismatch {row}");rng_cases+=1;},_=>panic!("Unexpected source row {row}")}}
 assert_eq!((ticks,rng_cases),(2772,396));assert!(overlap>0);println!("source_actual_no_physics_seeded_xyz_ticks2772_rng396_exact=true overlap_ticks={overlap} max_float_error={maxerr} original_global_rng_seed_allocator_deferred=true");
}
// The earlier ceiling-overlap oracle did not pin the entity RandomSource seed.
// This independent original Java fixture binds full XYZ, all source random draws,
// 61 ticks per case, and both clean/overlapping hanging head/body with valid support.
#[test]
fn source_original_cave_vines_seeded_long_clean_and_overlap_when_supplied(){
 use sha2::{Digest,Sha256};use crate::cave_vines::{self as vines,Vine};use crate::ore_feature::OreRandom;let Ok(dir)=std::env::var("XYO_CAVE_VINES_FALL_REFERENCE")else{return};let p=std::path::Path::new(&dir).join("source-cave-vines-seeded-long.tsv");let b=std::fs::read(p).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&b)),"B161C7B29D35A9D4F491F26AF99E1EF00D8BDFB341CDCE32B9B5438AAABF02B5");let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;175]});let mut d=spawn_block((8,111,8),ItemStack::new(DIRT,1),0,2641);let mut scenario=String::new();let(mut ticks,mut rng_cases,mut overlap,mut valid,mut maxerr)=(0,0,0,0,0f64);
 for row in std::str::from_utf8(&b).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();let f=|i:usize|v[i].parse::<f64>().unwrap();match v[0]{"V"=>{valid+=1;assert_eq!(&v[3..6],&["true","true","true"])},"N"=>{assert_eq!(v.len(),17);let phase=v[2].parse::<u8>().unwrap();let seed=v[3].parse::<u64>().unwrap();let t=v[5].parse::<u32>().unwrap();if t==0{w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;175]});for x in 6..=10{for z in 6..=10{w.edits.insert((x,110,z),STONE);w.edits.insert((x,111,z),POWDER_SNOW);for y in 112..=122{w.edits.insert((x,y,z),AIR);}}}let berries=v[1].contains("_berries_true_");let body=v[1].starts_with("body_");let head=vines::encode(Vine{age:Some(0),berries});let state=if body{vines::encode(Vine{age:None,berries})}else{head};assert!(vines::support(STONE).unwrap());w.edits.insert((8,115,8),STONE);w.edits.insert((8,114,8),state);if body{assert!(vines::support(state).unwrap());w.edits.insert((8,113,8),head);}d=spawn_block((8,111,8),ItemStack::new(DIRT,1),phase as u64,2641);d.body.pos=[f(6),f(7),f(8)];d.body.velocity=[f(9),f(10),f(11)];d.body.fall_distance=f(12);d.body.delay=0;d.body.escape_random=crate::farm::FarmRandom::new(seed);scenario=v[1].into();}else{d.life_tick(&w,false);}assert_eq!(scenario,v[1]);assert_eq!(d.tick_count,t);assert_eq!(d.body.grounded,v[13]=="true","Ground source mismatch {row}");assert_eq!(d.body.no_physics,v[14]=="true","Source noPhysics mismatch {row}");for i in 0..3{for(got,want)in [(d.body.pos[i],f(i+6)),(d.body.velocity[i],f(i+9))]{let e=(got-want).abs();maxerr=maxerr.max(e);assert!(e<2e-8,"Source cave seed long XYZ mismatch {row}, native {:?} got{got} expected{want}",d.body);}}let e=(d.body.fall_distance-f(12)).abs();maxerr=maxerr.max(e);assert!(e<2e-8,"Source long cave fall mismatch {row} native {:?}",d.body);assert_eq!(v[16],"false");ticks+=1;overlap+=usize::from(d.body.no_physics);},"G"=>{assert_eq!(v.len(),8);assert_eq!(scenario,v[1]);assert!(v[5].ends_with("LegacyRandomSource"));let seed=v[3].parse::<u64>().unwrap();let calls=v[7].parse::<usize>().unwrap();assert_eq!(calls,usize::from(f(4)>114.8));let mut expect=crate::farm::FarmRandom::new(seed);for _ in 0..calls{expect.next_float();}assert_eq!(d.body.escape_random.random,expect.random);let mut clone=d.body.escape_random;assert_eq!(clone.next_long()as i64,v[6].parse::<i64>().unwrap());assert_eq!(d.body.pos[1],111.);assert!(d.body.grounded);assert_eq!(d.body.fall_distance,0.);rng_cases+=1},_=>panic!("Unexpected original source row {row}")}}
 assert_eq!((ticks,rng_cases,overlap,valid),(7808,128,64,4));println!("source_actual_cave_vines_seeded_long_ticks7808_rng128_overlap64_valid4_exact=true max_float_error={maxerr}");
}
#[test]
fn source_cactus_item_server_tick_when_supplied(){
 use sha2::{Digest,Sha256};let Ok(file)=std::env::var("XYO_CACTUS_ITEM_SERVER_TICK_REFERENCE")else{return};let raw=std::fs::read(file).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"3A51D1D2EFD3C4CCBAAD9295FE4D10C46C627F0B799B9F48135D265DE2445DCA");
 let mut state=None;let mut counts=[0;3];for l in std::str::from_utf8(&raw).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();match v[0]{
 "C"=>{let case=v[1].parse::<u32>().unwrap();let raw=v[2].parse::<u32>().unwrap();let x=v[3].parse::<f64>().unwrap();let phase=v[5].parse::<u8>().unwrap();let seed=v[6].parse::<u64>().unwrap();assert_eq!(v[4].parse::<u32>().unwrap()%4,phase as u32);let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;175]});for xx in 6..=11{for z in 6..=10{w.set((xx,110,z),SAND);}}assert!(w.set((8,111,8),crate::source_catalog::BLOCK_BASE+raw));let mut item=spawn_block((8,111,8),ItemStack::new(DIRT,1),1,seed);item.body.pos=[x,111.,8.5];item.body.velocity=[0.;3];item.body.grounded=true;item.body.age=0;item.body.delay=10;item.body.phase=phase;item.body.escape_random=crate::farm::FarmRandom::new(seed);item.tick_count=0;state=Some((case,w,item));counts[0]+=1;},
 "T"=>{let(case,w,item)=state.as_mut().unwrap();assert_eq!(*case,v[1].parse::<u32>().unwrap());let tick=v[2].parse::<u32>().unwrap();if tick>0{assert!(item.health>0);item.life_tick(w,false)}assert_eq!(item.tick_count,v[3].parse::<u32>().unwrap());assert_eq!((item.tick_count+item.body.phase as u32)%4,v[4].parse::<u32>().unwrap());for j in 0..3{assert!((item.body.pos[j]-v[j+5].parse::<f64>().unwrap()).abs()<2e-11,"Source item position {l}");assert!((item.body.velocity[j]-v[j+8].parse::<f64>().unwrap()).abs()<2e-11,"Source item velocity {l}");}assert_eq!(item.health,v[11].parse::<i8>().unwrap(),"Source item cactus health {l}");assert_eq!(item.health<=0,v[12]=="true");assert_eq!(item.body.grounded,v[13]=="true");assert_eq!(item.body.no_physics,v[14]=="true");assert_eq!(item.body.age,v[15].parse::<u16>().unwrap());assert_eq!(item.body.delay,v[16].parse::<u16>().unwrap());counts[1]+=1;},
 "R"=>{let(case,_,item)=state.as_ref().unwrap();assert_eq!(*case,v[1].parse::<u32>().unwrap());let mut r=item.body.escape_random;assert_eq!(crate::ore_feature::OreRandom::next_long(&mut r)as i64,v[2].parse::<i64>().unwrap());counts[2]+=1;},_=>panic!("{l}")}}
 assert_eq!(counts,[32,372,32]);println!("source_cactus_item_server32_cases372_tick_rows_phase4_graze_clear_flower_health_removal_rng_exact=true");
}
#[cfg(test)]
#[test]fn original_swept_item_fluid_when_supplied(){
 use sha2::{Sha256,Digest};let Ok(path)=std::env::var("XYO_SOURCE_SWEPT_ITEM_FLUID")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"8FE2A7B7889D969BA5B2B66A604B86F347B16C92254E790E2E286246EF2752B3");
 let mut state=None;let mut counts=[0;6];let mut expected=Vec::<Vec<&str>>::new();for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();let f=|i:usize|v[i].parse::<f64>().unwrap();let n=|i:usize|v[i].parse::<u32>().unwrap();match v[0]{
 "C"=>{let scene=n(2);let mut w=World::new_flat(0,FlatSpec{min:-64,height:384,layers:vec![AIR]});for x in 3..=14{for z in 6..=10{w.edits.insert((x,159,z),STONE);}}let at=(8,160,8);w.edits.insert(at,if scene==6{SLAB_WET_BOTTOM}else if scene==7{WATER_START+7}else{LAVA_START+7});if scene==2{w.edits.insert((10,160,8),WATER_START+7);}if scene==3||scene==4{w.edits.insert((if scene==3{10}else{9},160,8),LAVA_START+7);}let mut e=spawn_block(at,ItemStack::new(DIRT,1),n(10)as u64,2641);e.body.pos=[f(4),f(5),8.5];e.body.velocity=[f(6),0.,0.];e.body.grounded=v[7]=="true";e.health=n(8)as i8;e.fire_ticks=n(9)as u16;e.body.delay=10;e.water_effect_random=Some(crate::weather::LegacyWeatherRng::seeded(2641));state=Some((n(1),scene,w,e));counts[0]+=1;},
 "T"=>{let(id,scene,w,e)=state.as_mut().unwrap();assert_eq!(*id,n(1));if n(2)>0{let mut obs=Vec::new();e.life_tick_control(w,false,&mut Vec::new(),*scene<=4,Some(&mut obs),|_|Ok(false)).unwrap();obs.retain(|a|!matches!(a,ItemTickObservation::Effect("fizz_before"|"fizz_after",..)));assert_eq!(obs.len(),expected.len(),"Trace count {line}: {obs:?} vs {expected:?}");for(a,r)in obs.iter().zip(expected.drain(..)){let near=|a:f64,b:&str|assert!((a-b.parse::<f64>().unwrap()).abs()<2e-10,"Trace {r:?} {a} !={b}");match *a{ItemTickObservation::Move(start,request)=>{assert_eq!(r[0],"M");for j in 0..3{near(start[j],r[3+j]);near(request[j],r[6+j]);}counts[3]+=1;},ItemTickObservation::Effect(tag,hp,fire,_cd,removed,pos,vel)=>{assert_eq!((r[0],tag,hp,fire,removed),("E",r[3],r[4].parse().unwrap(),r[5].parse().unwrap(),r[6]=="true"),"Trace {r:?}");for j in 0..3{near(pos[j],r[7+j]);near(vel[j],r[10+j]);}counts[4]+=1;}}}}for j in 0..3{assert!((e.body.pos[j]-f(j+5)).abs()<2e-10,"pos {line}, {:?}",e.body);assert!((e.body.velocity[j]-f(j+8)).abs()<2e-10,"vel {line}, {:?}",e.body);}assert_eq!((e.tick_count,(e.tick_count+e.body.phase as u32)%4,e.health,e.fire_ticks,e.health<=0,e.body.grounded,e.body.no_physics,e.body.age),(n(3),n(4),v[11].parse::<i8>().unwrap(),n(12)as u16,v[13]=="true",v[14]=="true",v[15]=="true",n(20)as u16),"{line}");if n(2)>0{let m=e.body.immersion(w);assert_eq!((m.water,m.lava),(v[16]=="true",v[17]=="true"),"{line}");assert!((m.water_height-f(18)).abs()<2e-10&&(m.lava_height-f(19)).abs()<2e-10,"{line}");}counts[1]+=1;},
 "N"=>{let(_,_,_,e)=state.as_ref().unwrap();let s=|i:usize|v[i].trim_end_matches('s').parse::<i32>().unwrap();assert_eq!((e.fire_ticks as i32,e.health as i32,e.body.age as i32,e.body.delay as i32),(s(3),s(4),s(5),s(6)),"{line}");counts[2]+=1;},"R"=>{let(_,_,_,e)=state.as_ref().unwrap();let mut rng=e.water_effect_random.unwrap();assert_eq!(rng.next_long(),v[2].parse::<i64>().unwrap(),"{line}");counts[5]+=1;},"M"|"E"=>expected.push(v),_=>{}}}assert_eq!(counts,[32,218,53,152,434,32]);println!("source_swept_item_fluid32_cases218_ticks53_nbt_fields152_moves434_effects32_rng_exact=true");}

#[cfg(test)]
#[test]fn original_item_rain_wall_when_supplied(){
 use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_SOURCE_ITEM_RAIN_WALL")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"D80600F4D67C2D1B2484DDB3A5C384112DDD9AEEE9C89C11E3F32D31F806CD02");let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let mut reference=crate::assets::Reference::open(&jar,None,&[]).unwrap();let runtime=crate::precipitation_tick::Runtime::installed(&mut reference).unwrap();let light=crate::lightblocks::LocalBlockLight::load(&crate::lightblocks::installed_profiles().unwrap()).unwrap();
 let mut worlds=Vec::new();for scene in 0..8{let mut w=World::new_flat(0,FlatSpec{min:-64,height:384,layers:vec![AIR]});for x in -1..=1{for z in -1..=1{w.load_chunk((x,z));}}for x in 3..=14{for z in 6..=10{w.set((x,158,z),STONE);if scene!=4{w.set((x,159,z),STONE);}if scene==1{w.set((x,163,z),STONE);}}}if scene==4{w.set((8,159,8),SLAB_BOTTOM);}if scene>=6{w.set((9,160,8),LAVA_START+7);if scene==6{w.set((8,160,8),STONE);}}w.weather.rain=if scene<=4{1.}else{0.};worlds.push(w);}
 let mut state=None;let mut counts=[0;5];let mut expected=Vec::<Vec<&str>>::new();let mut cue_count=0;for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();let f=|i:usize|v[i].parse::<f64>().unwrap();let n=|i:usize|v[i].parse::<usize>().unwrap();match v[0]{
 "C"=>{let scene=n(2);let mut d=spawn_block((8,160,8),ItemStack::new(DIRT,1),n(7)as u64,2641);d.body.pos=[f(4),f(5),8.5];d.body.velocity=[f(6),0.,0.];d.body.grounded=scene<6;d.health=n(8)as i8;d.fire_ticks=n(9)as u16;d.body.delay=10;d.water_effect_random=Some(crate::weather::LegacyWeatherRng::seeded(2641));assert_eq!(v[10],"false","Original accepted registration not tracked in isolated source shell");state=Some((n(1),scene,d));counts[0]+=1;},
 "T"=>{let(id,scene,d)=state.as_mut().unwrap();assert_eq!(*id,n(1));let w=&worlds[*scene];let biome=if *scene==2{"minecraft:snowy_plains"}else if *scene==3{"minecraft:desert"}else{"minecraft:plains"};let rain_at=|body:&DropBody|->Result<bool,String>{let[x,y,z]=body.pos;let feet=(x.floor()as i32,y.floor()as i32,z.floor()as i32);let head=(feet.0,(y+0.25).floor()as i32,feet.2);Ok(runtime.rain_at_for_biome(w,&light,feet,biome)?||runtime.rain_at_for_biome(w,&light,head,biome)?)};
 if n(2)>0{let mut obs=Vec::new();let mut cues=Vec::new();d.life_tick_control(w,false,&mut cues,*scene<6,Some(&mut obs),rain_at).unwrap();obs.retain(|a|!matches!(a,ItemTickObservation::Effect("damage"|"ignite_before_300"|"ignite_after_300",..)));assert_eq!(obs.len(),expected.len(),"source trace count {line} {obs:?} vs {expected:?}");for(a,r)in obs.iter().zip(expected.drain(..)){let near=|a:f64,b:&str|assert!((a-b.parse::<f64>().unwrap()).abs()<2e-10,"Trace {r:?} {a} !={b}");match *a{ItemTickObservation::Move(start,request)=>{assert_eq!(r[0],"M");for j in 0..3{near(start[j],r[3+j]);near(request[j],r[6+j]);}counts[2]+=1;},ItemTickObservation::Effect(tag,hp,fire,cd,removed,pos,vel)=>{assert_eq!((r[0],tag,hp,fire,cd,removed),("E",r[3],r[4].parse().unwrap(),r[5].parse().unwrap(),r[6].parse().unwrap(),r[7]=="true"),"Trace {r:?}");for j in 0..3{near(pos[j],r[8+j]);near(vel[j],r[11+j]);}counts[3]+=1;}}}for event in cues{if event.cue.sound==crate::water_motion_effects::MotionSound::ItemExtinguish{assert!(matches!(*scene,0|4));assert_eq!((event.cue.volume,event.cue.pitch),(0.7,1.6334567));cue_count+=1;}}}
 for j in 0..3{assert!((d.body.pos[j]-f(j+5)).abs()<2e-10,"pos {line} {:?}",d.body);assert!((d.body.velocity[j]-f(j+8)).abs()<2e-10,"vel {line} {:?}",d.body);}assert_eq!((d.tick_count,(d.tick_count+d.body.phase as u32)%4,d.health,d.fire_ticks,d.extinguish_sound_cooldown,d.health<=0,d.body.grounded,d.body.no_physics,crate::item_flame::source_display_flag(d),crate::precipitation_tick::source_raining(w.weather.rain),d.body.age),(n(3)as u32,n(4)as u32,v[11].parse::<i8>().unwrap(),n(12)as u16,v[13].parse::<i32>().unwrap(),v[14]=="true",v[15]=="true",v[16]=="true",v[19]=="true",v[20]=="true",n(27)as u16),"{line}");if n(2)>0{let m=d.body.immersion(w);assert_eq!((m.water,m.lava),(v[17]=="true",v[18]=="true"));}let[x,y,z]=d.body.pos;let feet=(x.floor()as i32,y.floor()as i32,z.floor()as i32);let head=(feet.0,(y+0.25).floor()as i32,feet.2);assert_eq!((runtime.rain_at_for_biome(w,&light,feet,biome).unwrap(),runtime.rain_at_for_biome(w,&light,head,biome).unwrap()),(v[21]=="true",v[22]=="true"),"{line}");assert_eq!((runtime.motion_blocking_height(w,feet.0,feet.2).unwrap(),runtime.motion_blocking_height(w,head.0,head.2).unwrap()),(n(23)as i32,n(24)as i32),"{line}");counts[1]+=1;},
 "M"|"E"=>expected.push(v),"R"=>{let(_,_,d)=state.as_ref().unwrap();let mut rng=d.water_effect_random.unwrap();assert_eq!(rng.next_long(),v[2].parse::<i64>().unwrap(),"{line}");counts[4]+=1;},"END"=>assert_eq!(n(1),32),_=>panic!("Unknown source item rain/wall row")}}
 assert_eq!(counts,[32,376,275,491,32]);assert_eq!(cue_count,8);println!("original_item_rain_wall32_cases376_ticks275_moves491_effects32_rng8_fizz_open_roof_snow_desert_head_wall_exact=true");
}
