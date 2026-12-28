from pathlib import Path
p=Path(r'D:\dev\26.4.1 Rust\qa\milestone-511dev-fluid-survival-prestage\native-run\src\render.rs');s=p.read_text(encoding='utf8');a='''    overlay_sampler:(bool,bool),
    water_colors:''';assert s.count(a)==1;s=s.replace(a,'''    overlay_sampler:(bool,bool),
    fire_sprite:crate::fluid_texture::Sprite,
    fire_texture:std::cell::Cell<Option<(u32,u64)>>,
    water_colors:''');a='''        let interpolation=if sprites.iter().any(|s|s.animation.interpolate){''';assert s.count(a)==1;s=s.replace(a,'''        let fire_sprite=crate::fluid_texture::Sprite::load(src,"fire_1",true)?;
        let interpolation=if sprites.iter().any(|s|s.animation.interpolate)||fire_sprite.animation.interpolate{''');a='''            overlay_image:assets::png(overlay_bytes)?,overlay_texture:std::cell::Cell::new(0),overlay_sampler,
            water_colors,''';assert s.count(a)==1;s=s.replace(a,'''            overlay_image:assets::png(overlay_bytes)?,overlay_texture:std::cell::Cell::new(0),overlay_sampler,
            fire_sprite,fire_texture:std::cell::Cell::new(None),
            water_colors,''');a='''    fn pixel_sizes(&self)->[[f32;2];5]''';i=s.index(a);s=s[:i]+'''    unsafe fn fire_texture_at(&self,tick:u64)->u32{unsafe{
        let s=&self.fire_sprite;let key=s.key(tick);let(mut tex,old_key)=self.fire_texture.get().unwrap_or((0,u64::MAX));if old_key==key&&tex!=0{return tex}if tex==0{glGenTextures(1,&mut tex);}glBindTexture(GL_TEXTURE_2D,tex);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,GL_NEAREST as i32);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,GL_NEAREST as i32);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,0x812F);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,0x812F);glPixelStorei(GL_UNPACK_ALIGNMENT,1);
        let state=s.state(tick);let(w,h)=(s.animation.width as i32,s.animation.height as i32);if s.animation.interpolate&&state.subframe!=0{let next=s.animation.sequence[(state.sequence+1)%s.animation.sequence.len()].0;let mix=((state.subframe as f32/state.duration as f32)*1000.)as u32;self.interpolation.as_ref().expect("Original fire sprite interpolation").draw(tex,0,w,h,&s.frames[state.frame][0],&s.frames[next][0],mix).expect("Original fire sprite interpolation");}else{let rgba=&s.frames[state.frame][0];glTexImage2D(GL_TEXTURE_2D,0,0x8058,w,h,0,GL_RGBA,GL_UNSIGNED_BYTE,rgba.as_ptr().cast());}self.fire_texture.set(Some((tex,key)));tex
    }}
'''+s[i:];a='''        let overlay=self.overlay_texture.get();if overlay!=0{unsafe{glDeleteTextures(1,&overlay);}}''';assert s.count(a)==1;s=s.replace(a,a+'\n        if let Some((fire,_))=self.fire_texture.get(){unsafe{glDeleteTextures(1,&fire);}}');a='''            self.draw_water_screen_overlay();
            glEnable(GL_DEPTH_TEST);''';assert s.count(a)==1;s=s.replace(a,'''            self.draw_water_screen_overlay();
            self.draw_fire_screen_overlay(p);
            glEnable(GL_DEPTH_TEST);''');i=s.index('    /// Diagnostic GPU-only fluid scene.');s=s[:i]+'''    unsafe fn draw_fire_screen_overlay(&self,p:&Player){unsafe{
        if p.fire_ticks<=0{return}let Some(visual)=self.fluid_visuals.as_ref()else{return};
        let tick=self.qa_fluid_frame.get().unwrap_or_else(||self.fluid_texture_tick());
        glDisable(GL_DEPTH_TEST);glDepthMask(0);glDisable(GL_ALPHA_TEST);glEnable(GL_CULL_FACE);glDisable(GL_FOG);glEnable(GL_TEXTURE_2D);glEnable(GL_BLEND);
        let ptr=wglGetProcAddress(c"glBlendFuncSeparate".as_ptr().cast()).expect("Original fire screen overlay blend");let blend:unsafe extern "system" fn(u32,u32,u32,u32)=std::mem::transmute(ptr);blend(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA,GL_ONE,GL_ONE_MINUS_SRC_ALPHA);
        glBindTexture(GL_TEXTURE_2D,visual.fire_texture_at(tick));glColor4ub(255,255,255,229);glMatrixMode(GL_PROJECTION);glPushMatrix();glLoadIdentity();glMatrixMode(GL_MODELVIEW);glPushMatrix();glLoadIdentity();
        glBegin(GL_QUADS);for(v,uv)in crate::fluid_survival::fire_overlay_vertices([0.,1.,0.,1.]){glTexCoord2f(uv[0],uv[1]);glVertex3f(v[0],v[1],v[2]);}glEnd();glPopMatrix();glMatrixMode(GL_PROJECTION);glPopMatrix();glMatrixMode(GL_MODELVIEW);glColor4f(1.,1.,1.,1.);glDisable(GL_BLEND);glDisable(GL_TEXTURE_2D);glDisable(GL_CULL_FACE);glDepthMask(1);glEnable(GL_DEPTH_TEST);
    }}
'''+s[i:];p.write_text(s,encoding='utf8')
