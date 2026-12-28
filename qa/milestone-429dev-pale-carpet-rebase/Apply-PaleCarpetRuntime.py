from pathlib import Path
import sys
q=Path(sys.argv[1]);p=q/'native-run/src/main.rs';s=p.read_text(encoding='utf8');f=q/'PaleCarpetRuntimeProof.rs';anchor='        if let Some(dir) = cfg\n            .proof\n            .as_ref()\n            .filter(|_| std::env::var_os("XYO_MOSS_VEGETATION_ONLY_QA").is_some())'
assert s.count(anchor)==1
branch='''        if let Some(dir) = cfg.proof.as_ref().filter(|_| std::env::var_os("XYO_PALE_CARPET_ONLY_QA").is_some()) {
            pale_carpet_runtime_proof(&cfg,&mut renderer,dir,env_source.as_ref().ok_or("Missing environment")?,sky_source.as_ref().ok_or("Missing sky")?,moon_source.as_ref().ok_or("Missing moon")?,loot.as_ref().ok_or("Missing loot")?)?;
            fs::write(dir.join("pale-carpet-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(());
        }
'''
assert 'unsafe fn pale_carpet_runtime_proof' not in s;p.write_text(s.replace(anchor,branch+anchor)+'\n'+f.read_text(encoding='utf8'),encoding='utf8')
