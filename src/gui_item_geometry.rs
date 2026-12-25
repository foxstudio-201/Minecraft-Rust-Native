//! CPU reference for original GUI item slot pose and Lighting.ITEMS_3D.
use crate::{assets::ModelQuad,item_transform::Transform};
pub fn light_vectors()->[[f32;3];2]{
 fn norm(v:[f32;3])->[f32;3]{let d=v.iter().map(|x|x*x).sum::<f32>().sqrt();v.map(|x|x/d)}
 fn rx([x,y,z]:[f32;3],a:f32)->[f32;3]{let(s,c)=a.sin_cos();[x,y*c-z*s,y*s+z*c]}
 fn ry([x,y,z]:[f32;3],a:f32)->[f32;3]{let(s,c)=a.sin_cos();[x*c+z*s,y,-x*s+z*c]}
 [[0.2,1.,-0.7],[-0.2,1.,0.7]].map(|v|{let v=ry(rx(ry(rx(norm(v),2.3561945),-0.3926991),3.2375858),1.0821041);[v[0],-v[1],v[2]]})
}
pub fn baked_direction(q:&ModelQuad)->[f32;3]{let a=std::array::from_fn::<_,3,_>(|i|q.pos[1][i]-q.pos[0][i]);let b=std::array::from_fn::<_,3,_>(|i|q.pos[2][i]-q.pos[0][i]);let n=[b[1]*a[2]-b[2]*a[1],b[2]*a[0]-b[0]*a[2],b[0]*a[1]-b[1]*a[0]];let dirs=[[0.,-1.,0.],[0.,1.,0.],[0.,0.,-1.],[0.,0.,1.],[-1.,0.,0.],[1.,0.,0.]];let mut best=0.;let mut d=[0.,0.,-1.];for v in dirs{let dot=(0..3).map(|i|v[i]*n[i]).sum::<f32>();if dot>best{best=dot;d=v;}}d}
#[derive(Clone,Copy,Debug)]pub struct GuiQuad{pub pos:[[f32;3];4],pub uv:[[f32;2];4],pub normal:[f32;3],pub shade:f32,pub tile:usize}
pub fn project(q:&ModelQuad,t:Transform)->GuiQuad{let pos=q.pos.map(|v|{let p=t.point(v,false);[8.+16.*p[0],8.-16.*p[1],16.*p[2]]});let mut n=t.normal_matrix(baked_direction(q),false);n[1]=-n[1];let l=light_vectors();let dot=|v:[f32;3]|(0..3).map(|i|v[i]*n[i]).sum::<f32>();let shade=((dot(l[0]).max(0.)+dot(l[1]).max(0.))*0.6+0.4).min(1.);GuiQuad{pos,uv:q.uv,normal:n,shade,tile:q.tile}}
