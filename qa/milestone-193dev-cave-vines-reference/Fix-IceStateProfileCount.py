from pathlib import Path
import sys
for r in sys.argv[1:]:
 p=Path(r)/'src/ice_block.rs';s=p.read_text(encoding='utf8');assert '006094513aa50ee9b7f2435b2055ba94288dd3dfa41793438c7c8d7130a76713' in s;s=s.replace('std::env::var("XYO_PALE_MOSS_CARPET_REFERENCE")','std::env::var("XYO_CAVE_VINES_REFERENCE").or_else(|_|std::env::var("XYO_PALE_MOSS_CARPET_REFERENCE"))').replace('map.len()!=815','map.len()!=869').replace('m.len(),648','m.len(),869').replace('source_ice_profiles=648','source_ice_profiles=869');p.write_text(s,encoding='utf8');print(p)
