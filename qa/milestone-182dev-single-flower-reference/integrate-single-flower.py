from pathlib import Path
d=Path(r"D:\dev\26.4.1 Rust\qa\milestone-182dev-single-flower-reference\runtime-run\src")
def edit(file,pairs):
 p=d/file;s=p.read_text(encoding="utf8")
 for a,b in pairs:
  if a not in s:raise RuntimeError(f"Missing {file}: {a}")
  s=s.replace(a,b)
 p.write_text(s,encoding="utf8",newline="\n")
names=['allium','azure_bluet','red_tulip','orange_tulip','white_tulip','pink_tulip','oxeye_daisy','cornflower']
ident=[n.upper() for n in names]
constants=''.join(f'pub const {n}:NativeId=BLOCK_BASE+{3818+i};pub const {n}_ITEM:NativeId=ITEM_BASE+{316+i};\n' for i,n in enumerate(ident))
edit("forest_flower.rs",[
("pub const STATES:[NativeId;7]=[",constants+"pub const STATES:[NativeId;15]=["),
("PEONY_UP,PEONY_LOW,LILY];","PEONY_UP,PEONY_LOW,LILY,"+",".join(ident)+"];"),
("pub const ITEMS:[NativeId;4]=[LILAC_ITEM,ROSE_ITEM,PEONY_ITEM,LILY_ITEM];","pub const ITEMS:[NativeId;12]=[LILAC_ITEM,ROSE_ITEM,PEONY_ITEM,LILY_ITEM,"+",".join(n+"_ITEM" for n in ident)+"];"),
('pub const NAMES:[&str;4]=["lilac","rose_bush","peony","lily_of_the_valley"];','pub const NAMES:[&str;12]=["lilac","rose_bush","peony","lily_of_the_valley",'+",".join('"'+n+'"' for n in names)+'];'),
("is_flower(b)&&b!=LILY","matches!(b,LILAC_UP|LILAC_LOW|ROSE_UP|ROSE_LOW|PEONY_UP|PEONY_LOW)"),
("LILY=>LILY_ITEM,_=>return None","LILY=>LILY_ITEM,"+",".join(n+"=>"+n+"_ITEM" for n in ident)+",_=>return None"),
("LILY_ITEM=>LILY,_=>return None","LILY_ITEM=>LILY,"+",".join(n+"_ITEM=>"+n for n in ident)+",_=>return None"),
("if lower==LILY{return p.is_empty().then_some(lower)}","if !is_tall(lower){return p.is_empty().then_some(lower)}"),
("if b==LILY{NAMES[i].into()}","if !is_tall(b){NAMES[i].into()}"),
("if !is_tall(b){return b==LILY}","if !is_tall(b){return is_flower(b)}"),
("if b==LILY{crate::oak_sapling::flower_shape(p)}","if !is_tall(b){crate::oak_sapling::flower_shape(p)}"),
('let entry=if name=="lily_of_the_valley"{','let entry=if !matches!(name,"lilac"|"rose_bush"|"peony"){'),
("registry_states=7 items=4","registry_states=15 items=12")])
edit("flower_gen.rs",[
("flower::NAMES.iter().map","flower::NAMES[..4].iter().map")])
edit("world.rs",[
("pub const CATALOG: [NativeId; 148]","pub const CATALOG: [NativeId; 156]"),
("crate::forest_flower::LILY_ITEM,\n];","crate::forest_flower::LILY_ITEM,"+",".join("crate::forest_flower::"+n+"_ITEM" for n in ident)+",\n];")])
edit("assets.rs",[
('cases.push(("lily_of_the_valley".into(),"lily_of_the_valley",BTreeMap::new()));','cases.push(("lily_of_the_valley".into(),"lily_of_the_valley",BTreeMap::new()));for n in ['+",".join('"'+n+'"' for n in names)+']{cases.push((n.into(),n,BTreeMap::new()));}')])
edit("render.rs",[("||b==crate::forest_flower::LILY","||(crate::forest_flower::is_flower(b)&&!crate::forest_flower::is_tall(b))")])
edit("flat.rs",[('(crate::forest_flower::LILY_ITEM,"lily_of_the_valley")])','(crate::forest_flower::LILY_ITEM,"lily_of_the_valley"),'+",".join(f'(crate::forest_flower::{i}_ITEM,"{n}")' for i,n in zip(ident,names))+'])')])
edit("craft.rs",[('"lily_of_the_valley"=>Some(crate::forest_flower::LILY_ITEM),','"lily_of_the_valley"=>Some(crate::forest_flower::LILY_ITEM),'+",".join(f'"{n}"=>Some(crate::forest_flower::{i}_ITEM)' for i,n in zip(ident,names))+",")])
for file in ("mining.rs","tool.rs"):
 edit(file,[('"lily_of_the_valley" => Some','"lily_of_the_valley"|'+ "|".join('"'+n+'"' for n in names)+' => Some')])
edit("oak_tree.rs",[("id==crate::forest_flower::LILY&&","crate::forest_flower::is_flower(id)&&!crate::forest_flower::is_tall(id)&&")])
print("Eight original single flowers integrated with all prior flower lifecycle paths")