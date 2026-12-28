from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-510dev-fluid-entity-interaction-prestage');p=q/'native-run/src/main.rs';s=p.read_text(encoding='utf8');needle='        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_FLUID_UNLOAD_ONLY_QA").is_some())';i=s.index(needle);s=s[:i]+'''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_FLUID_ENTITY_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;let sky=sky_source.as_ref().ok_or("Source sky missing")?;let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            source_fluid_entity_actual_proof(&cfg,&mut renderer,dir,env,sky,moon)?;fs::write(dir.join("fluid-entity-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(())
        }
'''+s[i:];s+='\n'+(q/'fluid-entity-actual-proof.draft.rs').read_text(encoding='utf-8-sig');p.write_text(s,encoding='utf8')
