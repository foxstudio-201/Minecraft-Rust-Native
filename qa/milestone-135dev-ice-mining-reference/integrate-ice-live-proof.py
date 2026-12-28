from pathlib import Path
p=Path('src/main.rs');s=p.read_text()
key='        // Focused source cloud GPU proof uses the same real runtime helper as full regression.'
insert='''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_ICE_MINING_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;
            let sky=sky_source.as_ref().ok_or("Source sky missing")?;
            let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            let loot=loot.as_ref().ok_or("Original loot missing")?;
            ice_mining_world_proof(&cfg,&mut renderer,dir,env,sky,moon,loot)?;
            fs::write(dir.join("ice-mining-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;
            return Ok(())
        }
'''
assert s.count(key)==1;s=s.replace(key,insert+key)
s+='\n'+Path('../ice-mining-world-proof.rs').read_text(encoding='utf-8-sig');p.write_text(s)
