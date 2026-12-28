from pathlib import Path
p=Path(r'D:\dev\26.4.1 Rust\qa\milestone-511dev-fluid-survival-prestage\native-run\src\fluid_survival.rs');s=p.read_text(encoding='utf8');start=s.index('fn contact_steps(');end=s.index('/// Source StepBasedCollector',start);s=s[:start]+'''// Original BlockGetter directional candidate scan. Candidate ordering is
// separate from actual swept fluid-volume collision and global visited state.
fn directional(a:[i32;3],b:[i32;3],d:[f64;3])->Vec<Pos>{
 let order=if d[0].abs()<d[2].abs(){[1,2,0]}else{[1,0,2]};let range=|axis:usize|{let lo=a[axis].min(b[axis]);let hi=a[axis].max(b[axis]);let mut v=(lo..=hi).collect::<Vec<_>>();if d[axis]<0.{v.reverse()}v};let mut out=Vec::new();for v0 in range(order[0]){for v1 in range(order[1]){for v2 in range(order[2]){let mut p=[0;3];p[order[0]]=v0;p[order[1]]=v1;p[order[2]]=v2;out.push((p[0],p[1],p[2]));}}}out
}
fn floor3(p:[f64;3])->[i32;3]{p.map(|v|v.floor()as i32)}
fn ray_clip_unit(start:[f64;3],end:[f64;3],cell:[i32;3])->Option<[f64;3]>{let d=std::array::from_fn::<_,3,_>(|i|end[i]-start[i]);let mut best=1.;let mut hit=false;for axis in 0..3{if d[axis].abs()<=1e-7{continue}let face=cell[axis]as f64+if d[axis]>0.{0.}else{1.};let t=(face-start[axis])/d[axis];if !(t>0.&&t<best){continue}if(0..3).filter(|&i|i!=axis).all(|i|{let v=start[i]+d[i]*t;v>cell[i]as f64-1e-7&&v<cell[i]as f64+1.+1e-7}){best=t;hit=true}}if hit{Some(std::array::from_fn(|i|start[i]+d[i]*best))}else{None}}
fn source_motion_candidates(startbox:Bounds,d:[f64;3])->Vec<(usize,Pos)>{
 use std::collections::BTreeSet;let endbox=Bounds{min:std::array::from_fn(|i|startbox.min[i]+d[i]),max:std::array::from_fn(|i|startbox.max[i]+d[i])};let mut out=Vec::new();let mut local=BTreeSet::new();let eps=1e-5f32 as f64;let tiny=(1e-5f32*1e-5f32)as f64;
 let len2=d[0]*d[0]+d[1]*d[1]+d[2]*d[2];if len2<tiny{let lo=floor3(endbox.min);let hi=floor3(endbox.max);for z in lo[2]..=hi[2]{for y in lo[1]..=hi[1]{for x in lo[0]..=hi[0]{out.push((0,(x,y,z)));}}}return out;}
 let mut append=|step:usize,cells:Vec<Pos>|{for p in cells{if local.insert(p){out.push((step,p));}}};append(0,directional(floor3(startbox.min),floor3(startbox.max),d));
 let sign=d.map(|v|if v>=0.{1.}else{-1.});let [sx,sy,sz]=sign;let [x,y,z]=d.map(f64::abs);let corner=if x<=y&&x<=z{[-sx,-sz,sy]}else if y<=z{[sz,-sy,-sx]}else{[-sy,sx,-sz]};
 let size=std::array::from_fn::<_,3,_>(|i|endbox.max[i]-endbox.min[i]);let leading=std::array::from_fn::<_,3,_>(|i|(endbox.min[i]+endbox.max[i])*0.5+size[i]*0.5*corner[i]);let start=std::array::from_fn::<_,3,_>(|i|leading[i]-d[i]);let mut cell=floor3(start);
 let signi=d.map(|v|if v>0.{1}else if v<0.{-1}else{0});let step=std::array::from_fn::<_,3,_>(|i|if signi[i]==0{f64::MAX}else{signi[i]as f64/d[i]});let mut t=std::array::from_fn::<_,3,_>(|i|if signi[i]==0{f64::MAX}else{let frac=start[i]-start[i].floor();step[i]*if signi[i]>0{1.-frac}else{frac}});let mut n=0usize;let mut guard=0usize;
 while t.iter().any(|x|*x<=1.){let axis=if t[0]<t[1]{if t[0]<t[2]{0}else{2}}else if t[1]<t[2]{1}else{2};cell[axis]+=signi[axis];t[axis]+=step[axis];guard+=1;if guard>128{break}if let Some(hit)=ray_clip_unit(start,leading,cell){n+=1;let clipped=std::array::from_fn::<_,3,_>(|i|hit[i].clamp(cell[i]as f64+eps,cell[i]as f64+1.-eps));let opp=floor3(std::array::from_fn(|i|clipped[i]-size[i]*corner[i]));append(n,directional(cell,opp,d));}}
 append(n+1,directional(floor3(endbox.min),floor3(endbox.max),d));out
}
fn contact_steps(w:&World,from:[f64;3],to:[f64;3],pose:PlayerPose,z_first:bool)->Vec<Step>{
 use std::collections::{BTreeMap,BTreeSet};let mut a=Bounds::player_pose(from[0],from[1],from[2],pose);let eps=1e-5f32 as f64;for i in 0..3{a.min[i]+=eps;a.max[i]-=eps;}
 let delta=std::array::from_fn::<_,3,_>(|i|to[i]-from[i]);let order=if z_first{[1,2,0]}else{[1,0,2]};let mut visited=BTreeSet::<Pos>::new();let mut result=Vec::new();let stationary=delta==[0.;3];let mut budget=16usize;
 for axis in order{if !stationary&&delta[axis]==0.{continue}let mut d=[0.;3];d[axis]=delta[axis];let mut groups=BTreeMap::<usize,Step>::new();let candidates=source_motion_candidates(a,d);let used=candidates.iter().map(|(step,_)|*step).max().unwrap_or_default()+1;
  for (step,pos)in candidates{if step>=budget||visited.contains(&pos){continue}let Some(sample)=crate::fluid_render_geometry::entity_fluid_sample(w,pos)else{continue};let at=[pos.0 as f64,pos.1 as f64,pos.2 as f64];let extent=Bounds{min:at,max:[at[0]+1.,at[1]+sample.body_height as f64,at[2]+1.]};if swept_overlap(a,extent,d).is_none(){continue}visited.insert(pos);let g=groups.entry(step).or_default();match sample.kind{FluidKind::Water=>g.water=true,FluidKind::Lava=>g.lava+=1}}
  result.extend(groups.into_values());for j in 0..3{a.min[j]+=d[j];a.max[j]+=d[j];}budget=budget.saturating_sub(used);if stationary{break}
 }
 if budget==0{let mut group=Step::default();for(_,pos)in source_motion_candidates(Bounds::player_pose(to[0],to[1],to[2],pose),[0.;3]){if visited.contains(&pos){continue}let Some(s)=crate::fluid_render_geometry::entity_fluid_sample(w,pos)else{continue};let at=[pos.0 as f64,pos.1 as f64,pos.2 as f64];if swept_overlap(a,Bounds{min:at,max:[at[0]+1.,at[1]+s.body_height as f64,at[2]+1.]},[0.;3]).is_none(){continue}visited.insert(pos);match s.kind{FluidKind::Water=>group.water=true,FluidKind::Lava=>group.lava+=1}}result.push(group)}result
}
'''+s[end:];p.write_text(s,encoding='utf8')
