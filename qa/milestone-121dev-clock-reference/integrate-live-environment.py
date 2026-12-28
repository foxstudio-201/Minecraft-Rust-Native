from pathlib import Path
def read(f):return Path(f).read_text(encoding="utf-8")
def write(f,s):Path(f).write_text(s,encoding="utf-8")
def rep(a,b,n=1):
 global s
 assert s.count(a)>=n,(a,s.count(a))
 s=s.replace(a,b,n)
runtime=read("qa/milestone-121dev-clock-reference/runtime-environment-stage.rs").lstrip("\ufeff")
i=runtime.index("struct LiveEnvironment")
f="src/lightblocks.rs";s=read(f)+"\n"+runtime[:i];write(f,s)
f="src/main.rs";s=read(f)
rep('''        let is_proof = cfg.proof.is_some();''','''        let is_proof = cfg.proof.is_some();
        let runtime_profiles=if !is_proof && !cfg.prototype{Some(lightblocks::installed_profiles()?)}else{None};''')
rep('''            if (is_proof || cfg.live_source_lighting) && cfg.sky_reference.is_some() {
                sky_source = Some(environment::SkyEnvironment::from_reference(&mut reference)?);
                if let Some(path) = cfg.star_reference.as_ref() {
                    let moon = stars::MoonTimeline::from_reference(&mut reference)?;
                    moon.verify(path)?;
                    moon_source = Some(moon);
                    stars::verify(path)?;
                }''','''            if runtime_profiles.is_some() || (is_proof || cfg.live_source_lighting) && cfg.sky_reference.is_some() {
                sky_source=Some(environment::SkyEnvironment::from_reference(&mut reference)?);
                let moon=stars::MoonTimeline::from_reference(&mut reference)?;
                if let Some(path)=cfg.star_reference.as_ref(){moon.verify(path)?;stars::verify(path)?;}
                moon_source=Some(moon);''')
rep('''            if (is_proof || cfg.live_source_lighting) && cfg.light_block_reference.is_some() {''','''            if runtime_profiles.is_some() || (is_proof || cfg.live_source_lighting) && cfg.light_block_reference.is_some() {''')
rep('''        if cfg.star_reference.is_some() {
            renderer.enable_proof_stars();
        }''','''        if runtime_profiles.is_some() || cfg.star_reference.is_some() {
            renderer.enable_proof_stars();
        }''')
start=s.index('                let live_table = if cfg.live_source_lighting {')
end=s.index('                ShowWindow(hwnd, SW_SHOW);',start)
s=s[:start]+'''                let mut live_environment=if let Some(profiles)=runtime_profiles.clone(){
                    Some(LiveEnvironment::new(profiles.clone(),profiles))
                }else if cfg.live_source_lighting{
                    Some(LiveEnvironment::new(cfg.light_block_reference.clone().ok_or("Missing source light profiles")?,cfg.ao_reference.clone().ok_or("Missing source AO profiles")?))
                }else{None};
'''+s[end:]
a=s.index('                    if let Some(table) = live_table {')
b=s.index('                    if !paused {',a)
s=s[:a]+s[b:]
# source game movement wrapper returns whether redstone changed, world revision now catches it
rep('''                            let redstone_stepped = w.gameplay_travel_tick(''','''                            w.gameplay_travel_tick(''')
rep('''                            if redstone_stepped && live_table.is_some() {
                                renderer.update_proof_lighting(&w, false)?;
                            }
''','')
rep('''                                if mining_control.tick(&mut w, &mut p, active && l, loot)
                                    && live_table.is_some()
                                {
                                    renderer.update_proof_lighting(&w, false)?;
                                }''','''                                mining_control.tick(&mut w,&mut p,active&&l,loot);''')
# remove changed accumulator only used by retired light path
rep('                    let mut changed = false;\n','')
s=s.replace('changed |= w.interact(&p, false);','w.interact(&p,false);').replace('changed |= w.interact_item(&mut p, true);','w.interact_item(&mut p,true);')
# Same shared refresh in death and normal path before sync.
a='''                        renderer.sync(&mut w, &p);
                        renderer.draw(&w, &p, width, height);'''
b='''                        if let Some(runtime)=live_environment.as_mut(){runtime.refresh(&mut renderer,&mut w,&p,env_source.as_ref().ok_or("Missing source environment")?,sky_source.as_ref().ok_or("Missing source sky")?,moon_source.as_ref().ok_or("Missing source moon")?)?;}
                        renderer.sync(&mut w, &p);
                        renderer.draw(&w, &p, width, height);'''
rep(a,b)
rep('''                    renderer.set_crack_stage(mining_control.stage());
                    renderer.sync(&mut w, &p);''','''                    renderer.set_crack_stage(mining_control.stage());
                    if let Some(runtime)=live_environment.as_mut(){runtime.refresh(&mut renderer,&mut w,&p,env_source.as_ref().ok_or("Missing source environment")?,sky_source.as_ref().ok_or("Missing source sky")?,moon_source.as_ref().ok_or("Missing source moon")?)?;}
                    renderer.sync(&mut w, &p);''')
# Ensure no stale optional runtime variables remained
assert "live_table" not in s and "live_center" not in s
s+="\n"+runtime[i:]
write(f,s)
