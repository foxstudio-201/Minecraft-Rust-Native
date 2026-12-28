from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-510dev-fluid-entity-interaction-prestage\native-run\src')
p=q/'fluid_render_geometry.rs';s=p.read_text(encoding='utf8');needle='pub fn world_faces(w:&World,p:Pos,k:FluidKind)';i=s.index(needle);insert='''/// Original FluidState body/camera heights and FlowingFluid current, from the same
/// installed source registry used for terrain materials. Gameplay normal-world
/// queries only read loaded cells; flat source diagnostics are finite pure fixtures.
#[derive(Clone,Copy,Debug)]
pub(crate) struct EntityFluidSample {pub kind:FluidKind,pub body_height:f32,pub camera_height:f32,pub current:[f64;3]}
pub(crate) fn entity_fluid_sample(w:&World,p:Pos)->Option<EntityFluidSample>{
    let profiles=installed();let state=|q:Pos|profiles.native(w,q,w.client_render_get(q.0,q.1,q.2));
    let center=state(p);let kind=center.fluid?;let above=state((p.0,p.1+1,p.2));
    let body_height=if above.fluid==Some(kind){1.}else{center.height};
    let camera_height=crate::fluid_fog::fluid_height(fog_cell(center,false),fog_cell(above,false));
    let mut cells=[profiles.raw(0);27];let mut i=0;for dy in -1..=1{for dz in -1..=1{for dx in -1..=1{cells[i]=state((p.0+dx,p.1+dy,p.2+dz));i+=1;}}}
    Some(EntityFluidSample{kind,body_height,camera_height,current:flow(cells,kind)})
}
''';s=s[:i]+insert+s[i:];p.write_text(s,encoding='utf8')
p=q/'travel.rs';s=p.read_text(encoding='utf8');start=s.index('fn motion_cell(');end=s.index('pub fn immersion(',start);s=s[:start]+s[end:];s=s.replace('/// EntityFluidInteraction\'s 26.4.1 source body/eye contact and current impulse for pure water/lava and oak slabs.','/// EntityFluidInteraction original source body/eye contact and current, including supported waterlogged hosts.');start=s.index('                let b = w.get(x, y, z);',s.index('pub fn immersion_bounds'));end=s.index('                let surface = y as f64 + raw;',start);s=s[:start]+'''                let Some(sample) = crate::fluid_render_geometry::entity_fluid_sample(w,(x,y,z)) else {continue};
                let k=sample.kind;
                let i = if k == FluidKind::Water { 0 } else { 1 };
                let raw=sample.body_height as f64;
'''+s[end:];s=s.replace('if surface < pos[1] + 0.001 {','if surface < b.min[1] + 0.001 {',1).replace('h[i] = h[i].max(surface - pos[1]);','h[i] = h[i].max(surface - b.min[1]);',1);start=s.index('                    let camera_height = if l == 0',s.index('pub fn immersion_bounds'));end=s.index('                    if eye_y <=',start);s=s[:start]+'                    let camera_height=sample.camera_height as f64;\n'+s[end:];s=s.replace('let current = flow(w, x, y, z);','let current = sample.current;',1);p.write_text(s,encoding='utf8')
