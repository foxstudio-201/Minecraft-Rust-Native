from pathlib import Path
import sys
root=Path(sys.argv[1])/'native-run/src';p=root/'render.rs'
def replace(a,b):
 s=p.read_text(encoding='utf-8-sig');assert s.count(a)==1,(a[:140],s.count(a));p.write_text(s.replace(a,b),encoding='utf8')
replace('    held_flat_textures:BTreeMap<NativeId,(u32,[u8;3])>,','    held_flat_textures:BTreeMap<NativeId,(u32,[u8;3])>,\n    live_source_skin:Option<u32>,\n    live_world_bob:std::cell::Cell<Option<crate::firstperson_pose::Pose>>,')
replace('                held_flat_textures:BTreeMap::new(),','                held_flat_textures:BTreeMap::new(),\n                live_source_skin:None,\n                live_world_bob:std::cell::Cell::new(None),')
replace('    pub unsafe fn draw_original_hand_proof(&self, w:&World, p:&Player, width:i32,height:i32, skin:&Image, slim:bool, main:NativeId, other:NativeId, swing:f32, kind:crate::firstperson_pose::Swing, eating:Option<(f32,f32,i32)>, bob:crate::firstperson_pose::Pose,equip:[f32;2]) -> Result<(String,String),String> {','''    pub unsafe fn load_live_source_skin(&mut self,skin:&Image){self.live_source_skin=Some(unsafe{upload(skin)});}
    pub fn set_live_world_bob(&self,bob:Option<crate::firstperson_pose::Pose>){self.live_world_bob.set(bob);}
    pub unsafe fn draw_original_hand_proof(&self, w:&World, p:&Player, width:i32,height:i32, skin:&Image, slim:bool, main:NativeId, other:NativeId, swing:f32, kind:crate::firstperson_pose::Swing, eating:Option<(f32,f32,i32)>, bob:crate::firstperson_pose::Pose,equip:[f32;2]) -> Result<(String,String),String> {
        unsafe { self.draw_source_hand_frame(w,p,width,height,skin,slim,main,other,swing,kind,false,eating.map(|e|(false,e.0,e.1,e.2)),bob,equip,128.,true,true) }
    }
    /// Shared live/QA hand pass. Main arm right is current original default; selectable left-arm profile and ranged special models are separate work.
    pub unsafe fn draw_source_hand_frame(&self,w:&World,p:&Player,width:i32,height:i32,skin:&Image,slim:bool,main:NativeId,other:NativeId,swing:f32,kind:crate::firstperson_pose::Swing,swing_offhand:bool,eating:Option<(bool,f32,f32,i32)>,bob:crate::firstperson_pose::Pose,equip:[f32;2],far:f32,capture_vertices:bool,show_hud:bool)->Result<(String,String),String>{''')
replace('hud_gl_projection(width as u32,height as u32,128.,70.)','hud_gl_projection(width as u32,height as u32,far,70.)')
replace('if left{continue;}let tex=upload(skin);glBindTexture(GL_TEXTURE_2D,tex);','if left{continue;}let tex=if capture_vertices{upload(skin)}else{self.live_source_skin.ok_or("Live source skin not initialized")?};glBindTexture(GL_TEXTURE_2D,tex);')
replace('let pose=Pose::arm(hand,equip[left as usize],swing,kind,true);','let active=left==swing_offhand;let pose=Pose::arm(hand,equip[left as usize],if active{swing}else{0.},if active{kind}else{crate::firstperson_pose::Swing::None},true);')
replace('if !back{vertices.push_str','if !back&&capture_vertices{vertices.push_str')
replace('glCullFace(GL_BACK);glDeleteTextures(1,&tex);glDisable(GL_BLEND);','glCullFace(GL_BACK);if capture_vertices{glDeleteTextures(1,&tex);}glDisable(GL_BLEND);')
replace('let pose=if !left{if let Some((partial,remaining,duration))=eating{Pose::eating(hand,equip[left as usize],partial,remaining,duration)}else{Pose::item(hand,equip[left as usize],swing,kind,true)}}else{Pose::item(hand,equip[left as usize],swing,kind,false)};','let active=left==swing_offhand;let pose=if let Some((eating_left,partial,remaining,duration))=eating.filter(|e|e.0==left){let _=eating_left;Pose::eating(hand,equip[left as usize],partial,remaining,duration)}else{Pose::item(hand,equip[left as usize],if active{swing}else{0.},kind,active)};')
replace('vertices.push_str(&format!("{id}\\t{left}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\n",pos[0],pos[1],pos[2],n[0],n[1],n[2],uv[0],uv[1],f));','if capture_vertices{vertices.push_str(&format!("{id}\\t{left}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\n",pos[0],pos[1],pos[2],n[0],n[1],n[2],uv[0],uv[1],f));}')
replace('vertices.push_str(&format!("{id}\\t{left}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\n",pos[0],pos[1],pos[2],n[0],n[1],n[2],v[3],v[4],f));','if capture_vertices{vertices.push_str(&format!("{id}\\t{left}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\n",pos[0],pos[1],pos[2],n[0],n[1],n[2],v[3],v[4],f));}')
replace('glPopAttrib();self.draw_hud(p,width,height);glEnable(GL_DEPTH_TEST);','glPopAttrib();if show_hud{self.draw_hud(p,width,height);}glEnable(GL_DEPTH_TEST);')
replace('source_projection_fov70_near0.05_far128_fixture=true','source_projection_fov70_near0.05_far={far} source_hud_drawn={show_hud} source_swing_offhand={swing_offhand}')
replace('        Ok((format!("source_hand_fixture=true','        if !capture_vertices{return Ok((String::new(),String::new()));}\n        Ok((format!("source_hand_fixture=true')
# World GameRenderer source applies ViewBob to the projection matrix before rendering sky/terrain. Preserve default None for all earlier QA and normal builds.
replace('            if frame.is_some() || self.clouds.as_ref().is_some_and(|c| c.position.is_some()) {','            let projection=self.live_world_bob.get().map(|bob|crate::firstperson_pose::Pose{m:projection}.concat(bob).m).unwrap_or(projection);\n            if frame.is_some() || self.clouds.as_ref().is_some_and(|c| c.position.is_some()) {')
