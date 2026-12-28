from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage')
p=q/'native-run/src/assets.rs';s=p.read_text()
a='        } else if let Some((model, angle, faces, culls)) = dripleaf_source_variant(b) {'
b='''        } else if let Some(cocoa) = crate::cocoa::Cocoa::decode(b) {
            // The original pod has six body faces plus two authored stalk faces.
            let authored=format!("minecraft:block/cocoa_stage{}",cocoa.age);
            let angle=match cocoa.facing {crate::cocoa::Dir::South=>0,crate::cocoa::Dir::West=>90,crate::cocoa::Dir::North=>180,crate::cocoa::Dir::East=>270,_=>unreachable!()};
            if name!="cocoa" || v["model"].as_str()!=Some(authored.as_str())
                || v["x"].as_u64().unwrap_or(0)!=0 || v["y"].as_u64().unwrap_or(0)!=angle
                || v["uvlock"].as_bool().unwrap_or(false) || w!=1 || mesh.len()!=8
                || mesh.iter().any(|q|q.cull_face.is_some()||q.tint_index.is_some()||q.ambient_occlusion) {
                return Err(format!("Original cocoa authored six body and two stalk faces mismatch {authored} {angle}"));
            }
'''+a
assert s.count(a)==1;s=s.replace(a,b)
a='    assert_eq!((atlas.width, atlas.height), (221 * 16, 16));'
assert s.count(a)==1
s=s.replace(a,'''    // Three authored cocoa textures, raw and tinted Jungle leaf, sapling,
    // and four side/end sources for normal/stripped logs add ten layers.
    assert_eq!((atlas.width, atlas.height), ((221+10) * 16, 16));''')
# old dry slots now relocated; assert exact final three model-derived source addresses 
s=s.replace('q.tile == 218 + i','q.tile == 228 + i').replace('atlas.leaf_mip_tiles[218 + i]','atlas.leaf_mip_tiles[228 + i]').replace('(218 + i) * 16','(228 + i) * 16')
a='    assert_eq!(all.len(), 5);'
assert s.count(a)==1
b=a+'''
    use crate::jungle_tree as j;
    let sap=&atlas.models["jungle_sapling"];
    let st=sap[0].tile;
    let sprite=png(r.read("assets/minecraft/textures/block/jungle_sapling.png").unwrap()).unwrap();
    assert_eq!(sap.len(),4);
    assert!(sap.iter().all(|q|q.tile==st&&q.cull_face.is_none()&&q.tint_index.is_none()&&!q.ambient_occlusion));
    assert!(tile_matches(st,&sprite,[255;3])&&atlas.leaf_mip_tiles[st]);
    let sources=["jungle_log","jungle_log_top","stripped_jungle_log","stripped_jungle_log_top"].map(|name|png(r.read(&format!("assets/minecraft/textures/block/{name}.png")).unwrap()).unwrap());
    let mut jt=std::collections::BTreeSet::new();
    for b in j::log_ids(){
        let mesh=&atlas.models[&crate::world::generic_cube_key(b).unwrap()];
        assert_eq!(mesh.len(),6);
        for q in mesh {assert!(q.cull_face.is_some()&&q.tint_index.is_none());assert!(sources.iter().any(|im|tile_matches(q.tile,im,[255;3])));jt.insert(q.tile);}
    }
    assert_eq!(jt.len(),4);
    assert!(sources.iter().all(|im|jt.iter().any(|&t|tile_matches(t,im,[255;3]))));
    let leaf=png(r.read("assets/minecraft/textures/block/jungle_leaves.png").unwrap()).unwrap();
    let lt=atlas.models[&format!("leaf/{}",j::LEAF_END)][0].tile;
    for b in j::LEAF_START..=j::LEAF_END{
        let m=&atlas.models[&format!("leaf/{b}")];assert_eq!(m.len(),6);
        assert!(m.iter().all(|q|q.tile==lt&&q.tint_index==Some(0)&&q.cull_face.is_some()));
    }
    assert!(tile_matches(lt,&leaf,[255;3])&&atlas.leaf_mip_tiles[lt]);
    let tt=atlas.models["cube/jungle_leaves"][0].tile;
    assert!(tile_matches(tt,&leaf,[72,181,24]));
    let mut ct=std::collections::BTreeSet::new();
    for b in crate::cocoa::START..=crate::cocoa::END{
        let c=crate::cocoa::Cocoa::decode(b).unwrap();
        let mesh=&atlas.models[&crate::world::generic_cube_key(b).unwrap()];
        let im=png(r.read(&format!("assets/minecraft/textures/block/cocoa_stage{}.png",c.age)).unwrap()).unwrap();
        assert_eq!(mesh.len(),8);
        let t=mesh[0].tile;
        assert!(mesh.iter().all(|q|q.tile==t&&q.tint_index.is_none()&&q.cull_face.is_none()&&!q.ambient_occlusion));
        assert!(tile_matches(t,&im,[255;3])&&atlas.leaf_mip_tiles[t]);ct.insert(t);
    }
    assert_eq!(ct.len(),3);
    let new_layers=jt.into_iter().chain(ct).chain([st,lt,tt]).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(new_layers.len(),10);
    println!("source_jungle_cocoa_production_atlas10_new_layer_keys28_leaf_states12_log_wood_states12_cocoa_states96_quads_source_alpha_and_opaque_rgb_exact=true");
'''
s=s.replace(a,b)
s=s.replace('source_dry_vegetation_production_atlas3_states12_quads_actual_complete_atlas221_tiles','source_dry_vegetation_production_atlas3_states12_quads_actual_complete_atlas231_tiles')
p.write_text(s)
print('source atlas cocoa route and exact per-state/source layer checks')