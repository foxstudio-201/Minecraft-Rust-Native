from pathlib import Path
import hashlib,json
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-520dev-grouped-acacia-rebase-prestage');p=q/'native-run'/'src'/'assets.rs';b=p.read_bytes();a=b
for old,new in [(b'(216*16,16)',b'(221*16,16)'),(b'213+i',b'218+i'),(b'actual_complete_atlas216_tiles_source_alpha',b'actual_complete_atlas221_tiles_source_alpha')]:
 assert a.count(old)==(3 if old==b'213+i' else 1),(old,a.count(old))
 a=a.replace(old,new)
anchor=b'    println!("source_dry_vegetation_production_atlas3_states12_quads_actual_complete_atlas221_tiles_source_alpha_and_opaque_rgb_exact=true");'
assert a.count(anchor)==1
test=b'''    // Original Acacia adds five distinct terrain layer keys: authored sapling,
    // log side/end, raw untinted leaf and the existing inventory-style tinted leaf.
    let tile_matches=|tile:usize,image:&Image,tint:[u8;3]|->bool{
      if (image.width,image.height)!=(16,16){return false}
      (0..16).all(|y|(0..16).all(|x|{
        let s=(y*16+x)*4;let a=(y*atlas.width as usize+tile*16+x)*4;
        let src=&image.rgba[s..s+4];let dst=&atlas.image[a..a+4];
        dst[3]==src[3]&&(src[3]==0||(0..3).all(|k|dst[k]==((src[k]as f32*tint[k]as f32/255.0).round()as u8)))
      }))
    };
    use crate::acacia_tree as ac;
    let sap=&atlas.models["acacia_sapling"];assert_eq!(sap.len(),4);
    let st=sap[0].tile;assert!(sap.iter().all(|q|q.tile==st&&q.cull_face.is_none()&&q.tint_index.is_none()&&!q.ambient_occlusion));
    let sprite=png(r.read("assets/minecraft/textures/block/acacia_sapling.png").unwrap()).unwrap();assert!(tile_matches(st,&sprite,[255;3])&&atlas.leaf_mip_tiles[st]);
    let log_side=png(r.read("assets/minecraft/textures/block/acacia_log.png").unwrap()).unwrap();let log_top=png(r.read("assets/minecraft/textures/block/acacia_log_top.png").unwrap()).unwrap();
    let mut log_tiles=std::collections::BTreeSet::new();
    for b in ac::LOG_X..=ac::LOG_Z{let key=crate::world::generic_cube_key(b).unwrap();let mesh=&atlas.models[&key];assert_eq!(mesh.len(),6);for q in mesh{assert!(q.cull_face.is_some()&&q.tint_index.is_none());assert!(tile_matches(q.tile,&log_side,[255;3])||tile_matches(q.tile,&log_top,[255;3]));log_tiles.insert(q.tile);}}
    assert_eq!(log_tiles.len(),2);assert!(log_tiles.iter().any(|&t|tile_matches(t,&log_side,[255;3]))&&log_tiles.iter().any(|&t|tile_matches(t,&log_top,[255;3])));
    let leaf=png(r.read("assets/minecraft/textures/block/acacia_leaves.png").unwrap()).unwrap();
    let lt=atlas.models[&format!("leaf/{}",ac::LEAF_END)][0].tile;
    for b in ac::LEAF_START..=ac::LEAF_END{let m=&atlas.models[&format!("leaf/{b}")];assert_eq!(m.len(),6);assert!(m.iter().all(|q|q.tile==lt&&q.tint_index==Some(0)&&q.cull_face.is_some()));}
    assert!(tile_matches(lt,&leaf,[255;3])&&atlas.leaf_mip_tiles[lt]);
    let tinted=&atlas.models["cube/acacia_leaves"];assert_eq!(tinted.len(),6);let tt=tinted[0].tile;assert!(tinted.iter().all(|q|q.tile==tt&&q.tint_index==Some(0)));assert!(tile_matches(tt,&leaf,[72,181,24]));
    let all=log_tiles.into_iter().chain([st,lt,tt]).collect::<std::collections::BTreeSet<_>>();assert_eq!(all.len(),5);
    println!("source_acacia_production_atlas5_new_layer_keys28_leaf_states3_logs1_sapling_source_alpha_opaque_rgb_exact=true");
'''
# Image type follows original png() return, validate declaration from source before editing.
assert b'struct Image' in a
# keep native current dry source atlas proof and append new actual source verification
a=a.replace(anchor,test+anchor)
p.write_bytes(a)
(q/'acacia-atlas-source-test-edit.json').write_text(json.dumps(dict(before=hashlib.sha256(b).hexdigest().upper(),after=hashlib.sha256(a).hexdigest().upper(),expectedNewLayers=5,oldTileCount=216,newTileCount=221,dryIndices=[218,219,220],scope='source-authored exact texture/alpha/mesh proof in existing complete startup test'),indent=2)+'\n')
print(hashlib.sha256(a).hexdigest().upper())