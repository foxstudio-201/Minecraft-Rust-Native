from pathlib import Path
def read(f):return Path(f).read_text(encoding="utf-8")
def write(f,s):Path(f).write_text(s,encoding="utf-8")
def rep(a,b,n=1):
 global s
 assert s.count(a)>=n,(a,s.count(a))
 s=s.replace(a,b,n)
f="src/lightblocks.rs";s=read(f)
rep('''    pub fn smooth_cube(
        &self,
        p: world::Pos,
        face: usize,
        pos: [f32; 3],
        shade: f32,
    ) -> Option<[f32; 3]> {''','''    pub fn smooth_sample(
        &self,
        p: world::Pos,
        face: usize,
        pos: [f32; 3],
        shade: f32,
    ) -> Option<(u32,f32,f32)> {''')
rep('''        let color = crate::ao::sample_table(&self.table, info.light);
        Some(color.map(|v| v * info.brightness as f32 / 255.))
    }
    pub fn flat(&self, p: world::Pos, neighbor: world::Pos, shade: f32) -> [f32; 3] {''','''        Some((info.light,info.brightness as f32,255.))
    }
    pub fn smooth_cube(&self,p:world::Pos,face:usize,pos:[f32;3],shade:f32)->Option<[f32;3]>{
        self.smooth_sample(p,face,pos,shade).map(|(packed,num,den)|self.sample_color(packed,num,den))
    }
    pub fn sample_color(&self,packed:u32,num:f32,den:f32)->[f32;3]{
        crate::ao::sample_table(&self.table,packed).map(|v|v*num/den)
    }
    pub fn flat_sample(&self,p:world::Pos,neighbor:world::Pos,shade:f32)->(u32,f32,f32){''')
rep('''        let rgb = crate::ao::sample_table(&self.table, crate::lightdata::pack(b as u32, s as u32));
        rgb.map(|c| c * shade)
    }''','''        (crate::lightdata::pack(b as u32,s as u32),shade,1.)
    }
    pub fn flat(&self,p:world::Pos,neighbor:world::Pos,shade:f32)->[f32;3]{
        let (packed,num,den)=self.flat_sample(p,neighbor,shade);
        self.sample_color(packed,num,den)
    }''')
write(f,s)
f="src/render.rs";s=read(f)
rep('    light: [f32; 3],\n}','    light: [f32; 3],\n    source_packed:u32,\n    source_factor:[f32;2],\n}')
# replace existing per-vertex color calculation preserving source AO/flat choice
rep('''                            let uv = q.uv[i];
                            out.push(Vertex {''','''                            let uv = q.uv[i];
                            let sample=lights.map(|l|{
                                let n=q.cull_face.map(|f|NORMALS[f]).unwrap_or([0,0,0]);
                                if b==STONE && q.cull_face.is_some() && q.pos.iter().all(|v|v.iter().all(|&x|x==0.||x==1.)){
                                    if let Some(sample)=l.smooth_sample((x,y,z),q.cull_face.unwrap(),v,q.shade){return sample}
                                }
                                l.flat_sample((x,y,z),(x+n[0],y+n[1],z+n[2]),q.shade)
                            });
                            out.push(Vertex {''')
a=s.index('                                light: lights\n                                    .map(|l| {')
b=s.index('                                    .unwrap_or([q.shade; 3]),',a)+len('                                    .unwrap_or([q.shade; 3]),')
s=s[:a]+'''                                light: sample.and_then(|(p,n,d)|lights.map(|l|l.sample_color(p,n,d))).unwrap_or([q.shade;3]),
                                source_packed:sample.map(|p|p.0).unwrap_or(u32::MAX),
                                source_factor:sample.map(|p|[p.1,p.2]).unwrap_or([1.,1.]),'''+s[b:]
rep('''                        let v = FACES[f][i];
                        out.push(Vertex {''','''                        let v=FACES[f][i];
                        let sample=lights.map(|l|{
                            if b==STONE{if let Some(sample)=l.smooth_sample((x,y,z),f,v,shade){return sample}}
                            l.flat_sample((x,y,z),(x+n[0],y+n[1],z+n[2]),shade)
                        });
                        out.push(Vertex {''')
a=s.index('                            light: lights\n                                .map(|l| {')
b=s.index('                                .unwrap_or([shade; 3]),',a)+len('                                .unwrap_or([shade; 3]),')
s=s[:a]+'''                            light:sample.and_then(|(p,n,d)|lights.map(|l|l.sample_color(p,n,d))).unwrap_or([shade;3]),
                            source_packed:sample.map(|p|p.0).unwrap_or(u32::MAX),
                            source_factor:sample.map(|p|[p.1,p.2]).unwrap_or([1.,1.]),'''+s[b:]
rep('''    pub fn set_proof_table(&mut self, table: [[u8; 3]; 256]) {
        if let Some(l) = self.proof_lighting.as_mut() {
            l.table = table;
        }
        self.mesh.clear();
    }''','''    pub fn set_proof_table(&mut self,table:[[u8;3];256]){
        let Some(l)=self.proof_lighting.as_mut() else{return};
        if l.table==table{return}
        l.table=table;
        // Original light sample is evaluated per vertex; reuse geometry and cache
        // the exact 8-bit interpolated block/sky coordinate pair for the new table.
        let mut cache=vec![None::<[f32;3]>;65536];
        for vertex in self.mesh.values_mut().flatten(){
            let p=vertex.source_packed;
            if p==u32::MAX{continue}
            let i=(crate::lightdata::smooth_sky(p)*256+crate::lightdata::smooth_block(p)) as usize;
            let rgb=*cache[i].get_or_insert_with(||crate::ao::sample_table(&table,p));
            vertex.light=rgb.map(|v|v*vertex.source_factor[0]/vertex.source_factor[1]);
        }
    }''')
write(f,s)
