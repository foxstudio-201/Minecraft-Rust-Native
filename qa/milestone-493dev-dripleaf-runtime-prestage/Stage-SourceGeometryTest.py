from pathlib import Path
p=Path('qa/milestone-493dev-dripleaf-runtime-prestage/native-run/src/assets.rs')
old=Path('qa/milestone-223dev-dripleaf-model-geometry-reference/direct-run/src/assets.rs').read_text();i=old.index('#[test]fn source_dripleaf_model_geometry_when_supplied()');end='vertex_count={} max_error={max}",groups.len(),count,total);}';j=old.index(end,i)+len(end);s=p.read_text();assert 'fn source_dripleaf_model_geometry_when_supplied' not in s;p.write_text(s+'\n'+old[i:j]+'\n')
