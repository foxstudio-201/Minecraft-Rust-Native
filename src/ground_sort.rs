//! Source 26.4.1 ordinary perspective translucent mesh sorting.
//! Source submit order is sorted by post-display pose translation distance; same-render-type
//! consecutive translucent submits are merged; MeshData then sorts all quad diagonal centers.
#[derive(Clone,Copy,Debug,PartialEq)]pub struct Quad{pub copy:usize,pub face:usize,pub xyz:[[f32;3];4]}
pub fn distance_squared(v:[f32;3])->f32{v[0]*v[0]+v[1]*v[1]+v[2]*v[2]}
pub fn diagonal_centroid(q:&Quad)->[f32;3]{std::array::from_fn(|i|(q.xyz[0][i]+q.xyz[2][i])*0.5)}
pub fn ordinary_translucent_order(quads:&[Quad],sort_on_upload:bool)->Vec<usize>{let mut order=(0..quads.len()).collect::<Vec<_>>();if sort_on_upload{order.sort_by(|&a,&b|distance_squared(diagonal_centroid(&quads[b])).total_cmp(&distance_squared(diagonal_centroid(&quads[a]))));}order}
pub fn stable_submit_order(translations:&[[f32;3]])->Vec<usize>{let mut order=(0..translations.len()).collect::<Vec<_>>();order.sort_by(|&a,&b|distance_squared(translations[b]).total_cmp(&distance_squared(translations[a])));order}
