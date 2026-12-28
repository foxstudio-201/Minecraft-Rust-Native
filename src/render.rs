use crate::assets::{self, Atlas, Face, Image, ModelQuad};
use crate::world::*;
use std::collections::BTreeMap;
use std::{collections::HashMap, ffi::CStr, fs, io, path::Path};
use windows_sys::Win32::Graphics::OpenGL::*;

#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    pos: [f32; 3],
    uv: [f32; 2],
    light: [f32; 3],
    source_packed: u32,
    source_factor: [f32; 2],
    tint: [f32; 3],
}
const NORMALS: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];
const FACES: [[[f32; 3]; 4]; 6] = [
    [[1., 0., 0.], [1., 0., 1.], [1., 1., 1.], [1., 1., 0.]],
    [[0., 0., 1.], [0., 0., 0.], [0., 1., 0.], [0., 1., 1.]],
    [[0., 1., 0.], [1., 1., 0.], [1., 1., 1.], [0., 1., 1.]],
    [[0., 0., 1.], [1., 0., 1.], [1., 0., 0.], [0., 0., 0.]],
    [[1., 0., 1.], [0., 0., 1.], [0., 1., 1.], [1., 1., 1.]],
    [[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]],
];
const COLORS: [[u8; 3]; 10] = [
    [108, 170, 72],
    [113, 77, 45],
    [119, 123, 125],
    [121, 88, 51],
    [67, 125, 53],
    [217, 198, 141],
    [166, 120, 68],
    [47, 50, 55],
    [84, 146, 56],
    [155, 116, 68],
];
fn tile(b: NativeId, face: usize) -> usize {
    match b {
        GRASS => {
            if face == 2 {
                0
            } else if face == 3 {
                1
            } else {
                8
            }
        }
        DIRT => 1,
        STONE => 2,
        LOG => {
            if face == 2 || face == 3 {
                9
            } else {
                3
            }
        }
        b if crate::oak_leaves::is_leaf(b) => 4,
        SAND => 5,
        PLANK => 6,
        _ => 7,
    }
}
fn hash(x: usize, y: usize, t: usize) -> i32 {
    let n = (x as u32)
        .wrapping_mul(374761393)
        .wrapping_add((y as u32).wrapping_mul(668265263))
        .wrapping_add((t as u32).wrapping_mul(1274126177));
    ((n ^ (n >> 13)).wrapping_mul(1274126177) >> 24) as i32
}
fn prototype_pixels() -> Vec<u8> {
    let mut data = vec![0; 160 * 16 * 3];
    for t in 0..10 {
        for y in 0..16 {
            for x in 0..16 {
                let color = if t == 8 && y < 11 {
                    COLORS[1]
                } else {
                    COLORS[t]
                };
                let mut d = (hash(x, y, t) % 25) - 12;
                if t == 3 {
                    d += (x % 3) as i32 * 10 - 9;
                }
                if t == 6 {
                    d += if y % 5 == 0 { -24 } else { 4 };
                }
                if t == 9 {
                    let r = (x as i32 - 7).abs().max((y as i32 - 7).abs());
                    d += if r % 3 == 0 { -25 } else { 12 };
                }
                let i = (y * 160 + t * 16 + x) * 3;
                for k in 0..3 {
                    data[i + k] = (color[k] as i32 + d).clamp(0, 255) as u8;
                }
            }
        }
    }
    data
}
pub(crate) fn prototype_atlas() -> Atlas {
    let input = prototype_pixels();
    let mut image = Vec::with_capacity(160 * 16 * 4);
    for y in (0..16).rev() {
        for x in 0..160 {
            let i = (y * 160 + x) * 3;
            image.extend_from_slice(&[input[i], input[i + 1], input[i + 2], 255]);
        }
    }
    let mut faces = [[Face::default(); 6]; 9];
    for b in 1..=8 {
        for f in 0..6 {
            faces[b][f].tile = tile(b as NativeId, f);
        }
    }
    Atlas {
        leaf_colors: crate::leaf_visual::Colors::default(),
        grass_colors: None,
        leaf_mips: Vec::new(),
        leaf_mip_tiles: Vec::new(),
        mip_layout: assets::PaddedMipLayout::default(),
        animated: Vec::new(),
        image,
        width: 160,
        height: 16,
        faces,
        summary: "prototype_textures=true\n".into(),
        hud: None,

        models: BTreeMap::new(),
        weights: BTreeMap::new(),
    }
}
pub fn block_render_seed((x, y, z): Pos) -> i64 {
    let n = (x.wrapping_mul(3129871) as i64) ^ (z as i64).wrapping_mul(116129781) ^ y as i64;
    n.wrapping_mul(n)
        .wrapping_mul(42317861)
        .wrapping_add(n.wrapping_mul(11))
        >> 16
}
pub fn weighted_variant(p: Pos, weights: &[u32]) -> usize { weighted_variant_state(p,weights).0 }
fn weighted_variant_state(p:Pos,weights:&[u32])->(usize,u64){
    let bound = weights.iter().sum::<u32>();
    assert!(bound > 0 && bound <= i32::MAX as u32);
    let mut state = (block_render_seed(p) as u64 ^ 0x5deece66d) & ((1u64 << 48) - 1);
    let mut next = || {
        state = state.wrapping_mul(0x5deece66d).wrapping_add(0xb) & ((1u64 << 48) - 1);
        (state >> 17) as u32
    };
    let mut target = if bound.is_power_of_two() {
        ((bound as u64 * next() as u64) >> 31) as u32
    } else {
        loop {
            let bits = next();
            let value = bits % bound;
            if (bits.wrapping_sub(value).wrapping_add(bound - 1) as i32) >= 0 {
                break value;
            }
        }
    };
    for (i, w) in weights.iter().enumerate() {
        if target < *w {
            return (i,state);
        }
        target -= *w;
    }
    unreachable!()
}
pub fn verify_weighted_variant(path: &std::path::Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut count, mut errors, mut variants) = (0, 0, [0; 4]);
    for l in text.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p.len() != 5 {
            return Err("Bad source variant oracle".into());
        }
        let n = |i: usize| p[i].parse::<i32>().map_err(|e| e.to_string());
        let pos = (n(0)?, n(1)?, n(2)?);
        let v = weighted_variant(pos, &[1, 1, 1, 1]);
        errors += (block_render_seed(pos) != p[3].parse::<i64>().map_err(|e| e.to_string())?
            || v != n(4)? as usize) as usize;
        variants[v] += 1;
        count += 1;
    }
    if count != 2048 || errors != 0 {
        return Err(format!("Weighted source mismatch {errors}/{count}"));
    }
    Ok(format!(
        "source_variant_rows={count}\nmismatches={errors}\nvariant_counts={variants:?}\n"
    ))
}
#[derive(Clone,Copy,Debug)]struct SectionDrawRange{y:i32,solid:(usize,usize),sampled:(usize,usize),ice:(usize,usize)}
fn mesh(
    w: &World,
    k: Key,
    face_data: &[[Face; 6]; 9],
    tiles: usize,
    models: &BTreeMap<String, Vec<ModelQuad>>,
    weights: &BTreeMap<String, Vec<u32>>,
    lights: Option<&crate::lightblocks::ProofLighting>,
    translucent_tiles: &[bool],
    leaf_colors: &crate::leaf_visual::Colors,
    grass_colors: &Option<crate::grass_visual::Colors>,
    leaf_mip_tiles: &[bool],
    mip_layout: assets::PaddedMipLayout,
    ambient_occlusion: bool,
) -> (Vec<Vertex>, Vec<Vertex>, Vec<Vertex>,Vec<SectionDrawRange>, Vec<Pos>) {
    let mut out = Vec::new();
    let mut ice_mesh = Vec::new();let mut ice_quad_cells=Vec::new();
    let mut leaf_cache = HashMap::new();
    let mut grass_cache=HashMap::new();
    let mut leaf_mesh = Vec::new();
    let mut ranges=Vec::new();
    for sy in w.mesh_min_y().div_euclid(16)..=(w.max_y()-1).div_euclid(16){
        let (a,b,c)=(out.len(),leaf_mesh.len(),ice_mesh.len());
        for lz in 0..CHUNK {
          for y in (sy*16).max(w.mesh_min_y())..((sy+1)*16).min(w.max_y()){
            for lx in 0..CHUNK {
                let x = k.0 * CHUNK + lx;
                let z = k.1 * CHUNK + lz;
                let b = w.client_render_get(x, y, z);
                if b == AIR || fluid_state(b).is_some() {
                    continue;
                }
                if let Some(model) = w.client_model_key((x, y, z), b).and_then(|key| {
                    if let Some(w) = weights.get(&key) {
                        models.get(&format!(
                            "{key}/weighted/{}",
                            weighted_variant((x, y, z), w)
                        ))
                    } else {
                        models.get(&key)
                    }
                }) {
                    let shift = source_model_offset(b, (x, y, z)).map(|v| v as f32);
                    let whole_cube = assets::validated_cube(model).is_ok();
                    for q in model {
                        if let Some(f) = q.cull_face {
                            let n = NORMALS[f];
                            let neighbor = w.client_render_get(x + n[0], y + n[1], z + n[2]);
                            let range = q
                                .pos
                                .iter()
                                .map(|p| p[1])
                                .fold((1.0f32, 0.0f32), |(a, b), v| (a.min(v), b.max(v)));
                            if ((b == crate::ice_block::BLOCK||crate::cracking_ice::is(b))
                                && crate::ice_block::client_skip_face(
                                    w,
                                    (x + n[0], y + n[1], z + n[2]),
                                    f,
                                )
                                .unwrap_or_else(|e| panic!("{e}")))
                                || b == POWDER_SNOW && neighbor == POWDER_SNOW
                                || occludes(neighbor, f ^ 1, range)
                            {
                                continue;
                            }
                        }
                        if !leaf_mip_tiles.get(q.tile).copied().unwrap_or(false)&&(b==crate::ice_block::BLOCK||crate::cracking_ice::is(b))&&translucent_tiles[q.tile]{ice_quad_cells.push((x,y,z));}
                        for i in [0, 1, 2, 0, 2, 3] {
                            let v = q.pos[i];
                            let uv = q.uv[i];
                            let sample = lights.map(|l| {
                                let n = q.cull_face.map(|f| NORMALS[f]).unwrap_or([0, 0, 0]);
                                if ambient_occlusion
                                    && whole_cube
                                    && q.ambient_occlusion
                                    && l.source_nonemissive((x, y, z))
                                    && q.cull_face.is_some()
                                    && q.pos.iter().all(|v| v.iter().all(|&x| x == 0. || x == 1.))
                                {
                                    if let Some(sample) =
                                        l.smooth_sample((x, y, z), q.cull_face.unwrap(), v, q.shade)
                                    {
                                        return sample;
                                    }
                                }
                                l.flat_sample((x, y, z), (x + n[0], y + n[1], z + n[2]), q.shade)
                            });
                            let output = if leaf_mip_tiles.get(q.tile) == Some(&true) {
                                &mut leaf_mesh
                            } else if (b == crate::ice_block::BLOCK||crate::cracking_ice::is(b)) && translucent_tiles[q.tile] {
                                &mut ice_mesh
                            } else {
                                &mut out
                            };
                            let tint = if crate::sugar_cane::is(b)&&q.tint_index==Some(0){grass_colors.as_ref().expect("Original source grass tint required").world(w,(x,y,z),&mut grass_cache)}else if (crate::oak_leaves::is_leaf(b)
                                || crate::decorators::vine(b).is_some())
                                && q.tint_index == Some(0)
                            {
                                leaf_colors.world(w, (x, y, z), b, &mut leaf_cache)
                            } else {
                                [1.; 3]
                            };
                            output.push(Vertex {
                                tint,
                                pos: [
                                    x as f32 + v[0] + shift[0],
                                    y as f32 + v[1] + shift[1],
                                    z as f32 + v[2] + shift[2],
                                ],
                                uv: if leaf_mip_tiles.get(q.tile) == Some(&true) {
                                    mip_layout.uv(q.tile, uv)
                                } else {
                                    [
                                        (q.tile as f32 + uv[0].clamp(0.001, 0.999)) / tiles as f32,
                                        uv[1].clamp(0.001, 0.999),
                                    ]
                                },
                                light: sample
                                    .and_then(|(p, n, d)| lights.map(|l| l.sample_color(p, n, d)))
                                    .map(|rgb| std::array::from_fn(|k| rgb[k] * tint[k]))
                                    .unwrap_or(tint.map(|v| v * q.shade)),
                                source_packed: sample.map(|p| p.0).unwrap_or(u32::MAX),
                                source_factor: sample.map(|p| [p.1, p.2]).unwrap_or([1., 1.]),
                            });
                        }
                    }
                    continue;
                }
                assert!(
                    !crate::oak_leaves::is_leaf(b),
                    "No source model for leaf state {b}"
                );
                for f in 0..6 {
                    let n = NORMALS[f];
                    let neighbor = w.client_render_get(x + n[0], y + n[1], z + n[2]);
                    if occludes(neighbor, f ^ 1, (0., 1.)) {
                        continue;
                    }
                    let shade = crate::lightdata::flat_factor(f);
                    for i in [0, 1, 2, 0, 2, 3] {
                        let v = FACES[f][i];
                        let sample = lights.map(|l| {
                            if ambient_occlusion
                                && b <= BEDROCK
                                && face_data[b as usize][f].ambient_occlusion
                                && l.source_nonemissive((x, y, z))
                            {
                                if let Some(sample) = l.smooth_sample((x, y, z), f, v, shade) {
                                    return sample;
                                }
                            }
                            l.flat_sample((x, y, z), (x + n[0], y + n[1], z + n[2]), shade)
                        });
                        let face = face_data[if b >= SLAB_BOTTOM {
                            PLANK as usize
                        } else {
                            b as usize
                        }][f];
                        let output = if leaf_mip_tiles.get(face.tile) == Some(&true) {
                            &mut leaf_mesh
                        } else {
                            &mut out
                        };
                        output.push(Vertex {
                            tint: [1.; 3],
                            pos: [x as f32 + v[0], y as f32 + v[1], z as f32 + v[2]],
                            uv: if leaf_mip_tiles.get(face.tile) == Some(&true) {
                                mip_layout.uv(face.tile, assets::uv_local(f, v, face))
                            } else {
                                assets::uv(f, v, face, tiles)
                            },
                            light: sample
                                .and_then(|(p, n, d)| lights.map(|l| l.sample_color(p, n, d)))
                                .unwrap_or([shade; 3]),
                            source_packed: sample.map(|p| p.0).unwrap_or(u32::MAX),
                            source_factor: sample.map(|p| [p.1, p.2]).unwrap_or([1., 1.]),
                        });
                    }
                }
            }
        }
        }
        ranges.push(SectionDrawRange{y:sy,solid:(a,out.len()),sampled:(b,leaf_mesh.len()),ice:(c,ice_mesh.len())});
    }
    assert_eq!(ice_quad_cells.len()*6,ice_mesh.len());(out, ice_mesh, leaf_mesh,ranges,ice_quad_cells)
}
struct HudTextures {
    hotbar: u32,
    offhand_left: u32,
    selection: u32,
    crosshair: u32,
    creative: u32,
    survival: u32,
    table_gui: u32,
    furnace_gui: u32,
    furnace_lit: u32,
    furnace_burn: u32,
    equip_empty: [u32; 5],
    recipe_button: u32,
    scroller: u32,
    highlight: u32,
    plant_icons: [u32; 2],
    bucket_icons: [u32; 3],
    heart_icons: [u32; 3],
    frozen_hearts: [u32; 2],
    powder_outline: u32,
    food_icons: [u32; 3],
    edible_icons: [u32; 3],
    stick_icon: u32,
    wooden_pickaxe_icon: u32,
    stone_pickaxe_icon: u32,
    air_icons: [u32; 3],
}
pub struct FluidVisuals {
    sprites: Vec<crate::fluid_texture::Sprite>,
    layers: [crate::fluid_texture::Layer;2],
    overlay_image:Image,
    overlay_texture:std::cell::Cell<u32>,
    overlay_sampler:(bool,bool),
    fire_sprite:crate::fluid_texture::Sprite,
    item_fire0_sprite:crate::fluid_texture::Sprite,
    item_fire0_texture:std::cell::Cell<Option<(u32,u64)>>,
    item_flame_program:crate::fog_gl::CoreProgram,
    fire_texture:std::cell::Cell<Option<(u32,u64)>>,
    water_colors: crate::fluid_visual::WaterColors,
    tint_cache: std::cell::RefCell<Option<(std::rc::Weak<Vec<FluidFace>>,Option<u64>,std::rc::Rc<Vec<[u8;3]>>) >>,
    texture_cache: std::cell::RefCell<Option<([u32;5],[u64;5])>>,
    interpolation:Option<crate::fluid_sprite_gl::Mixer>,
    qa_original_interpolation:Option<crate::fluid_sprite_gl::Mixer>,
}
impl FluidVisuals {
    pub fn load(src: &mut assets::Reference) -> Result<Self, String> {
        let water_colors = crate::fluid_visual::WaterColors::load(src)?;
        let sprites=crate::fluid_texture::NAMES.iter().map(|name|crate::fluid_texture::Sprite::load(src,name,*name!="water_overlay")).collect::<Result<Vec<_>,_>>()?;
        let layers=crate::fluid_texture::layers(std::array::from_fn(|i|sprites[i].layer));
        let fire_sprite=crate::fluid_texture::Sprite::load(src,"fire_1",true)?;
        let item_fire0_sprite=crate::fluid_texture::Sprite::load(src,"fire_0",true)?;
        // Original entity cutout: NO_OVERLAY and source lightmap/diffuse per vertex.
        // Source entity spherical/cylindrical fog, not terrain OIT.
        let item_flame_program=unsafe{crate::fog_gl::CoreProgram::link(r#"#version 120
varying vec2 uv;varying vec4 tint;varying float sphere;varying float cylinder;
void main(){vec3 p=gl_Vertex.xyz;gl_Position=gl_ModelViewProjectionMatrix*gl_Vertex;sphere=length(p);cylinder=max(length(p.xz),abs(p.y));uv=gl_MultiTexCoord0.st;tint=gl_Color;}
"#,r#"#version 120
uniform sampler2D colorTex;uniform vec4 fogColor;uniform vec4 fogRanges;varying vec2 uv;varying vec4 tint;varying float sphere;varying float cylinder;
float ramp(float x,float a,float b){if(x<=a)return 0.;if(x>=b)return 1.;return (x-a)/(b-a);}
void main(){vec4 c=texture2D(colorTex,uv);if(c.a<.1)discard;c*=tint;float f=max(ramp(sphere,fogRanges.x,fogRanges.y),ramp(cylinder,fogRanges.z,fogRanges.w));gl_FragColor=vec4(mix(c.rgb,fogColor.rgb,f*fogColor.a),c.a);}
"#)?};
        let interpolation=if sprites.iter().any(|s|s.animation.interpolate)||fire_sprite.animation.interpolate||item_fire0_sprite.animation.interpolate{Some(unsafe{crate::fluid_sprite_gl::Mixer::native()?})}else{None};
        let qa_original_interpolation=if std::env::var_os("XYO_WATER_PACK_ONLY_QA").is_some()&&interpolation.is_some(){Some(unsafe{crate::fluid_sprite_gl::Mixer::original(src)?})}else{None};
        let (overlay_bytes,overlay_meta)=src.selected_texture_pair("assets/minecraft/textures/misc/underwater.png")?;let overlay_meta=overlay_meta.map(|v|serde_json::from_slice::<serde_json::Value>(&v)).transpose().map_err(|e|e.to_string())?;let overlay_sampler=(overlay_meta.as_ref().and_then(|v|v["texture"]["blur"].as_bool()).unwrap_or(false),overlay_meta.as_ref().and_then(|v|v["texture"]["clamp"].as_bool()).unwrap_or(false));
        Ok(Self {
            sprites,
            layers,
            overlay_image:assets::png(overlay_bytes)?,overlay_texture:std::cell::Cell::new(0),overlay_sampler,
            fire_sprite,fire_texture:std::cell::Cell::new(None),item_fire0_sprite,item_fire0_texture:std::cell::Cell::new(None),item_flame_program,
            water_colors,
            tint_cache: std::cell::RefCell::new(None),
            texture_cache: std::cell::RefCell::new(None),
            interpolation,qa_original_interpolation,
        })
    }
    fn face_tints(&self, faces:&std::rc::Rc<Vec<FluidFace>>, world:Option<&World>)->std::rc::Rc<Vec<[u8;3]>> {
        let instance=world.map(|w|w.instance_id);
        if let Some((key, old_instance, colors))=&*self.tint_cache.borrow(){
            if *old_instance==instance && key.ptr_eq(&std::rc::Rc::downgrade(faces)){return colors.clone()}
        }
        let mut biome_cache=HashMap::new();
        let mut resolved=HashMap::new();
        let colors=std::rc::Rc::new(faces.iter().map(|f|{
            if f.0!=crate::fluid::FluidKind::Water{return [255;3]}
            *resolved.entry(f.1).or_insert_with(||world.map(|w|self.water_colors.world(w,f.1,&mut biome_cache)).unwrap_or_else(||self.water_colors.uniform("minecraft:plains")))
        }).collect::<Vec<_>>());
        *self.tint_cache.borrow_mut()=Some((std::rc::Rc::downgrade(faces),instance,colors.clone()));
        colors
    }
    unsafe fn textures_at(&self,tick:u64)->([u32;5],[usize;5]){
        let mut cache=self.texture_cache.borrow_mut();let(mut textures,mut keys)=cache.unwrap_or(([0;5],[u64::MAX;5]));
        for(i,s)in self.sprites.iter().enumerate(){let key=s.key(tick);if keys[i]!=key{unsafe{
            if textures[i]==0{glGenTextures(1,&mut textures[i]);}glBindTexture(GL_TEXTURE_2D,textures[i]);
            glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,GL_LINEAR_MIPMAP_LINEAR as i32);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,GL_LINEAR as i32);
            glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,0x812F);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,0x812F);glTexParameteri(GL_TEXTURE_2D,0x813D,s.levels as i32);
            glPixelStorei(GL_UNPACK_ALIGNMENT,1);
            let state=s.state(tick);for l in 0..=s.levels{let(w,h)=((s.animation.width>>l)as i32,(s.animation.height>>l)as i32);
                if s.animation.interpolate&&state.subframe!=0{let next=s.animation.sequence[(state.sequence+1)%s.animation.sequence.len()].0;let mix=((state.subframe as f32/state.duration as f32)*1000.)as u32;
                    self.interpolation.as_ref().expect("Source fluid animation GPU").draw(textures[i],l as i32,w,h,&s.frames[state.frame][l],&s.frames[next][l],mix).expect("Source fluid sprite interpolation");
                }else{let rgba=&s.frames[state.frame][l];glTexImage2D(GL_TEXTURE_2D,l as i32,0x8058,w,h,0,GL_RGBA,GL_UNSIGNED_BYTE,rgba.as_ptr().cast());}}
            keys[i]=key;
        }}}
        *cache=Some((textures,keys));(textures,std::array::from_fn(|i|self.sprites[i].state(tick).frame))
    }
    unsafe fn overlay_texture(&self)->u32{unsafe{let old=self.overlay_texture.get();if old!=0{return old}let tex=upload(&self.overlay_image);let wrap=if self.overlay_sampler.1{0x812F}else{GL_REPEAT as i32};let filter=if self.overlay_sampler.0{GL_LINEAR}else{GL_NEAREST};glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,wrap);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,wrap);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,filter as i32);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,filter as i32);self.overlay_texture.set(tex);tex}}
    unsafe fn fire_texture_at(&self,tick:u64)->u32{unsafe{self.item_fire_texture_at(1,tick)}}
    unsafe fn item_fire_texture_at(&self,layer:usize,tick:u64)->u32{unsafe{
        let(s,cache)=if layer==0{(&self.item_fire0_sprite,&self.item_fire0_texture)}else{(&self.fire_sprite,&self.fire_texture)};let key=s.key(tick);let(mut tex,old_key)=cache.get().unwrap_or((0,u64::MAX));if old_key==key&&tex!=0{return tex}if tex==0{glGenTextures(1,&mut tex);}glBindTexture(GL_TEXTURE_2D,tex);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,GL_NEAREST as i32);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,GL_NEAREST as i32);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,0x812F);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,0x812F);glPixelStorei(GL_UNPACK_ALIGNMENT,1);
        let state=s.state(tick);let(w,h)=(s.animation.width as i32,s.animation.height as i32);if s.animation.interpolate&&state.subframe!=0{let next=s.animation.sequence[(state.sequence+1)%s.animation.sequence.len()].0;let mix=((state.subframe as f32/state.duration as f32)*1000.)as u32;self.interpolation.as_ref().expect("Original fire sprite interpolation").draw(tex,0,w,h,&s.frames[state.frame][0],&s.frames[next][0],mix).expect("Original fire sprite interpolation");}else{let rgba=&s.frames[state.frame][0];glTexImage2D(GL_TEXTURE_2D,0,0x8058,w,h,0,GL_RGBA,GL_UNSIGNED_BYTE,rgba.as_ptr().cast());}cache.set(Some((tex,key)));tex
    }}
    fn pixel_sizes(&self)->[[f32;2];5]{std::array::from_fn(|i|[1./self.sprites[i].animation.width as f32,1./self.sprites[i].animation.height as f32])}

}
impl Drop for FluidVisuals {
    fn drop(&mut self) {
        let overlay=self.overlay_texture.get();if overlay!=0{unsafe{glDeleteTextures(1,&overlay);}}
        if let Some((fire,_))=self.fire_texture.get(){unsafe{glDeleteTextures(1,&fire);}}if let Some((fire,_))=self.item_fire0_texture.get(){unsafe{glDeleteTextures(1,&fire);}}
        if let Some((textures, _)) = self.texture_cache.get_mut().take() {
            unsafe {
                glDeleteTextures(5, textures.as_ptr());
            }
        }
    }
}
type FluidFace = (
    crate::fluid::FluidKind,
    Pos,
    crate::fluid::SurfaceFace,
    usize,
    [[f32; 2]; 4],
);
#[derive(Clone,Copy)]enum ClassicQuad<'a>{Fluid(&'a PreparedFluid,usize),Ice(&'a [Vertex])}
struct PreparedFluid {
    textures: [u32; 5],
    frames: [usize; 5],
    colors: Vec<[f32; 3]>,
    layers:[crate::fluid_texture::Layer;2],
    pixel_sizes:[[f32;2];5],
    faces: std::rc::Rc<Vec<FluidFace>>,
    order: Vec<usize>,
}
impl PreparedFluid {
    unsafe fn draw(&self, filter: Option<bool>, classic: bool, mut sample:impl FnMut(Option<[f32;2]>)) {
        use crate::fluid_texture::{Layer,layer_for};
        unsafe {
            glEnable(GL_TEXTURE_2D);
            glEnable(GL_DEPTH_TEST);
            glEnable(GL_CULL_FACE);
            glCullFace(GL_BACK);
            glFrontFace(GL_CCW);
            glDisable(GL_ALPHA_TEST);
            if classic {
                glEnable(GL_FOG);
            } else {
                glDisable(GL_FOG);
            }
            let mut last_tex=None;
            for &index in &self.order {
                let (kind,(x,y,z),f,tex,uv)=&self.faces[index];
                let layer=layer_for(self.layers,*kind);let translucent=layer==Layer::Translucent;
                if filter.is_some_and(|want|want!=translucent){continue}
                let color=self.colors[index];
                if classic{
                    if translucent{glEnable(GL_BLEND);let ptr=wglGetProcAddress(c"glBlendFuncSeparate".as_ptr().cast()).expect("Original fluid alpha blend");let blend:unsafe extern "system" fn(u32,u32,u32,u32)=std::mem::transmute(ptr);blend(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA,GL_ONE,GL_ONE_MINUS_SRC_ALPHA);glDepthMask(0);}else{glDisable(GL_BLEND);glDepthMask(1);}
                    if let Some(cutoff)=layer.cutoff(){glEnable(GL_ALPHA_TEST);glAlphaFunc(GL_GEQUAL,cutoff);}else{glDisable(GL_ALPHA_TEST);}
                }
                glColor4f(color[0], color[1], color[2], 1.);
                if last_tex!=Some(*tex){sample(Some(self.pixel_sizes[*tex]));last_tex=Some(*tex);}
                glBindTexture(GL_TEXTURE_2D, self.textures[*tex]);
                glBegin(GL_QUADS);
                for i in 0..4 {
                    glTexCoord2f(uv[i][0], uv[i][1]);
                    let v = f.vertices[i];
                    glVertex3f(*x as f32 + v[0], *y as f32 + v[1], *z as f32 + v[2]);
                }
                glEnd();
            }
            sample(None);
            if classic {glDisable(GL_BLEND);glDepthMask(1);glDisable(GL_ALPHA_TEST);}
            glDisable(GL_CULL_FACE);
            glDisable(GL_TEXTURE_2D);
            glDisable(GL_FOG);
        }
    }
}
pub(crate) struct GroundGpuItem {pub(crate) quads:Vec<ModelQuad>,pub(crate) texture_ids:Vec<u32>,pub(crate) tints:Vec<[u8;3]>,pub(crate) alpha:Vec<(bool,bool)>,transform:crate::item_transform::Transform,pub(crate) held:[crate::item_transform::Transform;2],pub(crate) gui:crate::item_transform::Transform,bounds:([f32;3],[f32;3]),seed:u64}
struct SplashVisuals {sprites:Vec<u32>,rng:std::cell::RefCell<crate::weather::LegacyWeatherRng>,particles:std::cell::RefCell<Vec<(crate::splash_particle::SplashParticle,usize)>>,pending:std::cell::RefCell<Vec<(crate::splash_particle::SplashParticle,usize)>>}
struct BubbleVisuals { sprites:Vec<u32>, rng:std::cell::RefCell<crate::weather::LegacyWeatherRng>, particles:std::cell::RefCell<Vec<(crate::wet_effects::BubbleParticle,usize)>>, pending:std::cell::RefCell<Vec<(crate::wet_effects::BubbleParticle,usize)>> }
struct AmbientVisuals{sprites:[Vec<u32>;8],provider:std::cell::RefCell<crate::weather::LegacyWeatherRng>,seed:std::cell::RefCell<crate::weather::LegacyWeatherRng>,particles:std::cell::RefCell<Vec<(crate::fluid_ambient::Particle,usize)>>,world:std::cell::Cell<Option<u64>>,events:std::cell::RefCell<Vec<crate::fluid_ambient::Event>>,hidden:std::cell::Cell<bool>}
struct SporeVisuals {
    runtime: std::cell::RefCell<crate::spore_particle::Runtime>,
    sprites: [Vec<u32>; 2],
}
pub struct Renderer {
    pub fov: f64,
    source_gamma: f32,
    ambient_occlusion: bool,
    fluid_visuals: Option<FluidVisuals>,
    fluid_cells_cache:
        std::cell::RefCell<Option<((u64, u64, u64, Key, i32, i32), std::rc::Rc<Vec<FluidFace>>)>>,

