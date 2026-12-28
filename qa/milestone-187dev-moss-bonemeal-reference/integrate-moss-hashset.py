from pathlib import Path
p=Path("qa/milestone-187dev-moss-bonemeal-reference/direct-run/src/moss_feature.rs");s=p.read_text(encoding="utf8");i=s.index("fn java_hash(");j=s.index("fn masks(",i);s=s[:i]+s[j:];s=s.replace("java_set_order(ground)?","crate::java_moss_set::order(ground)?");p.write_text(s,encoding="utf8",newline="\n")
