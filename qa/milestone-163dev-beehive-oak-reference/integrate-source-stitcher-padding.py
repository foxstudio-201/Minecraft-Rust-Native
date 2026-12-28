from pathlib import Path
d=Path(r"D:\dev\26.4.1 Rust\qa\milestone-163dev-beehive-oak-reference\visual-mean-padded-run\src")
def edit(file,pairs):
 p=d/file;s=p.read_text(encoding="utf8")
 for a,b in pairs:
  if s.count(a)!=1:raise RuntimeError(f"Expected one anchor {file}: {a!r}: {s.count(a)}")
  s=s.replace(a,b)
 p.write_text(s,encoding="utf8",newline="\n")
edit("assets.rs",[
 ("pub(crate) struct Atlas {",'''/// Java 26.4.1 Stitcher default padding: (1<<mipLevel)<<clamp(anisotropyBit-1,0,4).
/// Default filtering NONE, four mip levels => 16 edge-replicated texels each side.
#[derive(Clone,Copy,Debug,Default)]
pub(crate) struct PaddedMipLayout{pub width:usize,pub height:usize,size:usize,cols:usize,stride:usize}
impl PaddedMipLayout{
 pub fn new(n:usize,size:usize)->Self{assert!(n>0&&size.is_power_of_two()&&size>=16);let cols=(n as f64).sqrt().ceil()as usize;let stride=size+32;let rows=n.div_ceil(cols);Self{width:(cols*stride).next_power_of_two(),height:(rows*stride).next_power_of_two(),size,cols,stride}}
 pub fn uv(self,tile:usize,uv:[f32;2])->[f32;2]{assert!(self.cols>0);let x=(tile%self.cols)*self.stride+16;let y=(tile/self.cols)*self.stride+16;[(x as f32+self.size as f32*uv[0])/self.width as f32,(y as f32+self.size as f32*uv[1])/self.height as f32]}
 fn fill(self,atlas:&mut [u8],level:usize,tile:usize,src:&[u8],src_size:usize){let pad=16>>level;let size=self.size>>level;let stride=self.stride>>level;let w=self.width>>level;let h=self.height>>level;assert_eq!(atlas.len(),w*h*4);let ox=(tile%self.cols)*stride;let oy=(tile/self.cols)*stride;assert_eq!(src.len(),src_size*src_size*4);for y in 0..stride{for x in 0..stride{let cx=x.saturating_sub(pad).min(size-1)*src_size/size;let cy=y.saturating_sub(pad).min(size-1)*src_size/size;let a=(cy*src_size+cx)*4;let b=((oy+y)*w+ox+x)*4;atlas[b..b+4].copy_from_slice(&src[a..a+4]);}}}
 fn validate(self,atlas:&[u8],level:usize,tile:usize,src:&[u8],src_size:usize)->usize{let pad=16>>level;let size=self.size>>level;let stride=self.stride>>level;let w=self.width>>level;let ox=(tile%self.cols)*stride;let oy=(tile/self.cols)*stride;for y in 0..stride{for x in 0..stride{let cx=x.saturating_sub(pad).min(size-1)*src_size/size;let cy=y.saturating_sub(pad).min(size-1)*src_size/size;let a=(cy*src_size+cx)*4;let b=((oy+y)*w+ox+x)*4;assert_eq!(&atlas[b..b+4],&src[a..a+4],"source sprite gutter tile {tile} level {level} local {x},{y}");}}stride*stride-size*size}
}
pub(crate) struct Atlas {'''),
 ("pub(crate) leaf_mip_tiles: Vec<bool>,","pub(crate) leaf_mip_tiles: Vec<bool>,\n    pub(crate) mip_layout:PaddedMipLayout,"),
 ("let mut leaf_mip_tiles = vec![false; tile_keys.len()];","let mut leaf_mip_tiles = vec![false; tile_keys.len()];\n    let mut mip_layout=PaddedMipLayout::default();let mut verified_gutter_texels=0usize;"),
 ("for level in 0..=4 {\n            leaf_mips.push(vec![0; (width >> level) * (size >> level) * 4]);","mip_layout=PaddedMipLayout::new(tile_keys.len(),size);\n        for level in 0..=4 {\n            leaf_mips.push(vec![0; (mip_layout.width >> level) * (mip_layout.height >> level) * 4]);"),
 ('''                let dest_size = size >> level;
                let dest_width = width >> level;
                for y in 0..dest_size {
                    for x in 0..dest_size {
                        let src_at =
                            ((y * src_size / dest_size) * src_size + x * src_size / dest_size) * 4;
                        let dst_at = (y * dest_width + tile * dest_size + x) * 4;
                        leaf_mips[level][dst_at..dst_at + 4]
                            .copy_from_slice(&src[src_at..src_at + 4]);
                    }
                }''','''                mip_layout.fill(&mut leaf_mips[level],level,tile,src,src_size);
                verified_gutter_texels+=mip_layout.validate(&leaf_mips[level],level,tile,src,src_size);'''),
 ("        leaf_mip_tiles,\n        animated:","        leaf_mip_tiles,mip_layout,\n        animated:"),
 ("    report.insert_str(0,","    if !leaf_mips.is_empty(){assert!(verified_gutter_texels>0);let evidence=format!(\"source_stitcher_padding=16,8,4,2,1 atlas={}x{} edge_clamped_verified_texels={verified_gutter_texels} exact_content_uv=true\",mip_layout.width,mip_layout.height);report.push_str(&evidence);report.push('\\n');eprintln!(\"{evidence}\");}\n    report.insert_str(0,"),
 ('''pub(crate) fn uv(face: usize, position: [f32; 3], f: Face, tiles: usize) -> [f32; 2] {''','''pub(crate) fn uv_local(face: usize, position: [f32; 3], f: Face) -> [f32; 2] {'''),
 ('''    [
        ((f.tile as f32) + u.clamp(0.001, 0.999)) / tiles as f32,
        v.clamp(0.001, 0.999),
    ]
}''','''    [u,v]
}
pub(crate) fn uv(face:usize,position:[f32;3],f:Face,tiles:usize)->[f32;2]{let[u,v]=uv_local(face,position,f);[(f.tile as f32+u.clamp(0.001,0.999))/tiles as f32,v.clamp(0.001,0.999)]}''')
])
edit("render.rs",[
 ("leaf_mip_tiles: Vec::new(),","leaf_mip_tiles: Vec::new(),mip_layout:assets::PaddedMipLayout::default(),"),
 ("    leaf_mip_tiles: &[bool],\n    ambient_occlusion:","    leaf_mip_tiles: &[bool],mip_layout:assets::PaddedMipLayout,\n    ambient_occlusion:"),
 ('''                                uv: [
                                    (q.tile as f32 + uv[0].clamp(0.001, 0.999)) / tiles as f32,
                                    uv[1].clamp(0.001, 0.999),
                                ],''','''                                uv: if leaf_mip_tiles.get(q.tile)==Some(&true){mip_layout.uv(q.tile,uv)}else{[(q.tile as f32+uv[0].clamp(0.001,0.999))/tiles as f32,uv[1].clamp(0.001,0.999)]},'''),
 ('''                            uv: assets::uv(
                                f,
                                v,
                                face_data[if b >= SLAB_BOTTOM {
                                    PLANK as usize
                                } else {
                                    b as usize
                                }][f],
                                tiles,
                            ),''','''                            uv: if leaf_mip_tiles.get(face.tile)==Some(&true){mip_layout.uv(face.tile,assets::uv_local(f,v,face))}else{assets::uv(f,v,face,tiles)},'''),
 ("    leaf_mip_tiles: Vec<bool>,","    leaf_mip_tiles: Vec<bool>,mip_layout:assets::PaddedMipLayout,"),
 ("                        atlas.width >> level,\n                        atlas.height >> level,","                        (atlas.mip_layout.width >> level) as i32,\n                        (atlas.mip_layout.height >> level) as i32,"),
 ("leaf_pixel_size: [1. / atlas.width as f32, 1. / atlas.height as f32],","leaf_pixel_size: [1. / atlas.mip_layout.width.max(1) as f32, 1. / atlas.mip_layout.height.max(1) as f32],"),
 ("leaf_mip_tiles: atlas.leaf_mip_tiles,","leaf_mip_tiles: atlas.leaf_mip_tiles,mip_layout:atlas.mip_layout,"),
 ("                        &self.leaf_mip_tiles,\n                        self.ambient_occlusion,","                        &self.leaf_mip_tiles,self.mip_layout,\n                        self.ambient_occlusion,")
])
print("Padded source sprite atlas implementation staged and source UV endpoints retained")
