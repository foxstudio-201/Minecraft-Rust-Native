import pathlib,sys
p=pathlib.Path(sys.argv[1]); old=pathlib.Path(sys.argv[2]).read_text();t=p.read_text()
helper=old[old.index('fn source_birch_natural_camera('):]
# helper at EOF in birch exact proof
helper=helper.replace('source_birch_natural_camera','source_spruce_natural_camera').replace('crate::birch_tree as b','crate::spruce_tree as b').replace('if tall{10}else{6}','if tall{20}else{6}').replace('hi+3','hi+4').replace('hi-3','hi-8').replace('abs()<=4','abs()<=6').replace('for radius in [13.,16.,19.,22.,25.]','for radius in [15.,19.,23.,27.,31.,35.]').replace('for dy in [1.8,3.,5.,7.,10.,13.]','for dy in [2.,4.,6.,9.,12.,15.,18.,22.]').replace('logs<(height as usize/2)','logs<(height as usize/3)').replace('(26-radius as usize)','(36-radius as usize)').replace('No safe natural birch camera','No safe natural spruce camera')
assert helper.count('fn source_spruce_natural_camera(')==1
start=t.index('unsafe fn natural_spruce_world_proof(');end=t.index('\nunsafe fn source_light_visual_world_proof(',start);f=t[start:end]
f=f.replace('        let mut stats = Vec::new();','        let mut stats = Vec::new();\n        let mut cameras=Vec::new();')
f=f.replace('            let (mut logs, mut leaves) = (0, 0);','            let (mut logs, mut leaves) = (0, 0);\n            let mut local=std::collections::BTreeMap::new();')
f=f.replace('sample.insert(pos, id);','sample.insert(pos, id); local.insert(pos,id);')
s=f.index('            p.x = x as f32 + 7.;');e=f.index('            live.refresh',s)
f=f[:s]+'''            let(camera,proof)=source_spruce_natural_camera(&w,(x,y,z),&local,height>20)?;
            [p.x,p.y,p.z,p.yaw,p.pitch]=camera;
            w.stream(p.x,p.z,2);
            cameras.push((label,camera));
            stats.push(format!("{label}_camera {proof}"));
'''+f[e:]
s=f.index('        live.refresh(renderer, &mut w, &p, env, sky, moon)?;',f.index('        for (&(x, y, z), &id) in &sample'))
e=f.index('        fs::write',s)
f=f[:s]+'''        for(label,camera) in cameras {
            [p.x,p.y,p.z,p.yaw,p.pitch]=camera;
            w.stream(p.x,p.z,2);
            live.refresh(renderer,&mut w,&p,env,sky,moon)?;
            renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);
            Renderer::capture(&dir.join(format!("native-{label}-spruce-reopened.bmp")),1280,720).map_err(|e|e.to_string())?;
        }
'''+f[e:]
f=f.replace('old_v25_generator_separate=true','old_v25_generator_separate=true safe_source_derived_all_five_cameras=true all_five_same_view_reopen=true natural_terrain_unmodified=true')
t=t[:start]+f+t[end:]+'\n'+helper
p.write_text(t)
