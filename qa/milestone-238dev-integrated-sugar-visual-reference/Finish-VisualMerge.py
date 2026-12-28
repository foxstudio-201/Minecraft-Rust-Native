from pathlib import Path
import re
p=Path(__file__).parent/'native-run/src';rx=re.compile(r'^<<<<<<<[^\n]*\n(.*?)^\|\|\|\|\|\|\|[^\n]*\n(.*?)^=======\n(.*?)^>>>>>>>[^\n]*\n',re.M|re.S)
for n in ('assets.rs','main.rs'):
 f=p/n;s=f.read_text();s,k=rx.subn(lambda m:m[1]+(m[3] if n=='main.rs' else ''),s);assert k==1 and '<<<<<<<' not in s;f.write_text(s,encoding='utf8',newline='\n')