    fluid_mesh_rebuilds: std::cell::Cell<usize>,
    fluid_texture_clock:std::cell::Cell<crate::fluid_texture::TextureClock>,
    fluid_texture_epoch:std::time::Instant,
    qa_fluid_frame: Option<u64>,
    qa_actual_fluid_frame:std::cell::Cell<Option<u64>>,
    tex: u32,
    animated_atlas: Vec<assets::AnimationTile>,
    atlas_tick: std::cell::Cell<Option<u64>>,
    qa_atlas_tick: std::cell::Cell<Option<u64>>,
    hud: Option<HudTextures>,
    hud_air:std::cell::Cell<crate::wet_effects::HudAir>,
    hud_tick:std::cell::Cell<u32>,
    hud_paused:std::cell::Cell<bool>,
    pending_hud_pop:std::cell::Cell<Option<crate::wet_effects::PopCue>>,
    stack_font: Option<crate::startup::Font>,
    spore_visuals: Option<SporeVisuals>,
    bubble_visuals: Option<BubbleVisuals>,
    splash_visuals:Option<SplashVisuals>,
    ambient_visuals:Option<AmbientVisuals>,
    qa_motion_particles_hidden:std::cell::Cell<bool>,qa_item_flame_hidden:std::cell::Cell<bool>,
    spore_partial: std::cell::Cell<f32>,
    death_partial: std::cell::Cell<f32>,
    death_projection: std::cell::Cell<Option<crate::death_camera::ProjectionProof>>,
    leaf_colors: crate::leaf_visual::Colors,
    grass_colors: Option<crate::grass_visual::Colors>,
    leaf_tex: u32,
    leaf_pixel_size: [f32; 2],
    leaf_mip_tiles: Vec<bool>,
    mip_layout: assets::PaddedMipLayout,
    leaf_mesh: HashMap<Key, Vec<Vertex>>,
    models: BTreeMap<String, Vec<ModelQuad>>,
    weights: BTreeMap<String, Vec<u32>>,
    showcase: Vec<(String, Pos)>,
    drop_fixture: Option<crate::drops::DropBody>,
    cracks: Option<[u32; 10]>,
    crack_stage: Option<(Pos, u8)>,
    ground_models:BTreeMap<NativeId,GroundGpuItem>,
    portrait:Option<(crate::portrait_gl::Portrait,bool)>, gui_item_atlas:std::cell::RefCell<Option<crate::portrait_gl::ItemAtlas>>,
    portrait_motion:crate::portrait_motion::PortraitMotion,
    portrait_prior_shift:bool,
    ground_shadow:Option<(u32,crate::fog_gl::CoreProgram,crate::shadow_support::ShadowProfiles)>,
    ground_shadows_enabled:bool,
    ground_animated:Vec<(u32,std::sync::Arc<crate::fluid::Animation>)>,
    ground_tick:std::cell::Cell<Option<u64>>,
    flat_models: BTreeMap<NativeId, (u32, Vec<crate::flat::Quad>, [f32; 3])>,
    flat_ground: BTreeMap<NativeId, [f32; 3]>,
    proof_lighting: Option<crate::lightblocks::ProofLighting>,
    proof_sky: Option<crate::environment::SkyAttributes>,
    celestial_textures: Option<[u32; 9]>,
    weather_assets: Option<crate::weather::WeatherAssets>,
    clouds: Option<crate::cloud::CloudRuntime>,
    fog_gl: Option<crate::fog_gl::FogGl>,
    atmospheric: Option<crate::atmosphere::AtmosphericFrame>,
    medium:crate::fluid_fog::Medium,
    camera_aspect:f64,
    water_overlay:Option<crate::fluid_fog::WaterScreenOverlay>,
    improved_fog: bool,
    improved_transparency: bool,
    oit_gl: Option<crate::oit_gl::OitGl>,
    oit_last: std::cell::Cell<bool>,
    oit_error: std::cell::RefCell<Option<String>>,
    cloud_status: u8,
    cloud_range: i32,
    cloud_gl: Option<crate::cloud_gl::CloudGl>,
    cloud_qa_hidden: bool,
    weather_textures: Option<[u32; 2]>,
    weather_frame: Option<crate::weather::WeatherFrame>,
    weather_cache: Option<crate::weather::WeatherColumnCache>,
    proof_moon: usize,
    proof_rain: f32,
    proof_stars: Vec<[f32; 3]>,
    mesh: HashMap<Key, Vec<Vertex>>,
    ice_mesh: HashMap<Key, Vec<Vertex>>,
    ice_quad_cells:HashMap<Key,Vec<Pos>>,
    translucent_tiles: Vec<bool>,
    last: Option<Key>,
    last_world:Option<u64>,
    section_ranges:HashMap<Key,Vec<SectionDrawRange>>,
    classic_sort_cache:std::cell::RefCell<crate::fluid_visual::ClassicSortCache>,
    faces: [[Face; 6]; 9],
    tiles: usize,
}
impl Renderer {
    pub unsafe fn new(atlas: Atlas) -> Self {
        unsafe {
            let mut tex = 0;
            glGenTextures(1, &mut tex);
            glBindTexture(GL_TEXTURE_2D, tex);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST as i32);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST as i32);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP as i32);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP as i32);
            glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
            glTexImage2D(
                GL_TEXTURE_2D,
                0,
                GL_RGBA as i32,
                atlas.width,
                atlas.height,
                0,
                GL_RGBA,
                GL_UNSIGNED_BYTE,
                atlas.image.as_ptr().cast(),
            );
            let mut leaf_tex = 0;
            if !atlas.leaf_mips.is_empty() {
                glGenTextures(1, &mut leaf_tex);
                glBindTexture(GL_TEXTURE_2D, leaf_tex);
                glTexParameteri(
                    GL_TEXTURE_2D,
                    GL_TEXTURE_MIN_FILTER,
                    GL_LINEAR_MIPMAP_LINEAR as i32,
                );
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR as i32);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, 0x812F);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, 0x812F);
                glTexParameteri(GL_TEXTURE_2D, 0x813D, 4); // GL_TEXTURE_MAX_LEVEL
                for (level, data) in atlas.leaf_mips.iter().enumerate() {
                    glTexImage2D(
                        GL_TEXTURE_2D,
                        level as i32,
                        GL_RGBA as i32,
                        (atlas.mip_layout.width >> level) as i32,
                        (atlas.mip_layout.height >> level) as i32,
                        0,
                        GL_RGBA,
                        GL_UNSIGNED_BYTE,
                        data.as_ptr().cast(),
                    );
                    if std::env::var_os("XYO_LEAF_MIP_REFERENCE").is_some()
                        || std::env::var_os("XYO_DECORATOR_MIP_REFERENCE").is_some()
                    {
                        let mut roundtrip = vec![0u8; data.len()];
                        glGetTexImage(
                            GL_TEXTURE_2D,
                            level as i32,
                            GL_RGBA,
                            GL_UNSIGNED_BYTE,
                            roundtrip.as_mut_ptr().cast(),
                        );
                        assert_eq!(
                            glGetError(),
                            GL_NO_ERROR,
                            "Source leaf mip GPU upload/readback level {level}"
                        );
                        assert_eq!(
                            &roundtrip, data,
                            "Exact uploaded source leaf mip RGBA level {level}"
                        );
                        eprintln!(
                            "source_leaf_gpu_roundtrip_level={level} bytes={}",
                            data.len()
                        );
                    }
                }
                glBindTexture(GL_TEXTURE_2D, tex);
            }
            glEnable(GL_DEPTH_TEST);
            glDepthFunc(GL_LEQUAL);
            glClearColor(0.51, 0.73, 0.94, 1.0);
            let fog = [0.51, 0.73, 0.94, 1.0];
            glFogfv(GL_FOG_COLOR, fog.as_ptr());
            glFogi(GL_FOG_MODE, GL_LINEAR as i32);
            glFogf(GL_FOG_START, 27.0);
            glFogf(GL_FOG_END, 48.0);
            let hud = atlas.hud.as_ref().map(|h| HudTextures {
                hotbar: upload(&h.hotbar),
                offhand_left: upload(&h.offhand_left),
                selection: upload(&h.selection),
                crosshair: upload(&h.crosshair),
                creative: upload(&h.creative),
                survival: upload(&h.survival),
                table_gui: upload(&h.table_gui),
                furnace_gui: upload(&h.furnace_gui),
                furnace_lit: upload(&h.furnace_lit),
                furnace_burn: upload(&h.furnace_burn),
                equip_empty: h.equip_empty.each_ref().map(|i| upload(i)),
                recipe_button: upload(&h.recipe_button),
                scroller: upload(&h.scroller),
                highlight: upload(&h.highlight),
                plant_icons: [upload(&h.plant_icons[0]), upload(&h.plant_icons[1])],
                bucket_icons: h.bucket_icons.each_ref().map(|i| upload(i)),
                heart_icons: h.heart_icons.each_ref().map(|i| upload(i)),
                frozen_hearts: h.frozen_hearts.each_ref().map(|i| upload(i)),
                powder_outline: upload(&h.powder_outline),
                food_icons: h.food_icons.each_ref().map(|i| upload(i)),
                edible_icons: h.edible_icons.each_ref().map(|i| upload(i)),
                stick_icon: upload(&h.stick_icon),
                wooden_pickaxe_icon: upload(&h.wooden_pickaxe_icon),
                stone_pickaxe_icon: upload(&h.stone_pickaxe_icon),
                air_icons: h.air_icons.each_ref().map(|i| upload(i)),
            });
            Self {
                fov: 70.,
                source_gamma: crate::client_light::DEFAULT_GAMMA,
                ambient_occlusion: true,
                fluid_visuals: None,
                fluid_cells_cache: std::cell::RefCell::new(None),
                fluid_mesh_rebuilds: std::cell::Cell::new(0),
                fluid_texture_clock:std::cell::Cell::new(crate::fluid_texture::TextureClock::default()),fluid_texture_epoch:std::time::Instant::now(),
                qa_fluid_frame: None,
                qa_actual_fluid_frame:std::cell::Cell::new(None),
                tex,
                animated_atlas: atlas.animated,
                atlas_tick: std::cell::Cell::new(Some(0)),
                qa_atlas_tick: std::cell::Cell::new(None),
                hud,
                hud_air:std::cell::Cell::new(crate::wet_effects::HudAir::seeded(0)),hud_tick:std::cell::Cell::new(0),hud_paused:std::cell::Cell::new(false),pending_hud_pop:std::cell::Cell::new(None),
                leaf_colors: atlas.leaf_colors,
                grass_colors: atlas.grass_colors,
                leaf_tex,
                leaf_pixel_size: [
                    1. / atlas.mip_layout.width.max(1) as f32,
                    1. / atlas.mip_layout.height.max(1) as f32,
                ],
                leaf_mip_tiles: atlas.leaf_mip_tiles,
                mip_layout: atlas.mip_layout,
                leaf_mesh: HashMap::new(),
                models: atlas.models,
                weights: atlas.weights,
                showcase: Vec::new(),
                drop_fixture: None,
                cracks: None,
                crack_stage: None,
                stack_font: None,
                ground_models:BTreeMap::new(),
                portrait:None,gui_item_atlas:std::cell::RefCell::new(None),
                portrait_motion:Default::default(),
                portrait_prior_shift:false,
                ground_shadow:None,
                ground_shadows_enabled:true,
                ground_animated:Vec::new(),
                ground_tick:std::cell::Cell::new(None),
                spore_visuals: None,
                bubble_visuals: None,
            splash_visuals:None, ambient_visuals:None,
            qa_motion_particles_hidden:std::cell::Cell::new(false),qa_item_flame_hidden:std::cell::Cell::new(false),
                spore_partial: std::cell::Cell::new(1.),
                death_partial: std::cell::Cell::new(0.),
                death_projection: std::cell::Cell::new(None),
                flat_models: BTreeMap::new(),
                flat_ground: BTreeMap::new(),
                proof_lighting: None,
                proof_sky: None,
                celestial_textures: None,
                weather_assets: None,
                clouds: None,
                fog_gl: None,
                atmospheric: None,medium:crate::fluid_fog::Medium::None,camera_aspect:1280./720.,water_overlay:None,
                improved_fog: true,
                improved_transparency: false,
                oit_gl: None,
                oit_last: std::cell::Cell::new(false),
                oit_error: std::cell::RefCell::new(None),
                cloud_status: 2,
                cloud_range: 128,
                cloud_gl: None,
                cloud_qa_hidden: false,
                weather_textures: None,
                weather_frame: None,
                weather_cache: None,
                proof_moon: 0,
                proof_rain: 0.,
                proof_stars: Vec::new(),
                mesh: HashMap::new(),
                ice_mesh: HashMap::new(),ice_quad_cells:HashMap::new(),
                translucent_tiles: {
                    let size = atlas.height as usize;
                    let width = atlas.width as usize;
                    (0..width / size)
                        .map(|t| {
                            (0..size).any(|y| {
                                (0..size).any(|x| {
                                    let a = atlas.image[(y * width + t * size + x) * 4 + 3];
                                    a > 0 && a < 255
                                })
                            })
                        })
                        .collect()
                },
                last: None,
                last_world:None,section_ranges:HashMap::new(),classic_sort_cache:std::cell::RefCell::new(Default::default()),
                faces: atlas.faces,
                tiles: (atlas.width / atlas.height) as usize,
            }
        }
    }
    pub unsafe fn load_source_fog(&mut self) -> Result<(), String> {
        self.fog_gl = Some(unsafe { crate::fog_gl::FogGl::new()? });
        Ok(())
    }
    pub fn atmosphere_info(&self) -> Option<crate::atmosphere::AtmosphericFrame> {
        self.atmospheric
    }
    pub fn set_camera_aspect(&mut self,w:i32,h:i32){self.camera_aspect=w.max(1)as f64/h.max(1)as f64;}
    pub fn camera_aspect(&self)->f64{self.camera_aspect}
    pub fn set_camera_medium(&mut self,m:crate::fluid_fog::Medium){self.medium=m;}
    pub fn set_water_overlay(&mut self,overlay:Option<crate::fluid_fog::WaterScreenOverlay>){self.water_overlay=overlay;}
    pub fn water_overlay(&self)->Option<crate::fluid_fog::WaterScreenOverlay>{self.water_overlay}
    pub fn camera_medium(&self)->crate::fluid_fog::Medium{self.medium}
    pub fn set_atmosphere(&mut self, frame: Option<crate::atmosphere::AtmosphericFrame>) {
        self.atmospheric = frame
    }
    pub fn set_cloud_settings(&mut self, status: u8, range: i32) {
        self.cloud_status = status;
        self.cloud_range = range;
        if status == 0 {
            if let Some(c) = self.clouds.as_mut() {
                c.clear();
            }
        }
    }
    pub fn cloud_range(&self) -> i32 {
        self.cloud_range
    }
    pub unsafe fn load_source_oit(&mut self) -> Result<(), String> {
        self.oit_gl = Some(unsafe { crate::oit_gl::OitGl::new()? });
        Ok(())
    }
    pub fn set_improved_transparency(&mut self, on: bool) {
        self.improved_transparency = on
    }
    pub fn source_oit_active(&self) -> bool {
        self.oit_last.get()
    }
    pub fn source_oit_error(&self) -> Option<String> {
        self.oit_error.borrow().clone()
    }
    pub unsafe fn source_oit_diagnostics(&self) -> Result<crate::oit_gl::OitDiagnostics, String> {
        if !self.oit_last.get() {
            return Err("Live source OIT not active".into());
        }
        unsafe {
            self.oit_gl
                .as_ref()
                .ok_or("Native OIT missing")?
                .diagnostics()
        }
    }

    pub fn set_improved_fog(&mut self, on: bool) {
        self.improved_fog = on
    }
    pub fn source_has_precipitation(&self, w: &World, p: [i32; 3]) -> Result<bool, String> {
        let Some(a) = self.weather_assets.as_ref() else {
            return Ok(false);
        };
        let name = w
            .source_biome(p[0], p[1], p[2])
            .unwrap_or_else(|| "minecraft:plains".to_owned());
        Ok(!matches!(
            a.profiles.sample(&name, p)?.1,
            crate::worldgen::Precipitation::None
        ))
    }
    pub unsafe fn load_clouds(&mut self, assets: crate::cloud::CloudRuntime) -> Result<(), String> {
        self.cloud_gl = Some(unsafe { crate::cloud_gl::CloudGl::new()? });
        self.clouds = Some(assets);
        Ok(())
    }
    pub fn prepare_clouds(
        &mut self,
        camera: [f64; 3],
        game_time: i64,
        partial: f32,
        environment: [f32; 6],
    ) -> Result<(), String> {
        if let Some(c) = self.clouds.as_mut() {
            if self.cloud_status == 0 {
                c.clear();
            } else {
                c.prepare(
                    camera,
                    game_time,
                    partial,
                    environment,
                    self.cloud_range,
                    self.cloud_status == 2,
                )?;
            }
        }
        Ok(())
    }
    pub fn cloud_info(&self) -> Option<(crate::cloud::CloudPosition, usize, usize, [f32; 4])> {
        let c = self.clouds.as_ref()?;
        Some((c.position?, c.encoded_faces, c.rebuilds, c.color))
    }
    pub fn set_cloud_qa_hidden(&mut self, hide: bool) {
        self.cloud_qa_hidden = hide
    }
    pub unsafe fn load_weather(&mut self, assets: crate::weather::WeatherAssets) {
        unsafe {
            self.weather_textures = Some(assets.images.each_ref().map(|image| {
                let t = upload(image);
                glBindTexture(GL_TEXTURE_2D, t);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_REPEAT as i32);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT as i32);
                t
            }));
        }
        self.weather_assets = Some(assets);
    }
    pub fn prepare_weather(&mut self, w: &World, p: &Player, partial: f32) -> Result<(), String> {
        self.weather_frame = None;
        if w.weather.sample(partial).0 <= 0. {
            return Ok(());
        }
        let Some(assets) = self.weather_assets.as_ref() else {
            return Ok(());
        };
        let light = self
            .proof_lighting
            .as_ref()
            .ok_or("Source weather requires source light volume")?;
        let eye = p.eye();
        if self
            .weather_cache
            .as_ref()
            .is_none_or(|c| !c.valid(w, eye, 10))
        {
            self.weather_cache = Some(crate::weather::WeatherColumnCache::build(
                w,
                eye,
                10,
                &assets.profiles,
                &assets.motion_blocking,
                &assets.motion_states,
                light,
            )?);
        }
        self.weather_frame = Some(self.weather_cache.as_ref().unwrap().frame(w, eye, partial));
        Ok(())
    }
    pub fn advance_fluid_texture_frame(&self){let steps=self.advance_fluid_texture_frame_at(self.fluid_texture_epoch.elapsed().as_millis() as u64,true,true);if !self.hud_paused.get(){self.hud_tick.set(self.hud_tick.get().wrapping_add(steps.min(10)));}}
    pub fn advance_fluid_texture_frame_at(&self,now_ms:u64,tick:bool,normally:bool)->u32{let mut c=self.fluid_texture_clock.get();let n=c.advance_frame(now_ms,tick,normally);self.fluid_texture_clock.set(c);n}
    pub fn update_fluid_texture_pause(&self,paused:bool){self.hud_paused.set(paused);let mut c=self.fluid_texture_clock.get();c.update_pause_state(paused);self.fluid_texture_clock.set(c);}
    pub fn reset_qa_fluid_texture_clock(&self){self.fluid_texture_clock.set(crate::fluid_texture::TextureClock::default());}
    pub fn fluid_texture_tick(&self)->u64{self.fluid_texture_clock.get().animation_ticks}
    pub fn qa_actual_fluid_frame(&self)->Option<u64>{self.qa_actual_fluid_frame.get()}
    pub fn set_qa_fluid_frame(&mut self, tick: Option<u64>) {
        self.qa_fluid_frame = tick;
    }
    pub fn clear_weather_frame(&mut self) {
        self.weather_frame = None;
    }
    pub fn source_weather_gpu_table_compare(
        &self,
        original: &[[u8; 3]; 256],
    ) -> Result<(usize, u8), String> {
        let actual = self
            .proof_lighting
            .as_ref()
            .ok_or("No actual live lightmap table")?;
        let (mut changed, mut max) = (0usize, 0u8);
        for (a, b) in actual.table.iter().zip(original) {
            for k in 0..3 {
                let d = a[k].abs_diff(b[k]);
                changed += usize::from(d != 0);
                max = max.max(d);
            }
        }
        Ok((changed, max))
    }
    pub fn source_weather_environment_matches(
        &self,
        expected: crate::environment::SkyAttributes,
        table: [[u8; 3]; 256],
    ) -> bool {
        self.proof_sky.is_some_and(|s| {
            s.sky == expected.sky
                && s.fog == expected.fog
                && s.star_brightness == expected.star_brightness
                && s.angles == expected.angles
                && s.sunset == expected.sunset
        }) && self
            .proof_lighting
            .as_ref()
            .is_some_and(|l| l.table == table)
    }
    pub fn weather_fingerprint(&self) -> Option<u64> {
        self.weather_frame.as_ref().map(|f| f.fingerprint())
    }
    pub fn weather_counts(&self) -> ([usize; 2], usize, usize) {
        self.weather_frame
            .as_ref()
            .map(|f| (f.counts, f.skipped_none, f.roof_skipped))
            .unwrap_or(([0, 0], 0, 0))
    }
    // Reuse existing vanilla OIT pass; classify the original texture alpha, no new shader.
    unsafe fn draw_ice_translucent(&self, eye: [f32; 3], classic: bool,sections:&[(Key,usize)]) {
        unsafe {
            let mut faces=Vec::new();
            // Original classic translucent traversal reverses source section encounter order;
            // preserve existing far-to-near face sorter and only make equal-key insertion source-stable.
            for i in 0..sections.len(){let (k,j)=sections[if classic{sections.len()-1-i}else{i}];let(a,b)=self.section_ranges[&k][j].ice;if let Some(m)=self.ice_mesh.get(&k){faces.extend(m[a..b].chunks_exact(6));}}
            if faces.is_empty() {
                return;
            }
            if classic {
                let dist = |f: &[Vertex]| {
                    let c = std::array::from_fn::<f32, 3, _>(|i| (f[0].pos[i] + f[2].pos[i]) * 0.5);
                    (0..3).map(|i| (c[i] - eye[i]).powi(2)).sum::<f32>()
                };
                faces.sort_by(|a, b| dist(b).total_cmp(&dist(a)));
                glDepthMask(0);
                glEnable(GL_BLEND);
                glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            }
            glEnable(GL_TEXTURE_2D);
            glBindTexture(GL_TEXTURE_2D, self.tex);
            glDisable(GL_ALPHA_TEST);
            glEnable(GL_CULL_FACE);
            glCullFace(GL_BACK);
            glFrontFace(GL_CW);
            glBegin(GL_TRIANGLES);
            for face in faces {
                for v in face {
                    glColor4f(v.light[0], v.light[1], v.light[2], 1.);
                    glTexCoord2f(v.uv[0], v.uv[1]);
                    glVertex3f(v.pos[0], v.pos[1], v.pos[2]);
                }
            }
            glEnd();
            glDisable(GL_CULL_FACE);
            glDisable(GL_TEXTURE_2D);
            if classic {
                glDisable(GL_BLEND);
                glDepthMask(1);
            }
        }
    }
    fn classic_mixed_order<'a>(&'a self,w:&World,p:&Player,fluid:Option<&'a PreparedFluid>,sections:&[(Key,usize)],advance:bool)->Vec<(Pos,[i32;3],ClassicQuad<'a>)>{
        use crate::fluid_texture::{layer_for,Layer};let eye=p.eye();let mut groups=BTreeMap::<[i32;3],Vec<(Pos,usize,ClassicQuad<'a>,[f32;3])>>::new();
        if let Some(f)=fluid{for(i,(kind,pos,face,_,_))in f.faces.iter().enumerate(){if layer_for(f.layers,*kind)!=Layer::Translucent{continue}let section=[pos.0.div_euclid(16),pos.1.div_euclid(16),pos.2.div_euclid(16)];let center=crate::fluid_visual::section_quad_center([pos.0,pos.1,pos.2],face.vertices[0],face.vertices[2]);groups.entry(section).or_default().push((*pos,i,ClassicQuad::Fluid(f,i),center));}}
        for &(key,si) in sections{let r=self.section_ranges[&key][si];let(a,b)=r.ice;if let Some(mesh)=self.ice_mesh.get(&key){let cells=&self.ice_quad_cells[&key];let section=[key.0,r.y,key.1];for(i,vs)in mesh[a..b].chunks_exact(6).enumerate(){let j=a/6+i;let pos=cells[j];let center=std::array::from_fn(|axis|((vs[0].pos[axis]-section[axis]as f32*16.)+(vs[2].pos[axis]-section[axis]as f32*16.))*0.5);groups.entry(section).or_default().push((pos,j,ClassicQuad::Ice(vs),center));}}}
        let camera=eye.map(|v|(v.floor()as i32).div_euclid(16));let count=(w.max_y()-w.min_y()+15)/16;
        let mut keys=sections.iter().map(|&(key,i)|[key.0,self.section_ranges[&key][i].y,key.1]).chain(groups.keys().copied()).collect::<Vec<_>>();
        keys.sort_by_key(|&s|crate::section_order::octree_key(camera,s,12,count,w.min_y()));keys.dedup();
        for quads in groups.values_mut(){quads.sort_by_key(|(p,ordinal,quad,_)|(p.2,p.1,p.0,usize::from(matches!(quad,ClassicQuad::Ice(_))),*ordinal));}
        let centers=groups.iter().map(|(&key,quads)|(key,quads.iter().map(|q|q.3).collect::<Vec<_>>())).collect::<BTreeMap<_,_>>();
        let orders=self.classic_sort_cache.borrow_mut().orders(w.instance_id,&keys,&centers,eye,|section|crate::fluid_visual::source_section_nearby(camera,section),advance);
        let mut out=Vec::new();for section in keys.into_iter().rev(){if let Some(quads)=groups.remove(&section){for &index in &orders[&section]{let(p,_,q,_)=quads[index];out.push((p,section,q));}}}out
    }
    unsafe fn draw_classic_mixed(&self,w:&World,p:&Player,fluid:Option<&PreparedFluid>,sections:&[(Key,usize)],mut sampler:impl FnMut(Option<[f32;2]>)){unsafe{
        let order=self.classic_mixed_order(w,p,fluid,sections,true);if order.is_empty(){return}glEnable(GL_TEXTURE_2D);glEnable(GL_DEPTH_TEST);glDepthMask(0);glEnable(GL_CULL_FACE);glCullFace(GL_BACK);glEnable(GL_BLEND);glEnable(GL_ALPHA_TEST);glAlphaFunc(GL_GEQUAL,0.1);
        let ptr=wglGetProcAddress(c"glBlendFuncSeparate".as_ptr().cast()).expect("Original translucent terrain blend");let blend:unsafe extern "system" fn(u32,u32,u32,u32)=std::mem::transmute(ptr);blend(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA,GL_ONE,GL_ONE_MINUS_SRC_ALPHA);
        let mut active=None::<(bool,u32)>;
        for(_,_,q)in order{match q{
            ClassicQuad::Fluid(f,i)=>{let (_,pos,face,tex,uv)=&f.faces[i];let key=(true,f.textures[*tex]);if active!=Some(key){sampler(Some(f.pixel_sizes[*tex]));glBindTexture(GL_TEXTURE_2D,key.1);glFrontFace(GL_CCW);active=Some(key);}let c=f.colors[i];glColor4f(c[0],c[1],c[2],1.);glBegin(GL_QUADS);for j in 0..4{let v=face.vertices[j];glTexCoord2f(uv[j][0],uv[j][1]);glVertex3f(pos.0 as f32+v[0],pos.1 as f32+v[1],pos.2 as f32+v[2]);}glEnd();},
            ClassicQuad::Ice(vs)=>{let key=(false,self.tex);if active!=Some(key){sampler(None);glBindTexture(GL_TEXTURE_2D,key.1);glFrontFace(GL_CW);active=Some(key);}glBegin(GL_TRIANGLES);for v in vs{glColor4f(v.light[0],v.light[1],v.light[2],1.);glTexCoord2f(v.uv[0],v.uv[1]);glVertex3f(v.pos[0],v.pos[1],v.pos[2]);}glEnd();}
        }}sampler(None);glDisable(GL_ALPHA_TEST);glDisable(GL_CULL_FACE);glDisable(GL_TEXTURE_2D);glDisable(GL_BLEND);glDepthMask(1);glDisable(GL_FOG);
    }}
    fn source_section_draw_order(&self,w:&World,eye:[f32;3])->Vec<(Key,usize)>{
        let camera=eye.map(|v|(v.floor()as i32).div_euclid(16));let count=(w.max_y()-w.min_y()+15)/16;
        let mut sections=self.section_ranges.iter().flat_map(|(&k,r)|r.iter().enumerate().map(move |(i,s)|(k,i,[k.0,s.y,k.1]))).collect::<Vec<_>>();
        sections.sort_by_key(|(_,_,section)|crate::section_order::octree_key(camera,*section,12,count,w.min_y()));sections.into_iter().map(|(k,i,_)|(k,i)).collect()
    }
    pub fn ice_translucent_stats(&self) -> usize {
        self.ice_mesh.values().map(|m| m.len() / 6).sum()
    }
    unsafe fn draw_weather(&self, eye: [f32; 3], classic: bool) {
        let (Some(textures), Some(frame), Some(light)) = (
            self.weather_textures,
            self.weather_frame.as_ref(),
            self.proof_lighting.as_ref(),
        ) else {
            return;
        };
        unsafe {
            // Exact original column geometry/color/light, composited by the current native
            // transparent path until the original order-independent transparency is ported.
            glPushMatrix();
            glTranslatef(eye[0], eye[1], eye[2]);
            glEnable(GL_DEPTH_TEST);
            if classic {
                glDepthMask(0);
                glEnable(GL_BLEND);
                glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            }
            glDisable(GL_CULL_FACE);
            glDisable(GL_ALPHA_TEST);
            glEnable(GL_TEXTURE_2D);
            if classic {
                glEnable(GL_FOG);
            } else {
                glDisable(GL_FOG);
            }
            for (i, vertices) in frame.meshes.iter().enumerate() {
                glBindTexture(GL_TEXTURE_2D, textures[i]);
                glBegin(GL_QUADS);
                for v in vertices {
                    let rgb = light.sample_color(v.light, 1., 1.);
                    glColor4f(rgb[0], rgb[1], rgb[2], (v.color >> 24) as f32 / 255.);
                    glTexCoord2f(v.uv[0], v.uv[1]);
                    glVertex3f(v.p[0], v.p[1], v.p[2]);
                }
                glEnd();
            }
            glDisable(GL_TEXTURE_2D);
            if classic {
                glDisable(GL_BLEND);
                glDepthMask(1);
            }
            glDisable(GL_FOG);
            glColor4f(1., 1., 1., 1.);
            glPopMatrix();
        }
    }
    pub fn set_fluid_visuals(&mut self, visuals: Option<FluidVisuals>) {
        self.fluid_visuals = visuals;
    }
    /// Native fluid render scope includes full solids, air, pure fluids and oak slab shapes. Other partial shapes unsupported.
    pub fn world_fluid_cells(w: &World, p: &Player) -> BTreeMap<Pos, crate::fluid::Cell> {
        let mut keys=w.chunks.keys().copied().collect::<Vec<_>>();keys.sort_unstable();
        Self::client_fluid_cells_in_order(w,p,&keys)
    }
    pub(crate) fn client_fluid_cells_in_order(w:&World,p:&Player,keys:&[Key])->BTreeMap<Pos,crate::fluid::Cell>{
        use crate::fluid::Cell;
        let key=World::key(p.x.floor() as i32,p.z.floor()as i32);
        let mut out=BTreeMap::new();
        for &k in keys {let chunk=&w.chunks[&k];
            if (k.0 - key.0).abs() > 3 || (k.1 - key.1).abs() > 3 {
                continue;
            }
            for (q, kind, level) in chunk.fluid_positions(k) {
                // Six fully internal same-fluid faces cannot be visible. Surface geometry
                // samples all 27 real neighboring cells later, not guessed air at map edges.
                let visible = NORMALS.iter().any(|d| {
                    contained_fluid(w.client_render_get(q.0 + d[0], q.1 + d[1], q.2 + d[2]))
                        .is_none_or(|(k, _)| k != kind)
                });
                if visible {
                    out.insert(q, Cell::Fluid(kind, level));
                }
            }
        }
        // Client source chunks are snapshots: unloaded edits are not presented until loaded.
        if w.has_source_terrain(){return out}
        // Legacy isolated/editor states before the loaded chunk has been constructed.
        for (&q, &b) in &w.edits {
            let k = World::key(q.0, q.2);
            if w.chunks.contains_key(&k) || (k.0 - key.0).abs() > 3 || (k.1 - key.1).abs() > 3 {
                continue;
            }
            if let Some((kind, level)) = contained_fluid(b) {
                out.insert(q, Cell::Fluid(kind, level));
            }
        }
        out
    }
    #[cfg(test)]
    pub(crate) fn client_fluid_border_face_probe(cells:&BTreeMap<Pos,crate::fluid::Cell>,w:&World,border:Pos)->[usize;4]{ let mut out=[0;4];for f in Self::build_fluid_faces(cells,Some(w)).iter().filter(|f|f.1==border){let q=&f.2; let east=q.vertices.iter().all(|v|v[0].to_bits()==(1f32-0.001f32).to_bits()); let west=q.vertices.iter().all(|v|v[0].to_bits()==0.001f32.to_bits()); match (east,west,q.normal,q.reversed){(true,false,"EAST",false)=>out[0]+=1,(true,false,"WEST",true)=>out[1]+=1,(false,true,"WEST",false)=>out[2]+=1,(false,true,"EAST",true)=>out[3]+=1,_=>{}} }out }
    #[cfg(test)]
    pub(crate) fn client_fluid_face_probe(cells:&BTreeMap<Pos,crate::fluid::Cell>,w:&World)->usize {Self::build_fluid_faces(cells,Some(w)).len()}
    pub fn fluid_geometry_rebuild_count(&self) -> usize {
        self.fluid_mesh_rebuilds.get()
    }
    fn live_fluid_geometry(&self, w: &World, p: &Player) -> std::rc::Rc<Vec<FluidFace>> {
        let key = (
            w.seed,
            w.revision,
            w.region_revision,
            World::key(p.x.floor() as i32, p.z.floor() as i32),
            w.min_y(),
            w.max_y(),
        );
        if self
            .fluid_cells_cache
            .borrow()
            .as_ref()
            .is_none_or(|(k, _)| *k != key)
        {
            let cells = Self::world_fluid_cells(w, p);
            let mesh = std::rc::Rc::new(Self::build_fluid_faces(&cells, Some(w)));
            *self.fluid_cells_cache.borrow_mut() = Some((key, mesh));
            self.fluid_mesh_rebuilds
                .set(self.fluid_mesh_rebuilds.get() + 1);
        }
        self.fluid_cells_cache.borrow().as_ref().unwrap().1.clone()
    }
    pub unsafe fn load_proof_celestials(&mut self, images: &[Image; 9]) {
        unsafe {
            self.celestial_textures = Some(images.each_ref().map(|i| upload(i)));
        }
    }
    pub fn enable_proof_stars(&mut self) {
        self.proof_stars = crate::stars::geometry();
    }
    pub fn set_proof_sky(
        &mut self,
        sky: Option<crate::environment::SkyAttributes>,
        moon: usize,
        rain: f32,
    ) {
        self.proof_sky = sky;
        self.atmospheric = None;self.medium=crate::fluid_fog::Medium::None;self.water_overlay=None;
        self.proof_moon = moon.min(7);
        self.proof_rain = rain;
    }
    unsafe fn draw_celestials(&self, sky: crate::environment::SkyAttributes) {
        if let Some(textures) = self.celestial_textures {
            unsafe {
                glDisable(GL_FOG);
                glDisable(GL_DEPTH_TEST);
                glDepthMask(0);
                glDisable(GL_ALPHA_TEST);
                glEnable(GL_TEXTURE_2D);
                glEnable(GL_BLEND);
                glBlendFunc(GL_SRC_ALPHA, GL_ONE);
                if sky.sunset[3] > 0.001 && !self.proof_stars.is_empty() {
                    glDisable(GL_TEXTURE_2D);
                    glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
                    glPushMatrix();
                    glRotatef(90., 1., 0., 0.);
                    glRotatef(
                        if sky.angles[0].to_radians().sin() < 0. {
                            270.
                        } else {
                            90.
                        },
                        0.,
                        0.,
                        1.,
                    );
                    let scale = if self.atmospheric.is_some() { 1. } else { 0.4 };
                    glScalef(scale, scale, scale * sky.sunset[3]);
                    glBegin(GL_TRIANGLE_FAN);
                    for (i, v) in crate::stars::sunrise_fan().iter().enumerate() {
                        glColor4f(
                            sky.sunset[0],
                            sky.sunset[1],
                            sky.sunset[2],
                            if i == 0 { sky.sunset[3] } else { 0. },
                        );
                        glVertex3f(v[0], v[1], v[2]);
                    }
                    glEnd();
                    glPopMatrix();
                    glEnable(GL_TEXTURE_2D);
                    glBlendFunc(GL_SRC_ALPHA, GL_ONE);
                }
                glPushMatrix();
                glRotatef(-90., 0., 1., 0.);
                // Original SkyRenderer transform: translate y=100 then scale 30 sun / 20 moon.
                // Uniform 0.4 scaling retains angles while fitting this native camera's 64-unit far plane.
                for (tex, angle, size) in [
                    (textures[0], sky.angles[0], 12.),
                    (textures[1 + self.proof_moon], sky.angles[1], 8.),
                ] {
                    glPushMatrix();
                    glRotatef(angle, 1., 0., 0.);
                    let scale = if self.atmospheric.is_some() { 2.5 } else { 1. };
                    glTranslatef(0., 40. * scale, 0.);
                    glScalef(size * scale, size * scale, size * scale);
                    glBindTexture(GL_TEXTURE_2D, tex);
                    glColor4f(1., 1., 1., 1. - self.proof_rain);
                    glBegin(GL_QUADS);
                    for (x, z, u, v) in [
                        (-1., -1., 0., 0.),
                        (1., -1., 1., 0.),
                        (1., 1., 1., 1.),
                        (-1., 1., 0., 1.),
                    ] {
                        glTexCoord2f(u, v);
                        glVertex3f(x, 0., z);
                    }
                    glEnd();
                    glPopMatrix();
                }
                if sky.star_brightness > 0. && !self.proof_stars.is_empty() {
                    glDisable(GL_TEXTURE_2D);
                    glPushMatrix();
                    glRotatef(sky.angles[2], 1., 0., 0.);
                    let scale = if self.atmospheric.is_some() { 1. } else { 0.4 };
                    glScalef(scale, scale, scale);
                    let b = sky.star_brightness;
                    glColor4f(b, b, b, b);
                    glBegin(GL_QUADS);
                    for v in &self.proof_stars {
                        glVertex3f(v[0], v[1], v[2]);
                    }
                    glEnd();
                    glPopMatrix();
                }
                glPopMatrix();
                glDisable(GL_BLEND);
                glDepthMask(1);
                glEnable(GL_DEPTH_TEST);
            }
        }
    }
    pub fn source_gamma(&self) -> f32 {
        self.source_gamma
    }
    pub fn set_source_visual_options(&mut self, ao: bool, gamma: f32) {
        self.source_gamma = gamma.clamp(0., 1.);
        if self.ambient_occlusion != ao {
            self.ambient_occlusion = ao;
            self.mesh.clear();self.section_ranges.clear();
            self.ice_mesh.clear();self.ice_quad_cells.clear();
            self.leaf_mesh.clear();
        }
    }
    pub fn set_proof_lighting(&mut self, lights: Option<crate::lightblocks::ProofLighting>) {
        self.proof_lighting = lights;
        *self.fluid_cells_cache.borrow_mut() = None;
        self.atmospheric = None;
        self.weather_frame = None;
        self.weather_cache = None;
        if let Some(c) = self.clouds.as_mut() {
            c.clear();
        }
        self.mesh.clear();self.section_ranges.clear();
        self.ice_mesh.clear();self.ice_quad_cells.clear();
        self.leaf_mesh.clear();
        self.last = None;
    }
    pub fn update_proof_lighting(
        &mut self,
        w: &World,
        verify: bool,
    ) -> Result<(usize, usize, usize), String> {
        let lights = self
            .proof_lighting
            .as_mut()
            .ok_or("No source lighting volume")?;
        let (affected, blocks, sky) = lights.update(w, verify)?;
        let count = affected.len();
        for key in affected {
            self.mesh.remove(&key);self.section_ranges.remove(&key);
            self.ice_mesh.remove(&key);self.ice_quad_cells.remove(&key);
            self.leaf_mesh.remove(&key);
        }
        Ok((count, blocks, sky))
    }
    /// Diagnostic only: bind the exact actual terrain model/tile and read the original
    /// source sprite from GPU level0. This is not a replacement texture or a material override.
    pub unsafe fn source_moss_binding_proof(&self,w:&World,pos:Pos,source:&Image)->Result<String,String>{unsafe{
        let id=w.client_render_get(pos.0,pos.1,pos.2);let key=w.client_model_key(pos,id).ok_or("Source moss model key")?;
        let model=self.models.get(&key).ok_or("Actual bound moss model missing")?;if model.len()!=6{return Err("Source moss cube must have six actual model quads".into())}let tile=model[0].tile;
        if !model.iter().all(|q|q.tile==tile&&q.tint_index.is_none()&&q.cull_face.is_some()){return Err("Source cube material/tint/face routing differs".into())}
        if self.leaf_mip_tiles.get(tile)!=Some(&true)||self.leaf_tex==0{return Err("Source moss texture must use validated original MEAN mip atlas".into())}
        let layout=self.mip_layout;let a=layout.uv(tile,[0.,0.]);let b=layout.uv(tile,[1.,1.]);let x=(a[0]*layout.width as f32).round()as usize;let y=(a[1]*layout.height as f32).round()as usize;let x1=(b[0]*layout.width as f32).round()as usize;let y1=(b[1]*layout.height as f32).round()as usize;
        if x1-x!=source.width||y1-y!=source.height{return Err("Actual source moss sprite dimensions differ from original".into())}
        let mut actual=vec![0u8;layout.width*layout.height*4];glBindTexture(GL_TEXTURE_2D,self.leaf_tex);glGetTexImage(GL_TEXTURE_2D,0,GL_RGBA,GL_UNSIGNED_BYTE,actual.as_mut_ptr().cast());if glGetError()!=GL_NO_ERROR{return Err("Actual moss GPU sprite readback failed".into())}glBindTexture(GL_TEXTURE_2D,self.tex);
        let mut sprite=Vec::new();for yy in y..y1{let from=(yy*layout.width+x)*4;sprite.extend_from_slice(&actual[from..from+(x1-x)*4]);}if sprite!=source.rgba{return Err("Actual bound moss GPU texture differs from original source RGBA".into())}
        let frame=self.atmospheric.ok_or("Missing actual source light/fog frame")?;use sha2::{Digest,Sha256};Ok(format!("source_gpu_bound_moss_material=true id={id} model={key} tile={tile} source_rgba_sha256={:x} frame_fog={:?} environment_range={},{} distance_range={},{} gamma={} ao={} actual_top_light={:?}",Sha256::digest(&sprite),frame.color,frame.ranges.environmental_start,frame.ranges.environmental_end,frame.ranges.distance_start,frame.ranges.distance_end,self.source_gamma,self.ambient_occlusion,self.proof_levels((pos.0,pos.1+1,pos.2))))
    }}
    pub fn proof_fluid_packed(&self,p:Pos)->Option<u32>{self.proof_lighting.as_ref().map(|l|l.fluid_light(p))}
    pub fn proof_levels(&self, p: Pos) -> Option<(u8, u8)> {
        self.proof_lighting.as_ref().map(|l| l.levels(p))
    }
    pub fn set_proof_table(&mut self, table: [[u8; 3]; 256]) {
        let Some(l) = self.proof_lighting.as_mut() else {
            return;
        };
        if l.table == table {
            return;
        }
        l.table = table;
        // Original light sample is evaluated per vertex; reuse geometry and cache
        // the exact 8-bit interpolated block/sky coordinate pair for the new table.
        let mut cache = vec![None::<[f32; 3]>; 65536];
        for vertex in self
            .mesh
            .values_mut()
            .chain(self.ice_mesh.values_mut())
            .chain(self.leaf_mesh.values_mut())
            .flatten()
        {
            let p = vertex.source_packed;
            if p == u32::MAX {
                continue;
            }
            let i = (crate::lightdata::smooth_sky(p) * 256 + crate::lightdata::smooth_block(p))
                as usize;
            let rgb = *cache[i].get_or_insert_with(|| crate::ao::sample_table(&table, p));
            vertex.light = std::array::from_fn(|k| {
                rgb[k] * vertex.source_factor[0] / vertex.source_factor[1] * vertex.tint[k]
            });
        }
    }
    pub fn set_showcase(&mut self, items: Vec<(String, Pos)>) {
        self.showcase = items;
        self.mesh.clear();self.section_ranges.clear();
        self.ice_mesh.clear();self.ice_quad_cells.clear();
        self.leaf_mesh.clear();
        self.last = None;
    }
    pub fn sync(&mut self, w: &mut World, p: &Player) {
        // Fresh/restored world needs its own meshes even when camera chunk matches the prior world.
        if self.last_world!=Some(w.instance_id)||w.chunks.is_empty() {
            self.last_world=Some(w.instance_id);*self.fluid_cells_cache.borrow_mut()=None;
            self.mesh.clear();self.section_ranges.clear();
            self.ice_mesh.clear();self.ice_quad_cells.clear();
            self.leaf_mesh.clear();
            self.last = None;
        }
        let key = World::key(p.x.floor() as i32, p.z.floor() as i32);
        if self.last != Some(key) {
            w.stream(p.x, p.z, 3);
            if w.source_error().is_some() {
                return;
            }
            self.last = Some(key);
        }
        let radius = 2;
        self.section_ranges.retain(|&(x,z),_|(x-key.0).abs()<=radius&&(z-key.1).abs()<=radius);
        self.leaf_mesh
            .retain(|&(x, z), _| (x - key.0).abs() <= radius && (z - key.1).abs() <= radius);
        self.ice_mesh.retain(|&(x,z),_|(x-key.0).abs()<=radius&&(z-key.1).abs()<=radius);
        self.ice_quad_cells.retain(|&(x,z),_|(x-key.0).abs()<=radius&&(z-key.1).abs()<=radius);
        self.mesh
            .retain(|&(x, z), _| (x - key.0).abs() <= radius && (z - key.1).abs() <= radius);
        for x in key.0 - radius..=key.0 + radius {
            for z in key.1 - radius..=key.1 + radius {
                let k = (x, z);
                if !self.mesh.contains_key(&k) || w.dirty.remove(&k) {
                    let (solid, ice, leaf,ranges,ice_cells) = mesh(
                        w,
                        k,
                        &self.faces,
                        self.tiles,
                        &self.models,
                        &self.weights,
                        self.proof_lighting.as_ref(),
                        &self.translucent_tiles,
                        &self.leaf_colors,
                        &self.grass_colors,
                        &self.leaf_mip_tiles,
                        self.mip_layout,
                        self.ambient_occlusion,
                    );
                    self.section_ranges.insert(k,ranges);
                    self.mesh.insert(k, solid);
                    self.ice_mesh.insert(k, ice);self.ice_quad_cells.insert(k,ice_cells);
                    self.leaf_mesh.insert(k, leaf);
                    w.dirty.remove(&k);
                }
            }
        }
    }
    pub fn stats(&self) -> (usize, usize) {
        (
            self.mesh.len(),
            self.mesh
                .values()
                .chain(self.ice_mesh.values())
                .chain(self.leaf_mesh.values())
                .map(|m| m.len())
                .sum(),
        )
    }
    pub unsafe fn driver() -> String {
        unsafe {
            let name = glGetString(GL_RENDERER);
            if name.is_null() {
                "Unknown".into()
            } else {
                CStr::from_ptr(name.cast()).to_string_lossy().into_owned()
            }
        }
    }
    pub unsafe fn draw(&self, w: &World, p: &Player, width: i32, height: i32) {
        unsafe {
            self.draw_without_hud(w, p, width, height);
            self.draw_hud(p, width, height);
            glEnable(GL_DEPTH_TEST);
        }
    }
    pub unsafe fn load_spore_visuals(&mut self, assets: crate::spore_particle::Assets) {
        unsafe {
            let sprites = assets
                .sprites
                .map(|images| images.iter().map(|img| upload(img)).collect());
            self.spore_visuals = Some(SporeVisuals {
                runtime: std::cell::RefCell::new(crate::spore_particle::Runtime::new(0)),
                sprites,
            });
        }
    }
    pub unsafe fn load_bubble_visuals(&mut self,images:Vec<assets::Image>){let sprites=images.iter().map(|img|unsafe{upload(img)}).collect();self.bubble_visuals=Some(BubbleVisuals{sprites,rng:std::cell::RefCell::new(crate::wet_effects::independent_effect_rng()),particles:std::cell::RefCell::new(Vec::new()),pending:std::cell::RefCell::new(Vec::new())});}
    pub fn spawn_drowning_bubbles(&self,p:&Player,count:usize){if let Some(b)=&self.bubble_visuals{let mut rng=b.rng.borrow_mut();for _ in 0..count{for spawn in crate::wet_effects::drowning_event67(p.physical_position(),p.pose.eye(),p.motion_velocity.unwrap_or([0.,p.vy as f64,0.]),&mut rng){if spawn.pos.iter().zip(p.eye()).map(|(a,b)|(a-b as f64).powi(2)).sum::<f64>()>1024.{continue}let sprite=rng.bounded(b.sprites.len() as u32)as usize;let mut random=crate::wet_effects::independent_effect_rng();b.pending.borrow_mut().push((crate::wet_effects::BubbleParticle::spawn(spawn,&mut random),sprite));}}}}
    pub fn tick_bubbles(&self,w:&World){if let Some(b)=&self.bubble_visuals{let mut particles=b.particles.borrow_mut();for (p,_) in particles.iter_mut(){p.tick(w)}particles.retain(|(p,_)|!p.removed);particles.append(&mut b.pending.borrow_mut());}}
    pub fn bubble_stats(&self)->(usize,usize){self.bubble_visuals.as_ref().map_or((0,0),|b|(b.particles.borrow().len(),b.pending.borrow().len()))}
    unsafe fn draw_bubbles(&self,w:&World,p:&Player){if self.qa_motion_particles_hidden.get(){return}unsafe{let(Some(b),Some(lights))=(&self.bubble_visuals,&self.proof_lighting)else{return};let particles=b.particles.borrow();if particles.is_empty(){return}
      let camera=crate::spore_particle::source_camera_quaternion(p.yaw+180.,-p.pitch);let eye=p.eye().map(f64::from);let partial=self.spore_partial.get();
      glPushMatrix();glLoadIdentity();glRotatef(-p.pitch,1.,0.,0.);glRotatef(p.yaw,0.,1.,0.);
      glEnable(GL_TEXTURE_2D);glEnable(GL_ALPHA_TEST);glAlphaFunc(GL_GEQUAL,0.1);glDisable(GL_BLEND);glEnable(GL_CULL_FACE);glCullFace(GL_BACK);glFrontFace(GL_CCW);glDepthMask(1);
      for(m,sprite)in particles.iter(){let cell=(m.position[0].floor()as i32,m.position[1].floor()as i32,m.position[2].floor()as i32);let packed=lights.particle_light(cell,w.chunks.contains_key(&World::key(cell.0,cell.2)));let color=lights.sample_color(packed,255.,255.);glColor4f(color[0],color[1],color[2],1.);glBindTexture(GL_TEXTURE_2D,b.sprites[*sprite]);glBegin(GL_QUADS);for(at,uv)in crate::spore_particle::source_billboard(m.previous,m.position,eye,partial,m.size,camera){glTexCoord2f(uv[0],uv[1]);glVertex3f(at[0],at[1],at[2]);}glEnd();}
      glColor4f(1.,1.,1.,1.);glAlphaFunc(GL_GREATER,0.5);glDisable(GL_ALPHA_TEST);glDisable(GL_TEXTURE_2D);glDisable(GL_CULL_FACE);glFrontFace(GL_CCW);glPopMatrix();
    }}
    pub unsafe fn load_splash_visuals(&mut self,images:Vec<assets::Image>){let sprites=images.iter().map(|img|unsafe{let tex=upload(img);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,0x812F);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,0x812F);tex}).collect();self.splash_visuals=Some(SplashVisuals{sprites,rng:std::cell::RefCell::new(crate::wet_effects::independent_effect_rng()),particles:std::cell::RefCell::new(Vec::new()),pending:std::cell::RefCell::new(Vec::new())});}
    pub fn spawn_water_entry(&self,p:&Player,event:&crate::water_motion_effects::EntryEvent){
      use crate::water_motion_effects::EntryParticleKind;
      for part in &event.particles{let spawn=part.spawn;if spawn.pos.iter().zip(p.eye()).map(|(a,b)|(a-b as f64).powi(2)).sum::<f64>()>1024.{continue}match part.kind{
        EntryParticleKind::Bubble=>if let Some(b)=&self.bubble_visuals{let sprite=b.rng.borrow_mut().bounded(b.sprites.len()as u32)as usize;let mut rng=crate::wet_effects::independent_effect_rng();b.pending.borrow_mut().push((crate::wet_effects::BubbleParticle::spawn(spawn,&mut rng),sprite));},
        EntryParticleKind::Splash=>if let Some(b)=&self.splash_visuals{let sprite=b.rng.borrow_mut().bounded(b.sprites.len()as u32)as usize;b.pending.borrow_mut().push((crate::splash_particle::SplashParticle::spawn(spawn,crate::wet_effects::independent_effect_rng()),sprite));},
      }}
    }
    pub fn tick_splashes(&self,w:&World){if let Some(b)=&self.splash_visuals{let mut particles=b.particles.borrow_mut();for (p,_) in particles.iter_mut(){p.tick(w)}particles.retain(|(p,_)|!p.removed);particles.append(&mut b.pending.borrow_mut());}}
    pub fn splash_stats(&self)->(usize,usize){self.splash_visuals.as_ref().map_or((0,0),|b|(b.particles.borrow().len(),b.pending.borrow().len()))}
    unsafe fn draw_splashes(&self,w:&World,p:&Player){if self.qa_motion_particles_hidden.get(){return}unsafe{let(Some(b),Some(lights))=(&self.splash_visuals,&self.proof_lighting)else{return};let particles=b.particles.borrow();if particles.is_empty(){return}
      let camera=crate::spore_particle::source_camera_quaternion(p.yaw+180.,-p.pitch);let eye=p.eye().map(f64::from);let partial=self.spore_partial.get();
      glPushMatrix();glLoadIdentity();glRotatef(-p.pitch,1.,0.,0.);glRotatef(p.yaw,0.,1.,0.);
      glEnable(GL_TEXTURE_2D);glEnable(GL_ALPHA_TEST);glAlphaFunc(GL_GEQUAL,0.1);glDisable(GL_BLEND);glEnable(GL_CULL_FACE);glCullFace(GL_BACK);glFrontFace(GL_CCW);glDepthMask(1);
      for(m,sprite)in particles.iter(){let cell=(m.position[0].floor()as i32,m.position[1].floor()as i32,m.position[2].floor()as i32);let packed=lights.particle_light(cell,w.chunks.contains_key(&World::key(cell.0,cell.2)));let color=lights.sample_color(packed,255.,255.);glColor4f(color[0],color[1],color[2],1.);glBindTexture(GL_TEXTURE_2D,b.sprites[*sprite]);glBegin(GL_QUADS);for(at,uv)in crate::spore_particle::source_billboard(m.previous,m.position,eye,partial,m.size,camera){glTexCoord2f(uv[0],uv[1]);glVertex3f(at[0],at[1],at[2]);}glEnd();}
      glColor4f(1.,1.,1.,1.);glAlphaFunc(GL_GREATER,0.5);glDisable(GL_ALPHA_TEST);glDisable(GL_TEXTURE_2D);glDisable(GL_CULL_FACE);glFrontFace(GL_CCW);glPopMatrix();
    }}
    // Explicit render-only diagnostics. Real event state and source geometry stay unchanged.
    pub fn qa_motion_particles_hidden(&self,hidden:bool){self.qa_motion_particles_hidden.set(hidden)}
    pub fn qa_reset_water_motion_particles(&self){if let Some(b)=&self.bubble_visuals{b.particles.borrow_mut().clear();b.pending.borrow_mut().clear();}if let Some(b)=&self.splash_visuals{b.particles.borrow_mut().clear();b.pending.borrow_mut().clear();}}
    pub fn qa_water_motion_particle_rows(&self,w:&World,label:&str)->String{let mut out=String::new();let lights=self.proof_lighting.as_ref();let mut row=|kind:&str,i:usize,previous:[f64;3],position:[f64;3],size:f32,sprite:usize|{let cell=(position[0].floor()as i32,position[1].floor()as i32,position[2].floor()as i32);let packed=lights.map_or(0,|l|l.particle_light(cell,w.chunks.contains_key(&World::key(cell.0,cell.2))));out+=&format!("P\t{label}\t{kind}\t{i}\t{previous:?}\t{position:?}\t{size}\t{sprite}\t{packed}\n");};if let Some(b)=&self.bubble_visuals{for(i,(p,s))in b.particles.borrow().iter().enumerate(){row("bubble",i,p.previous,p.position,p.size,*s);}}if let Some(b)=&self.splash_visuals{for(i,(p,s))in b.particles.borrow().iter().enumerate(){row("splash",i,p.previous,p.position,p.size,*s);}}out}
    pub unsafe fn qa_splash_texture_readback(&self,source:&[assets::Image])->Result<String,String>{unsafe{use sha2::{Digest,Sha256};let visuals=self.splash_visuals.as_ref().ok_or("Original splash textures unavailable")?;if visuals.sprites.len()!=source.len(){return Err("Splash sprite count mismatch".into())}let mut out=String::new();for(i,(&tex,im))in visuals.sprites.iter().zip(source).enumerate(){let(mut min,mut mag,mut ws,mut wt)=(0,0,0,0);glBindTexture(GL_TEXTURE_2D,tex);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,&mut min);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,&mut mag);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,&mut ws);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,&mut wt);assert_eq!((min,mag,ws,wt),(GL_NEAREST as i32,GL_NEAREST as i32,0x812F,0x812F));let mut actual=vec![0u8;im.rgba.len()];glGetTexImage(GL_TEXTURE_2D,0,GL_RGBA,GL_UNSIGNED_BYTE,actual.as_mut_ptr().cast());if glGetError()!=GL_NO_ERROR||actual!=im.rgba{return Err(format!("Splash texture {i} GPU mismatch"))}out+=&format!("SPLASH_GPU\t{i}\t{}\t{}\t{:X}\n",im.width,im.height,Sha256::digest(&actual));}Ok(out)}}
    pub unsafe fn load_ambient_visuals(&mut self,assets:crate::fluid_ambient::Assets){let sprites=assets.sprites.map(|set|set.iter().map(|im|unsafe{let tex=upload(im);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,0x812F);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,0x812F);tex}).collect());self.ambient_visuals=Some(AmbientVisuals{sprites,provider:std::cell::RefCell::new(crate::wet_effects::independent_effect_rng()),seed:std::cell::RefCell::new(crate::wet_effects::independent_effect_rng()),particles:std::cell::RefCell::new(Vec::new()),world:std::cell::Cell::new(None),events:std::cell::RefCell::new(Vec::new()),hidden:std::cell::Cell::new(false)});}
    // One shared actual source 667x16/32 client sample, block observation first,
    // then fluid and drip with the same client RNG. Simulation RNG never read.
    pub fn tick_client_ambient(&self,w:&World,p:&Player)->Result<Vec<crate::fluid_ambient::Cue>,String>{let Some(a)=&self.ambient_visuals else{self.tick_spore_particles(w,p)?;return Ok(Vec::new())};let Some(s)=&self.spore_visuals else{return Err("Shared source client display sampler missing".into())};if a.world.get()!=Some(w.instance_id){a.world.set(Some(w.instance_id));a.particles.borrow_mut().clear();a.events.borrow_mut().clear();*s.runtime.borrow_mut()=crate::spore_particle::Runtime::new(a.seed.borrow_mut().next_long()as u64);}
      let pp=p.physical_position();let center=(pp[0].floor()as i32,pp[1].floor()as i32,pp[2].floor()as i32);let mut events=Vec::new();let effect_seed=a.seed.borrow_mut().next_long()as u64;s.runtime.borrow_mut().tick_sampled(w,center,p.eye().map(f64::from),s.sprites.each_ref().map(|r|r.len()as u32),Some(effect_seed),|q,effect,sample|crate::fluid_ambient::sampled(w,q,effect,sample,&mut events))?;self.apply_ambient_events(w,p,events)
    }
    fn apply_ambient_events(&self,w:&World,p:&Player,mut events:Vec<crate::fluid_ambient::Event>)->Result<Vec<crate::fluid_ambient::Cue>,String>{use crate::fluid_ambient::{Event,Kind};let a=self.ambient_visuals.as_ref().ok_or("Source ambient visuals missing")?;let eye=p.eye().map(f64::from);let mut particles=a.particles.borrow_mut();let mut pending=Vec::new();let mut cues=Vec::new();let add=|spawn:crate::fluid_ambient::Spawn,pending:&mut Vec<_>|{if (0..3).map(|i|(spawn.pos[i]-eye[i]).powi(2)).sum::<f64>()>1024.{return}if spawn.kind==Kind::Splash{if let Some(b)=&self.splash_visuals{let sprite=b.rng.borrow_mut().bounded(b.sprites.len()as u32)as usize;b.pending.borrow_mut().push((crate::splash_particle::SplashParticle::spawn(crate::wet_effects::BubbleSpawn{pos:spawn.pos,velocity:spawn.velocity},crate::wet_effects::independent_effect_rng()),sprite));}return}let count=a.sprites[crate::fluid_ambient::particle_index(spawn.kind)].len();let selected=if spawn.kind==Kind::Smoke{0}else{a.provider.borrow_mut().bounded(count as u32)as usize};pending.push((crate::fluid_ambient::Particle::spawn(spawn,crate::wet_effects::independent_effect_rng()),selected));};
      for e in &events{match *e{Event::Particle(spawn)=>add(spawn,&mut pending),Event::Sound(cue)=>cues.push(cue)}}for(x,_)in particles.iter_mut(){for spawn in x.tick(w){events.push(Event::Particle(spawn));add(spawn,&mut pending);}}particles.retain(|(x,_)|!x.removed);for entry in pending{let n=particles.len();if n>=16384{continue}if n>=12288{let chance=(16384-n)as f32/4096.;if a.provider.borrow_mut().next_float()>=chance*chance{continue}}particles.push(entry);}*a.events.borrow_mut()=events;Ok(cues)
    }
    pub fn qa_reset_ambient(&self,w:&World,seed:u64){if let(Some(a),Some(s))=(&self.ambient_visuals,&self.spore_visuals){a.world.set(Some(w.instance_id));a.particles.borrow_mut().clear();a.events.borrow_mut().clear();*a.seed.borrow_mut()=crate::weather::LegacyWeatherRng::seeded(seed);*a.provider.borrow_mut()=crate::weather::LegacyWeatherRng::seeded(seed);*s.runtime.borrow_mut()=crate::spore_particle::Runtime::new(seed);}}
    pub fn qa_ambient_sample(&self,w:&World,p:&Player,pos:Pos,effect:&mut crate::farm::FarmRandom,sample:&mut crate::farm::FarmRandom)->Result<Vec<crate::fluid_ambient::Cue>,String>{let mut events=Vec::new();crate::fluid_ambient::sampled(w,pos,effect,sample,&mut events);self.apply_ambient_events(w,p,events)}
    pub fn qa_ambient_hidden(&self,hide:bool){if let Some(a)=&self.ambient_visuals{a.hidden.set(hide)}}
    pub fn qa_ambient_events(&self)->Vec<crate::fluid_ambient::Event>{self.ambient_visuals.as_ref().map_or(Vec::new(),|a|a.events.borrow().clone())}
    pub fn qa_ambient_particle_rows(&self,w:&World,label:&str)->String{let Some(a)=&self.ambient_visuals else{return String::new()};let mut out=String::new();let lights=self.proof_lighting.as_ref();for(i,(x,selected))in a.particles.borrow().iter().enumerate(){let pos=x.position;let cell=(pos[0].floor()as i32,pos[1].floor()as i32,pos[2].floor()as i32);let mut packed=lights.map_or(0,|l|l.particle_light(cell,w.chunks.contains_key(&World::key(cell.0,cell.2))));if x.full_block_light(){packed=(packed&!0xff)|240;}let sprite=x.age_sprite(a.sprites[crate::fluid_ambient::particle_index(x.kind)].len(),*selected);out+=&format!("P\t{label}\t{i}\t{}\t{:?}\t{:?}\t{}\t{}\t{:?}\t{sprite}\t{packed}\t{}\t{}\n",x.kind.key(),x.previous,x.position,x.quad_size(self.spore_partial.get()),x.size,x.color,x.age,x.lifetime);}out}
    pub unsafe fn qa_ambient_texture_readback(&self,source:&crate::fluid_ambient::Assets)->Result<String,String>{unsafe{use sha2::{Digest,Sha256};let v=self.ambient_visuals.as_ref().ok_or("Original fluid ambient sprites absent")?;let mut out=String::new();for (i,(textures,images))in v.sprites.iter().zip(source.sprites.iter()).enumerate(){if textures.len()!=images.len(){return Err("Ambient sprite count mismatch".into())}for (j,(&tex,im))in textures.iter().zip(images).enumerate(){glBindTexture(GL_TEXTURE_2D,tex);let(mut min,mut mag,mut ws,mut wt)=(0,0,0,0);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,&mut min);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,&mut mag);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,&mut ws);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,&mut wt);assert_eq!((min,mag,ws,wt),(GL_NEAREST as i32,GL_NEAREST as i32,0x812F,0x812F));let mut actual=vec![0;im.rgba.len()];glGetTexImage(GL_TEXTURE_2D,0,GL_RGBA,GL_UNSIGNED_BYTE,actual.as_mut_ptr().cast());if glGetError()!=GL_NO_ERROR||actual!=im.rgba{return Err("Ambient sprite actual GPU mismatch".into())}out+=&format!("AMBIENT_GPU\t{i}\t{j}\t{}\t{}\t{:X}\n",im.width,im.height,Sha256::digest(&actual));}}Ok(out)}}
    unsafe fn draw_ambient_particles(&self,w:&World,p:&Player){unsafe{let(Some(a),Some(lights))=(&self.ambient_visuals,&self.proof_lighting)else{return};if a.hidden.get(){return}let particles=a.particles.borrow();if particles.is_empty(){return}let camera=crate::spore_particle::source_camera_quaternion(p.yaw+180.,-p.pitch);let eye=p.eye().map(f64::from);let partial=self.spore_partial.get();glPushMatrix();glLoadIdentity();glRotatef(-p.pitch,1.,0.,0.);glRotatef(p.yaw,0.,1.,0.);glEnable(GL_TEXTURE_2D);glEnable(GL_ALPHA_TEST);glAlphaFunc(GL_GEQUAL,0.1);glDisable(GL_BLEND);glEnable(GL_CULL_FACE);glCullFace(GL_BACK);glFrontFace(GL_CCW);glDepthMask(1);for(m,choice)in particles.iter(){let cell=(m.position[0].floor()as i32,m.position[1].floor()as i32,m.position[2].floor()as i32);let mut packed=lights.particle_light(cell,w.chunks.contains_key(&World::key(cell.0,cell.2)));if m.full_block_light(){packed=(packed&!0xff)|240;}let color=lights.sample_color(packed,255.,255.);glColor4f(color[0]*m.color[0],color[1]*m.color[1],color[2]*m.color[2],m.color[3]);let sprites=&a.sprites[crate::fluid_ambient::particle_index(m.kind)];glBindTexture(GL_TEXTURE_2D,sprites[m.age_sprite(sprites.len(),*choice)]);glBegin(GL_QUADS);for(at,uv)in crate::spore_particle::source_billboard(m.previous,m.position,eye,partial,m.quad_size(partial),camera){glTexCoord2f(uv[0],uv[1]);glVertex3f(at[0],at[1],at[2]);}glEnd();}glColor4f(1.,1.,1.,1.);glAlphaFunc(GL_GREATER,0.5);glDisable(GL_ALPHA_TEST);glDisable(GL_TEXTURE_2D);glDisable(GL_CULL_FACE);glFrontFace(GL_CCW);glPopMatrix();}}
    pub fn reset_spore_particles(&self, seed: u64) {
        if let Some(v) = &self.spore_visuals {
            *v.runtime.borrow_mut() = crate::spore_particle::Runtime::new(seed);
        }
    }
    pub fn tick_spore_particles(&self, w: &World, p: &Player) -> Result<(), String> {
        if let Some(v) = &self.spore_visuals {
            let pp = p.physical_position();
            let center = (
                pp[0].floor() as i32,
                pp[1].floor() as i32,
                pp[2].floor() as i32,
            );
            v.runtime.borrow_mut().tick(
                w,
                center,
                p.eye().map(f64::from),
                v.sprites.each_ref().map(|r| r.len() as u32),
            )?;
        }
        Ok(())
    }
    pub fn set_death_partial(&self,t:f32){self.death_partial.set(t.clamp(0.,1.));}
    pub fn death_projection_proof(&self)->Option<crate::death_camera::ProjectionProof>{self.death_projection.get()}
    pub fn set_spore_partial(&self, t: f32) {
        self.spore_partial.set(t.clamp(0., 1.));
    }
    pub fn spore_particle_stats(&self) -> (usize, usize, [u64; 2], u64) {
        self.spore_visuals
            .as_ref()
            .map(|v| {
                let rt = v.runtime.borrow();
                let air = rt.particles.iter().filter(|p| !p.motion.falling).count();
                (
                    rt.particles.len() - air,
                    air,
                    rt.emitted,
                    rt.sampled_blossoms,
                )
            })
            .unwrap_or((0, 0, [0; 2], 0))
    }
    unsafe fn draw_spore_particles(&self, w: &World, p: &Player) {
        unsafe {
            let (Some(v), Some(lights)) = (&self.spore_visuals, &self.proof_lighting) else {
                return;
            };
            let rt = v.runtime.borrow();
            if rt.particles.is_empty() {
                return;
            }
            let camera_q=crate::spore_particle::source_camera_quaternion(p.yaw+180.,-p.pitch);
            let eye=p.eye().map(f64::from);
            let partial=self.spore_partial.get();
            // Particle extraction is camera-relative; use only camera rotation in the draw matrix.
            glPushMatrix();glLoadIdentity();glRotatef(-p.pitch,1.,0.,0.);glRotatef(p.yaw,0.,1.,0.);
            glEnable(GL_TEXTURE_2D);
            glEnable(GL_ALPHA_TEST);
            glAlphaFunc(GL_GEQUAL, 0.1);
            glDisable(GL_BLEND);
            glEnable(GL_CULL_FACE);glCullFace(GL_BACK);glFrontFace(GL_CCW);
            glDepthMask(1);
            for particle in &rt.particles {
                let m = particle.motion;
                let vertices=crate::spore_particle::source_billboard(m.previous,m.position,eye,partial,m.size,camera_q);
                let cell = (
                    m.position[0].floor() as i32,
                    m.position[1].floor() as i32,
                    m.position[2].floor() as i32,
                );
                let packed =
                    lights.particle_light(cell, w.chunks.contains_key(&World::key(cell.0, cell.2)));
                let color = lights.sample_color(packed, 255., 255.);
                // SingleQuadParticle.extractRotatedQuad packs ARGB.colorFromFloat, flooring channels.
                let tint = crate::spore_particle::SOURCE_COLOR.map(|v| (v * 255.).floor() / 255.);
                glColor4f(
                    tint[0] * color[0],
                    tint[1] * color[1],
                    tint[2] * color[2],
                    1.,
                );
                let kind = usize::from(!m.falling);
                glBindTexture(GL_TEXTURE_2D, v.sprites[kind][particle.sprite]);
                glBegin(GL_QUADS);
                for (at,uv) in vertices {
                    glTexCoord2f(uv[0],uv[1]);
                    glVertex3f(at[0],at[1],at[2]);
                }
                glEnd();
            }
            glColor4f(1., 1., 1., 1.);
            glAlphaFunc(GL_GREATER, 0.5);
            glDisable(GL_ALPHA_TEST);
            glDisable(GL_TEXTURE_2D);
            glDisable(GL_CULL_FACE);glFrontFace(GL_CCW);
            glPopMatrix();
        }
    }
    pub fn set_stack_font(&mut self, font: Option<crate::startup::Font>) {
        self.stack_font = font;
    }
    /// Validate every currently implemented catalogue icon at runtime.
    /// Unknown or absent wide model IDs must not silently appear as oak planks.
    pub fn verify_catalog_icons(&self) -> Result<String, String> {
        let mut out = String::new();
        for &b in &CATALOG {
            let route = if self.flat_models.contains_key(&b) {
                "source_generated".to_owned()
            } else if crate::flat::is_flat(b) {
                return Err(format!("missing generated source icon {b}"));
            } else if b == DANDELION && self.hud.is_some() {
                "source_dandelion_sprite".to_owned()
            } else if let Some(k) = Self::catalog_model_key(b) {
                if !self.models.contains_key(&k) {
                    return Err(format!("missing source icon model {b} {k}"));
                }
                format!("source_geometry:{k}")
            } else if (GRASS..=BEDROCK).contains(&b) || b == SLAB_BOTTOM {
                "legacy_source_block_geometry".to_owned()
            } else {
                return Err(format!("unresolved source catalog icon {b}"));
            };
            out.push_str(&format!("{b}\t{route}\n"));
        }
        Ok(out)
    }
    fn catalog_model_key(b: NativeId) -> Option<String> {
        if b == FENCE {
            Some("item/fence".into())
        } else if b == SNOW_START {
            Some("snow/1".into())
        } else if b == STAIR_START {
            Some("oak_stairs/north/bottom/straight".into())
        } else {
            generic_cube_key(b)
        }
    }

    pub unsafe fn load_ground_catalog(&mut self,assets:BTreeMap<NativeId,assets::GroundItemAsset>)->Result<(),String>{unsafe{
        let mut cache=BTreeMap::<String,u32>::new();for (id,item) in assets{let mut texture_ids=Vec::new();for tex in item.textures{let texture=if let Some(&t)=cache.get(&tex.path){t}else{let t=upload(&tex.image);glBindTexture(GL_TEXTURE_2D,t);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,0x812f);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,0x812f);if let Some(a)=tex.animation{self.ground_animated.push((t,a));}cache.insert(tex.path,t);t};texture_ids.push(texture);}self.ground_models.insert(id,GroundGpuItem{quads:item.quads,texture_ids,tints:item.tints,alpha:item.alpha,transform:item.transform,held:item.held,gui:item.gui,bounds:item.bounds,seed:item.seed});}
        if self.ground_models.len()!=CATALOG.len(){return Err("Original source ground model GPU catalog incomplete".into())}glBindTexture(GL_TEXTURE_2D,self.tex);Ok(())
    }}
    /// Original source geometry and one render phase. One source atlas RenderType groups
    /// translucent item submissions across copies and entities; the native per-sprite GL
    /// storage only affects texture binding, not the source quad order.
    unsafe fn draw_source_ground_phase(&self,p:&Player,drops:&[crate::drops::DropEntity],translucent:bool){unsafe{
        use crate::ground_item_geometry as geom;
        use crate::ground_sort::{Quad,stable_submit_order,ordinary_translucent_order};
        let eye=p.eye();
        let mut submits=Vec::new();
        let mut origins=Vec::new();
        for drop in drops {
            let item=self.ground_models.get(&drop.stack.id).unwrap_or_else(||panic!("Missing initialized source ground item model {}",drop.stack.id));
            if !item.alpha.iter().any(|a|a.1==translucent){continue}
            let (lift,spin)=geom::motion(item.bounds.0[1],drop.body.age as f32,drop.bob);
            let rel: [f32;3]=std::array::from_fn(|i|(drop.body.pos[i]-eye[i]as f64)as f32);
            let cell=geom::light_probe(drop.body.pos);
            let light=self.proof_lighting.as_ref().map(|l|{let(b,s)=l.levels(cell);l.sample_color(crate::lightdata::pack(if drop.fire_ticks>0{15}else{b as u32},s as u32),1.,1.)}).unwrap_or([1.;3]);
            for offset in geom::cluster_offsets(item.seed,drop.stack.damage,drop.stack.count,item.bounds.1[2]-item.bounds.0[2]) {
                origins.push(geom::copy_point(item.transform,[0.;3],offset,lift,spin,rel));
                submits.push((item,rel,lift,spin,offset,light));
            }
        }
        let submit_indices=if translucent{stable_submit_order(&origins)}else{(0..submits.len()).collect()};
        let mut quads=Vec::new();
        for k in submit_indices {let(item,rel,lift,spin,offset,_)=submits[k];
            for(i,q)in item.quads.iter().enumerate(){if item.alpha[i].1!=translucent{continue}
                let xyz=q.pos.map(|v|geom::copy_point(item.transform,v,offset,lift,spin,rel));
                quads.push(Quad{copy:k,face:i,xyz});
            }
        }
        if quads.is_empty(){return}
        let order=ordinary_translucent_order(&quads,translucent&&!self.improved_transparency);
        glPushMatrix();glLoadIdentity();glRotatef(-p.pitch,1.,0.,0.);glRotatef(p.yaw,0.,1.,0.);
        glEnable(GL_ALPHA_TEST);glAlphaFunc(GL_GEQUAL,0.1);glEnable(GL_CULL_FACE);glCullFace(GL_BACK);glFrontFace(GL_CW);
        if translucent{glEnable(GL_BLEND);let ptr=wglGetProcAddress(c"glBlendFuncSeparate".as_ptr().cast()).expect("Original item color/alpha blend");let blend:unsafe extern "system" fn(u32,u32,u32,u32)=std::mem::transmute(ptr);blend(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA,GL_ONE,GL_ONE_MINUS_SRC_ALPHA);}else{glDisable(GL_BLEND);}
        glDepthMask(1);
        for j in order {let q=quads[j];let(item,rel,lift,spin,offset,light)=submits[q.copy];let face=&item.quads[q.face];
            glPushMatrix();glTranslatef(rel[0],rel[1]+lift,rel[2]);glRotatef(spin.to_degrees(),0.,1.,0.);glTranslatef(offset[0],offset[1],offset[2]);
            glBindTexture(GL_TEXTURE_2D,item.texture_ids[face.tile]);let shade=geom::project(face,item.transform,lift,spin).shade;let tint=item.tints[q.face];glColor4f(light[0]*shade*tint[0]as f32/255.,light[1]*shade*tint[1]as f32/255.,light[2]*shade*tint[2]as f32/255.,1.);
            glBegin(GL_QUADS);for i in 0..4{let v=item.transform.point(face.pos[i],false);let uv=face.uv[i];glTexCoord2f(uv[0],uv[1]);glVertex3f(v[0],v[1],v[2]);}glEnd();glPopMatrix();
        }
        glDisable(GL_BLEND);glBlendFunc(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA);glDisable(GL_CULL_FACE);glFrontFace(GL_CCW);glAlphaFunc(GL_GREATER,0.5);glBindTexture(GL_TEXTURE_2D,self.tex);glPopMatrix();
    }}
    // Original entityCutoutCull item FlameFeatureRenderer, not player fire overlay.
    // Two opaque depth-writing cutout quads, pre-translucent. The current ground
    // item meshes and flame share source item-relative position/light.
    unsafe fn draw_source_item_flames(&self,p:&Player,drops:&[crate::drops::DropEntity]){unsafe{
        if self.qa_item_flame_hidden.get()||!drops.iter().any(crate::item_flame::display){return}let(Some(v),Some(l),Some(frame))=(&self.fluid_visuals,&self.proof_lighting,self.atmospheric)else{return};
        let tick=self.qa_fluid_frame.unwrap_or_else(||self.fluid_texture_tick());let tex=[v.item_fire_texture_at(0,tick),v.item_fire_texture_at(1,tick)];
        glPushMatrix();glLoadIdentity();glRotatef(-p.pitch,1.,0.,0.);glRotatef(p.yaw,0.,1.,0.);glEnable(GL_TEXTURE_2D);glDisable(GL_BLEND);glEnable(GL_CULL_FACE);glCullFace(GL_BACK);glFrontFace(GL_CCW);glDepthMask(1);glDepthFunc(GL_LEQUAL);glEnable(GL_ALPHA_TEST);glAlphaFunc(GL_GEQUAL,0.1);glDisable(GL_FOG);
        let shader=&v.item_flame_program;shader.bind();shader.i("colorTex",0);shader.v4("fogColor",frame.color);shader.v4("fogRanges",[frame.ranges.environmental_start,frame.ranges.environmental_end,frame.ranges.distance_start,frame.ranges.distance_end]);
        for d in drops.iter().filter(|d|crate::item_flame::display(d)){let(b,s)=l.levels(crate::ground_item_geometry::light_probe(d.body.pos));let vertices=crate::item_flame::camera_relative(d,p,crate::lightdata::pack(b as u32,s as u32));let light=l.sample_color(vertices[0].packed,1.,1.);let shade=crate::item_flame::source_diffuse(vertices[0].normal);glColor4f(light[0]*shade,light[1]*shade,light[2]*shade,1.);for layer in 0..2{glBindTexture(GL_TEXTURE_2D,tex[layer]);glBegin(GL_QUADS);for a in &vertices[layer*4..layer*4+4]{glTexCoord2f(a.uv[0],a.uv[1]);glVertex3f(a.pos[0],a.pos[1],a.pos[2]);}glEnd();}}
        shader.end();glColor4f(1.,1.,1.,1.);glDisable(GL_CULL_FACE);glFrontFace(GL_CCW);glAlphaFunc(GL_GREATER,0.5);glEnable(GL_FOG);glBindTexture(GL_TEXTURE_2D,self.tex);glPopMatrix();
    }}
    pub fn qa_item_flame_hidden(&self,hidden:bool){self.qa_item_flame_hidden.set(hidden)}
    pub fn qa_item_flame_rows(&self,p:&Player,drops:&[crate::drops::DropEntity],label:&str)->String{let Some(l)=self.proof_lighting.as_ref()else{return String::new()};let mut out=String::new();for(i,d)in drops.iter().enumerate().filter(|(_,d)|crate::item_flame::display(d)){let(b,s)=l.levels(crate::ground_item_geometry::light_probe(d.body.pos));let verts=crate::item_flame::camera_relative(d,p,crate::lightdata::pack(b as u32,s as u32));let color=l.sample_color(verts[0].packed,1.,1.);out+=&format!("ITEM_FLAME\t{label}\t{i}\t{:?}\t{}\t{}\t{}\t{:?}\t{:?}\n",d.body.pos,d.fire_ticks,b,s,color,p.eye());for(j,a)in verts.iter().enumerate(){out+=&format!("ITEM_FLAME_VERTEX\t{label}\t{i}\t{j}\t{}\t{:?}\t{:?}\t{}\t{:?}\n",a.layer,a.pos,a.uv,a.packed,a.normal);}}out}
    pub unsafe fn qa_item_flame_texture_readback(&self)->Result<String,String>{unsafe{use sha2::{Digest,Sha256};let v=self.fluid_visuals.as_ref().ok_or("Original item flame sprite absent")?;let mut out=String::new();for layer in 0..2{let s=if layer==0{&v.item_fire0_sprite}else{&v.fire_sprite};for tick in [0u64,1,15,16,31,32]{let state=s.state(tick);let tex=v.item_fire_texture_at(layer,tick);glBindTexture(GL_TEXTURE_2D,tex);let(mut min,mut mag,mut ws,mut wt)=(0,0,0,0);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,&mut min);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,&mut mag);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,&mut ws);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,&mut wt);assert_eq!((min,mag,ws,wt),(GL_NEAREST as i32,GL_NEAREST as i32,0x812F,0x812F));let expected=&s.frames[state.frame][0];let mut actual=vec![0;expected.len()];glGetTexImage(GL_TEXTURE_2D,0,GL_RGBA,GL_UNSIGNED_BYTE,actual.as_mut_ptr().cast());if glGetError()!=GL_NO_ERROR||actual!=*expected{return Err("Actual source item flame GPU mismatch".into())}out+=&format!("ITEM_FIRE_GPU\t{layer}\t{tick}\t{}\t{}\t{}\t{min}\t{mag}\t{ws}\t{wt}\t{:X}\n",state.frame,s.animation.width,s.animation.height,Sha256::digest(&actual));}}Ok(out)}}
    // Source ordinary entity-shadow material, with exact source fog ramps and view-depth
    // offset. P*(scale*V.xyz,1) = scale*(P*V)+(1-scale)*P.col3; evaluate
    // the equivalent expression using terrain MVP to avoid separate matrix rounding
    // shifting coplanar receiver depth. This standard perspective matrix has only
    // col3.z nonzero. No depth disabling or artificial Y/polygon bias.
    // This is the vanilla core renderer, NOT a shaderpack or OIT implementation.
    pub unsafe fn load_ground_shadow(&mut self,image:Image)->Result<(),String>{unsafe{
        let vs=r#"#version 120
varying vec2 uv;varying vec4 tint;varying float sphere;varying float cylinder;
uniform vec3 cameraPosition;void main(){vec3 p=gl_Vertex.xyz-cameraPosition;float s=1.0-1.0/4096.0;vec4 c=gl_ModelViewProjectionMatrix*gl_Vertex;gl_Position=c*s;gl_Position.z+=gl_ProjectionMatrix[3][2]*(1.0-s);uv=gl_MultiTexCoord0.st;tint=gl_Color;sphere=length(p);cylinder=max(length(p.xz),abs(p.y));}"#;
        let fs=r#"#version 120
uniform sampler2D colorTex;uniform vec4 fogColor;uniform vec4 fogRanges;
varying vec2 uv;varying vec4 tint;varying float sphere;varying float cylinder;
float ramp(float x,float a,float b){if(x<=a)return 0.0;if(x>=b)return 1.0;return (x-a)/(b-a);}
void main(){vec4 color=texture2D(colorTex,clamp(uv,0.0,1.0))*tint;float f=max(ramp(sphere,fogRanges.x,fogRanges.y),ramp(cylinder,fogRanges.z,fogRanges.w));gl_FragColor=vec4(mix(color.rgb,fogColor.rgb,f*fogColor.a),color.a);}"#;
        let shader=crate::fog_gl::CoreProgram::link(vs,fs)?;
        let tex=upload(&image);glBindTexture(GL_TEXTURE_2D,tex);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,0x812f);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,0x812f);glBindTexture(GL_TEXTURE_2D,self.tex);
        self.ground_shadow=Some((tex,shader,crate::shadow_support::ShadowProfiles::installed()?));Ok(())
    }}
    pub fn set_ground_shadows(&mut self,enable:bool){self.ground_shadows_enabled=enable;}
    pub fn source_ground_shadow_fog(&self)->Option<crate::atmosphere::AtmosphericFrame>{self.atmospheric}
    pub fn source_ground_shadow_pieces(&self,w:&World,p:&Player,drop:&crate::drops::DropEntity)->Vec<crate::shadow_geometry::ShadowPiece>{
        use crate::shadow_geometry::{self as src,Support};
        let Some(l)=&self.proof_lighting else{return Vec::new()};
        let Some((_,_,profiles))=&self.ground_shadow else{return Vec::new()};
        let eye=p.eye();let pos=drop.body.pos;
        let distance_sq=(0..3).map(|i|{let d=pos[i]-eye[i]as f64;d*d}).sum::<f64>();
        let (rain,thunder)=w.weather.sample(1.);
        let dark=crate::environment::installed_gameplay_sky().and_then(|sky|sky.darken(0,w.clock.total,rain,thunder)).expect("Original Overworld raw sky lighting profile");
        // Native normal worlds are Overworld only: original dimension_type ambient_light=0.
        src::pieces(pos,distance_sq,0.,self.ground_shadows_enabled,false,|at,below|{
            let at=(at[0],at[1],at[2]);let below=(below[0],below[1],below[2]);
            let (block,sky)=l.levels(at);
            let eligible=profiles.supports(w,below).unwrap_or_else(||panic!("Missing original shadow support state {:?} at {below:?}",crate::palette::client_effective_state(w,below,w.client_render_get(below.0,below.1,below.2))));
            Support{visible:eligible,collision_full:eligible,shape:eligible.then_some(([0.;3],[1.;3])),raw_brightness:block.max(sky.saturating_sub(dark))}
        })
    }
    unsafe fn draw_source_ground_shadows(&self,w:&World,p:&Player,drops:&[crate::drops::DropEntity]){unsafe{
        // Improved transparency entity OIT remains separate, not falsely substituted with ordinary blending.
        if self.improved_transparency || !self.ground_shadows_enabled{return}
        let Some((tex,shader,_))=&self.ground_shadow else{return};let Some(frame)=self.atmospheric else{return};
        let eye=p.eye();glPushMatrix();glLoadIdentity();glRotatef(-p.pitch,1.,0.,0.);glRotatef(p.yaw,0.,1.,0.);glTranslatef(-eye[0],-eye[1],-eye[2]);
        glDisable(GL_FOG);glDisable(GL_ALPHA_TEST);glEnable(GL_BLEND);glEnable(GL_CULL_FACE);glCullFace(GL_BACK);glFrontFace(GL_CCW);glDepthMask(0);glDepthFunc(GL_LEQUAL);
        let ptr=wglGetProcAddress(c"glBlendFuncSeparate".as_ptr().cast()).expect("Original shadow color/alpha blend");let blend:unsafe extern "system" fn(u32,u32,u32,u32)=std::mem::transmute(ptr);blend(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA,GL_ONE,GL_ONE_MINUS_SRC_ALPHA);
        shader.bind();shader.i("colorTex",0);shader.v3("cameraPosition",eye);shader.v4("fogColor",frame.color);shader.v4("fogRanges",[frame.ranges.environmental_start,frame.ranges.environmental_end,frame.ranges.distance_start,frame.ranges.distance_end]);glBindTexture(GL_TEXTURE_2D,*tex);
        for drop in drops{for piece in self.source_ground_shadow_pieces(w,p,drop){glColor4f(1.,1.,1.,piece.alpha as f32/255.);glBegin(GL_QUADS);for v in piece.vertices{glTexCoord2f(v.uv[0],v.uv[1]);let world:[f32;3]=std::array::from_fn(|i|(drop.body.pos[i]+v.pos[i]as f64)as f32);glVertex3f(world[0],world[1],world[2]);}glEnd();}}
        shader.end();glDepthMask(1);glDisable(GL_BLEND);glBlendFunc(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA);glDisable(GL_CULL_FACE);glFrontFace(GL_CCW);glEnable(GL_ALPHA_TEST);glEnable(GL_FOG);glBindTexture(GL_TEXTURE_2D,self.tex);glPopMatrix();
    }}
    pub fn source_ground_model_count(&self)->usize{self.ground_models.len()}
    pub fn source_ground_probe(&self,body:&crate::drops::DropEntity)->Option<((u8,u8),[f32;3])>{let l=self.proof_lighting.as_ref()?;let c=crate::ground_item_geometry::light_probe(body.body.pos);let(b,s)=l.levels(c);Some(((b,s),l.sample_color(crate::lightdata::pack(if body.fire_ticks>0{15}else{b as u32},s as u32),1.,1.)))}
    unsafe fn update_ground_tick(&self,tick:u64){if self.ground_tick.get()==Some(tick){return}self.ground_tick.set(Some(tick));unsafe{glPixelStorei(GL_UNPACK_ALIGNMENT,1);for (tex,a) in &self.ground_animated{let rgba=a.interpolated_rgba(tick);glBindTexture(GL_TEXTURE_2D,*tex);glTexSubImage2D(GL_TEXTURE_2D,0,0,0,a.width as i32,a.height as i32,GL_RGBA,GL_UNSIGNED_BYTE,rgba.as_ptr().cast());}glBindTexture(GL_TEXTURE_2D,self.tex);}}
    pub unsafe fn load_flat(&mut self, assets: &[crate::flat::FlatAsset]) {
        unsafe {
            for a in assets {
                self.flat_models
                    .insert(a.id, (upload(&a.image), a.quads.clone(), a.ground_scale));
                self.flat_ground.insert(a.id, a.ground_translation);
            }
        }
    }
    pub unsafe fn load_cracks(&mut self, images: &[Image; 10]) {
        unsafe {
            self.cracks = Some(images.each_ref().map(|img| {
                let t = upload(img);
                glBindTexture(GL_TEXTURE_2D, t);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_REPEAT as i32);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT as i32);
                t
            }));
        }
    }
    pub fn set_crack_stage(&mut self, stage: Option<(Pos, u8)>) {
        self.crack_stage = stage;
    }
    pub fn set_drop_fixture(&mut self, body: Option<crate::drops::DropBody>) {
        self.drop_fixture = body;
    }
    pub fn set_qa_atlas_tick(&self, tick: Option<u64>) {
        self.qa_atlas_tick.set(tick);
    }
    pub fn source_animated_atlas_tiles(&self) -> usize {
        self.animated_atlas.len()
    }
    unsafe fn update_atlas_tick(&self, tick: u64) {
        if self.atlas_tick.get() == Some(tick) {
            return;
        }
        self.atlas_tick.set(Some(tick));
        unsafe {
            glBindTexture(GL_TEXTURE_2D, self.tex);
            glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
            for tile in &self.animated_atlas {
                let rgba = tile.rgba(tick);
                glTexSubImage2D(
                    GL_TEXTURE_2D,
                    0,
                    (tile.tile * tile.size) as i32,
                    0,
                    tile.size as i32,
                    tile.size as i32,
                    GL_RGBA,
                    GL_UNSIGNED_BYTE,
                    rgba.as_ptr().cast(),
                );
            }
        }
    }
    pub unsafe fn draw_without_hud(&self, w: &World, p: &Player, width: i32, height: i32) {
        self.qa_actual_fluid_frame.set(None);
        // A render-only camera copy; game actor and saved inventory/position remain untouched.
        let mut camera=*p;
        if p.health<=0.{let eye=p.death_camera_eye(self.death_partial.get());let height=p.camera_eye_override.unwrap_or(p.pose.eye()) as f64;
            camera.x=eye[0] as f32;camera.y=(eye[1]-height) as f32;camera.z=eye[2] as f32;
            camera.camera_eye_override=Some(eye[1] as f32-camera.y);camera.motion_position=None;}
        let p=&camera;
        unsafe {
            // Source custom interpolated sprites update before terrain passes
            // so actual per-mip GPU animation does not interrupt OIT/fog.
            if let Some(v)=self.fluid_visuals.as_ref(){if v.interpolation.is_some(){v.textures_at(self.qa_fluid_frame.unwrap_or(self.fluid_texture_tick()));}}
            self.update_atlas_tick(self.qa_atlas_tick.get().unwrap_or(w.clock.game_time as u64));
            self.update_ground_tick(self.qa_atlas_tick.get().unwrap_or(w.clock.game_time as u64));
            let (width, height) = (width.max(1), height.max(1));
            glEnable(GL_DEPTH_TEST);
            glDepthFunc(GL_LEQUAL);
            glDepthMask(1);
            glDisable(GL_BLEND);
            glViewport(0, 0, width, height);
            let frame = self.atmospheric;
            self.oit_last.set(false);
            *self.oit_error.borrow_mut() = None;
            let oit = self
                .oit_gl
                .as_ref()
                .filter(|_| self.improved_transparency && frame.is_some());
            let bg = frame
                .map(|f| [f.color[0], f.color[1], f.color[2]])
                .or_else(|| self.proof_sky.map(|s| s.sky))
                .unwrap_or([0.51, 0.73, 0.94]);
            glClearColor(bg[0], bg[1], bg[2], 1.);
            let fog = self
                .proof_sky
                .map(|s| [s.fog[0], s.fog[1], s.fog[2], 1.])
                .unwrap_or([0.51, 0.73, 0.94, 1.]);
            glFogfv(GL_FOG_COLOR, fog.as_ptr());
            glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
            glMatrixMode(GL_PROJECTION);
            glLoadIdentity();
            let dead=p.health<=0.;let partial=self.death_partial.get();
            // Source dry death FOV default effect strength=1; source Camera fluid classification and
            // configurable accessibility settings are distinct, not guessed from gameplay immersion.
            let in_fluid=matches!(self.medium,crate::fluid_fog::Medium::Water|crate::fluid_fog::Medium::Lava);
            let effective_fov=if dead||in_fluid{crate::death_camera::source_fov(self.fov as f32,dead,p.death_view.death_time,partial,1.,in_fluid)}else{self.fov as f32};
            let source_void_hurt=!dead&&p.void_damage.hurt>0&&p.death_view.hurt_time>0;let camera_effect=if dead||source_void_hurt{crate::death_camera::effect(dead,p.death_view.death_time,p.death_view.hurt_time,p.death_view.hurt_duration,p.death_view.hurt_dir,partial,1.)}else{crate::death_camera::IDENTITY};
            let effect_active=camera_effect!=crate::death_camera::IDENTITY;
            let top = 0.1 * ((if dead||in_fluid{effective_fov as f64}else{self.fov}).to_radians() / 2.0).tan();
            let right = top * width as f64 / height as f64;
            let projection = crate::cloud::source_gl_projection(
                3,
                self.cloud_range,
                effective_fov,
                width,
                height,
            );
            if frame.is_some() || self.clouds.as_ref().is_some_and(|c| c.position.is_some()) {
                // Preserve original projection in the classic vanilla cloud path.
                // RenderPearl reversed depth is complemented for the native GL convention.
                glLoadMatrixf(projection.as_ptr());
            } else {
                glFrustum(-right, right, -top, top, 0.1, 64.0);
            }
            // Source GameRenderer projection P.mul(bobHurtPose), before the view rotation.
            // Keep the old living path byte-for-byte: no effect matrix multiply when inactive.
            if dead||source_void_hurt{
                let mut base=[0.;16];glGetFloatv(GL_PROJECTION_MATRIX,base.as_mut_ptr());
                if effect_active{glMultMatrixf(camera_effect.as_ptr());}
                let mut actual=[0.;16];glGetFloatv(GL_PROJECTION_MATRIX,actual.as_mut_ptr());
                self.death_projection.set(Some(crate::death_camera::ProjectionProof{death_time:p.death_view.death_time,hurt_time:p.death_view.hurt_time,partial,effective_fov,roll:crate::death_camera::death_roll(dead,p.death_view.death_time,partial),base,effect:camera_effect,actual,eye:p.eye()}));
            }else{self.death_projection.set(None);}
            glMatrixMode(GL_MODELVIEW);
            glLoadIdentity();
            glRotatef(-p.pitch, 1.0, 0.0, 0.0);
            glRotatef(p.yaw, 0.0, 1.0, 0.0);
            if let Some(sky)=self.proof_sky.filter(|_|!matches!(self.medium,crate::fluid_fog::Medium::Lava|crate::fluid_fog::Medium::PowderSnow)){
                if let (Some(f), Some(gl)) = (frame, &self.fog_gl) {
                    gl.sky_disc(f, sky.sky);
                }
                self.draw_celestials(sky);
                if let (Some(f), Some(gl)) = (frame, &self.fog_gl) {
                    gl.sky_occluder(f, projection, p.pitch, p.yaw, camera_effect);
                }
            }
            if let (Some(_),Some(gl))=(frame,&self.fog_gl){if self.improved_fog{gl.capture_sky(width,height);}}
            let mut cloud_oit = None;
            let mut active_oit = None;
            if let Some(oit) = oit {
                // Original LevelRenderer draws cloud color and depth separately before terrain
                // when improved transparency is enabled.
                match oit.cloud_begin(width, height) {
                    Ok(()) => {
                        if !self.cloud_qa_hidden {
                            if let (Some(c), Some(gl)) = (&self.clouds, &self.cloud_gl) {
                                gl.render(c, p.pitch, p.yaw);
                            }
                        }
                        oit.cloud_end();
                        cloud_oit = oit.cloud_textures();
                        active_oit = Some(oit);
                    }
                    Err(e) => {
                        *self.oit_error.borrow_mut() =
                            Some(format!("Native source OIT framebuffer unavailable: {e}"));
                        oit.cloud_end();
                    }
                }
            }
            let eye = p.eye();
            glTranslatef(-eye[0], -eye[1], -eye[2]);
            glEnable(GL_FOG);
            glEnable(GL_ALPHA_TEST);
            glAlphaFunc(GL_GREATER, 0.5);
            glEnable(GL_TEXTURE_2D);
            glBindTexture(GL_TEXTURE_2D, self.tex);
            if let (Some(f), Some(gl)) = (frame, &self.fog_gl) {
                gl.terrain_begin(f, eye, self.improved_fog, cloud_oit);
            }
            // Native terrain quads are wound clockwise as seen from the exterior.
            // Source terrain pipeline culls back faces, especially opposite coplanar cross faces.
            glEnable(GL_CULL_FACE);
            glCullFace(GL_BACK);
            glFrontFace(GL_CW);
            glEnableClientState(GL_VERTEX_ARRAY);
            glEnableClientState(GL_TEXTURE_COORD_ARRAY);
            glEnableClientState(GL_COLOR_ARRAY);
            let stride = std::mem::size_of::<Vertex>() as i32;
            let section_order=self.source_section_draw_order(w,eye);
            for &(k,i) in &section_order { let(a,b)=self.section_ranges[&k][i].solid;let m=&self.mesh[&k][a..b];
                if m.is_empty() {
                    continue;
                }
                let first = m.as_ptr();
                glVertexPointer(3, GL_FLOAT, stride, (&(*first).pos).as_ptr().cast());
                glTexCoordPointer(2, GL_FLOAT, stride, (&(*first).uv).as_ptr().cast());
                glColorPointer(3, GL_FLOAT, stride, (&(*first).light).as_ptr().cast());
                glDrawArrays(GL_TRIANGLES, 0, m.len() as i32);
            }
            if self.leaf_tex != 0 {
                glBindTexture(GL_TEXTURE_2D, self.leaf_tex);
                if let (Some(_), Some(gl)) = (frame, &self.fog_gl) {
                    gl.source_leaf_sampling(Some(self.leaf_pixel_size));
                }
                glAlphaFunc(GL_GEQUAL, 0.5);
                for &(k,i) in &section_order {let(a,b)=self.section_ranges[&k][i].sampled;let m=&self.leaf_mesh[&k][a..b];
                    if m.is_empty() {
                        continue;
                    }
                    let first = m.as_ptr();
                    glVertexPointer(3, GL_FLOAT, stride, (&(*first).pos).as_ptr().cast());
                    glTexCoordPointer(2, GL_FLOAT, stride, (&(*first).uv).as_ptr().cast());
                    glColorPointer(3, GL_FLOAT, stride, (&(*first).light).as_ptr().cast());
                    glDrawArrays(GL_TRIANGLES, 0, m.len() as i32);
                }
                glAlphaFunc(GL_GREATER, 0.5);
                if let (Some(_), Some(gl)) = (frame, &self.fog_gl) {
                    gl.source_leaf_sampling(None);
                }
                glBindTexture(GL_TEXTURE_2D, self.tex);
            }
            for (key, at) in &self.showcase {
                if let Some(model) = self.models.get(key) {
                    for q in model {
                        if let Some(f) = q.cull_face {
                            let n = NORMALS[f];
                            let b = w.client_render_get(at.0 + n[0], at.1 + n[1], at.2 + n[2]);
                            if b != AIR && !crate::oak_leaves::is_leaf(b) {
                                continue;
                            }
                        }
                        glColor3f(q.shade, q.shade, q.shade);
                        glBegin(GL_QUADS);
                        for i in 0..4 {
                            let v = q.pos[i];
                            let uv = q.uv[i];
                            glTexCoord2f(
                                (q.tile as f32 + uv[0].clamp(0.001, 0.999)) / self.tiles as f32,
                                uv[1].clamp(0.001, 0.999),
                            );
                            glVertex3f(at.0 as f32 + v[0], at.1 as f32 + v[1], at.2 as f32 + v[2]);
                        }
                        glEnd();
                    }
                }
            }
            if let (Some(_), Some(gl)) = (frame, &self.fog_gl) {
                gl.terrain_end();
                glEnable(GL_FOG);
            }
            glDisableClientState(GL_VERTEX_ARRAY);
            glDisableClientState(GL_TEXTURE_COORD_ARRAY);
            glDisableClientState(GL_COLOR_ARRAY);
            glDisable(GL_CULL_FACE);
            glFrontFace(GL_CCW);
            if let (Some(tex), Some((at, stage))) = (&self.cracks, self.crack_stage) {
                let b = w.client_render_get(at.0, at.1, at.2);
                let noncube = crate::pointed::profile(b).is_some()
                    || slab_model(b).is_some()
                    || stair_state(b).is_some()
                    || b == SHORT_GRASS
                    || b == crate::fern::FERN
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_large(b);
                let model = if noncube {
                    w.client_model_key(at, b).and_then(|key| {
                        if let Some(weights) = self.weights.get(&key) {
                            self.models
                                .get(&format!("{key}/weighted/{}", weighted_variant(at, weights)))
                        } else {
                            self.models.get(&key)
                        }
                    })
                } else {
                    None
                };
                let cube = b <= BEDROCK && b != AIR || generic_cube_key(b).is_some();
                if stage < 10 && (model.is_some() || cube && !noncube) {
                    // Original ordinary crumbling pipeline: cull back faces,
                    // reverse-depth GEQUAL/write off translated to our LEQUAL,
                    // RGB DST_COLOR/SRC_COLOR and alpha ONE/ZERO.
                    // OIT crumbling variants remain independent future scope.
                    glEnable(GL_TEXTURE_2D);
                    glEnable(GL_BLEND);
                    let blend = wglGetProcAddress(c"glBlendFuncSeparate".as_ptr().cast())
                        .expect("OpenGL separate blend required for source crumbling pipeline");
                    let blend: unsafe extern "system" fn(u32, u32, u32, u32) =
                        std::mem::transmute(blend);
                    blend(GL_DST_COLOR, GL_SRC_COLOR, GL_ONE, GL_ZERO);
                    glDepthFunc(GL_LEQUAL);
                    glDepthMask(0);
                    glEnable(GL_CULL_FACE);
                    glCullFace(GL_BACK);
                    glFrontFace(GL_CW);
                    glEnable(GL_POLYGON_OFFSET_FILL);
                    glPolygonOffset(-1., -10.);
                    glEnable(GL_ALPHA_TEST);
                    glAlphaFunc(GL_GEQUAL, 0.1);
                    glColor4f(1., 1., 1., 1.);
                    glBindTexture(GL_TEXTURE_2D, tex[stage as usize]);
                    let shift = source_model_offset(b, at).map(|v| v as f32);
                    // Actual baked model, no neighbor-face suppression. Decal UV
                    // uses baked source cardinal and local position, NOT offset.
                    let draw = |pos: [[f32; 3]; 4], n: [i32; 3]| {
                        glBegin(GL_QUADS);
                        for v in pos {
                            let [u, t] = crate::mining::crack_uv(n, v);
                            glTexCoord2f(u, t);
                            glVertex3f(
                                at.0 as f32 + v[0] + shift[0],
                                at.1 as f32 + v[1] + shift[1],
                                at.2 as f32 + v[2] + shift[2],
                            );
                        }
                        glEnd();
                    };
                    if let Some(model) = model {
                        for q in model {
                            draw(q.pos, NORMALS[assets::decal_face(q.pos)]);
                        }
                    } else {
                        for f in 0..6 {
                            draw(FACES[f], NORMALS[f]);
                        }
                    }
                    glDisable(GL_POLYGON_OFFSET_FILL);
                    glDepthMask(1);
                    glDisable(GL_CULL_FACE);
                    glFrontFace(GL_CCW);
                    glDisable(GL_BLEND);
                    glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
                    glAlphaFunc(GL_GREATER, 0.5);
                    glBindTexture(GL_TEXTURE_2D, self.tex);
                }
            }
            for b in &w.falling.bodies {
                glPushMatrix();
                glTranslatef(b.x as f32, b.y as f32, b.z as f32);
                glBindTexture(GL_TEXTURE_2D, self.tex);
                if let Some(model) = generic_cube_key(b.b)
                    .or_else(|| crate::pointed::profile(b.b).map(crate::pointed::key))
                    .as_ref()
                    .and_then(|key| self.models.get(key))
                {
                    for q in model {
                        glColor3f(q.shade, q.shade, q.shade);
                        glBegin(GL_QUADS);
                        for i in 0..4 {
                            let v = q.pos[i];
                            let uv = q.uv[i];
                            glTexCoord2f(
                                (q.tile as f32 + uv[0].clamp(0.001, 0.999)) / self.tiles as f32,
                                uv[1],
                            );
                            glVertex3f(v[0], v[1], v[2]);
                        }
                        glEnd();
                    }
                } else if b.b <= BEDROCK {
                    for f in 0..6 {
                        let shade = [0.65, 0.65, 1., 0.5, 0.82, 0.82][f];
                        glColor3f(shade, shade, shade);
                        glBegin(GL_QUADS);
                        for v in FACES[f] {
                            let [u, t] = assets::uv(f, v, self.faces[b.b as usize][f], self.tiles);
                            glTexCoord2f(u, t);
                            glVertex3f(v[0], v[1], v[2]);
                        }
                        glEnd();
                    }
                }
                glPopMatrix();
            }
            // Isolated dirt item QA: source cube model, ground scale .25, minY corrected
            // by source ItemEntityRenderer to hover .0625 plus sin(age/10 + bob)*.1+.1.
            let fixture = self.drop_fixture.map(|body| crate::drops::DropEntity {
                body,
                stack: ItemStack::new(DIRT, 1),
                bob: 0.,
                health: 5,
                fire_ticks: 0,
                tick_count: 0,
                water_entry:Default::default(),water_effect_random:None,extinguish_sound_cooldown:0,
            });
            // Original ordinary phase: solid item quads precede all translucent item quads.
            // Prototype legacy path remains only when no source catalog was loaded.
            if !self.ground_models.is_empty() {
                let drops=w.drops.iter().copied().chain(fixture).collect::<Vec<_>>();
                self.draw_source_ground_phase(p,&drops,false);
                self.draw_source_item_flames(p,&drops);
                self.draw_source_ground_shadows(w,p,&drops);
                self.draw_source_ground_phase(p,&drops,true);
            }
            for drop in w.drops.iter().copied().chain(fixture).filter(|_|self.ground_models.is_empty()) {
                let body = drop.body;
                let age = body.age as f32;
                let bob = drop.bob;
                if let Some((tex, quads, scale)) = self.flat_models.get(&drop.stack.id) {
                    let lift = (age / 10. + bob).sin() * 0.1 + 0.1 + 0.0625 + scale[1] * 0.5;
                    glPushMatrix();
                    glTranslatef(
                        body.pos[0] as f32,
                        body.pos[1] as f32 + lift,
                        body.pos[2] as f32,
                    );
                    glRotatef((age / 20. + bob).to_degrees(), 0., 1., 0.);
                    glBindTexture(GL_TEXTURE_2D, *tex);
                    glEnable(GL_ALPHA_TEST);
                    glAlphaFunc(GL_GEQUAL, 0.1);
                    glColor4f(1., 1., 1., 1.);
                    for offset in crate::flat::offsets(drop.stack, scale[2] / 16.) {
                        glPushMatrix();
                        glTranslatef(offset[0], offset[1], offset[2]);
                        glScalef(scale[0], scale[1], scale[2]);
                        glTranslatef(-0.5, -0.5, -0.5);
                        for q in quads {
                            glBegin(GL_QUADS);
                            for v in q.v {
                                glTexCoord2f(v[3], v[4]);
                                glVertex3f(v[0], v[1], v[2]);
                            }
                            glEnd();
                        }
                        glPopMatrix();
                    }
                    glAlphaFunc(GL_GREATER, 0.5);
                    glBindTexture(GL_TEXTURE_2D, self.tex);
                    glPopMatrix();
                    continue;
                }

                let lift = (age / 10. + bob).sin() * 0.1 + 0.1 + 0.0625 + 0.125;
                glPushMatrix();
                glTranslatef(
                    body.pos[0] as f32,
                    body.pos[1] as f32 + lift,
                    body.pos[2] as f32,
                );
                glRotatef((age / 20. + bob).to_degrees(), 0., 1., 0.);
                for offset in crate::drops::cluster_offsets(drop.stack.id, drop.stack.count) {
                    glPushMatrix();
                    glTranslatef(offset[0], offset[1], offset[2]);
                    glScalef(0.25, 0.25, 0.25);
                    glTranslatef(-0.5, -0.5, -0.5);
                    glBindTexture(GL_TEXTURE_2D, self.tex);
                    if let Some(model) = (if drop.stack.id == SNOW_START {
                        Some("snow/1".into())
                    } else {
                        generic_cube_key(drop.stack.id)
                    })
                    .as_ref()
                    .and_then(|key| self.models.get(key))
                    {
                        for q in model {
                            glColor3f(q.shade, q.shade, q.shade);
                            glBegin(GL_QUADS);
                            for i in 0..4 {
                                let v = q.pos[i];
                                let uv = q.uv[i];
                                glTexCoord2f(
                                    (q.tile as f32 + uv[0].clamp(0.001, 0.999)) / self.tiles as f32,
                                    uv[1],
                                );
                                glVertex3f(v[0], v[1], v[2]);
                            }
                            glEnd();
                        }
                    } else if drop.stack.id <= BEDROCK {
                        for f in 0..6 {
                            let shade = [0.65, 0.65, 1., 0.5, 0.82, 0.82][f];
                            glColor3f(shade, shade, shade);
                            glBegin(GL_QUADS);
                            for v in FACES[f] {
                                let [u, t] = assets::uv(
                                    f,
                                    v,
                                    self.faces[drop.stack.id as usize][f],
                                    self.tiles,
                                );
                                glTexCoord2f(u, t);
                                glVertex3f(v[0], v[1], v[2]);
                            }
                            glEnd();
                        }
                    }
                    glPopMatrix();
                }
                glPopMatrix();
            }
            // Source ThrownItemRenderer: camera-facing ground display transform.
            if let Some((tex, quads, scale)) = self.flat_models.get(&SNOWBALL) {
                if let Some(translation) = self.flat_ground.get(&SNOWBALL) {
                    let eye = p.eye();
                    for ball in &w.snowballs {
                        let d2 = (0..3).map(|i| (ball.pos[i] - eye[i] as f64).powi(2)).sum();
                        if !ball.visible(d2) {
                            continue;
                        }
                        let color = self
                            .proof_lighting
                            .as_ref()
                            .map(|l| {
                                let (b, s) = l.levels(ball.light_probe());
                                l.sample_color(crate::lightdata::pack(b as u32, s as u32), 1., 1.)
                            })
                            .unwrap_or([1.; 3]);
                        glPushMatrix();
                        glTranslatef(ball.pos[0] as f32, ball.pos[1] as f32, ball.pos[2] as f32);
                        glRotatef(-p.yaw, 0., 1., 0.);
                        glRotatef(p.pitch, 1., 0., 0.);
                        glTranslatef(translation[0], translation[1], translation[2]);
                        glScalef(scale[0], scale[1], scale[2]);
                        glTranslatef(-0.5, -0.5, -0.5);
                        glBindTexture(GL_TEXTURE_2D, *tex);
                        glEnable(GL_TEXTURE_2D);
                        glEnable(GL_ALPHA_TEST);
                        glAlphaFunc(GL_GEQUAL, 0.1);
                        glColor3f(color[0], color[1], color[2]);
                        for q in quads {
                            glBegin(GL_QUADS);
                            for v in q.v {
                                glTexCoord2f(v[3], v[4]);
                                glVertex3f(v[0], v[1], v[2]);
                            }
                            glEnd();
                        }
                        glAlphaFunc(GL_GREATER, 0.5);
                        glBindTexture(GL_TEXTURE_2D, self.tex);
                        glPopMatrix();
                    }
                }
            }
            // Source SingleQuadParticle opaque layer before transparent contributors:
            // ordinary texture sampling, original lightmap color and alpha >= .1, source standard fog.
            if self
                .spore_visuals
                .as_ref()
                .is_some_and(|v| !v.runtime.borrow().particles.is_empty()) || self.bubble_stats().0>0 || self.splash_stats().0>0 || self.ambient_visuals.as_ref().is_some_and(|v|!v.particles.borrow().is_empty())
            {
                if let (Some(f), Some(gl)) = (frame, &self.fog_gl) {
                    gl.terrain_begin(f, [0.,0.,0.], false, None);
                }
                self.draw_spore_particles(w, p);
                self.draw_bubbles(w,p);
        self.draw_splashes(w,p); self.draw_ambient_particles(w,p);
                if let (Some(_), Some(gl)) = (frame, &self.fog_gl) {
                    gl.terrain_end();
                }
            }
            glDisable(GL_ALPHA_TEST);
            glDisable(GL_TEXTURE_2D);
            glDisable(GL_FOG);
            if let (Some(oit), Some(frame), Some(fog)) = (active_oit, frame, &self.fog_gl) {
                // Prepare fluid geometry once for all stages; lava goes through opaque terrain
                // before copying its final opaque depth for the order-independent water passes.
                let mut fluid = None;
                if let Some(visuals) = self.fluid_visuals.as_ref() {
                    let faces = self.live_fluid_geometry(w, p);
                    if !faces.is_empty() {
                        let tick=self.qa_fluid_frame.unwrap_or(self.fluid_texture_tick());
                        self.qa_actual_fluid_frame.set(Some(tick));fluid = Some(Self::prepare_fluid_draw(visuals, faces, p, tick, false, Some(w), self.proof_lighting.as_ref()));
                    }
                }
                if let Some(f) = fluid.as_ref() {
                    fog.terrain_begin(frame, eye, self.improved_fog, cloud_oit);
                    f.draw(Some(false), true, |size|fog.source_leaf_sampling(size));
                    fog.terrain_end();
                }
                use crate::oit_gl::Phase;
                oit.start_bounds();
                for phase in [Phase::Bounds, Phase::Transmittance, Phase::Accumulate] {
                    match phase {
                        Phase::Bounds => {}
                        Phase::Transmittance => oit.begin_transmittance(projection),
                        Phase::Accumulate => oit.begin_accumulate(),
                    }
                    if let Some(f) = fluid.as_ref() {
                        oit.begin_geometry(
                            phase,
                            projection,
                            frame,
                            eye,
                            false,
                            fog.sky_texture(),
                            self.improved_fog,
                        );
                        f.draw(Some(true), false, |size|oit.source_fluid_sampling(phase,size));
                        oit.end_geometry(phase);
                    }
                    if self.ice_translucent_stats() > 0 {
                        oit.begin_geometry(
                            phase,
                            projection,
                            frame,
                            eye,
                            false,
                            fog.sky_texture(),
                            self.improved_fog,
                        );
                        self.draw_ice_translucent(eye, false,&section_order);
                        oit.end_geometry(phase);
                    }
                    oit.begin_geometry(
                        phase,
                        projection,
                        frame,
                        [0.; 3],
                        true,
                        fog.sky_texture(),
                        false,
                    );
                    self.draw_weather(eye, false);
                    oit.end_geometry(phase);
                    oit.draw_cloud_layer(phase, projection);
                }
                oit.finish(projection);
                self.oit_last.set(true);
                glDisable(GL_TEXTURE_2D);
                glDisable(GL_FOG);
                glColor4f(1., 1., 1., 1.);
            } else {
                let mut fluid=None;
                if let Some(visuals)=self.fluid_visuals.as_ref(){let faces=self.live_fluid_geometry(w,p);if !faces.is_empty(){let tick=self.qa_fluid_frame.unwrap_or(self.fluid_texture_tick());self.qa_actual_fluid_frame.set(Some(tick));fluid=Some(Self::prepare_fluid_draw(visuals,faces,p,tick,false,Some(w),self.proof_lighting.as_ref()));}}
                if let (Some(f),Some(gl))=(frame,&self.fog_gl){gl.terrain_begin(f,eye,self.improved_fog,cloud_oit);}
                let set_sampler=|size|{if let (Some(_),Some(gl))=(frame,&self.fog_gl){gl.source_leaf_sampling(size);}};
                if let Some(f)=&fluid{f.draw(Some(false),true,set_sampler);}
                self.draw_classic_mixed(w,p,fluid.as_ref(),&section_order,set_sampler);
                if let (Some(_),Some(gl))=(frame,&self.fog_gl){gl.terrain_end();}
                // Source executeClassicTransparency draws clouds after translucent
                // terrain/features and before weather, with opaque depth intact.
                if !self.cloud_qa_hidden {
                    if let (Some(c), Some(gl)) = (&self.clouds, &self.cloud_gl) {
                        gl.render(c, p.pitch, p.yaw);
                    }
                }
                self.draw_weather(eye, true);
            }
            if let Some((pos, _)) = w.ray(eye, p.direction(), 5.0) {
                let (x, y, z) = (pos.0 as f32, pos.1 as f32, pos.2 as f32);
                glColor3f(0.08, 0.08, 0.10);
                glLineWidth(2.0);
                glBegin(GL_LINES);
                let block = w.client_render_get(pos.0, pos.1, pos.2);
                if crate::wet_fence_stairs::is_fence(block) || plant(block) || farmland(block) {
                    for (lo, hi) in w.boxes(pos).into_iter().flatten() {
                        for axis in 0..3 {
                            let a = (axis + 1) % 3;
                            let b = (axis + 2) % 3;
                            for i in [0, 1] {
                                for j in [0, 1] {
                                    let mut p = lo;
                                    p[a] = if i == 0 { lo[a] } else { hi[a] };
                                    p[b] = if j == 0 { lo[b] } else { hi[b] };
                                    glVertex3f(x + p[0], y + p[1], z + p[2]);
                                    p[axis] = hi[axis];
                                    glVertex3f(x + p[0], y + p[1], z + p[2]);
                                }
                            }
                        }
                    }
                } else {
                    let mask = w.client_occupied_mask(pos);
                    let filled = |c: [i32; 3]| -> bool {
                        c.iter().all(|n| (0..2).contains(n))
                            && mask & (1 << (c[0] + 2 * c[2] + 4 * c[1])) != 0
                    };
                    for axis in 0..3 {
                        let a = (axis + 1) % 3;
                        let b = (axis + 2) % 3;
                        for t in 0..2 {
                            for i in 0..=2 {
                                for j in 0..=2 {
                                    let mut occ = [false; 4];
                                    for k in 0..4 {
                                        let mut c = [0; 3];
                                        c[axis] = t;
                                        c[a] = i - 1 + k % 2;
                                        c[b] = j - 1 + k / 2;
                                        occ[k as usize] = filled(c);
                                    }
                                    let n = occ.iter().filter(|&&q| q).count();
                                    if n == 1
                                        || n == 3
                                        || n == 2 && (occ[0] && occ[3] || occ[1] && occ[2])
                                    {
                                        let mut p = [0.; 3];
                                        p[axis] = t as f32 / 2.;
                                        p[a] = i as f32 / 2.;
                                        p[b] = j as f32 / 2.;
                                        glVertex3f(x + p[0], y + p[1], z + p[2]);
                                        p[axis] += 0.5;
                                        glVertex3f(x + p[0], y + p[1], z + p[2]);
                                    }
                                }
                            }
                        }
                    }
                }
                glEnd();
            }
            self.draw_water_screen_overlay(p,width,height);
            self.draw_fire_screen_overlay(p,width,height);
            glEnable(GL_DEPTH_TEST);
        }
    }
    unsafe fn draw_water_screen_overlay(&self,p:&Player,width:i32,height:i32){unsafe{
        let(Some(overlay),Some(visual))=(self.water_overlay,self.fluid_visuals.as_ref())else{return};
        glDisable(GL_DEPTH_TEST);glDepthMask(0);glDisable(GL_ALPHA_TEST);glDisable(GL_CULL_FACE);glDisable(GL_FOG);glEnable(GL_TEXTURE_2D);glEnable(GL_BLEND);
        let ptr=wglGetProcAddress(c"glBlendFuncSeparate".as_ptr().cast()).expect("Original screen overlay blend");let blend:unsafe extern "system" fn(u32,u32,u32,u32)=std::mem::transmute(ptr);blend(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA,GL_ONE,GL_ONE_MINUS_SRC_ALPHA);
        glBindTexture(GL_TEXTURE_2D,visual.overlay_texture());let c=overlay.argb;glColor4ub((c>>16)as u8,(c>>8)as u8,c as u8,(c>>24)as u8);
        glMatrixMode(GL_PROJECTION);glPushMatrix();let hud_fov=crate::death_camera::source_fov(70.,p.health<=0.,p.death_view.death_time,self.death_partial.get(),1.,matches!(self.medium,crate::fluid_fog::Medium::Water|crate::fluid_fog::Medium::Lava));let hud_projection=crate::cloud::source_gl_projection(3,self.cloud_range,hud_fov,width,height);glLoadMatrixf(hud_projection.as_ptr());glMatrixMode(GL_MODELVIEW);glPushMatrix();glLoadIdentity();
        glBegin(GL_QUADS);let pos=[[-1.,-1.,-0.5],[1.,-1.,-0.5],[1.,1.,-0.5],[-1.,1.,-0.5]];for i in 0..4{glTexCoord2f(overlay.uv[i][0],overlay.uv[i][1]);glVertex3f(pos[i][0],pos[i][1],pos[i][2]);}glEnd();
        glPopMatrix();glMatrixMode(GL_PROJECTION);glPopMatrix();glMatrixMode(GL_MODELVIEW);glColor4f(1.,1.,1.,1.);glDisable(GL_BLEND);glDisable(GL_TEXTURE_2D);glDepthMask(1);glEnable(GL_DEPTH_TEST);
    }}
    pub unsafe fn qa_fire_texture_readback(&self)->Result<String,String>{unsafe{use sha2::{Digest,Sha256};let visual=self.fluid_visuals.as_ref().ok_or("Original fire sprite absent")?;let sprite=&visual.fire_sprite;let mut report=String::new();for tick in [0u64,1,31,32]{let state=sprite.state(tick);let tex=visual.fire_texture_at(tick);glBindTexture(GL_TEXTURE_2D,tex);let(mut min,mut mag,mut wrap_s,mut wrap_t)=(0,0,0,0);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,&mut min);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,&mut mag);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,&mut wrap_s);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,&mut wrap_t);assert_eq!((min,mag,wrap_s,wrap_t),(GL_NEAREST as i32,GL_NEAREST as i32,0x812F,0x812F));let expected=&sprite.frames[state.frame][0];let mut actual=vec![0u8;expected.len()];glGetTexImage(GL_TEXTURE_2D,0,GL_RGBA,GL_UNSIGNED_BYTE,actual.as_mut_ptr().cast());if glGetError()!=GL_NO_ERROR||actual!=*expected{return Err(format!("Actual fire sprite frame {} GPU mismatch",state.frame))}report+=&format!("FIRE_GPU\t{tick}\t{}\t{}\t{}\t{min}\t{mag}\t{wrap_s}\t{wrap_t}\t{:X}\n",state.frame,sprite.animation.width,sprite.animation.height,Sha256::digest(&actual));}Ok(report)}}
    unsafe fn draw_fire_screen_overlay(&self,p:&Player,width:i32,height:i32){unsafe{
        if p.fire_ticks<=0{return}let Some(visual)=self.fluid_visuals.as_ref()else{return};
        let tick=self.qa_fluid_frame.unwrap_or_else(||self.fluid_texture_tick());
        glDisable(GL_DEPTH_TEST);glDepthMask(0);glDisable(GL_ALPHA_TEST);glEnable(GL_CULL_FACE);glDisable(GL_FOG);glEnable(GL_TEXTURE_2D);glEnable(GL_BLEND);
        let ptr=wglGetProcAddress(c"glBlendFuncSeparate".as_ptr().cast()).expect("Original fire screen overlay blend");let blend:unsafe extern "system" fn(u32,u32,u32,u32)=std::mem::transmute(ptr);blend(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA,GL_ONE,GL_ONE_MINUS_SRC_ALPHA);
        glBindTexture(GL_TEXTURE_2D,visual.fire_texture_at(tick));glColor4ub(255,255,255,229);glMatrixMode(GL_PROJECTION);glPushMatrix();let hud_fov=crate::death_camera::source_fov(70.,p.health<=0.,p.death_view.death_time,self.death_partial.get(),1.,matches!(self.medium,crate::fluid_fog::Medium::Water|crate::fluid_fog::Medium::Lava));let hud_projection=crate::cloud::source_gl_projection(3,self.cloud_range,hud_fov,width,height);glLoadMatrixf(hud_projection.as_ptr());glMatrixMode(GL_MODELVIEW);glPushMatrix();glLoadIdentity();
        glBegin(GL_QUADS);for(v,uv)in crate::fluid_survival::fire_overlay_vertices([0.,1.,0.,1.]){glTexCoord2f(uv[0],uv[1]);glVertex3f(v[0],v[1],v[2]);}glEnd();glPopMatrix();glMatrixMode(GL_PROJECTION);glPopMatrix();glMatrixMode(GL_MODELVIEW);glColor4f(1.,1.,1.,1.);glDisable(GL_BLEND);glDisable(GL_TEXTURE_2D);glDisable(GL_CULL_FACE);glDepthMask(1);glEnable(GL_DEPTH_TEST);
    }}
    /// Diagnostic GPU-only fluid scene. Uses the independently verified surface mesh and original
    /// resource-pack sprite frames; live simulation and vanilla lightmap/transparency are not yet connected.
    pub unsafe fn draw_fluid_proof(
        &self,
        src: &mut assets::Reference,
        cells: &BTreeMap<Pos, crate::fluid::Cell>,
        p: &Player,
        tick: u64,
    ) -> Result<(usize, [usize; 5]), String> {
        let visual = FluidVisuals::load(src)?;
        unsafe { Self::render_fluid_cells(&visual, cells, p, tick, None) }
    }
    unsafe fn render_fluid_cells(
        visual: &FluidVisuals,
        cells: &BTreeMap<Pos, crate::fluid::Cell>,
        p: &Player,
        tick: u64,
        world: Option<&World>,
    ) -> Result<(usize, [usize; 5]), String> {
        let faces = std::rc::Rc::new(Self::build_fluid_faces(cells, world));
        let f = unsafe { Self::prepare_fluid_draw(visual, faces, p, tick, true, world, None) };
        let answer = (f.faces.len(), f.frames);
        unsafe {
            f.draw(None, true, |_|{});
        }
        Ok(answer)
    }
    fn build_fluid_faces(
        cells: &BTreeMap<Pos, crate::fluid::Cell>,
        world: Option<&World>,
    ) -> Vec<FluidFace> {
        use crate::fluid::{
            Cell, FluidKind, face_texture, flow_vector_shaped, surface_faces_shaped,
        };
        let mut faces = Vec::new();
        for (&(x, y, z), &c) in cells {
            let Cell::Fluid(kind, _) = c else { continue };
            if let Some(w)=world{
                for(face,tex,uv)in crate::fluid_render_geometry::world_faces(w,(x,y,z),kind){faces.push((kind,(x,y,z),face,tex,uv));}
                continue;
            }
            let mut sample = [Cell::Air; 27];
            let mut shapes = [0; 27];
            let mut i = 0;
            for dy in -1..=1 {
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        if let Some(w) = world {
                            let b = w.client_render_get(x + dx, y + dy, z + dz);
                            shapes[i] = slab_shape(b);
                            sample[i] = if let Some((k, l)) = contained_fluid(b) {
                                Cell::Fluid(k, l)
                            } else if b == AIR || plant(b) || crate::lichen::is_lichen(b) {
                                Cell::Air
                            } else {
                                Cell::Solid
                            };
                        } else {
                            sample[i] = *cells.get(&(x + dx, y + dy, z + dz)).unwrap_or(&Cell::Air);
                        }

                        i += 1;
                    }
                }
            }
            let flow = flow_vector_shaped(sample, shapes);
            for face in surface_faces_shaped(sample, shapes) {
                let (tex, uv) = face_texture(&face, kind, flow);
                faces.push((kind, (x, y, z), face, tex, uv));
            }
        }
        faces
    }
    unsafe fn prepare_fluid_draw(
        visual: &FluidVisuals,
        faces: std::rc::Rc<Vec<FluidFace>>,
        p: &Player,
        tick: u64,
        sorted: bool,
        world: Option<&World>,
        lighting: Option<&crate::lightblocks::ProofLighting>,
    ) -> PreparedFluid {
        use crate::fluid::FluidKind;
        let (textures, frames) = unsafe { visual.textures_at(tick) };
        let mut order = (0..faces.len()).collect::<Vec<_>>();
        if sorted {
            let eye = p.eye();
            let dist = |i: usize| {
                let (_, pos, f, _, _) = &faces[i];
                f.vertices
                    .iter()
                    .map(|v| {
                        let a = pos.0 as f32 + v[0] - p.x;
                        let b = pos.1 as f32 + v[1] - eye[1];
                        let c = pos.2 as f32 + v[2] - p.z;
                        a * a + b * b + c * c
                    })
                    .sum::<f32>()
            };
            order.sort_by(|&a, &b| {
                (crate::fluid_texture::layer_for(visual.layers,faces[a].0) == crate::fluid_texture::Layer::Translucent)
                    .cmp(&(crate::fluid_texture::layer_for(visual.layers,faces[b].0)==crate::fluid_texture::Layer::Translucent))
                    .then_with(|| dist(b).total_cmp(&dist(a)))
            });
        }
        // Geometry-based tint cache is independent of time of day. Source packed
        // light is sampled from the current client lighting volume; color table
        // changes (weather/time/gamma/flicker) never reuse stale face RGB.
        let tints=visual.face_tints(&faces,world);
        let mut samples=[[None::<[f32;3]>;16];16];
        let colors=faces.iter().enumerate().map(|(i,(kind,pos,face,_,_))|{
            let light=if let Some(l)=lighting{
                let packed=crate::fluid_visual::packed_face(*pos,face,|q|l.fluid_light(q));
                let b=crate::lightdata::block(packed)as usize;
                let s=crate::lightdata::sky(packed)as usize;
                *samples[s][b].get_or_insert_with(||l.sample_color(packed,1.,1.))
            }else{[1.;3]}; // explicit geometry-only proof has no light volume
            crate::fluid_visual::face_rgb(*kind,tints[i],crate::fluid_visual::source_shade(face.normal,face.reversed&&face.normal=="DOWN",false),light)
        }).collect();
        PreparedFluid {
            textures,
            frames,
            colors,
            layers:visual.layers,
            pixel_sizes:visual.pixel_sizes(),
            faces,
            order,
        }
    }
    /// Read-only actual production mesh, color, shader-input and uploaded mip proof.
    pub fn qa_fluid_pack_identity(&self)->Result<String,String>{
        let v=self.fluid_visuals.as_ref().ok_or("Source fluid sprites missing")?;
        let mut out=String::new();for(i,s)in v.sprites.iter().enumerate(){out+=&format!("{}\t{}\t{}x{}\t{}\t{}\t{:?}\t{}\n",crate::fluid_texture::NAMES[i],s.source_name,s.animation.width,s.animation.height,s.layer.label(),s.animation.interpolate,s.animation.sequence,s.levels);}out+=&format!("Water={} Lava={}\n",v.layers[0].label(),v.layers[1].label());Ok(out)
    }
    pub unsafe fn qa_source_fluid_report(&self,w:&World,p:&Player,tick:u64,bounds:Option<(Pos,Pos)>)->Result<String,String>{unsafe{
        use sha2::{Digest,Sha256};let visual=self.fluid_visuals.as_ref().ok_or("Original fluid textures missing")?;let lights=self.proof_lighting.as_ref().ok_or("Original fluid light volume missing")?;
        let faces=self.live_fluid_geometry(w,p);let tints=visual.face_tints(&faces,Some(w));let prepared=Self::prepare_fluid_draw(visual,faces.clone(),p,tick,true,Some(w),Some(lights));
        let mut out=String::new();let(mut proj,mut mv)=([0f32;16],[0f32;16]);glGetFloatv(GL_PROJECTION_MATRIX,proj.as_mut_ptr());glGetFloatv(GL_MODELVIEW_MATRIX,mv.as_mut_ptr());
        out+=&format!("C\t{:?}\t{}\t{}\t{:?}\t{:?}\t{:?}\t{}\t{}\t{:?}\n",p.eye(),p.yaw,p.pitch,proj,mv,self.medium,self.source_oit_active(),tick,self.water_overlay);
        for(i,(kind,pos,face,tex,uv))in faces.iter().enumerate(){if bounds.is_some_and(|(lo,hi)|pos.0<lo.0||pos.0>hi.0||pos.1<lo.1||pos.1>hi.1||pos.2<lo.2||pos.2>hi.2){continue}let packed=crate::fluid_visual::packed_face(*pos,face,|q|lights.fluid_light(q));let rgb=lights.sample_color(packed,1.,1.);out+=&format!("F\t{}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{:?}\t{}",i,pos.0,pos.1,pos.2,kind,face.normal,face.reversed,face.overlay,tex,packed,face.shade,tints[i],rgb,prepared.colors[i],crate::fluid_texture::layer_for(visual.layers,*kind).label());for j in 0..4{let v=face.vertices[j];out+=&format!("\t{:.9}\t{:.9}\t{:.9}\t{:.9}\t{:.9}",v[0],v[1],v[2],uv[j][0],uv[j][1]);}out.push('\n');}
        for(i,sprite)in visual.sprites.iter().enumerate(){glBindTexture(GL_TEXTURE_2D,prepared.textures[i]);let(mut min,mut mag,mut max)=(0i32,0i32,0i32);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,&mut min);glGetTexParameteriv(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,&mut mag);glGetTexParameteriv(GL_TEXTURE_2D,0x813D,&mut max);assert_eq!((min,mag,max),(GL_LINEAR_MIPMAP_LINEAR as i32,GL_LINEAR as i32,sprite.levels as i32));for l in 0..=sprite.levels{let st=sprite.state(tick);let expected=if sprite.animation.interpolate&&st.subframe!=0{let next=sprite.animation.sequence[(st.sequence+1)%sprite.animation.sequence.len()].0;let mix=((st.subframe as f32/st.duration as f32)*1000.)as u32;std::borrow::Cow::Owned(visual.qa_original_interpolation.as_ref().ok_or("Original source animation GPU proof unavailable")?.original_pixels((sprite.animation.width>>l)as i32,(sprite.animation.height>>l)as i32,&sprite.frames[st.frame][l],&sprite.frames[next][l],mix)?)}else{std::borrow::Cow::Borrowed(sprite.frames[st.frame][l].as_slice())};glBindTexture(GL_TEXTURE_2D,prepared.textures[i]);let mut actual=vec![0;expected.len()];glGetTexImage(GL_TEXTURE_2D,l as i32,GL_RGBA,GL_UNSIGNED_BYTE,actual.as_mut_ptr().cast());if glGetError()!=GL_NO_ERROR||actual!=expected.as_ref(){return Err(format!("Actual source fluid texture GPU mismatch {i} level{l}"))}out+=&format!("T\t{}\t{}\t{}\t{}\t{}\t{}\t{:x}\n",crate::fluid_texture::NAMES[i],prepared.frames[i],l,min,mag,max,Sha256::digest(&actual));if sprite.animation.interpolate&&st.subframe!=0{let mix=((st.subframe as f32/st.duration as f32)*1000.)as u32;out+=&format!("I\t{}\t{}\t{}\t{}\t{}\t{:x}\tactual_original_shader_rgba_exact=true\n",sprite.source_name,tick,l,st.frame,mix,Sha256::digest(&actual));}}}
        if !self.source_oit_active(){let sections=self.source_section_draw_order(w,p.eye());for(index,(pos,section,quad))in self.classic_mixed_order(w,p,Some(&prepared),&sections,false).into_iter().enumerate(){if bounds.is_some_and(|(lo,hi)|pos.0<lo.0||pos.0>hi.0||pos.1<lo.1||pos.1>hi.1||pos.2<lo.2||pos.2>hi.2){continue}let(kind,center)=match quad{ClassicQuad::Fluid(f,i)=>{let(_,pos,q,_,_)=&f.faces[i];("fluid",crate::fluid_visual::section_quad_center([pos.0,pos.1,pos.2],q.vertices[0],q.vertices[2]))},ClassicQuad::Ice(vs)=>("ice",std::array::from_fn::<f32,3,_>(|k|((vs[0].pos[k]-section[k]as f32*16.)+(vs[2].pos[k]-section[k]as f32*16.))*0.5))};let camera=std::array::from_fn(|i|p.eye()[i]-section[i]as f32*16.);out+=&format!("O\t{index}\t{kind}\t{}\t{}\t{}\t{:?}\t{:?}\t{}\n",pos.0,pos.1,pos.2,section,center,crate::fluid_visual::distance_squared(center,camera));}}
        if self.water_overlay.is_some(){let tex=visual.overlay_texture();glBindTexture(GL_TEXTURE_2D,tex);let mut actual=vec![0u8;visual.overlay_image.rgba.len()];glGetTexImage(GL_TEXTURE_2D,0,GL_RGBA,GL_UNSIGNED_BYTE,actual.as_mut_ptr().cast());if glGetError()!=GL_NO_ERROR||actual!=visual.overlay_image.rgba{return Err("Actual underwater overlay GPU RGBA differs from source".into())}out+=&format!("W\t{}\t{}\t{:x}\t{:?}\n",visual.overlay_image.width,visual.overlay_image.height,Sha256::digest(&actual),visual.overlay_sampler);}
        glBindTexture(GL_TEXTURE_2D,self.tex);Ok(out)
    }}
    pub fn take_hud_water_pop(&self)->Option<crate::wet_effects::PopCue>{self.pending_hud_pop.take()}
    pub fn set_qa_hud_tick(&self,tick:u32){self.hud_tick.set(tick);}
    pub unsafe fn draw_hud(&self, p: &Player, width: i32, height: i32) {
        unsafe {
            let Some(h) = &self.hud else {
                return;
            };
            let (gw, gh) = gui_dimensions(width, height);
            let cx = (gw / 2) as f32;
            let left = cx - 91.;
            let y = gh as f32 - 22.;
            glDisable(GL_DEPTH_TEST);
            glMatrixMode(GL_PROJECTION);
            glLoadIdentity();
            glOrtho(0., gw as f64, gh as f64, 0., -1., 1.);
            glMatrixMode(GL_MODELVIEW);
            glLoadIdentity();
            glEnable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            glEnable(GL_TEXTURE_2D);
            if p.snow.frozen > 0 {
                sprite_alpha(
                    h.powder_outline,
                    0.,
                    0.,
                    gw as f32,
                    gh as f32,
                    p.snow.percent(),
                );
            }
            sprite(h.hotbar, left, y, 182., 22.);
            if p.offhand.id != AIR {
                sprite(h.offhand_left, cx - 120., gh as f32 - 23., 29., 24.);
                self.stack_icon(p.offhand, [cx - 109., gh as f32 - 11.]);
            }
            // Hud.extractPlayerHealth: y=guiHeight-39; both rows step 8, sprites size 9.
            let status_y = gh as f32 - 39.;
            let hp = p.health.ceil() as i32;let tick=self.hud_tick.get();let mut air=self.hud_air.get();air.random=crate::weather::LegacyWeatherRng::seeded((tick as i32).wrapping_mul(312871)as i64 as u64);
            for i in (0..10).rev() {
                let x = left + 8. * i as f32;
                let yy=status_y+if hp<=4{air.random.bounded(2)as f32}else{0.};sprite(h.heart_icons[0], x, yy, 9., 9.);
                let halves = hp - 2 * i;
                if halves > 0 {
                    sprite(
                        if p.snow.frozen >= crate::powder::FULL_FREEZE {
                            h.frozen_hearts[usize::from(halves == 1)]
                        } else {
                            h.heart_icons[if halves == 1 { 2 } else { 1 }]
                        },
                        x,
                        yy,
                        9.,
                        9.,
                    );
                }
            }
            for i in 0..10 {
                let x = cx + 91. - 9. - 8. * i as f32;
                let yy=status_y+if p.saturation<=0.&&tick%(p.food as u32*3+1)==0{air.random.bounded(3)as f32-1.}else{0.};sprite(h.food_icons[0], x, yy, 9., 9.);
                let halves = p.food as i32 - 2 * i;
                if halves > 0 {
                    sprite(
                        h.food_icons[if halves == 1 { 2 } else { 1 }],
                        x,
                        yy,
                        9.,
                        9.,
                    );
                }
            }
            let(draws,cue)=air.extract(p.air,p.eye_water,tick,cx+91.,status_y-10.);for d in draws{sprite(h.air_icons[d.sprite.index()],d.x,d.y,9.,9.);}self.hud_air.set(air);if let Some(cue)=cue{self.pending_hud_pop.set(Some(cue));}
            sprite(
                h.selection,
                left - 1. + 20. * p.selected as f32,
                y - 1.,
                24.,
                23.,
            );
            glBindTexture(GL_TEXTURE_2D, self.tex);
            for (i, _) in p.hotbar.iter().enumerate() {
                self.stack_icon(
                    p.inventory_stack(27 + i),
                    [left + 11. + 20. * i as f32, gh as f32 - 11.],
                );
            }
            glColor4f(1., 1., 1., 1.);
            glEnable(GL_ALPHA_TEST);
            glAlphaFunc(GL_GREATER, 0.1);
            glBlendFunc(GL_ONE_MINUS_DST_COLOR, GL_ONE_MINUS_SRC_COLOR);
            sprite(
                h.crosshair,
                ((gw - 15) / 2) as f32,
                ((gh - 15) / 2) as f32,
                15.,
                15.,
            );
            glDisable(GL_ALPHA_TEST);
            glDisable(GL_BLEND);
            glDisable(GL_TEXTURE_2D);
        }
    }
    unsafe fn stack_icon(&self, stack: ItemStack, anchor: [f32; 2]) {
        unsafe {
            if stack.id == AIR || stack.count == 0 {
                return;
            }
            self.icon(stack.id, anchor);
            if tool_item(stack.id) {
                let (visible, wide, color) = crate::tool::bar_for(stack.id, stack.damage);
                if visible {
                    glDisable(GL_TEXTURE_2D);
                    glDisable(GL_ALPHA_TEST);
                    let (x, y) = (anchor[0] - 6., anchor[1] + 5.);
                    let quad = |w: f32, h: f32, rgb: u32| {
                        glColor4f(
                            ((rgb >> 16) & 255) as f32 / 255.,
                            ((rgb >> 8) & 255) as f32 / 255.,
                            (rgb & 255) as f32 / 255.,
                            1.,
                        );
                        glBegin(GL_QUADS);
                        glVertex2f(x, y);
                        glVertex2f(x + w, y);
                        glVertex2f(x + w, y + h);
                        glVertex2f(x, y + h);
                        glEnd();
                    };
                    quad(13., 2., 0);
                    quad(wide as f32, 1., color);
                    glColor4f(1., 1., 1., 1.);
                    glEnable(GL_TEXTURE_2D);
                }
            }
            // GuiGraphicsExtractor.itemCount: itemX+17-font.width, itemY+9, white shadow.
            if stack.count > 1 {
                if let Some(font) = &self.stack_font {
                    let count = stack.count.to_string();
                    font.draw(
                        &count,
                        anchor[0] + 9. - font.width(&count) as f32,
                        anchor[1] + 1.,
                        [1.; 4],
                        true,
                    );
                }
            }
            glColor4f(1., 1., 1., 1.);
        }
    }
    /// Original authored GUI transform/quad lighting for the newly installed 3D items.
    /// Keep the per-slot depth and clip local; older HUD routes remain unchanged.
    unsafe fn source_new_3d_item_icon(&self,b:NativeId,anchor:[f32;2])->bool {unsafe{
        if b==crate::cracking_ice::BRITTLE_ITEM{let item=self.ground_models.get(&b).expect("Missing original brittle GUI item");let mut vp=[0i32;4];glGetIntegerv(GL_VIEWPORT,vp.as_mut_ptr());let mut projection=[0f32;16];glGetFloatv(GL_PROJECTION_MATRIX,projection.as_mut_ptr());let scale=(projection[0].abs()*vp[2]as f32*0.5).round().max(1.)as u32;let mut atlas=self.gui_item_atlas.borrow_mut();if atlas.is_none(){*atlas=Some(crate::portrait_gl::ItemAtlas::new().expect("Original brittle GUI atlas required"))}atlas.as_mut().unwrap().render_composite(item,scale,anchor,!self.improved_transparency).expect("Original brittle GUI atlas failed");return true}
        if !matches!(b,crate::small_dripleaf::ITEM|crate::big_dripleaf::ITEM|crate::redstone_power::BLOCK){return false}
        let item=self.ground_models.get(&b).expect("Missing original new 3D GUI item route");
        let mut vp=[0i32;4];glGetIntegerv(GL_VIEWPORT,vp.as_mut_ptr());let mut projection=[0f32;16];glGetFloatv(GL_PROJECTION_MATRIX,projection.as_mut_ptr());
        let window=|x:f32,y:f32|{[(x*projection[0]+projection[12]+1.)*vp[2]as f32*0.5+vp[0]as f32,(y*projection[5]+projection[13]+1.)*vp[3]as f32*0.5+vp[1]as f32]};
        let a=window(anchor[0]-8.,anchor[1]-8.);let z=window(anchor[0]+8.,anchor[1]+8.);
        let(mut l,mut r,mut bottom,mut top)=(a[0].min(z[0]).floor()as i32,a[0].max(z[0]).ceil()as i32,a[1].min(z[1]).floor()as i32,a[1].max(z[1]).ceil()as i32);
        l=l.max(vp[0]);r=r.min(vp[0]+vp[2]);bottom=bottom.max(vp[1]);top=top.min(vp[1]+vp[3]);
        if glIsEnabled(GL_SCISSOR_TEST)!=0{let mut old=[0i32;4];glGetIntegerv(GL_SCISSOR_BOX,old.as_mut_ptr());l=l.max(old[0]);r=r.min(old[0]+old[2]);bottom=bottom.max(old[1]);top=top.min(old[1]+old[3]);}
        if r<=l||top<=bottom{return true}
        glPushAttrib(GL_ENABLE_BIT|GL_DEPTH_BUFFER_BIT|GL_COLOR_BUFFER_BIT|GL_POLYGON_BIT|GL_CURRENT_BIT|GL_TEXTURE_BIT|GL_SCISSOR_BIT);
        glEnable(GL_SCISSOR_TEST);glScissor(l,bottom,r-l,top-bottom);glDepthMask(1);glClearDepth(1.);glClear(GL_DEPTH_BUFFER_BIT);
        glEnable(GL_DEPTH_TEST);glDepthFunc(GL_LEQUAL);glEnable(GL_CULL_FACE);glCullFace(GL_BACK);glFrontFace(GL_CW);glDisable(GL_BLEND);glDisable(GL_FOG);glEnable(GL_TEXTURE_2D);glEnable(GL_ALPHA_TEST);glAlphaFunc(GL_GEQUAL,0.1);
        for(i,face)in item.quads.iter().enumerate(){let q=crate::gui_item_geometry::project(face,item.gui);let tint=item.tints[i];glBindTexture(GL_TEXTURE_2D,item.texture_ids[q.tile]);glColor4f(q.shade*tint[0]as f32/255.,q.shade*tint[1]as f32/255.,q.shade*tint[2]as f32/255.,1.);glBegin(GL_QUADS);for v in 0..4{glTexCoord2f(q.uv[v][0],q.uv[v][1]);glVertex3f(anchor[0]-8.+q.pos[v][0],anchor[1]-8.+q.pos[v][1],q.pos[v][2]/16.);}glEnd();}
        glPopAttrib();true
    }}
    unsafe fn icon(&self, b: NativeId, anchor: [f32; 2]) {
        unsafe {
            if b == AIR {
                return;
            }
            if self.source_new_3d_item_icon(b,anchor){return;}
            // All resolved generated items use their effective resource-stack texture,
            // including wide item IDs; there is no legacy numeric whitelist.
            if let Some((tex, _, _)) = self.flat_models.get(&b) {
                sprite(*tex, anchor[0] - 8., anchor[1] - 8., 16., 16.);
                return;
            }
            if crate::flat::is_flat(b) && self.stack_font.is_some() {
                // Source mode requires the generated item asset; don't draw an unrelated block.
                eprintln!("missing source flat item icon: {b}");
                return;
            }
            if tool_item(b) {
                if let Some(h) = &self.hud {
                    sprite(
                        if b == WOODEN_PICKAXE {
                            h.wooden_pickaxe_icon
                        } else {
                            h.stone_pickaxe_icon
                        },
                        anchor[0] - 8.,
                        anchor[1] - 8.,
                        16.,
                        16.,
                    );
                }
                return;
            }
            if b == STICK {
                if let Some(h) = &self.hud {
                    sprite(h.stick_icon, anchor[0] - 8., anchor[1] - 8., 16., 16.);
                }
                return;
            }
            if food_item(b) {
                if let Some(h) = &self.hud {
                    sprite(
                        h.edible_icons[(b - APPLE) as usize],
                        anchor[0] - 8.,
                        anchor[1] - 8.,
                        16.,
                        16.,
                    );
                }
                return;
            }
            if bucket_item(b) {
                if let Some(h) = &self.hud {
                    sprite(
                        h.bucket_icons[(b - BUCKET) as usize],
                        anchor[0] - 8.,
                        anchor[1] - 8.,
                        16.,
                        16.,
                    );
                }
                return;
            }
            if plant(b) {
                if let Some(h) = &self.hud {
                    sprite(
                        h.plant_icons[if b == SHORT_GRASS { 0 } else { 1 }],
                        anchor[0] - 8.,
                        anchor[1] - 8.,
                        16.,
                        16.,
                    );
                }
                return;
            }
            glBindTexture(GL_TEXTURE_2D, self.tex);
            if let Some(model_key) = Self::catalog_model_key(b) {
                if let Some(model) = self.models.get(&model_key) {
                    for q in model {
                        let v = q.pos;
                        let a = [v[1][0] - v[0][0], v[1][1] - v[0][1], v[1][2] - v[0][2]];
                        let b = [v[2][0] - v[0][0], v[2][1] - v[0][1], v[2][2] - v[0][2]];
                        let n = [
                            a[1] * b[2] - a[2] * b[1],
                            a[2] * b[0] - a[0] * b[2],
                            a[0] * b[1] - a[1] * b[0],
                        ];
                        let facing = n[0] + n[1] + n[2];
                        if facing >= 0.0 {
                            continue;
                        }
                        glColor3f(q.shade, q.shade, q.shade);
                        glBegin(GL_QUADS);
                        for i in 0..4 {
                            let [x, y, z] = q.pos[i];
                            let uv = q.uv[i];
                            glTexCoord2f(
                                (q.tile as f32 + uv[0].clamp(0.001, 0.999)) / self.tiles as f32,
                                uv[1],
                            );
                            glVertex2f(
                                anchor[0] + (x - z) * 7.,
                                anchor[1] + (x + z - 1.) * 3.3 - (y - 0.5) * 9.4,
                            );
                        }
                        glEnd();
                    }
                    return;
                }
            }
            if b > BEDROCK && b != SLAB_BOTTOM {
                eprintln!("unresolved source item icon: {b}");
                return;
            }
            for (f, shade) in [(4, 0.82), (0, 0.65), (2, 1.0)] {
                glColor3f(shade, shade, shade);
                glBegin(GL_QUADS);
                for v in FACES[f] {
                    let [u, t] = assets::uv(
                        f,
                        v,
                        self.faces[if b >= SLAB_BOTTOM {
                            PLANK as usize
                        } else {
                            b as usize
                        }][f],
                        self.tiles,
                    );
                    let [x, mut y, z] = v;
                    if b == SLAB_BOTTOM {
                        y *= 0.5;
                    }
                    glTexCoord2f(u, t);
                    glVertex2f(
                        anchor[0] + (x - z) * 7.0,
                        anchor[1] + (x + z - 1.) * 3.3 - (y - 0.5) * 9.4,
                    );
                }
                glEnd();
            }
        }
    }
    pub unsafe fn draw_inventory(&self, p: &Player, width: i32, height: i32) {
        unsafe { self.draw_inventory_page(p, width, height, 0) }
    }
    pub unsafe fn draw_table_inventory(
        &self,
        p: &Player,
        width: i32,
        height: i32,
        mouse: (i32, i32),
        result: ItemStack,
    ) {
        unsafe {
            let Some(h) = &self.hud else {
                return;
            };
            let (gw, gh) = gui_dimensions(width, height);
            let (left, top) = survival_origin(gw, gh);
            let (mx, my) = (mouse.0 * gw / width.max(1), mouse.1 * gh / height.max(1));
            glDisable(GL_DEPTH_TEST);
            glMatrixMode(GL_PROJECTION);
            glLoadIdentity();
            glOrtho(0., gw as f64, gh as f64, 0., -1., 1.);
            glMatrixMode(GL_MODELVIEW);
            glLoadIdentity();
            glEnable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            glDisable(GL_TEXTURE_2D);
            glColor4f(0., 0., 0., 0.55);
            glBegin(GL_QUADS);
            for (x, y) in [
                (0., 0.),
                (gw as f32, 0.),
                (gw as f32, gh as f32),
                (0., gh as f32),
            ] {
                glVertex2f(x, y);
            }
            glEnd();
            glEnable(GL_TEXTURE_2D);
            glBindTexture(GL_TEXTURE_2D, h.table_gui);
            glColor4f(1., 1., 1., 1.);
            glBegin(GL_QUADS);
            for (x, y) in [(0., 0.), (176., 0.), (176., 166.), (0., 166.)] {
                glTexCoord2f(x / 256., y / 256.);
                glVertex2f(left as f32 + x, top as f32 + y);
            }
            glEnd();
            sprite(
                h.recipe_button,
                (left + 5) as f32,
                (gh / 2 - 49) as f32,
                20.,
                18.,
            );
            for slot in 0..46 {
                let (x, y) = crate::craft::table_slot_pos(slot).unwrap();
                let s = if slot == 0 {
                    result
                } else if slot < 10 {
                    p.table_crafting[slot - 1]
                } else {
                    p.inventory_stack(slot - 10)
                };
                if mx >= left + x && mx < left + x + 16 && my >= top + y && my < top + y + 16 {
                    sprite(
                        h.highlight,
                        (left + x - 4) as f32,
                        (top + y - 4) as f32,
                        24.,
                        24.,
                    );
                }
                self.stack_icon(s, [(left + x + 8) as f32, (top + y + 8) as f32]);
            }
            if p.carried.id != AIR {
                self.stack_icon(p.carried, [mx as f32, my as f32]);
            }
            glDisable(GL_BLEND);
            glDisable(GL_TEXTURE_2D);
            glEnable(GL_DEPTH_TEST);
        }
    }
    pub unsafe fn draw_furnace_inventory(
        &self,
        p: &Player,
        width: i32,
        height: i32,
        mouse: (i32, i32),
        f: &crate::furnace::Furnace,
    ) {
        unsafe {
            let Some(h) = &self.hud else {
                return;
            };
            let (gw, gh) = gui_dimensions(width, height);
            let (left, top) = survival_origin(gw, gh);
            let (mx, my) = (mouse.0 * gw / width.max(1), mouse.1 * gh / height.max(1));
            glDisable(GL_DEPTH_TEST);
            glMatrixMode(GL_PROJECTION);
            glLoadIdentity();
            glOrtho(0., gw as f64, gh as f64, 0., -1., 1.);
            glMatrixMode(GL_MODELVIEW);
            glLoadIdentity();
            glEnable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            glDisable(GL_TEXTURE_2D);
            glColor4f(0., 0., 0., 0.55);
            glBegin(GL_QUADS);
            for (x, y) in [
                (0., 0.),
                (gw as f32, 0.),
                (gw as f32, gh as f32),
                (0., gh as f32),
            ] {
                glVertex2f(x, y);
            }
            glEnd();
            glEnable(GL_TEXTURE_2D);
            glBindTexture(GL_TEXTURE_2D, h.furnace_gui);
            glColor4f(1., 1., 1., 1.);
            glBegin(GL_QUADS);
            for (x, y) in [(0., 0.), (176., 0.), (176., 166.), (0., 166.)] {
                glTexCoord2f(x / 256., y / 256.);
                glVertex2f(left as f32 + x, top as f32 + y);
            }
            glEnd();
            sprite(
                h.recipe_button,
                (left + 20) as f32,
                (gh / 2 - 49) as f32,
                20.,
                18.,
            );
            let (lit, burn) = crate::furnace::progress_pixels(f);
            for (texture, x, y, w, h, u, v, uw, vh) in [
                (
                    h.furnace_lit,
                    56,
                    50 - lit,
                    14,
                    lit,
                    0.,
                    (14 - lit) as f32 / 14.,
                    1.,
                    1.,
                ),
                (
                    h.furnace_burn,
                    79,
                    34,
                    burn,
                    16,
                    0.,
                    0.,
                    burn as f32 / 24.,
                    1.,
                ),
            ] {
                if w == 0 || h == 0 {
                    continue;
                }
                glBindTexture(GL_TEXTURE_2D, texture);
                glColor4f(1., 1., 1., 1.);
                glBegin(GL_QUADS);
                for (xx, yy, uu, vv) in [(0, 0, u, v), (w, 0, uw, v), (w, h, uw, vh), (0, h, u, vh)]
                {
                    glTexCoord2f(uu, vv);
                    glVertex2f((left + x + xx) as f32, (top + y + yy) as f32);
                }
                glEnd();
            }
            for slot in 0..39 {
                let (x, y) = crate::furnace::slot_pos(slot).unwrap();
                let s = if slot < 3 {
                    f.slots[slot]
                } else {
                    p.inventory_stack(slot - 3)
                };
                if mx >= left + x && mx < left + x + 16 && my >= top + y && my < top + y + 16 {
                    sprite(
                        h.highlight,
                        (left + x - 4) as f32,
                        (top + y - 4) as f32,
                        24.,
                        24.,
                    );
                }
                self.stack_icon(s, [(left + x + 8) as f32, (top + y + 8) as f32]);
            }
            if p.carried.id != AIR {
                self.stack_icon(p.carried, [mx as f32, my as f32]);
            }
            glDisable(GL_BLEND);
            glDisable(GL_TEXTURE_2D);
            glEnable(GL_DEPTH_TEST);
        }
    }
    pub(crate) unsafe fn load_local_portrait(&mut self,image:&crate::profile_skin::BuiltinSkin,source:crate::profile_skin::SourceSkin)->Result<(),String>{unsafe{if self.portrait.is_some(){return Err("Duplicate source portrait".into())}self.portrait=Some((crate::portrait_gl::Portrait::new_selected_image(image,source)?,source.slim));Ok(())}}
    pub(crate) fn portrait_reset(&mut self){self.portrait_motion=Default::default();self.portrait_prior_shift=false;}
    pub(crate) fn portrait_set_motion(&mut self,state:crate::portrait_motion::PortraitMotion){self.portrait_motion=state;}
    pub(crate) fn portrait_motion_state(&self)->crate::portrait_motion::PortraitMotion{self.portrait_motion}
    pub(crate) fn portrait_tick_begin(&mut self,w:&World,p:&Player,current_shift:bool){if self.portrait.is_none(){return}let pos=p.physical_position();let medium=crate::travel::immersion_pose(w,pos,p.motion_velocity.unwrap_or([0.;3]),p.pose);let crouching=!p.swimming&&crate::collision::pose_fits(w,pos,PlayerPose::Crouching)&&(self.portrait_prior_shift||!crate::collision::pose_fits(w,pos,PlayerPose::Standing));self.portrait_motion.begin_tick(p.pose,medium.water,crouching);self.portrait_prior_shift=current_shift;}
    pub(crate) fn portrait_tick_end(&mut self,before:[f64;3],after:[f64;3],alive:bool){if self.portrait.is_some(){self.portrait_motion.end_tick(before,after,alive,false);}}
    pub(crate) unsafe fn portrait_gpu_proof(&self,builtin:&crate::profile_skin::BuiltinSkin,profile:crate::profile_skin::SourceSkin)->Result<String,String>{unsafe{self.portrait.as_ref().ok_or("Missing actual source portrait")?.0.verify_selected_gpu(builtin,profile)}}
    pub(crate) unsafe fn portrait_raw_rgba(&self)->Option<(i32,i32,Vec<u8>)>{unsafe{self.portrait.as_ref()?.0.rgba()}}
    pub unsafe fn draw_survival_inventory(
        &self,
        p: &Player,
        width: i32,
        height: i32,
        mouse: (i32, i32),
        result: ItemStack,
    ) -> Result<(),String> {
        unsafe {
            let Some(h) = &self.hud else {
                return Ok(());
            };
            let (gw, gh) = gui_dimensions(width, height);
            let (left, top) = survival_origin(gw, gh);
            let (mx, my) = (mouse.0 * gw / width.max(1), mouse.1 * gh / height.max(1));
            glDisable(GL_DEPTH_TEST);
            glMatrixMode(GL_PROJECTION);
            glLoadIdentity();
            glOrtho(0., gw as f64, gh as f64, 0., -1., 1.);
            glMatrixMode(GL_MODELVIEW);
            glLoadIdentity();
            glEnable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            glDisable(GL_TEXTURE_2D);
            glColor4f(0., 0., 0., 0.55);
            glBegin(GL_QUADS);
            for (x, y) in [
                (0., 0.),
                (gw as f32, 0.),
                (gw as f32, gh as f32),
                (0., gh as f32),
            ] {
                glVertex2f(x, y);
            }
            glEnd();
            glEnable(GL_TEXTURE_2D);
            glBindTexture(GL_TEXTURE_2D, h.survival);
            glColor4f(1., 1., 1., 1.);
            glBegin(GL_QUADS);
            for (x, y) in [(0., 0.), (176., 0.), (176., 166.), (0., 166.)] {
                glTexCoord2f(x / 256., y / 256.);
                glVertex2f(left as f32 + x, top as f32 + y);
            }
            glEnd();
            // Source InventoryScreen portrait, after original background and before item slots.
            let (portrait,slim)=self.portrait.as_ref().ok_or("Missing original local player portrait")?;
            let main=p.inventory_stack(27+p.selected);
            let get_model=|st:ItemStack|->Result<Option<&GroundGpuItem>,String>{if st.id==AIR||st.count==0{Ok(None)}else{self.ground_models.get(&st.id).map(Some).ok_or_else(||format!("Missing actual source held item {}",st.id))}};
            let models=[get_model(main)?,get_model(p.offhand)?];
            let mut scale=1u32;while width/(scale as i32+1)>=320&&height/(scale as i32+1)>=240{scale+=1;}
            let pmx=(mx-left)as f32;
            let pmy=(my-top)as f32;
            // Fixed source widget partial=1; transient local pose/age, not world game time.
            let anim=self.portrait_motion.sample(p.pose,1.,0);
            let tex=portrait.render_dynamic(*slim,(pmx,pmy),p.pose.height(),p.pose.eye(),anim,scale,models,!self.improved_transparency)?;
            portrait.composite(tex,left+26,top+8);
            for (i, slot) in [5, 6, 7, 8, 45].into_iter().enumerate() {
                if slot == 45 && p.offhand.id != AIR {
                    continue;
                }
                let (x, y) = inventory_slot_pos(slot).unwrap();
                sprite(
                    h.equip_empty[i],
                    (left + x) as f32,
                    (top + y) as f32,
                    16.,
                    16.,
                );
            }
            sprite(
                h.recipe_button,
                (left + 104) as f32,
                (gh / 2 - 22) as f32,
                20.,
                18.,
            );
            for i in 0..37 {
                let st = p.inventory_stack(i);
                let (x, y) = inventory_slot_pos(i + 9).unwrap();
                if mx >= left + x && mx < left + x + 16 && my >= top + y && my < top + y + 16 {
                    sprite(
                        h.highlight,
                        (left + x - 4) as f32,
                        (top + y - 4) as f32,
                        24.,
                        24.,
                    );
                }
                self.stack_icon(st, [(left + x + 8) as f32, (top + y + 8) as f32]);
            }
            for i in 0..4 {
                let (x, y) = inventory_slot_pos(i + 1).unwrap();
                self.stack_icon(p.crafting[i], [(left + x + 8) as f32, (top + y + 8) as f32]);
            }
            self.stack_icon(result, [(left + 154 + 8) as f32, (top + 28 + 8) as f32]);
            if p.carried.id != AIR {
                self.stack_icon(p.carried, [mx as f32, my as f32]);
            }
            glDisable(GL_BLEND);
            glDisable(GL_TEXTURE_2D);
            glEnable(GL_DEPTH_TEST);
            Ok(())
        }
    }
    pub unsafe fn draw_inventory_page(&self, p: &Player, width: i32, height: i32, row: usize) {
        unsafe {
            let Some(h) = &self.hud else {
                return;
            };
            let (gw, gh) = gui_dimensions(width, height);
            let (left, top) = inventory_origin(gw, gh);
            let (left, top) = (left as f32, top as f32);
            glDisable(GL_DEPTH_TEST);
            glMatrixMode(GL_PROJECTION);
            glLoadIdentity();
            glOrtho(0., gw as f64, gh as f64, 0., -1., 1.);
            glMatrixMode(GL_MODELVIEW);
            glLoadIdentity();
            glEnable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            glDisable(GL_TEXTURE_2D);
            glColor4f(0., 0., 0., 0.55);
            glBegin(GL_QUADS);
            for (x, y) in [
                (0., 0.),
                (gw as f32, 0.),
                (gw as f32, gh as f32),
                (0., gh as f32),
            ] {
                glVertex2f(x, y);
            }
            glEnd();
            glEnable(GL_TEXTURE_2D);
            glBindTexture(GL_TEXTURE_2D, h.creative);
            glColor4f(1., 1., 1., 1.);
            glBegin(GL_QUADS);
            for (x, y) in [(0., 0.), (195., 0.), (195., 136.), (0., 136.)] {
                glTexCoord2f(x / 256., y / 256.);
                glVertex2f(left + x, top + y);
            }
            glEnd();
            sprite(
                h.scroller,
                left + 175.,
                top + 18.
                    + 75. * row.min(creative_max_row()) as f32 / creative_max_row().max(1) as f32,
                12.,
                15.,
            );
            sprite(
                h.highlight,
                left + 9. + 18. * p.selected as f32 - 4.,
                top + 112. - 4.,
                24.,
                24.,
            );
            for (i, &b) in CATALOG
                .iter()
                .skip(row.min(creative_max_row()) * 9)
                .take(45)
                .enumerate()
            {
                self.icon(
                    b,
                    [
                        left + 17. + 18. * (i % 9) as f32,
                        top + 26. + 18. * (i / 9) as f32,
                    ],
                );
            }
            for (i, _) in p.hotbar.iter().enumerate() {
                self.stack_icon(
                    p.inventory_stack(27 + i),
                    [left + 17. + 18. * i as f32, top + 120.],
                );
            }
            glDisable(GL_BLEND);
            glDisable(GL_TEXTURE_2D);
            glEnable(GL_DEPTH_TEST);
        }
    }
    pub unsafe fn capture(path: &Path, width: i32, height: i32) -> io::Result<()> {
        unsafe {
            let row = (width as usize * 3 + 3) & !3;
            let mut data = vec![0_u8; row * height as usize];
            glPixelStorei(GL_PACK_ALIGNMENT, 4);
            glReadPixels(
                0,
                0,
                width,
                height,
                GL_RGB,
                GL_UNSIGNED_BYTE,
                data.as_mut_ptr().cast(),
            );
            for y in 0..height as usize {
                for x in 0..width as usize {
                    let i = y * row + x * 3;
                    data.swap(i, i + 2);
                }
            }
            let mut bmp = Vec::with_capacity(54 + data.len());
            bmp.extend_from_slice(b"BM");
            bmp.extend_from_slice(&((54 + data.len()) as u32).to_le_bytes());
            bmp.extend_from_slice(&[0; 4]);
            bmp.extend_from_slice(&54_u32.to_le_bytes());
            bmp.extend_from_slice(&40_u32.to_le_bytes());
            bmp.extend_from_slice(&width.to_le_bytes());
            bmp.extend_from_slice(&height.to_le_bytes());
            bmp.extend_from_slice(&1_u16.to_le_bytes());
            bmp.extend_from_slice(&24_u16.to_le_bytes());
            bmp.extend_from_slice(&0_u32.to_le_bytes());
            bmp.extend_from_slice(&(data.len() as u32).to_le_bytes());
            bmp.extend_from_slice(&[0; 16]);
            bmp.extend_from_slice(&data);
            fs::write(path, bmp)
        }
    }
    pub(crate) unsafe fn brittle_gui_atlas_rgba(&self)->Option<(i32,i32,Vec<u8>,[i32;2])>{unsafe{self.gui_item_atlas.borrow().as_ref()?.rgba()}}
    pub unsafe fn dispose(&mut self) {
        unsafe {
            // Delete PIP FBO/skin while the actual GL context is still current.
            self.portrait.take();self.gui_item_atlas.get_mut().take();
            if let Some((tex,_,_))=&self.ground_shadow{glDeleteTextures(1,tex);}
            glDeleteTextures(1, &self.tex);
            if self.leaf_tex != 0 {
                glDeleteTextures(1, &self.leaf_tex);
            }
            if let Some(h) = &self.hud {
                for t in [
                    h.hotbar,
                    h.offhand_left,
                    h.selection,
                    h.crosshair,
                    h.creative,
                    h.survival,
                    h.table_gui,
                    h.furnace_gui,
                    h.furnace_lit,
                    h.furnace_burn,
                    h.recipe_button,
                    h.equip_empty[0],
                    h.equip_empty[1],
                    h.equip_empty[2],
                    h.equip_empty[3],
                    h.equip_empty[4],
                    h.scroller,
                    h.highlight,
                    h.plant_icons[0],
                    h.plant_icons[1],
                    h.bucket_icons[0],
                    h.bucket_icons[1],
                    h.bucket_icons[2],
                    h.heart_icons[0],
                    h.heart_icons[1],
                    h.heart_icons[2],
                    h.frozen_hearts[0],
                    h.frozen_hearts[1],
                    h.powder_outline,
                    h.food_icons[0],
                    h.food_icons[1],
                    h.food_icons[2],
                    h.edible_icons[0],
                    h.edible_icons[1],
                    h.edible_icons[2],
                    h.stick_icon,
                    h.air_icons[0],
                    h.air_icons[1],
                    h.air_icons[2],
                ] {
                    glDeleteTextures(1, &t);
                }
            }
        }
    }
}
pub fn inventory_origin(gw: i32, gh: i32) -> (i32, i32) {
    ((gw - 195) / 2, (gh - 136) / 2)
}
pub fn inventory_click(
    p: &mut Player,
    width: i32,
    height: i32,
    x: i32,
    y: i32,
    right: bool,
) -> bool {
    inventory_click_page(p, width, height, x, y, right, 0)
}
pub fn inventory_click_page(
    p: &mut Player,
    width: i32,
    height: i32,
    x: i32,
    y: i32,
    right: bool,
    page: usize,
) -> bool {
    if width <= 0 || height <= 0 {
        return false;
    }
    let (gw, gh) = gui_dimensions(width, height);
    let (left, top) = inventory_origin(gw, gh);
    let (x, y) = (x * gw / width - left, y * gh / height - top);
    let col = (x - 9).div_euclid(18);
    if !(0..9).contains(&col) || x < 9 || (x - 9) % 18 >= 16 {
        return false;
    }
    if (112..128).contains(&y) {
        p.selected = col as usize;
        if right {
            p.hotbar[p.selected] = AIR;
            p.hotbar_damage[p.selected] = 0;
            p.hotbar_counts[p.selected] = 0;
        }
        return true;
    }
    if (18..108).contains(&y) && (y - 18) % 18 < 16 {
        let row = (y - 18) / 18;
        let id = (row * 9 + col) as usize + page.min(creative_max_row()) * 9;
        if let Some(&b) = CATALOG.get(id) {
            if !right {
                if item_valid(b) {
                    p.hotbar_counts[p.selected] = if p.hotbar[p.selected] == b {
                        (p.hotbar_counts[p.selected] + 1).min(max_stack(b))
                    } else {
                        1
                    };
                } else {
                    p.hotbar_counts[p.selected] = 1;
                }
                p.hotbar[p.selected] = b;
                p.hotbar_damage[p.selected] = 0;
                return true;
            }
        }
    }
    false
}
pub fn gui_dimensions(width: i32, height: i32) -> (i32, i32) {
    let mut scale = 1;
    while width / (scale + 1) >= 320 && height / (scale + 1) >= 240 {
        scale += 1;
    }
    ((width + scale - 1) / scale, (height + scale - 1) / scale)
}
unsafe fn upload(img: &Image) -> u32 {
    unsafe {
        let mut tex = 0;
        glGenTextures(1, &mut tex);
        glBindTexture(GL_TEXTURE_2D, tex);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST as i32);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST as i32);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP as i32);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP as i32);
        glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
        glTexImage2D(
            GL_TEXTURE_2D,
            0,
            GL_RGBA as i32,
            img.width as i32,
            img.height as i32,
            0,
            GL_RGBA,
            GL_UNSIGNED_BYTE,
            img.rgba.as_ptr().cast(),
        );
        tex
    }
}
unsafe fn sprite(tex: u32, x: f32, y: f32, w: f32, h: f32) {
    unsafe { sprite_alpha(tex, x, y, w, h, 1.) }
}
unsafe fn sprite_alpha(tex: u32, x: f32, y: f32, w: f32, h: f32, alpha: f32) {
    unsafe {
        glBindTexture(GL_TEXTURE_2D, tex);
        glColor4f(1., 1., 1., alpha);
        glBegin(GL_QUADS);
        for (x, y, u, v) in [
            (x, y, 0., 0.),
            (x + w, y, 1., 0.),
            (x + w, y + h, 1., 1.),
            (x, y + h, 0., 1.),
        ] {
            glTexCoord2f(u, v);
            glVertex2f(x, y);
        }
        glEnd();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventory_mouse_selection_keeps_nine_slots() {
        let w = World::new(2641);
        let mut p = w.spawn();
        let (gw, gh) = gui_dimensions(1280, 720);
        let (left, top) = inventory_origin(gw, gh);
        let click = |p: &mut Player, x: i32, y: i32, right| {
            inventory_click(
                p,
                1280,
                720,
                ((left + x) * 1280 + gw - 1) / gw,
                ((top + y) * 720 + gh - 1) / gh,
                right,
            )
        };
        assert!(click(&mut p, 17 + 18 * 7, 120, false));
        assert_eq!(p.selected, 7);
        assert!(click(&mut p, 17 + 18, 44, false));
        assert_eq!(p.hotbar[7], FENCE);
        assert!(click(&mut p, 17 + 18 * 8, 120, false));
        assert!(click(&mut p, 17 + 18 * 2, 44, false));
        assert_eq!(p.hotbar[8], SHORT_GRASS);
        assert!(click(&mut p, 17 + 18 * 8, 120, true));
        assert_eq!(p.hotbar[8], AIR);
        assert!(click(&mut p, 161, 98, false));
        assert_eq!(p.hotbar[8], RAW_COPPER_BLOCK);
        assert!(!click(&mut p, 190, 98, false));
        assert_eq!(p.hotbar.len(), 9);
    }
    #[test]
    fn hud_scale_and_slots() {
        assert_eq!(gui_dimensions(1280, 720), (427, 240));
        assert_eq!(gui_dimensions(854, 480), (427, 240));
        assert_eq!(HOTBAR.len(), 9);
        assert_eq!(HOTBAR[8], STAIR_START);
    }
}

pub fn survival_origin(gw: i32, gh: i32) -> (i32, i32) {
    ((gw - 176) / 2, (gh - 166) / 2)
}
pub fn survival_hover(w: i32, h: i32, x: i32, y: i32) -> Option<usize> {
    if w <= 0 || h <= 0 {
        return None;
    }
    let (gw, gh) = gui_dimensions(w, h);
    let (l, t) = survival_origin(gw, gh);
    let (x, y) = (x * gw / w - l, y * gh / h - t);
    (0..42).find(|&i| {
        let (a, b) = inventory_slot_pos(if i < 37 {
            i + 9
        } else if i == 41 {
            0
        } else {
            i - 36
        })
        .unwrap();
        x >= a && x < a + 16 && y >= b && y < b + 16
    })
}
pub fn survival_click(p: &mut Player, w: i32, h: i32, x: i32, y: i32, right: bool) -> bool {
    if let Some(i) = survival_hover(w, h, x, y) {
        if i < 41 {
            p.inventory_pickup(i, right);
            return true;
        }
    }
    false
}

pub fn table_hover(w: i32, h: i32, x: i32, y: i32) -> Option<usize> {
    if w <= 0 || h <= 0 {
        return None;
    }
    let (gw, gh) = gui_dimensions(w, h);
    let (l, t) = survival_origin(gw, gh);
    let (x, y) = (x * gw / w - l, y * gh / h - t);
    for slot in 0..46 {
        let (a, b) = crate::craft::table_slot_pos(slot).unwrap();
        if x >= a && x < a + 16 && y >= b && y < b + 16 {
            return Some(if slot == 0 {
                51
            } else if slot < 10 {
                42 + slot - 1
            } else {
                slot - 10
            });
        }
    }
    None
}

pub fn furnace_hover(w: i32, h: i32, x: i32, y: i32) -> Option<usize> {
    if w <= 0 || h <= 0 {
        return None;
    }
    let (gw, gh) = gui_dimensions(w, h);
    let (l, t) = survival_origin(gw, gh);
    let (x, y) = (x * gw / w - l, y * gh / h - t);
    (0..39).find(|&slot| {
        let (a, b) = crate::furnace::slot_pos(slot).unwrap();
        x >= a && x < a + 16 && y >= b && y < b + 16
    })
}
#[test]
fn generated_palette_fluid_surfaces_are_rendered_without_edits() {
    let mut world = World::new_flat(
        2641,
        FlatSpec {
            min: 0,
            height: 16,
            layers: vec![BEDROCK, WATER_START, WATER_START],
        },
    );
    let mut p = world.spawn();
    p.x = 0.5;
    p.z = 0.5;
    world.stream(p.x, p.z, 1);
    assert!(world.edits.is_empty());
    let surface = Renderer::world_fluid_cells(&world, &p);
    assert!(surface.contains_key(&(0, 2, 0)));
    let faces = Renderer::build_fluid_faces(&surface, Some(&world));
    assert!(faces.iter().any(
        |(kind, pos, f, _, _)| *kind == crate::fluid::FluidKind::Water
            && *pos == (0, 2, 0)
            && f.normal == "UP"
    ));
    assert!(
        !faces
            .iter()
            .any(|(_, pos, f, _, _)| *pos == (0, 1, 0) && f.normal == "UP")
    );
    // The fluid continues over the loaded chunk boundary; missing local edit
    // entries must not fabricate a vertical water wall at that seam.
    assert!(
        !faces
            .iter()
            .any(|(_, pos, f, _, _)| *pos == (15, 2, 0) && f.normal == "EAST")
    );
}

use crate::world::NativeId;

// Runtime QA: compare actual mesh vertices (not a separate approximation) with
// original Java ModelBlockRenderer room-face records and render a source-derived
// same-camera reference by substituting the original source vertex lighting.
type RoomKey = (Pos, usize, Pos);
#[derive(Clone, Copy)]
struct RoomValue {
    packed: u32,
    brightness: u8,
}
fn room_face_key(quad: &[Vertex]) -> Option<(Pos, usize)> {
    if quad.len() != 6 {
        return None;
    }
    let a = quad[0].pos;
    let b = quad[1].pos;
    let c = quad[2].pos;
    let u = std::array::from_fn::<f32, 3, _>(|k| b[k] - a[k]);
    let v = std::array::from_fn::<f32, 3, _>(|k| c[k] - a[k]);
    // Native full cube winding is clockwise externally.
    let n = [
        u[2] * v[1] - u[1] * v[2],
        u[0] * v[2] - u[2] * v[0],
        u[1] * v[0] - u[0] * v[1],
    ];
    let axis = (0..3).find(|&k| n[k].abs() > 0.99)?;
    if (0..3).any(|k| k != axis && n[k].abs() > 0.001) {
        return None;
    }
    let mut lo = [i32::MAX; 3];
    let mut hi = [i32::MIN; 3];
    for p in quad.iter().map(|v| v.pos) {
        for k in 0..3 {
            if p[k] != p[k].round() {
                return None;
            }
            let x = p[k] as i32;
            lo[k] = lo[k].min(x);
            hi[k] = hi[k].max(x);
        }
    }
    if (0..3).any(|k| hi[k] - lo[k] != i32::from(k != axis)) {
        return None;
    }
    let positive = n[axis] > 0.;
    if positive {
        lo[axis] -= 1;
    }
    let face = axis * 2 + usize::from(!positive);
    // Native axis order X,Y,Z matches the source direction IDs.
    Some(((lo[0], lo[1], lo[2]), face))
}
fn room_oracle(
    path: &std::path::Path,
    stage: &str,
    ao: bool,
) -> Result<BTreeMap<RoomKey, RoomValue>, String> {
    let rows = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut out = BTreeMap::new();
    for l in rows.lines().skip(1) {
        let a = l.split('\t').collect::<Vec<_>>();
        if a[0] != stage || a[1] != (if ao { "true" } else { "false" }) {
            continue;
        }
        let p = (
            a[2].parse::<i32>().map_err(|e| e.to_string())?,
            a[3].parse::<i32>().map_err(|e| e.to_string())?,
            a[4].parse::<i32>().map_err(|e| e.to_string())?,
        );
        let face = a[6].parse::<usize>().map_err(|e| e.to_string())?;
        let c = (
            a[8].parse::<f32>().map_err(|e| e.to_string())? as i32,
            a[9].parse::<f32>().map_err(|e| e.to_string())? as i32,
            a[10].parse::<f32>().map_err(|e| e.to_string())? as i32,
        );
        let val = RoomValue {
            packed: a[11]
                .parse()
                .map_err(|e: std::num::ParseIntError| e.to_string())?,
            brightness: a[12].parse::<u16>().map_err(|e| e.to_string())? as u8,
        };
        if out.insert((p, face, c), val).is_some() {
            return Err("Duplicate source room vertex".into());
        }
    }
    let expected = if stage == "emitter" { 2512 } else { 2488 };
    if out.len() != expected {
        return Err(format!(
            "Incomplete room source vertex oracle {} != {expected}",
            out.len()
        ));
    }
    Ok(out)
}
impl Renderer {
    pub unsafe fn source_room_reference(
        &mut self,
        w: &World,
        p: &Player,
        dir: &Path,
        stage: &str,
        ao: bool,
        label: &str,
        source_table: &[[u8; 3]; 256],
    ) -> Result<(), String> {
        unsafe {
            let Some(path) = std::env::var_os("XYO_SOURCE_ROOM_VERTICES") else {
                return Ok(());
            };
            let expected = room_oracle(std::path::Path::new(&path), stage, ao)?;
            let table = self
                .proof_lighting
                .as_ref()
                .ok_or("Source lighting not active")?
                .table;
            let mut lightmap_error = 0u8;
            for (i, rgb) in table.iter().enumerate() {
                for k in 0..3 {
                    lightmap_error = lightmap_error.max(rgb[k].abs_diff(source_table[i][k]));
                }
            }
            if lightmap_error > 1 {
                return Err(format!(
                    "Source room official GPU lightmap max error {lightmap_error}"
                ));
            }
            let mut seen = std::collections::BTreeSet::new();
            let mut backups = Vec::<(bool, Key, usize, [f32; 3])>::new();
            let mut bad = 0usize;
            let mut first = String::new();
            for (sampled, meshes) in [(false, &mut self.mesh), (true, &mut self.leaf_mesh)] {
                for (&chunk, mesh) in meshes.iter_mut() {
                    for (index, quad) in mesh.chunks_exact_mut(6).enumerate() {
                        let Some((block, face)) = room_face_key(quad) else {
                            continue;
                        };
                        for (i, vert) in quad.iter_mut().enumerate() {
                            let pos = (vert.pos[0] as i32, vert.pos[1] as i32, vert.pos[2] as i32);
                            let key = (block, face, pos);
                            if let Some(source) = expected.get(&key) {
                                seen.insert(key);
                                let brightness = if vert.source_factor[1] == 255. {
                                    vert.source_factor[0] as u8
                                } else {
                                    (vert.source_factor[0] * 255. / vert.source_factor[1]) as u8
                                };
                                if vert.source_packed != source.packed
                                    || brightness != source.brightness
                                {
                                    bad += 1;
                                    if first.is_empty() {
                                        first = format!(
                                            "{key:?} packed {} vs {} brightness {} vs {}",
                                            vert.source_packed,
                                            source.packed,
                                            brightness,
                                            source.brightness
                                        );
                                    }
                                }
                                backups.push((sampled, chunk, index * 6 + i, vert.light));
                                vert.light = crate::ao::sample_table(source_table, source.packed)
                                    .map(|v| v * source.brightness as f32 / 255.);
                            }
                        }
                    }
                }
            }
            if seen.len() != expected.len() {
                let missing = expected
                    .keys()
                    .filter(|k| !seen.contains(k))
                    .take(5)
                    .collect::<Vec<_>>();
                return Err(format!(
                    "Actual room mesh missing source faces {}/{} {missing:?}",
                    seen.len(),
                    expected.len()
                ));
            }
            self.draw(w, p, 1280, 720);
            Self::capture(
                &dir.join(format!("source-derived-room-{label}.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            for (sampled, chunk, index, original) in backups {
                let meshes = if sampled {
                    &mut self.leaf_mesh
                } else {
                    &mut self.mesh
                };
                meshes.get_mut(&chunk).unwrap()[index].light = original;
            }
            let file = dir.join(format!("native-room-vertex-{label}.txt"));
            std::fs::write(file,format!("actual_mesh_unique_source_vertices={} source_java_vertices={} mismatches={bad} lightmap_max_error={lightmap_error} first={first}\nsource_derived_same_camera_reference=true not_full_java_client_frame=true\n",seen.len(),expected.len())).map_err(|e|e.to_string())?;
            if bad != 0 {
                return Err(format!(
                    "Actual renderer room vertex mismatch {bad}: {first}"
                ));
            }
            let native = std::fs::read(dir.join(format!("native-light-room-{label}.bmp")))
                .map_err(|e| e.to_string())?;
            let reference = std::fs::read(dir.join(format!("source-derived-room-{label}.bmp")))
                .map_err(|e| e.to_string())?;
            if native.len() != reference.len() || native[..54] != reference[..54] {
                return Err("Room reference image format mismatch".into());
            }
            let mut max = 0u8;
            let mut changed = 0usize;
            for (&a, &b) in native[54..].iter().zip(&reference[54..]) {
                let d = a.abs_diff(b);
                max = max.max(d);
                changed += usize::from(d != 0);
            }
            std::fs::write(dir.join(format!("source-derived-room-{label}-pixel-proof.txt")),format!("actual_native_frame_vs_source_java_vertex_and_official_gpu_lightmap_reference=true raw_rgb_channels={} changed_channels={changed} max_channel_error={max} source_scope=lighting_with_same_native_geometry_texture_rasterizer_not_full_java_client\n",native.len()-54)).map_err(|e|e.to_string())?;
            if max > 2 {
                return Err(format!(
                    "Same-camera source-derived room pixel mismatch max={max} changed={changed}"
                ));
            }
            Ok(())
        }
    }
}

/// Actual source BlockBehaviour.Properties.OffsetFunction. Selection shapes
/// for these six plants remain fixed local AABBs; never offset collision/ray.
pub fn source_model_offset(b: NativeId, p: Pos) -> [f64; 3] {if crate::dry_vegetation::is(b){return crate::dry_vegetation::offset(b,p)}
    if crate::small_dripleaf::Small::decode(b).is_some(){return crate::small_dripleaf::offset(p)}
    if crate::pointed::profile(b).is_some() {
        return crate::pointed::offset(p);
    }
    if b == SHORT_GRASS || b == crate::fern::FERN {
        let mut d = crate::oak_sapling::flower_offset(p);
        let seed = block_render_seed((p.0, 0, p.2));
        d[1] = (((seed >> 4 & 15) as f32 / 15.) as f64 - 1.) * 0.2f32 as f64;
        return d;
    }
    if b == DANDELION
        || b == crate::oak_sapling::POPPY
        || (crate::forest_flower::is_flower(b) && !crate::forest_flower::is_tall(b))
        || crate::tall_grass::is_tall(b)
        || crate::fern::is_large(b)
    {
        return crate::oak_sapling::flower_offset(p);
    }
    [0.; 3]
}
#[test]
fn source_grass_fern_model_offsets_fixed_selection_when_supplied() {
    let Ok(dir) = std::env::var("XYO_PLANT_OFFSET_REFERENCE") else {
        return;
    };
    let mut n = 0;
    let mut checked = 0;
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    for line in
        std::fs::read_to_string(std::path::Path::new(&dir).join("source-plant-offset-shape.tsv"))
            .unwrap()
            .lines()
    {
        let v = line.split('\t').collect::<Vec<_>>();
        assert_eq!(v[0], "S");
        let b = match v[1] {
            "short_grass" => SHORT_GRASS,
            "fern" => crate::fern::FERN,
            "tall_grass" => {
                if v[3].contains("half=upper") {
                    crate::tall_grass::UPPER
                } else {
                    crate::tall_grass::LOWER
                }
            }
            "large_fern" => {
                if v[3].contains("half=upper") {
                    crate::fern::UPPER
                } else {
                    crate::fern::LOWER
                }
            }
            _ => panic!("{line}"),
        };
        let at = (
            v[4].parse::<i32>().unwrap(),
            v[5].parse::<i32>().unwrap(),
            v[6].parse::<i32>().unwrap(),
        );
        assert_eq!(
            block_render_seed((at.0, 0, at.2)),
            v[7].parse::<i64>().unwrap(),
            "{line}"
        );
        let got = source_model_offset(b, at);
        for i in 0..3 {
            assert!(
                (got[i] - v[8 + i].parse::<f64>().unwrap()).abs() < 1e-14,
                "{line} {got:?}"
            )
        }
        // Place one of each source state away from the build ceiling to verify
        // actual Native selection/collision path; offsets differ per coordinate.
        let q = (at.0, 111, at.2);
        w.load_chunk(World::key(q.0, q.2));
        for y in 109..=113 {
            w.set((q.0, y, q.2), AIR);
        }
        w.drops.clear();
        let lower = (
            q.0,
            q.1 - if matches!(b, crate::tall_grass::UPPER | crate::fern::UPPER) {
                1
            } else {
                0
            },
            q.2,
        );
        w.set((lower.0, lower.1 - 1, lower.2), GRASS);
        if crate::tall_grass::is_tall(b) {
            assert!(crate::tall_grass::place(&mut w, lower, (0, 1, 0)));
        } else if crate::fern::is_large(b) {
            assert!(crate::fern::place(&mut w, lower, (0, 1, 0)));
        } else {
            assert!(w.set(q, b));
        }
        assert_eq!(w.get(q.0, q.1, q.2), b, "{line} fixture native state");
        let (a, z) = w.boxes(q)[0].expect("Source plant outline");
        for (i, g) in a.into_iter().chain(z).enumerate() {
            assert_eq!(g, v[11 + i].parse::<f32>().unwrap(), "{line} selection");
        }
        assert_eq!(w.collision_boxes(q), [None; 8]);
        w.set(q, AIR);
        w.drops.clear();
        n += 1;
        checked += 1;
    }
    assert_eq!((n, checked), (1200, 1200));
    println!("source_grass_fern_model_offsets1200_fixed_selection_empty_collision_exact=true");
}










#[test]fn source_rooted_dirt_weighted_positions_when_supplied(){
    let Ok(file)=std::env::var("XYO_ROOTED_DIRT_WEIGHT_REFERENCE") else{return};use sha2::{Digest,Sha256};let raw=std::fs::read(file).unwrap();assert_eq!(format!("{:x}",Sha256::digest(&raw)),"e424a354ae5940aa8c744e72f2e0affd9ce0a9003df5cf8a4e860726829aa0bb");let mut count=[0;4];let mut rows=0;
    for l in std::str::from_utf8(&raw).unwrap().lines(){let f=l.split('\t').collect::<Vec<_>>();assert_eq!(f.len(),8);assert_eq!(f[0],"W");let pos=(f[1].parse().unwrap(),f[2].parse().unwrap(),f[3].parse().unwrap());let seed=f[4].parse::<i64>().unwrap();assert_eq!(block_render_seed(pos),seed,"{l}");let (i,mut state)=weighted_variant_state(pos,&[1,1,1,1]);assert_eq!(weighted_variant(pos,&[1,1,1,1]),i);assert_eq!(i,f[5].parse::<usize>().unwrap(),"{l}");assert_eq!(i*90,f[6].parse::<usize>().unwrap());let mut next32=||{state=state.wrapping_mul(0x5deece66d).wrapping_add(0xb)&((1u64<<48)-1);(state>>16)as i32 as i64};let next=next32().wrapping_shl(32).wrapping_add(next32());assert_eq!(next,f[7].parse::<i64>().unwrap(),"{l}");count[i]+=1;rows+=1;}
    assert_eq!((rows,count),(1859,[447,500,465,447]));println!("source_rooted_dirt_positional_weighted1859_original_seed_index_rotation_and_nextLong_exact=true counts={count:?}");
}
