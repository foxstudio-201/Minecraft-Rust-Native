from pathlib import Path
import sys
q=Path(sys.argv[1]);p=q/'native-run'/'src'
f=p/'acacia_tree.rs';s=f.read_text(encoding='utf8');a='return if y==3{LOG_X}else{LOG_Y};';assert a in s;s=s.replace(a,'return if y==3{crate::world::LOG_X}else{LOG_Y};');f.write_text(s,encoding='utf8')
f=p/'worldgen.rs';s=f.read_text(encoding='utf8');a=s.index('fn source_savanna_worldgen_combined_when_supplied()');tail=s[a:];assert '|| crate::spruce_tree::log(b)\n' in tail;tail=tail.replace('|| crate::spruce_tree::log(b)\n','|| crate::spruce_tree::log(b)\n                    || crate::acacia_tree::log(b)\n');s=s[:a]+tail
# Restrict generated acacia state restoration to the new generator, without forbidding player edits in old worlds.
old='''                        crate::oak_leaves::is_leaf(*b)
                            || self.birch_tree.is_some() && crate::world::block_valid(*b)
                    })
                    .ok_or("Invalid generated tree state ID")?;''';new='''                        (self.savanna_tree.is_some()||!crate::acacia_tree::is_playable(*b)) && (crate::oak_leaves::is_leaf(*b)
                            || self.birch_tree.is_some() && crate::world::block_valid(*b))
                    })
                    .ok_or("Invalid generated tree state ID")?;''';assert old in s;s=s.replace(old,new)
# Original terrain source cell decoding may accept all old explicitly known leaf types; guard new acacia IDs separately.
old='''                let b = v[4]
                    .parse::<NativeId>()
                    .ok()
                    .filter(|b| {
                        crate::oak_leaves::is_leaf(*b)'''
# The generated-state guard above already covers the separate leaf-state map; use its exact state ID semantics.
f.write_text(s,encoding='utf8')
# Keep the independent actual runtime visualization along with the source-natural candidate.
visual=q.parent/'milestone-280dev-acacia-visual-reference'/'native-run'/'src'/'main.rs';s=visual.read_text(encoding='utf8');assert 'mod savanna_tree;' not in s;(p/'main.rs').write_text(s+'\nmod savanna_tree;\n',encoding='utf8')
print('Correct original overlap initial oak axis and source serialization; prepared generated-state marker guard.')