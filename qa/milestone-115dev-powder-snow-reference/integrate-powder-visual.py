from pathlib import Path
p=Path("src/assets.rs");s=p.read_text();s=s.replace("    pub(crate) heart_icons: [Image; 3],","    pub(crate) heart_icons: [Image; 3],\n    pub(crate) frozen_hearts:[Image;2],\n    pub(crate) powder_outline:Image,",1)
a='        heart_icons:['
assert a in s
s=s.replace(a,'''        frozen_hearts:[png(r.read("assets/minecraft/textures/gui/sprites/hud/heart/frozen_full.png")?)?,png(r.read("assets/minecraft/textures/gui/sprites/hud/heart/frozen_half.png")?)?],
        powder_outline:png(r.read("assets/minecraft/textures/misc/powder_snow_outline.png")?)?,
        heart_icons:[''',1)
p.write_text(s)
p=Path("src/render.rs");s=p.read_text();s=s.replace("    heart_icons: [u32; 3],","    heart_icons: [u32; 3],\n    frozen_hearts:[u32;2],\n    powder_outline:u32,",1)
s=s.replace("                heart_icons: h.heart_icons.each_ref().map(|i| upload(i)),","                heart_icons: h.heart_icons.each_ref().map(|i| upload(i)),\n                frozen_hearts:h.frozen_hearts.each_ref().map(|i|upload(i)),\n                powder_outline:upload(&h.powder_outline),",1)
s=s.replace("            sprite(h.hotbar, left, y, 182., 22.);","            if p.snow.frozen>0{sprite_alpha(h.powder_outline,0.,0.,gw as f32,gh as f32,p.snow.percent());}\n            sprite(h.hotbar, left, y, 182., 22.);",1)
s=s.replace("h.heart_icons[if halves == 1 { 2 } else { 1 }],","if p.snow.frozen>=crate::powder::FULL_FREEZE{h.frozen_hearts[usize::from(halves==1)]}else{h.heart_icons[if halves==1{2}else{1}]},",1)
s=s.replace("                    h.heart_icons[2],","                    h.heart_icons[2],\n                    h.frozen_hearts[0],h.frozen_hearts[1],h.powder_outline,",1)
s=s.replace('''unsafe fn sprite(tex: u32, x: f32, y: f32, w: f32, h: f32) {
    unsafe {
        glBindTexture(GL_TEXTURE_2D, tex);
        glColor4f(1., 1., 1., 1.);''','''unsafe fn sprite(tex:u32,x:f32,y:f32,w:f32,h:f32){unsafe{sprite_alpha(tex,x,y,w,h,1.)}}
unsafe fn sprite_alpha(tex: u32, x: f32, y: f32, w: f32, h: f32,alpha:f32) {
    unsafe {
        glBindTexture(GL_TEXTURE_2D, tex);
        glColor4f(1., 1., 1., alpha);''',1)
p.write_text(s)
p=Path("src/worldgen.rs");s=p.read_text()
# All ten canyon source material volumes now become playable, no substitution.
a='''                (-24, 11),
                (-23, 7),'''
b='''                (-24, 11),
                (-24, 12),
                (-23, 7),'''
assert a in s;s=s.replace(a,b,1)
start=s.index("        let mut unsupported = 0;")
end=s.index("    pub fn verify_iceberg",start)
s=s[:start]+'''        let powder_cells=if self.canyon_enabled{
            let chunk=self.raw_chunk((-24,12))?;
            let count=chunk.iter().filter(|&&b|b==crate::world::POWDER_SNOW).count();
            if count!=31{return Err(format!("Powder snow source material count {count}"))}
            count
        }else{0};
        Ok(format!("{report}source_cave_material_cells={n}\\nsource_cave_material_mismatches=0\\nsource_cave_powder_snow_cells={powder_cells}\\n"))
    }
'''+s[end:]
p.write_text(s)
p=Path("src/world.rs");s=p.read_text().replace('let has_extended = !self.furnaces.is_empty()','let has_extended=self.edits.values().any(|&id|id==POWDER_SNOW)||!self.furnaces.is_empty()',1);p.write_text(s)
