from pathlib import Path
a='''                            "minecraft:explosion_decay" => {}
                            "minecraft:apply_bonus"'''
b='''                            "minecraft:explosion_decay" => {}
                            // The source furnace copies only custom_name from block entity;
                            // native furnaces have no custom-name component, so this is identity.
                            "minecraft:copy_components" if furnace(b)
                                && m["source"]=="block_entity"
                                && m["include"].as_array().is_some_and(|a|a.len()==1&&a[0]=="minecraft:custom_name") => {}
                            "minecraft:apply_bonus"'''
for name in ["src/mining.rs","qa/milestone-135dev-ice-mining-reference/dry-run/src/mining.rs","qa/milestone-136dev-ice-neighbor-reference/dry-run/src/mining.rs"]:
 p=Path(name);s=p.read_text()
 if s.count(a)==1:p.write_text(s.replace(a,b));continue
 # Private source was not formatted after initial patch; guard exact old sequence.
 a2='''                            "minecraft:explosion_decay" => {}
                            "minecraft:apply_bonus"'''
 assert s.count(a2)==1,(name,s.count(a2));p.write_text(s.replace(a2,b))
