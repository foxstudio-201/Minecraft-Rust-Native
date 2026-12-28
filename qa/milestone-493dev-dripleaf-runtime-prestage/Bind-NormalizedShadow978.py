from pathlib import Path
import hashlib
base=Path('qa/visual-source-leaf-audit');q=Path('qa/milestone-493dev-dripleaf-runtime-prestage')
def normalize(f,n,sha):
 raw=f.read_bytes();assert hashlib.sha256(raw).hexdigest().upper()==sha
 rows=raw.decode().splitlines();assert len(rows)==n+1 and rows[-1]=='END' and all(x.startswith('B\t') for x in rows[:-1])
 assert raw.endswith(b'END\r\n');return raw[:-5]
old=normalize(base/'source-ground-shadow-support-921.tsv',921,'97ADBC12C06ABAE9A588C89248E8B037B506F6A724AFA3F83FE78CDE4F8C7874')
assert hashlib.sha256(old).hexdigest().upper()=='54C0270506BC7FB150A359562ED99CDB1763101B5130D2466C03872F65495251'
new=normalize(base/'source-ground-shadow-support-978.tsv',978,'1C309CE78D54304A3148785EFF276BF1084963A1D13756AF575AB588D6BE3C22')
(q/'source-ground-shadow-support.tsv').write_bytes(new);h=hashlib.sha256(new).hexdigest()
p=q/'native-run/src/shadow_support.rs';s=p.read_text();assert '1c309ce78d54304a3148785eff276bf1084963a1d13756af575ab588d6be3c22' in s;p.write_text(s.replace('1c309ce78d54304a3148785eff276bf1084963a1d13756af575ab588d6be3c22',h))
p=q/'native-run/src/death_source.rs';s=p.read_text();old='("visual-source-leaf-audit/rooted-hanging-ground-increment/source-catalog-inventory-limits.tsv","0815F6731801FBE382562BF469E3FE35FF00C97BEEFE74B6BB5EF78C3E543979",2)]';new=old[:-1]+',("visual-source-leaf-audit/dripleaf-redstone-ground-increment/source-catalog-inventory-limits.tsv","F952AE1A4C8F0603A352A6D80927E5D03EB7CA9F44F21197EB82CBBCC9F04E99",3)]';assert s.count(old)==1;p.write_text(s.replace(old,new))
print('Normalized source shadow rows978 SHA',h.upper(),'exact original END stripping as prior921.')
