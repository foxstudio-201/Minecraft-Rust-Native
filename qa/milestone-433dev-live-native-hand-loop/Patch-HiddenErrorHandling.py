from pathlib import Path
import sys
p=Path(sys.argv[1])/'native-run/src/main.rs';s=p.read_text(encoding='utf8');a='''        Err(e) => {
            unsafe { message(&e) };
            std::process::exit(2)
        }
''';assert s.count(a)==1;s=s.replace(a,'''        Err(e) => {
            if std::env::var_os("XYO_NATIVE_LIVE_LOOP_PROOF_DIR").is_some(){eprintln!("{e}");}else{unsafe { message(&e) };}
            std::process::exit(2)
        }
''');a='    let proof = cfg.proof.clone();\n    if let Err(e) = unsafe { run(cfg) }';assert s.count(a)==1;s=s.replace(a,'    let proof=cfg.proof.clone().or_else(||std::env::var_os("XYO_NATIVE_LIVE_LOOP_PROOF_DIR").map(PathBuf::from));\n    if let Err(e) = unsafe { run(cfg) }');p.write_text(s,encoding='utf8')
