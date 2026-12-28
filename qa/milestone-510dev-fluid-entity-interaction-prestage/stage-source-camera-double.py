from pathlib import Path
p=Path(r'D:\dev\26.4.1 Rust\qa\milestone-510dev-fluid-entity-interaction-prestage\native-run\src\main.rs');s=p.read_text(encoding='utf8');a='''                            &render_player,
                            env_source.as_ref().ok_or("Missing source environment")?,''';b='''                            &render_player,
                            [interp[0],interp[1]+render_player.camera_eye_override.unwrap_or(render_player.pose.eye()) as f64,interp[2]],
                            env_source.as_ref().ok_or("Missing source environment")?,''';assert s.count(a)==1;s=s.replace(a,b);a='self.refresh_camera_at(renderer, w, p, p, env, sky, moon, partial, 1.)';assert s.count(a)==1;s=s.replace(a,'self.refresh_camera_at(renderer, w, p, p, p.death_camera_eye(1.), env, sky, moon, partial, 1.)');a='''        camera: &Player,
        env: &environment::Environment,
        sky: &environment::SkyEnvironment,
        moon: &stars::MoonTimeline,
        partial: f32,
        frame_delta_ticks: f32,''';b='''        camera: &Player,
        source_camera_eye: [f64;3],
        env: &environment::Environment,
        sky: &environment::SkyEnvironment,
        moon: &stars::MoonTimeline,
        partial: f32,
        frame_delta_ticks: f32,''';assert s.count(a)==1;s=s.replace(a,b);a='''        let eye = camera.eye();
        let cell = eye.map(|v| v.floor() as i32);
        use fluid_fog::Medium;
        let medium=fluid_fog::camera_medium(eye.map(f64::from),''';b='''        // Original camera medium uses the interpolated double position before
        // the source float surface addition; preserve this separate from GL's f32 camera.
        let eye = camera.eye();
        let cell = source_camera_eye.map(|v| v.floor() as i32);
        use fluid_fog::Medium;
        let medium=fluid_fog::camera_medium(source_camera_eye,''';assert s.count(a)==1;s=s.replace(a,b);a='let local=p.eye().map(|v|v.floor()as i32);let(b,s)=renderer.proof_levels';assert s.count(a)==1;s=s.replace(a,'let local=p.death_camera_eye(1.).map(|v|v.floor()as i32);let(b,s)=renderer.proof_levels');p.write_text(s,encoding='utf8')
