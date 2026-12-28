from pathlib import Path
import sys
for arg in sys.argv[1:]:
 p=Path(arg)/'src/decorators.rs';s=p.read_text(encoding='utf8');a='pub fn source_sturdy_face_checked(b:NativeId,f:usize)->Result<bool,String>{let s=crate::palette::game_state(b);let key=registry::key(&s.name,&s.properties);';b='pub fn source_sturdy_face_checked(b:NativeId,f:usize)->Result<bool,String>{let s=if b>=crate::source_catalog::BLOCK_BASE {crate::source_catalog::installed()?.source_block(b).cloned().ok_or_else(||format!("Unknown original raw block state {b}"))?}else{crate::palette::game_state(b)};let key=registry::key(&s.name,&s.properties);';assert s.count(a)==1;(p).write_text(s.replace(a,b),encoding='utf8');print(arg)
