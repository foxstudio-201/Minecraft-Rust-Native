from pathlib import Path
import sys
q=Path(sys.argv[1]);p=q/'native-run'/'src';f=p/'palette.rs';s=f.read_text(encoding='utf8');a=s.index('    if matches!(\n        s.name.as_str(),\n        "minecraft:acacia_log"');b=s.index('        "minecraft:spruce_log"',a);s=s[:a]+'''    if matches!(s.name.as_str(),"minecraft:acacia_log" | "minecraft:acacia_leaves" | "minecraft:acacia_sapling") {
        return crate::source_catalog::installed().ok()?.source_block_id(s).filter(|&b|crate::acacia_tree::is_playable(b));
    }
    if matches!(
        s.name.as_str(),
'''+s[b:];f.write_text(s,encoding='utf8');test=next(x for x in (p/'spruce_tree.rs').read_text(encoding='utf8').splitlines() if x.startswith('#[test]fn source_spruce_leaf_loot_and_lifecycle_when_supplied'));test=test.replace('source_spruce','source_acacia').replace('source-spruce','source-acacia').replace('spruce_leaves','acacia_leaves').replace('spruce_log','acacia_log').replace('spruce_wood','acacia_wood').replace('XYO_SPRUCE_PINE_REFERENCE','XYO_ACACIA_LEAF_REFERENCE').replace('leaf_profile(leaf_id(s))','profile(leaf_id(s))');f=p/'acacia_tree.rs';f.write_text(f.read_text(encoding='utf8')+'\n'+test+'\n',encoding='utf8')