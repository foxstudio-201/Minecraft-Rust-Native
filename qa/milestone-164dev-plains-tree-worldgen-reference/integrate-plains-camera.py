from pathlib import Path
q=Path("qa/milestone-164dev-plains-tree-worldgen-reference")
f=q/"visual-mean-padded-camera-run/src/main.rs";s=f.read_text(encoding="utf8")
a="        assert_eq!((logs, leaves), (5, 54));"
b=a+'\n        let (camera0,camera1,camera_report)=source_plains_camera_candidates(&w,(x,y,z),&original)?;let [px,py,pz,yaw,pitch]=camera0;p.x=px;p.y=py;p.z=pz;p.yaw=yaw;p.pitch=pitch;w.stream(p.x,p.z,2);fs::write(dir.join("native-plains-camera-proof.txt"),camera_report).map_err(|e|e.to_string())?;'
assert s.count(a)==1;s=s.replace(a,b)
a='''        p.x = x as f32 + 5.0;
        p.y = y as f32 + 1.2;
        p.z = z as f32 + 8.;
        p.yaw = -32.;
        p.pitch = -4.;'''
assert s.count(a)==1;s=s.replace(a,'        let [px,py,pz,yaw,pitch]=camera1;p.x=px;p.y=py;p.z=pz;p.yaw=yaw;p.pitch=pitch;w.stream(p.x,p.z,2);')
s+='\n'+(q/"plains-camera-source.rs").read_text(encoding="utf8")
f.write_text(s,encoding="utf8",newline="\n")
