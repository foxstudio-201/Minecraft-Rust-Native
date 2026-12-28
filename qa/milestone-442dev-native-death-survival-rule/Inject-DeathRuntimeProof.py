from pathlib import Path
import sys
q=Path(sys.argv[1]).resolve()
assert q.name=='milestone-442dev-native-death-survival-rule'
p=q/'native-run/src/main.rs'
s=p.read_text(encoding='utf-8')
assert 'unsafe fn explicit_survival_death_runtime_proof' not in s
anchor='        if let Some(dir) = cfg.proof.as_ref().filter(|_| std::env::var_os("XYO_FRESH_SURVIVAL_ONLY_QA").is_some()) {'
assert s.count(anchor)==1
hook='''        if let Some(dir) = cfg.proof.as_ref().filter(|_| std::env::var_os("XYO_EXPLICIT_DEATH_ONLY_QA").is_some()) {
            explicit_survival_death_runtime_proof(&cfg,&mut renderer,dir,startup_ui.as_ref().ok_or("Missing source GUI")?,env_source.as_ref().ok_or("Missing environment")?,sky_source.as_ref().ok_or("Missing sky")?,moon_source.as_ref().ok_or("Missing moon")?)?;
            fs::write(dir.join("explicit-death-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(());
        }
'''
s=s.replace(anchor,hook+anchor)
s+='\n'+(q/'ExplicitSurvivalDeathRuntimeProof.rs').read_text(encoding='utf-8')
p.write_text(s,encoding='utf-8',newline='\n')
print('Scoped isolated explicit-death runtime proof installed')
