from pathlib import Path
import sys
p=Path(sys.argv[1]);s=p.read_text(encoding='utf8');a=s.index('unsafe fn natural_ceiling_moss_proof(');b=s.index('unsafe fn spore_world_proof(',a);fn=s[a:b].replace('natural_ceiling_moss_proof','natural_standalone_vine_proof').replace('enable_v32()','enable_v34()').replace('overworld_source_ceiling_moss_v32','overworld_source_standalone_vines_v34').replace('(7105, -2, 3397)','(7106, -2, 3409)').replace('ceiling-moss-vines','standalone-cave-vines').replace('ceiling-moss-v32-natural-isolated','standalone-vines-v34-natural-isolated').replace('worldgen_version=v32 natural_stage9_index=30','worldgen_version=v34 natural_stage9_index=31');assert '(7106, -2, 3409)' in fn and 'enable_v34()' in fn
hook='''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_STANDALONE_VINES_NATURAL_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;
            let sky=sky_source.as_ref().ok_or("Source sky missing")?;
            let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            natural_standalone_vine_proof(&cfg,&mut renderer,dir,env,sky,moon)?;
            fs::write(dir.join("standalone-vines-natural-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(())
        }
''';marker='        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_SPORE_NATURAL_ONLY_QA").is_some()){' ;assert s.count(marker)==1;s=s.replace(marker,hook+marker);p.write_text(s+'\n'+fn,encoding='utf8')
