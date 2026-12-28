from pathlib import Path
import sys
p=Path(sys.argv[1])/'src';f=p/'lightblocks.rs';s=f.read_text(encoding='utf8');key='    pub fn source_nonemissive(&self, p: world::Pos) -> bool {';assert s.count(key)==1;s=s.replace(key,'''    /// Vanilla Particle.getLightCoords reads LightCoordsUtil, no face/AO brightness.
    pub fn particle_light(&self,p:world::Pos,loaded:bool)->u32{
        if !loaded{return crate::lightdata::pack(0,15)}
        if let Some(i)=self.v.at(p.0,p.1,p.2){if let Some(cells)=&self.ao_cells{return cells[i].packed}return crate::lightdata::pack(self.block[i].max(self.emission[i])as u32,self.sky[i]as u32)}
        let(b,s)=self.levels(p);crate::lightdata::pack(b as u32,s as u32)
    }
'''+key);f.write_text(s,encoding='utf8');f=p/'render.rs';s=f.read_text(encoding='utf8');a='unsafe fn draw_spore_particles(&self,p:&Player)';assert s.count(a)==1;s=s.replace(a,'unsafe fn draw_spore_particles(&self,w:&World,p:&Player)');a='let (block,sky)=lights.levels(cell);\n            let color=lights.sample_color(crate::lightdata::pack(block as u32,sky as u32),255.,255.);\n            glColor4f(crate::spore_particle::SOURCE_COLOR[0]*color[0],crate::spore_particle::SOURCE_COLOR[1]*color[1],crate::spore_particle::SOURCE_COLOR[2]*color[2],1.);';b='''let packed=lights.particle_light(cell,w.chunks.contains_key(&World::key(cell.0,cell.2)));
            let color=lights.sample_color(packed,255.,255.);
            // SingleQuadParticle.extractRotatedQuad packs ARGB.colorFromFloat, flooring channels.
            let tint=crate::spore_particle::SOURCE_COLOR.map(|v|(v*255.).floor()/255.);
            glColor4f(tint[0]*color[0],tint[1]*color[1],tint[2]*color[2],1.);''';assert s.count(a)==1;s=s.replace(a,b);a='self.draw_spore_particles(p);';assert s.count(a)==1;s=s.replace(a,'self.draw_spore_particles(w,p);');f.write_text(s,encoding='utf8')
