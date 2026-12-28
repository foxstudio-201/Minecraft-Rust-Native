from pathlib import Path
import sys
root=Path(sys.argv[1])/ 'native-run' /'src'
def edit(p,a,b):
    s=p.read_text(encoding='utf-8-sig')
    assert s.count(a)==1,(p,a[:120],s.count(a))
    p.write_text(s.replace(a,b),encoding='utf-8')
p=root/'render.rs'
edit(p,'    flat_ground: BTreeMap<NativeId, [f32; 3]>,','    held_block_models: BTreeMap<NativeId, (Vec<ModelQuad>,Vec<u32>)>,\n    flat_ground: BTreeMap<NativeId, [f32; 3]>,')
edit(p,'                flat_ground: BTreeMap::new(),','                held_block_models: BTreeMap::new(),\n                flat_ground: BTreeMap::new(),')
edit(p,'    pub unsafe fn load_cracks(&mut self, images: &[Image; 10]) {','''    pub unsafe fn load_held_blocks(&mut self, assets:&[assets::HeldBlockAsset]){
        for a in assets {let textures=a.textures.iter().map(|im|unsafe{upload(im)}).collect();
            self.held_block_models.insert(a.id,(a.quads.clone(), textures));
            self.flat_firstperson.insert(a.id,a.firstperson);self.flat_hand_properties.insert(a.id,a.properties);
        }
    }
    pub unsafe fn load_cracks(&mut self, images: &[Image; 10]) {''')
edit(p,'(!self.flat_models.contains_key(&id)||!self.flat_firstperson.contains_key(&id))','((!self.flat_models.contains_key(&id)&&!self.held_block_models.contains_key(&id))||!self.flat_firstperson.contains_key(&id))')
edit(p,'}else{let (tex,quads,_)=self.flat_models.get(&id).unwrap();let t=','}else{let t=')
edit(p,'                    glBindTexture(GL_TEXTURE_2D,*tex);glEnable(GL_CULL_FACE);glCullFace(GL_BACK);glDisable(GL_BLEND);','''                    glEnable(GL_CULL_FACE);glCullFace(GL_BACK);glDisable(GL_BLEND);
                    if let Some((quads,textures))=self.held_block_models.get(&id){
                        glFrontFace(GL_CW);for q in quads {
                            let n=bob.transform_normal(pose.transform_normal(t.normal_matrix(crate::gui_item_geometry::baked_direction(q),left)));
                            let f=diffuse(n);glColor4f(rgb[0]*f,rgb[1]*f,rgb[2]*f,1.);
                            glBindTexture(GL_TEXTURE_2D,textures[q.tile]);glBegin(GL_QUADS);for i in 0..4 {
                                let pos=bob.transform_point(pose.transform_point(t.point(q.pos[i],left)));let uv=q.uv[i];
                                vertices.push_str(&format!("{id}\\t{left}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\n",pos[0],pos[1],pos[2],n[0],n[1],n[2],uv[0],uv[1],f));
                                glTexCoord2f(uv[0],uv[1]);glVertex3f(pos[0],pos[1],pos[2]);}
                            glEnd();
                        }glFrontFace(GL_CCW);continue;
                    }
                    let (tex,quads,_)=self.flat_models.get(&id).unwrap();glBindTexture(GL_TEXTURE_2D,*tex);''')
edit(p,'generated_items_only=true normal_world_light','generated_and_opaque_source_cuboids=true normal_world_light')
p=root/'main.rs'
edit(p,'let mut hand_skins: Option<[assets::Image;2]> = None;','let mut hand_skins: Option<[assets::Image;2]> = None;\n        let mut held_blocks:Option<Vec<assets::HeldBlockAsset>>=None;')
edit(p,'            stack_font = Some(startup::Font::load(&mut reference)?);','''            if is_proof && std::env::var_os("XYO_ORIGINAL_HELD_CUBOIDS_QA").is_some(){
                let ids=flat_items.as_ref().unwrap().iter().map(|a|a.id).collect();
                let (models,report)=assets::load_source_held_blocks(&mut reference,&ids)?;
                if models.len()!=112{return Err(format!("Expected 112 source held cuboids, got {}",models.len()).into());}
                if let Some(dir)=cfg.proof.as_ref(){fs::write(dir.join("native-current-held-catalog-audit.tsv"),report)?;}
                held_blocks=Some(models);
            }
            stack_font = Some(startup::Font::load(&mut reference)?);''')
edit(p,'            renderer.load_flat(items);','            renderer.load_flat(items);\n            if let Some(blocks)=held_blocks.as_ref(){renderer.load_held_blocks(blocks);}')
edit(p,'        // Actual native hotbar selection and distinct offhand, using source tick state.','''        if std::env::var_os("XYO_ORIGINAL_HELD_CUBOIDS_QA").is_some(){
            for (name,off_name,swing) in [("stone",None,0.),("dirt",None,0.),("oak_log",None,0.),("oak_planks",None,0.),("oak_slab",None,0.),("oak_stairs",None,0.),("oak_fence",None,0.),("moss_block",None,0.),("pale_moss_block",None,0.),("blackstone",None,0.),("copper_ore",None,0.),("oak_log",Some("oak_stairs"),0.34375)]{
                let id=craft::item_id(&format!("minecraft:{name}")).ok_or("Source item missing")?;
                let off=if let Some(n)=off_name{craft::item_id(&format!("minecraft:{n}")).ok_or("Source offhand missing")?}else{AIR};
                let label=if off!=AIR{format!("cuboid-{name}-offhand-stairs-whack")}else{format!("cuboid-{name}")};
                p.set_inventory_stack(27,ItemStack::new(id,1));p.offhand=ItemStack::new(off,if off==AIR{0}else{1});
                renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join(format!("native-hand-{label}-baseline.bmp")),1280,720).map_err(|e|e.to_string())?;
                let(proof,vertices)=renderer.draw_original_hand_proof(&w,&p,1280,720,&skins[0],true,id,off,swing,if swing==0.{Swing::None}else{Swing::Whack},None,Pose::default(),[0.;2])?;
                Renderer::capture(&dir.join(format!("native-hand-{label}.bmp")),1280,720).map_err(|e|e.to_string())?;
                fs::write(dir.join(format!("native-hand-{label}-vertices.tsv")),vertices).map_err(|e|e.to_string())?;rows.push(format!("{label} {proof}"));
            }
        }
        // Actual native hotbar selection and distinct offhand, using source tick state.''')
