from pathlib import Path
p=Path('src/flat.rs');s=p.read_text()
a='    pub ground_scale: [f32; 3],';assert s.count(a)==1;s=s.replace(a,a+'\n    pub ground_translation:[f32;3],')
a='            ground_scale,\n        });';assert s.count(a)==1;s=s.replace(a,'''            ground_scale,
            ground_translation:std::array::from_fn(|i|g["translation"][i].as_f64().unwrap_or(0.)as f32/16.),
        });''');p.write_text(s)
p=Path('src/render.rs');s=p.read_text()
def rep(a,b):
 global s
 assert s.count(a)==1,(a[:120],s.count(a));s=s.replace(a,b)
rep('    flat_models: BTreeMap<u8, (u32, Vec<crate::flat::Quad>, [f32; 3])>,','    flat_models: BTreeMap<u8, (u32, Vec<crate::flat::Quad>, [f32; 3])>,\n    flat_ground:BTreeMap<u8,[f32;3]>,')
rep('                flat_models: BTreeMap::new(),','                flat_models:BTreeMap::new(),\n                flat_ground:BTreeMap::new(),')
rep('                    .insert(a.id, (upload(&a.image), a.quads.clone(), a.ground_scale));','                    .insert(a.id, (upload(&a.image), a.quads.clone(), a.ground_scale));\n                self.flat_ground.insert(a.id,a.ground_translation);')
a='''            glDisable(GL_ALPHA_TEST);
            glDisable(GL_TEXTURE_2D);
            glDisable(GL_FOG);
            if let (Some(oit), Some(frame), Some(fog))'''
b='''            // Source ThrownItemRenderer: camera-facing ground display transform.
            if let Some((tex,quads,scale))=self.flat_models.get(&SNOWBALL){
                if let Some(translation)=self.flat_ground.get(&SNOWBALL){
                    let eye=p.eye();
                    for ball in &w.snowballs{
                        let d2=(0..3).map(|i|(ball.pos[i]-eye[i]as f64).powi(2)).sum();
                        if !ball.visible(d2){continue}
                        let color=self.proof_lighting.as_ref().map(|l|{let(b,s)=l.levels(ball.light_probe());l.sample_color(crate::lightdata::pack(b as u32,s as u32),1.,1.)}).unwrap_or([1.;3]);
                        glPushMatrix();
                        glTranslatef(ball.pos[0]as f32,ball.pos[1]as f32,ball.pos[2]as f32);
                        glRotatef(-p.yaw,0.,1.,0.);glRotatef(p.pitch,1.,0.,0.);
                        glTranslatef(translation[0],translation[1],translation[2]);
                        glScalef(scale[0],scale[1],scale[2]);glTranslatef(-0.5,-0.5,-0.5);
                        glBindTexture(GL_TEXTURE_2D,*tex);glEnable(GL_TEXTURE_2D);glEnable(GL_ALPHA_TEST);glAlphaFunc(GL_GEQUAL,0.1);
                        glColor3f(color[0],color[1],color[2]);
                        for q in quads{glBegin(GL_QUADS);for v in q.v{glTexCoord2f(v[3],v[4]);glVertex3f(v[0],v[1],v[2]);}glEnd();}
                        glAlphaFunc(GL_GREATER,0.5);glBindTexture(GL_TEXTURE_2D,self.tex);glPopMatrix();
                    }
                }
            }
            glDisable(GL_ALPHA_TEST);
            glDisable(GL_TEXTURE_2D);
            glDisable(GL_FOG);
            if let (Some(oit), Some(frame), Some(fog))'''
rep(a,b);p.write_text(s)
