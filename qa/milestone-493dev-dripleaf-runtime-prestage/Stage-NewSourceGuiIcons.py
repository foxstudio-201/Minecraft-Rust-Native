from pathlib import Path
p=Path('qa/milestone-493dev-dripleaf-runtime-prestage/native-run/src')
def one(s,a,b):
 assert s.count(a)==1,(a[:100],s.count(a));return s.replace(a,b)
a=p/'assets.rs';s=a.read_text();s=one(s,'pub held:[crate::item_transform::Transform;2],pub bounds:','pub held:[crate::item_transform::Transform;2],pub gui:crate::item_transform::Transform,pub bounds:')
s=one(s,'let bounds=crate::ground_item_geometry::bounds(&quads,transform);out.insert(id,GroundItemAsset{id,name:name.clone(),quads,textures,tints,alpha,transform,held,bounds,seed,generated});','let gui=crate::item_transform::Transform::load(r,model_id,"gui")?;let bounds=crate::ground_item_geometry::bounds(&quads,transform);out.insert(id,GroundItemAsset{id,name:name.clone(),quads,textures,tints,alpha,transform,held,gui,bounds,seed,generated});')
old=Path('qa/milestone-224dev-source-gui-item-projection-reference/direct-run/src/assets.rs').read_text();i=old.index('#[test]fn source_gui_item_projection_when_supplied()');j=old.index('max_error={max}",grouped.len(),count,total);}',i)+len('max_error={max}",grouped.len(),count,total);}')
t=old[i:j];t=t.replace('use crate::{gui_item_geometry as gui,item_transform::Transform};','use crate::gui_item_geometry as gui;let models=load_ground_catalog(&mut r).unwrap();')
t=t.replace('let t=Transform::load(&mut r,&format!("item/{name}"),"gui").unwrap();let mut tiles=Vec::new();let m=bake_variant(&mut r,&serde_json::json!({"model":format!("minecraft:item/{name}")}),&mut tiles,[255;3]).unwrap();let projected=m.iter().map(|q|gui::project(q,t))','let id=crate::craft::item_id(&format!("minecraft:{name}")).unwrap();let m=&models[&id];let projected=m.quads.iter().map(|q|gui::project(q,m.gui))')
assert 'let models=load_ground_catalog' in t and 'm.quads.iter().map' in t
a.write_text(s+'\n'+t+'\n')
a=p/'render.rs';s=a.read_text();s=one(s,'pub(crate) held:[crate::item_transform::Transform;2],bounds:','pub(crate) held:[crate::item_transform::Transform;2],gui:crate::item_transform::Transform,bounds:')
s=one(s,'transform:item.transform,held:item.held,bounds:','transform:item.transform,held:item.held,gui:item.gui,bounds:')
fn='''    /// Original authored GUI transform/quad lighting for the newly installed 3D items.
    /// Keep the per-slot depth and clip local; older HUD routes remain unchanged.
    unsafe fn source_new_3d_item_icon(&self,b:NativeId,anchor:[f32;2])->bool {unsafe{
        if !matches!(b,crate::small_dripleaf::ITEM|crate::big_dripleaf::ITEM|crate::redstone_power::BLOCK){return false}
        let item=self.ground_models.get(&b).expect("Missing original new 3D GUI item route");
        let mut vp=[0i32;4];glGetIntegerv(GL_VIEWPORT,vp.as_mut_ptr());let mut projection=[0f32;16];glGetFloatv(GL_PROJECTION_MATRIX,projection.as_mut_ptr());
        let window=|x:f32,y:f32|{[(x*projection[0]+projection[12]+1.)*vp[2]as f32*0.5+vp[0]as f32,(y*projection[5]+projection[13]+1.)*vp[3]as f32*0.5+vp[1]as f32]};
        let a=window(anchor[0]-8.,anchor[1]-8.);let z=window(anchor[0]+8.,anchor[1]+8.);
        let(mut l,mut r,mut bottom,mut top)=(a[0].min(z[0]).floor()as i32,a[0].max(z[0]).ceil()as i32,a[1].min(z[1]).floor()as i32,a[1].max(z[1]).ceil()as i32);
        l=l.max(vp[0]);r=r.min(vp[0]+vp[2]);bottom=bottom.max(vp[1]);top=top.min(vp[1]+vp[3]);
        if glIsEnabled(GL_SCISSOR_TEST)!=0{let mut old=[0i32;4];glGetIntegerv(GL_SCISSOR_BOX,old.as_mut_ptr());l=l.max(old[0]);r=r.min(old[0]+old[2]);bottom=bottom.max(old[1]);top=top.min(old[1]+old[3]);}
        if r<=l||top<=bottom{return true}
        glPushAttrib(GL_ENABLE_BIT|GL_DEPTH_BUFFER_BIT|GL_COLOR_BUFFER_BIT|GL_POLYGON_BIT|GL_CURRENT_BIT|GL_TEXTURE_BIT|GL_SCISSOR_BIT);
        glEnable(GL_SCISSOR_TEST);glScissor(l,bottom,r-l,top-bottom);glDepthMask(1);glClearDepth(1.);glClear(GL_DEPTH_BUFFER_BIT);
        glEnable(GL_DEPTH_TEST);glDepthFunc(GL_LEQUAL);glEnable(GL_CULL_FACE);glCullFace(GL_BACK);glFrontFace(GL_CW);glDisable(GL_BLEND);glDisable(GL_FOG);glEnable(GL_TEXTURE_2D);glEnable(GL_ALPHA_TEST);glAlphaFunc(GL_GEQUAL,0.1);
        for(i,face)in item.quads.iter().enumerate(){let q=crate::gui_item_geometry::project(face,item.gui);let tint=item.tints[i];glBindTexture(GL_TEXTURE_2D,item.texture_ids[q.tile]);glColor4f(q.shade*tint[0]as f32/255.,q.shade*tint[1]as f32/255.,q.shade*tint[2]as f32/255.,1.);glBegin(GL_QUADS);for v in 0..4{glTexCoord2f(q.uv[v][0],q.uv[v][1]);glVertex3f(anchor[0]-8.+q.pos[v][0],anchor[1]-8.+q.pos[v][1],q.pos[v][2]/16.);}glEnd();}
        glPopAttrib();true
    }}
'''
anchor='    unsafe fn icon(&self, b: NativeId, anchor: [f32; 2]) {';s=one(s,anchor,fn+anchor);s=one(s,'            // All resolved generated items use their effective resource-stack texture,','            if self.source_new_3d_item_icon(b,anchor){return;}\n            // All resolved generated items use their effective resource-stack texture,')
a.write_text(s)
print('NEW_DRIPLEAF_REDSTONE_GUI_SOURCE_POSE_AND_CLIPPED_DEPTH_STAGED')
