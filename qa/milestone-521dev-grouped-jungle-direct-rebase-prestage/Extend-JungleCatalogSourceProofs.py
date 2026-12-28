from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage')/'native-run/src'
p=q/'ground_catalog_proof.rs';s=p.read_text()
a='format!("{}\\n{}\\n{}\\n{}\\n{}\\n{}\\n{}\\n{}\\n{}\\n{}\\n{}\\n",old.trim_end(),new.trim_end(),spore.trim_end(),azalea.trim_end(),roots.trim_end(),dripleaf.trim_end(),cane.trim_end(),cactus.trim_end(),brittle.trim_end(),dry.trim_end(),acacia.trim_end())'
b='let jungle_dir=dir.parent().unwrap().join("visual-source-leaf-audit/jungle-cocoa-ground-increment");let jungle=read(&jungle_dir.join(file),match file{"catalog-source-ground-items.tsv"=>"6BA2B78CBA74367F60FA516DE4993C5C2A14836C82B58E398E82F1C60E2047BB","source-catalog-clusters.tsv"=>"0B7A560C5A6A98AABCFB097E36AB48AFFED0205C50B2BA5B77DDEFB26017E6CD","source-catalog-ground-normal-light.tsv"=>"C3CCF66F286F10265520267FCC4F947355D23E5EFA89DB92C39DFA10AB3C54FF","source-catalog-ground.tsv"=>"D35E1F6512144B76EBECAA7802C138514080FFD6C64885F6FE7A9100F8234811","source-catalog-inventory-limits.tsv"=>"E46703FEC5A3283E797F7C31C9CBB63F89F86789561B5735FA28023E957F529D",_=>panic!("Unknown original jungle/cocoa source increment {file}")});format!("{}\\n{}\\n{}\\n{}\\n{}\\n{}\\n{}\\n{}\\n{}\\n{}\\n{}\\n{}\\n",old.trim_end(),new.trim_end(),spore.trim_end(),azalea.trim_end(),roots.trim_end(),dripleaf.trim_end(),cane.trim_end(),cactus.trim_end(),brittle.trim_end(),dry.trim_end(),acacia.trim_end(),jungle.trim_end())'
assert s.count(a)==1;s=s.replace(a,b)
for a,b in [('(181,181,1629,159300,1516,4820,38560)','(188,188,1692,164772,1579,5023,40184)'),('native.len(),181','native.len(),188'),('light_rows,39825','light_rows,41193'),('source.len(),181','source.len(),188'),('traces.len(),181','traces.len(),188'),('(181,181,181)','(188,188,188)'),('original_ground_catalog=181','original_ground_catalog=188'),('all181_actual','all188_actual'),('wear181_exact','wear188_exact'),('other180_original','other187_original')]:
 assert a in s,a;s=s.replace(a,b)
p.write_text(s)
p=q/'portrait_held_models_proof.rs';s=p.read_text()
for name,file,sha in [('map','catalog-source-held-items.tsv','6BA2B78CBA74367F60FA516DE4993C5C2A14836C82B58E398E82F1C60E2047BB'),('held','source-inventory-held-items.tsv','693A5EC05251136A584146D825CA25E6CEA2753A28328314B0792C7415CC8BA5'),('norm','source-inventory-held-item-normal.tsv','6A41D5D0B09CB3EE0D38DCA6D1E153D8A6B2E7970CFA7E9F632BBFC587161F7D')]:
 a=f'let acacia_{name}=read(';i=s.index(a);j=s.index(';',i)+1;s=s[:j]+f'let jungle_{name}=read(&qa.join("visual-source-leaf-audit/jungle-cocoa-held-increment/{file}"),"{sha}");'+s[j:]
 a=f'.chain(acacia_{name}.lines())';assert s.count(a)==1;s=s.replace(a,a+f'.chain(jungle_{name}.lines())')
for a,b in [('native.len(),181','native.len(),188'),('map.len(),181','map.len(),188'),('(362,2172,212400)','(376,2256,219696)'),('(362,2172,53100)','(376,2256,54924)'),('held_normals53100','held_normals54924'),('181 catalog item models','188 catalog item models')]:
 assert a in s,a;s=s.replace(a,b)
p.write_text(s)
p=q/'death_source.rs';s=p.read_text()
a='("visual-source-leaf-audit/acacia-ground-increment/source-catalog-inventory-limits.tsv","AFADFB3272A9ECFDE1239E292BF1F382F4DB3399AD0647D82D33721126F8438B",3)]'
assert s.count(a)==1
s=s.replace(a,a[:-1]+',("visual-source-leaf-audit/jungle-cocoa-ground-increment/source-catalog-inventory-limits.tsv","E46703FEC5A3283E797F7C31C9CBB63F89F86789561B5735FA28023E957F529D",7)]')
for a,b in [('CATALOG.len(),181','CATALOG.len(),188'),('all.len(),181','all.len(),188'),('(181,181)','(188,188)'),('actual_death_catalog181_five_batches','actual_death_catalog188_six_batches'),('keep_true_all181','keep_true_all188')]:
 assert a in s,a;s=s.replace(a,b)
p.write_text(s)
print('exact new 7 item catalog source ground/held/death gates expanded to188')