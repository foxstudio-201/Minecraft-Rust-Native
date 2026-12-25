//! Original ItemEntityRenderer ground-space pose and diffuse lighting for baked cubes.
use crate::ore_feature::OreRandom;
use crate::{assets::ModelQuad, item_transform::Transform,gui_item_geometry::baked_direction};
pub fn bounds(mesh:&[ModelQuad],t:Transform)->([f32;3],[f32;3]){let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];for p in mesh.iter().flat_map(|q|q.pos){let p=t.point(p,false);for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}(lo,hi)}
pub fn motion(min_y:f32,age:f32,bob:f32)->(f32,f32){(-min_y+0.0625+crate::ore_feature::mth_sin((age/10.+bob)as f64)*0.1+0.1,age/20.+bob)}
pub(crate) fn rotate([x,y,z]:[f32;3],a:f32)->[f32;3]{let(s,c)=a.sin_cos();[x*c+z*s,y,-x*s+z*c]}
pub fn diffuse_vectors()->[[f32;3];2]{[[0.2f32,1.,-0.7],[-0.2f32,1.,0.7]].map(|v|{let norm=v.iter().map(|x|x*x).sum::<f32>().sqrt();v.map(|x|x/norm)})}
pub fn project(q:&ModelQuad,t:Transform,lift:f32,spin:f32)->crate::gui_item_geometry::GuiQuad{let pos=q.pos.map(|v|{let mut p=rotate(t.point(v,false),spin);p[1]+=lift;p});let normal=rotate(t.normal_matrix(baked_direction(q),false),spin);let l=diffuse_vectors();let dot=|v:[f32;3]|(0..3).map(|i|v[i]*normal[i]).sum::<f32>();let shade=((dot(l[0]).max(0.)+dot(l[1]).max(0.))*0.6+0.4).min(1.);crate::gui_item_geometry::GuiQuad{pos,uv:q.uv,normal,shade,tile:q.tile}}
// Entity.getLightProbePosition delegates to getEyePosition; source ItemType dimensions eyeHeight=.2125f.
pub fn light_probe(p:[f64;3])->crate::world::Pos{(p[0].floor()as i32,(p[1]+f32::from_bits(1046059418)as f64).floor()as i32,p[2].floor()as i32)}
/// Original ItemEntityRenderer.submitMultipleFromCount. Thickness is transformed source AABB z size,
/// not a guessed block/flat classification. Source registry seed includes item damage.
pub fn cluster_offsets(seed:u64,damage:u16,count:u8,depth:f32)->Vec<[f32;3]>{let n=crate::drops::rendered_amount(count);let mut rng=crate::farm::FarmRandom::new(seed+damage as u64);let mut next=|| (rng.next_float()*2.-1.)*0.15f32;if depth>0.0625{let mut res=vec![[0.;3]];for _ in 1..n{res.push([next(),next(),next()]);}res}else{let span=depth*1.5;let mut z=-(span*(n-1)as f32/2.);let mut res=vec![[0.,0.,z]];for _ in 1..n{z+=span;res.push([next()*0.5,next()*0.5,z]);}res}}
/// Original post-display copy-space origin and source vertex, both camera-relative.
pub fn copy_point(t:Transform,v:[f32;3],offset:[f32;3],lift:f32,spin:f32,rel:[f32;3])->[f32;3]{let v=t.point(v,false);let mut v=rotate(std::array::from_fn(|i|v[i]+offset[i]),spin);v[1]+=lift;std::array::from_fn(|i|v[i]+rel[i])}
