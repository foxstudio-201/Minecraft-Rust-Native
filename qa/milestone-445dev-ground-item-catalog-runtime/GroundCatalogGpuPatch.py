from pathlib import Path
import sys
q=Path(sys.argv[1]).resolve();assert q.name=='milestone-445dev-ground-item-catalog-runtime';s=q/'native-run/src'
p=s/'render.rs';t=p.read_text();assert 'struct GroundGpuItem' not in t
marker='pub struct Renderer {'
assert t.count(marker)==1
t=t.replace(marker,'''struct GroundGpuItem {quads:Vec<ModelQuad>,texture_ids:Vec<u32>,tints:Vec<[u8;3]>,alpha:Vec<(bool,bool)>,transform:crate::item_transform::Transform,bounds:([f32;3],[f32;3]),seed:u64}
'''+marker)
t=t.replace('    flat_models: BTreeMap<NativeId, (u32, Vec<crate::flat::Quad>, [f32; 3])>,','    ground_models:BTreeMap<NativeId,GroundGpuItem>,\n    ground_animated:Vec<(u32,std::sync::Arc<crate::fluid::Animation>)>,\n    ground_tick:std::cell::Cell<Option<u64>>,\n    flat_models: BTreeMap<NativeId, (u32, Vec<crate::flat::Quad>, [f32; 3])>,',1)
t=t.replace('                flat_models: BTreeMap::new(),','                ground_models:BTreeMap::new(),\n                ground_animated:Vec::new(),\n                ground_tick:std::cell::Cell::new(None),\n                flat_models: BTreeMap::new(),',1)
marker='    pub unsafe fn load_flat(&mut self, assets: &[crate::flat::FlatAsset]) {';assert t.count(marker)==1
t=t.replace(marker,'''    pub unsafe fn load_ground_catalog(&mut self,assets:BTreeMap<NativeId,assets::GroundItemAsset>)->Result<(),String>{unsafe{
        let mut cache=BTreeMap::<String,u32>::new();for (id,item) in assets{let mut texture_ids=Vec::new();for tex in item.textures{let texture=if let Some(&t)=cache.get(&tex.path){t}else{let t=upload(&tex.image);glBindTexture(GL_TEXTURE_2D,t);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,0x812f);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,0x812f);if let Some(a)=tex.animation{self.ground_animated.push((t,a));}cache.insert(tex.path,t);t};texture_ids.push(texture);}self.ground_models.insert(id,GroundGpuItem{quads:item.quads,texture_ids,tints:item.tints,alpha:item.alpha,transform:item.transform,bounds:item.bounds,seed:item.seed});}
        if self.ground_models.len()!=CATALOG.len(){return Err("Original source ground model GPU catalog incomplete".into())}glBindTexture(GL_TEXTURE_2D,self.tex);Ok(())
    }}
    pub fn source_ground_model_count(&self)->usize{self.ground_models.len()}
    pub fn source_ground_probe(&self,body:&crate::drops::DropEntity)->Option<((u8,u8),[f32;3])>{let l=self.proof_lighting.as_ref()?;let c=crate::ground_item_geometry::light_probe(body.body.pos);let(b,s)=l.levels(c);Some(((b,s),l.sample_color(crate::lightdata::pack(if body.fire_ticks>0{15}else{b as u32},s as u32),1.,1.)))}
    unsafe fn update_ground_tick(&self,tick:u64){if self.ground_tick.get()==Some(tick){return}self.ground_tick.set(Some(tick));unsafe{glPixelStorei(GL_UNPACK_ALIGNMENT,1);for (tex,a) in &self.ground_animated{let rgba=a.interpolated_rgba(tick);glBindTexture(GL_TEXTURE_2D,*tex);glTexSubImage2D(GL_TEXTURE_2D,0,0,0,a.width as i32,a.height as i32,GL_RGBA,GL_UNSIGNED_BYTE,rgba.as_ptr().cast());}glBindTexture(GL_TEXTURE_2D,self.tex);}}
'''+marker)
marker='            self.update_atlas_tick(self.qa_atlas_tick.get().unwrap_or(w.clock.game_time as u64));';assert t.count(marker)==1
t=t.replace(marker,marker+'\n            self.update_ground_tick(self.qa_atlas_tick.get().unwrap_or(w.clock.game_time as u64));')
marker='                if let Some((tex, quads, scale)) = self.flat_models.get(&drop.stack.id) {';assert t.count(marker)==1
t=t.replace(marker,'''                if let Some(item)=self.ground_models.get(&drop.stack.id){
                    let (lift,spin)=crate::ground_item_geometry::motion(item.bounds.0[1],age,bob);
                    let cell=crate::ground_item_geometry::light_probe(body.pos);
                    let light=self.proof_lighting.as_ref().map(|l|{let (b,s)=l.levels(cell);l.sample_color(crate::lightdata::pack(if drop.fire_ticks>0{15}else{b as u32},s as u32),1.,1.)}).unwrap_or([1.;3]);
                    let depth=item.bounds.1[2]-item.bounds.0[2];let offsets=crate::ground_item_geometry::cluster_offsets(item.seed,drop.stack.damage,drop.stack.count,depth);
                    glPushMatrix();glLoadIdentity();glRotatef(-p.pitch,1.,0.,0.);glRotatef(p.yaw,0.,1.,0.);let eye=p.eye();glTranslatef((body.pos[0]-eye[0]as f64)as f32,(body.pos[1]-eye[1]as f64)as f32+lift,(body.pos[2]-eye[2]as f64)as f32);glRotatef(spin.to_degrees(),0.,1.,0.);
                    glEnable(GL_ALPHA_TEST);glAlphaFunc(GL_GEQUAL,0.1);glEnable(GL_CULL_FACE);glCullFace(GL_BACK);glFrontFace(GL_CW);
                    for translucent in [false,true]{if translucent{glEnable(GL_BLEND);let blend=wglGetProcAddress(c"glBlendFuncSeparate".as_ptr().cast()).expect("Original item color/alpha blend");let blend:unsafe extern "system" fn(u32,u32,u32,u32)=std::mem::transmute(blend);blend(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA,GL_ONE,GL_ONE_MINUS_SRC_ALPHA);}else{glDisable(GL_BLEND);}
                        for offset in &offsets{glPushMatrix();glTranslatef(offset[0],offset[1],offset[2]);for(i,q)in item.quads.iter().enumerate(){if item.alpha[i].1!=translucent{continue}glBindTexture(GL_TEXTURE_2D,item.texture_ids[q.tile]);let shade=crate::ground_item_geometry::project(q,item.transform,lift,spin).shade;let tint=item.tints[i];glColor4f(light[0]*shade*tint[0]as f32/255.,light[1]*shade*tint[1]as f32/255.,light[2]*shade*tint[2]as f32/255.,1.);glBegin(GL_QUADS);for j in 0..4{let v=item.transform.point(q.pos[j],false);let uv=q.uv[j];glTexCoord2f(uv[0],uv[1]);glVertex3f(v[0],v[1],v[2]);}glEnd();}glPopMatrix();}}
                    glDisable(GL_BLEND);glDisable(GL_CULL_FACE);glFrontFace(GL_CCW);glAlphaFunc(GL_GREATER,0.5);glBindTexture(GL_TEXTURE_2D,self.tex);glPopMatrix();continue;
                } else if !self.ground_models.is_empty(){panic!("Missing initialized source ground item model {}",drop.stack.id);}
'''+marker)
p.write_text(t,encoding='utf-8',newline='\n')
p=s/'main.rs';t=p.read_text();marker='        let mut flat_items = None;';assert t.count(marker)==1;t=t.replace(marker,marker+'\n        let mut ground_items=None;');marker='            flat_items = Some(flat::load(&mut reference)?);';assert t.count(marker)==1;t=t.replace(marker,marker+'\n            ground_items=Some(assets::load_ground_catalog(&mut reference)?);');marker='        let mut renderer = Renderer::new(atlas);';assert t.count(marker)==1;t=t.replace(marker,marker+'\n        if let Some(items)=ground_items{renderer.load_ground_catalog(items)?;}');p.write_text(t,encoding='utf-8',newline='\n')
p=s/'drops.rs';t=p.read_text();a=t.index('pub fn supported_item(');b=t.index('\npub fn spawn_block(',a);t=t[:a]+'''pub fn supported_item(id: NativeId) -> bool { id!=AIR && item_valid(id) }
'''+t[b:];p.write_text(t,encoding='utf-8',newline='\n')
print('All current inventory items use loaded original source ground geometry; legacy fixture only if no source assets.')
