from pathlib import Path
import sys
for f in sys.argv[1:]:
 p=Path(f);s=p.read_text(encoding='utf8');a='.chain(crate::pale_carpet::START..=crate::pale_carpet::END)\n}';b='.chain(crate::pale_carpet::START..=crate::pale_carpet::END)\n        .chain(crate::cave_vines::START..=crate::cave_vines::END)\n}';assert s.count(a)==1;s=s.replace(a,b);start=s.index('    pub fn fence_mask(&self');end=s.index('    pub fn model_key(&self',start);seg=s[start:end];a='&& !plant(b)\n';assert seg.count(a)==1;seg=seg.replace(a,a+'                    && crate::cave_vines::decode(b).is_none()\n');s=s[:start]+seg+s[end:];p.write_text(s,encoding='utf8');print(p)
