from pathlib import Path
import sys
q=Path(sys.argv[1]);f=q/'native-run/src/main.rs';p=f.read_text(encoding='utf8');a='        let save=dir.join("pale-carpet-isolated.xyo");';assert p.count(a)==1
camera='''        let mask9_both_faces=|w:&mut World,actor:&Player,renderer:&mut Renderer,live:&mut LiveEnvironment,name:&str|->Result<(),String>{unsafe{
            let mut camera=*actor;camera.motion_position=None;camera.camera_eye_override=None;camera.x=cx as f32+7.5;camera.z=cz as f32+4.5;camera.y=111.7;camera.yaw=-36.8699;camera.pitch=-17.;
            let eye=camera.eye();assert_eq!(w.get(eye[0].floor() as i32,eye[1].floor() as i32,eye[2].floor() as i32),AIR,"Both-face camera must be in air");
            for (y,height) in [(111,0.5f32),(112,0.3f32)] {for (x,z,face) in [(cx as f32+4.5,cz as f32+0.03,(0,0,1)),(cx as f32+4.03,cz as f32+0.5,(1,0,0))]{let delta=[x-eye[0],y as f32+height-eye[1],z-eye[2]];let length=delta.iter().map(|x|x*x).sum::<f32>().sqrt();let hit=w.hit(eye,delta.map(|x|x/length),8.).ok_or("Source mask9 inside face ray missed")?;assert_eq!(hit.block,(cx+4,y,cz),"Source mask9 face visible");assert_eq!(hit.face,face,"Source mask9 inward face unobstructed");}}
            live.refresh(renderer,w,&camera,env,sky,moon)?;renderer.sync(w,&camera);renderer.draw(w,&camera,1280,720);Renderer::capture(&dir.join(name),1280,720).map_err(|e|e.to_string())?;Ok(())
        }};
        mask9_both_faces(&mut w,&p,renderer,&mut live,"native-pale-carpet-mask9-both-faces.bmp")?;
''';p=p.replace(a,camera+a);a='        p.x=cx as f32+2.5;p.z=cz as f32+5.5;';assert p.count(a)==1;p=p.replace(a,'        mask9_both_faces(&mut w,&p,renderer,&mut live,"native-pale-carpet-mask9-both-faces-reopened.bmp")?;\n'+a);p=p.replace('double_height_cleanup_single_item_drop=true natural_and_bonemeal_deferred=true states=','double_height_cleanup_single_item_drop=true mask9_north_west_lower_upper_inward_rays_exact=true supplementary_same_camera_reopen=true natural_and_bonemeal_deferred=true states=');f.write_text(p,encoding='utf8')
