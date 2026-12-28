from pathlib import Path
import sys
q=Path(sys.argv[1]);p=q/'native-run/src/main.rs';s=p.read_text(encoding='utf8')
a='        // Actual native hotbar selection and distinct offhand, using source tick state.'
assert s.count(a)==1
s=s.replace(a,'''        if std::env::var_os("XYO_ORIGINAL_ALL_HELD_MATERIALS_QA").is_some(){
            let catalog=source_catalog::installed()?;
            let source_id=|name:&str|->Result<NativeId,String>{let n=format!("minecraft:{name}");if let Some(id)=craft::item_id(&n){if CATALOG.contains(&id){return Ok(id)}}CATALOG.iter().copied().find(|id|catalog.source_item(*id)==Some(n.as_str())||catalog.source_block(*id).is_some_and(|b|b.name==n)).ok_or_else(||format!("Source held catalog item {name} missing"))};
            for (name,tick) in [("grass_block",0),("oak_leaves",0),("birch_leaves",0),("spruce_leaves",0),("acacia_leaves",0),("jungle_leaves",0),("azalea",0),("flowering_azalea",0),("azalea_leaves",0),("flowering_azalea_leaves",0),("cactus",0),("dirt_path",0),("spore_blossom",0),("big_dripleaf",0),("small_dripleaf",0),("rooted_dirt",0),("ice",0),("dandelion",0),("short_grass",0),("tall_grass",0),("fern",0),("large_fern",0),("vine",0),("magma_block",0),("magma_block",1),("magma_block",4),("magma_block",7),("magma_block",8),("magma_block",15),("magma_block",16),("magma_block",23),("magma_block",24)]{
                let id=source_id(name)?;let label=format!("material-{name}-{tick:02}");renderer.set_qa_atlas_tick(Some(tick));p.set_inventory_stack(27,ItemStack::new(id,1));p.offhand=ItemStack::EMPTY;
                renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join(format!("native-hand-{label}-baseline.bmp")),1280,720).map_err(|e|e.to_string())?;
                let(proof,vertices)=renderer.draw_original_hand_proof(&w,&p,1280,720,&skins[0],true,id,AIR,0.,Swing::None,None,Pose::default(),[0.;2])?;
                Renderer::capture(&dir.join(format!("native-hand-{label}.bmp")),1280,720).map_err(|e|e.to_string())?;fs::write(dir.join(format!("native-hand-{label}-vertices.tsv")),vertices).map_err(|e|e.to_string())?;rows.push(format!("{label} {proof}"));
            }
            renderer.set_qa_atlas_tick(None);
        }
'''+a)
p.write_text(s,encoding='utf8')
p=q/'native-run/src/render.rs';s=p.read_text(encoding='utf8').replace('generated_and_opaque_source_cuboids=true','source_generated_and_cuboid_materials=true');p.write_text(s,encoding='utf8')
