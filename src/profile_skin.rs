// Source-only future inventory default skin selection.
// UUID is local presentation identity, never entitlement or auth.
use md5::{Md5,Digest};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct SourceSkin{pub index:u8,pub slim:bool,pub name:&'static str}
const NAMES:[&str;9]=["alex","ari","efe","kai","makena","noor","steve","sunny","zuri"];
pub fn offline_uuid(name:&str)->[u8;16]{let mut h=Md5::new();h.update(b"OfflinePlayer:");h.update(name.as_bytes());let mut out:[u8;16]=h.finalize().into();out[6]=(out[6]&0x0f)|0x30;out[8]=(out[8]&0x3f)|0x80;out}
pub fn java_uuid_hash(uuid:[u8;16])->i32{uuid.chunks_exact(4).map(|v|i32::from_be_bytes(v.try_into().unwrap())).fold(0,|a,b|a^b)}
pub fn source_skin(uuid:[u8;16])->SourceSkin{let index=java_uuid_hash(uuid).rem_euclid(18) as u8;SourceSkin{index,slim:index<9,name:NAMES[index as usize%9]}}
impl SourceSkin{pub fn texture(self)->String{format!("minecraft:textures/entity/player/{}/{}.png",if self.slim{"slim"}else{"wide"},self.name)}}
pub fn supplied_uuid_canonical(s:&str)->Option<[u8;16]>{
 let b=s.as_bytes();let hex=if b.len()==32{s.to_owned()}else if b.len()==36&&[8,13,18,23].into_iter().all(|i|b[i]==b'-'){s.replace('-',"")}else{return None};if hex.len()!=32||!hex.bytes().all(|x|x.is_ascii_hexdigit()){return None}let mut uuid=[0;16];for i in 0..16{uuid[i]=u8::from_str_radix(&hex[i*2..i*2+2],16).ok()?;}Some(uuid)
}
pub fn local_visual_uuid(name:&str,provided:Option<&str>)->[u8;16]{provided.and_then(supplied_uuid_source_lenient).unwrap_or_else(||offline_uuid(name))}
#[test]fn original_source_default_skin_uuid_selection_when_supplied(){
 use sha2::{Sha256,Digest};let Ok(path)=std::env::var("XYO_DEFAULT_SKIN_REFERENCE")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"FB5D54669AEC547CFF62D9664F1CC53C71C966968A386551EE81814754E41426");let(mut rows,mut offline,mut provided,mut fallback)=(0,0,0,0);let mut seen=[false;18];
 for l in std::str::from_utf8(&raw).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();if v[0]=="D"{assert_eq!(v[1],"minecraft:textures/entity/player/slim/steve.png");assert_eq!(v[2],"SLIM");fallback+=1;continue;}assert_eq!(v[0],"S");let uuid=supplied_uuid_canonical(v[2]).unwrap();if let Some(raw)=v[1].strip_prefix("provided_"){assert_eq!(local_visual_uuid("NativeQA",Some(raw)),uuid);provided+=1;}else if !v[1].starts_with("positive_")&&!v[1].starts_with("negative_"){assert_eq!(offline_uuid(v[1]),uuid);offline+=1;}assert_eq!(java_uuid_hash(uuid),v[3].parse::<i32>().unwrap());let skin=source_skin(uuid);assert_eq!(skin.index,v[4].parse::<u8>().unwrap());assert_eq!(skin.texture(),v[5]);assert_eq!(skin.slim,v[6]=="SLIM");assert_eq!((v[7],v[8]),("true","true"));seen[skin.index as usize]=true;rows+=1;}
 assert_eq!((rows,offline,provided,fallback),(50,10,4,1));assert!(seen.into_iter().all(|x|x));println!("original_default_skin50_uuid_selection18_all_indices_offline10_md5_case_sensitive_provided4_canonical_fallback_exact=true no_auth_or_entitlement=true");
}pub(crate) struct BuiltinSkin{pub image:crate::assets::Image,pub blur:bool,pub clamp:bool,pub raw_png_sha256:String}
impl SourceSkin{pub(crate) fn load_builtin(self,reference:&mut crate::assets::Reference)->Result<BuiltinSkin,String>{let path=format!("assets/minecraft/textures/entity/player/{}/{}.png",if self.slim{"slim"}else{"wide"},self.name);let(raw,metadata)=reference.selected_texture_pair(&path)?;let raw_png_sha256={use sha2::{Sha256,Digest};format!("{:X}",Sha256::digest(&raw))};let image=crate::assets::png(raw)?;let(mut blur,mut clamp)=(false,false);if let Some(raw)=metadata{let meta:serde_json::Value=serde_json::from_slice(&raw).map_err(|e|e.to_string())?;let object=meta.as_object().ok_or("Source texture metadata must be an object")?;if let Some(section)=object.get("texture"){let section=section.as_object().ok_or("Invalid source texture metadata section")?;let boolean=|name:&str|->Result<bool,String>{match section.get(name){Some(v)=>v.as_bool().ok_or_else(||format!("Invalid source texture {name}")),None=>Ok(false)}};blur=boolean("blur")?;clamp=boolean("clamp")?;}}Ok(BuiltinSkin{image,blur,clamp,raw_png_sha256})}}
#[test]fn source_builtin_skin_assets_all18_raw_when_supplied(){use sha2::{Sha256,Digest};let Ok(path)=std::env::var("XYO_DEFAULT_SKIN_ASSETS_REFERENCE")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"55FCF0BF8277A8FDA39AE7B2ADCD26DF9F38EE0E553DCB054DAE2D766BA18C6C");let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let mut r=crate::assets::Reference::open(&jar,None,&[]).unwrap();let mut seen=[false;18];for l in std::str::from_utf8(&raw).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let index=v[0].parse::<usize>().unwrap();assert!(index<18&&!seen[index]);seen[index]=true;let mut uuid=[0;16];uuid[15]=index as u8;let skin=source_skin(uuid);assert_eq!(skin.index,index as u8);assert_eq!(skin.slim,v[1]=="slim");assert_eq!(skin.name,v[2]);assert_eq!(format!("assets/{}",skin.texture().replace(':',"/")),v[3]);let data=r.read(v[3]).unwrap();assert_eq!(format!("{:x}",Sha256::digest(&data)),v[4]);let builtin=skin.load_builtin(&mut r).unwrap();assert!(!builtin.blur&&!builtin.clamp);let image=builtin.image;assert_eq!((image.width,image.height),(64,64));assert_eq!(format!("{:x}",Sha256::digest(&image.rgba)),v[5]);let mut alpha=[0usize;3];for p in image.rgba.chunks_exact(4){alpha[match p[3]{0=>0,255=>2,_=>1}]+=1;}assert_eq!(alpha,[v[6].parse::<usize>().unwrap(),v[7].parse::<usize>().unwrap(),v[8].parse::<usize>().unwrap()]);}assert!(seen.into_iter().all(|v|v));println!("source_builtin_skin18_exact_original_asset_and_raw_rgba_alpha_no_download_preprocess=true");}

// Original Java25 Character.digit(char,16), exact compact ranges from source-uuid-digit.tsv.
const JAVA_HEX_RANGES:&[(u16,u16,u8)]=&[
 (0x0030,0x0039,0),
 (0x0041,0x0046,10),
 (0x0061,0x0066,10),
 (0x0660,0x0669,0),
 (0x06f0,0x06f9,0),
 (0x07c0,0x07c9,0),
 (0x0966,0x096f,0),
 (0x09e6,0x09ef,0),
 (0x0a66,0x0a6f,0),
 (0x0ae6,0x0aef,0),
 (0x0b66,0x0b6f,0),
 (0x0be6,0x0bef,0),
 (0x0c66,0x0c6f,0),
 (0x0ce6,0x0cef,0),
 (0x0d66,0x0d6f,0),
 (0x0de6,0x0def,0),
 (0x0e50,0x0e59,0),
 (0x0ed0,0x0ed9,0),
 (0x0f20,0x0f29,0),
 (0x1040,0x1049,0),
 (0x1090,0x1099,0),
 (0x17e0,0x17e9,0),
 (0x1810,0x1819,0),
 (0x1946,0x194f,0),
 (0x19d0,0x19d9,0),
 (0x1a80,0x1a89,0),
 (0x1a90,0x1a99,0),
 (0x1b50,0x1b59,0),
 (0x1bb0,0x1bb9,0),
 (0x1c40,0x1c49,0),
 (0x1c50,0x1c59,0),
 (0xa620,0xa629,0),
 (0xa8d0,0xa8d9,0),
 (0xa900,0xa909,0),
 (0xa9d0,0xa9d9,0),
 (0xa9f0,0xa9f9,0),
 (0xaa50,0xaa59,0),
 (0xabf0,0xabf9,0),
 (0xff10,0xff19,0),
 (0xff21,0xff26,10),
 (0xff41,0xff46,10),
];
fn java_hex_digit(c:u16)->Option<u8>{JAVA_HEX_RANGES.iter().find_map(|&(a,b,d)|if c>=a&&c<=b{Some(d+(c-a)as u8)}else{None})}
// Authlib UndashedUuid: replace first ASCII word run's first 32 units with dashed UUID,
// then original JDK UUID.fromString; this is only local visual identity, not auth.
pub fn supplied_uuid_source_lenient(s:&str)->Option<[u8;16]>{let units=s.encode_utf16().collect::<Vec<_>>();let word=|c:u16|c<128&&((c as u8).is_ascii_alphanumeric()||c==b'_' as u16);let mut start=None;let mut run=0usize;for(i,&u)in units.iter().enumerate(){if word(u){run+=1;if run==32{start=Some(i+1-32);break}}else{run=0;}}let units=if let Some(at)=start{let mut out=Vec::with_capacity(units.len()+4);out.extend_from_slice(&units[..at]);for(i,&u)in units[at..at+32].iter().enumerate(){if [8,12,16,20].contains(&i){out.push(b'-' as u16);}out.push(u);}out.extend_from_slice(&units[at+32..]);out}else{units};if units.len()>36{return None};let parts=units.split(|&u|u==b'-' as u16).collect::<Vec<_>>();if parts.len()!=5{return None}let parse=|p:&[u16]|->Option<u64>{let p=if p.first()==Some(&(b'+' as u16)){&p[1..]}else{p};if p.is_empty(){return None}let mut out=0i64;for &c in p{out=out.checked_mul(16)?.checked_add(java_hex_digit(c)? as i64)?;}Some(out as u64)};let hi=((parse(parts[0])?&0xffffffff)<<32)|((parse(parts[1])?&0xffff)<<16)|(parse(parts[2])?&0xffff);let lo=((parse(parts[3])?&0xffff)<<48)|(parse(parts[4])?&0xffffffffffff);let mut uuid=[0;16];uuid[..8].copy_from_slice(&hi.to_be_bytes());uuid[8..].copy_from_slice(&lo.to_be_bytes());Some(uuid)}
#[test]fn source_uuid_lenient_and_java_utf16_digit_when_supplied(){use sha2::{Sha256,Digest};let Ok(folder)=std::env::var("XYO_UUID_LENIENT_SOURCE_DIR")else{return};let p=std::path::Path::new(&folder);let read=|name:&str,hash:&str|{let raw=std::fs::read(p.join(name)).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),hash);String::from_utf8(raw).unwrap()};let edges=read("source-uuid-lenient-v2.tsv","ECB815A7B118267685D5C57D97A89F9A958E24951D541A00FAA1C0D87628F2D2");let digits=read("source-uuid-digit.tsv","C87DE41299CDBF436D162776AA1098415796269305C57BD06183135F15A88BDF");let mut actual=[None;65536];let(mut d,mut u)=(0,0);for l in digits.lines().filter(|l|l.starts_with("D\t")){let x=l.split('\t').collect::<Vec<_>>();let c=u16::from_str_radix(x[1],16).unwrap();assert_eq!(actual[c as usize],None);actual[c as usize]=Some(x[2].parse::<u8>().unwrap());d+=1;}for(i,v)in actual.into_iter().enumerate(){assert_eq!(java_hex_digit(i as u16),v,"UTF16 codeunit {i:04x}")}for l in edges.lines().chain(digits.lines().filter(|l|l.starts_with("U\t"))){let x=l.split('\t').collect::<Vec<_>>();assert_eq!(x[0],"U");let input=if x[1].starts_with("U+"){let units=x[1].split('-').map(|v|u16::from_str_radix(v.strip_prefix("U+").unwrap(),16).unwrap()).collect::<Vec<_>>();String::from_utf16(&units).unwrap()}else{x[1].to_owned()};let expected=if x[2]=="INVALID"{None}else{Some(supplied_uuid_canonical(x[2]).unwrap())};assert_eq!(supplied_uuid_source_lenient(&input),expected,"{l}");if let Some(id)=expected{assert_eq!(source_skin(id).index,x[3].parse::<u8>().unwrap())}u+=1;}assert_eq!((d,u),(394,34));println!("source_authlib_lenient_uuid34_edges_java_UTF16_digit65536_exact no_auth=true");}


#[test]fn original_builtin_skin_pack_precedence_when_supplied(){use sha2::{Sha256,Digest};let Ok(path)=std::env::var("XYO_SKIN_PACK_SOURCE_REFERENCE")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"5DF937C5CD045117C156F9D02345D1421FE147D75780A982B25AC226F4622B72");let folder=std::path::PathBuf::from(std::env::var("XYO_SKIN_PACK_FIXTURE_DIR").unwrap());let manifest=std::fs::read(folder.parent().unwrap().join("skin-pack-fixture-sha.json")).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&manifest)),"EC990F34EBA33BE3FDFAA0C6C93F6D04145E73A0243373402B887C4814B63FF0");let entries:serde_json::Value=serde_json::from_slice(&manifest).unwrap();let entries=entries.as_array().unwrap();assert_eq!(entries.len(),29);fn count_files(p:&std::path::Path)->usize{std::fs::read_dir(p).unwrap().map(|e|{let e=e.unwrap();if e.file_type().unwrap().is_dir(){count_files(&e.path())}else{assert!(e.file_type().unwrap().is_file());1}}).sum()}assert_eq!(count_files(&folder),29);for e in entries{let p=folder.join(e["path"].as_str().unwrap());assert_eq!(format!("{:X}",Sha256::digest(std::fs::read(p).unwrap())),e["sha256"].as_str().unwrap());}let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let profile=source_skin(offline_uuid("NativeQA"));assert_eq!((profile.index,profile.slim,profile.name),(15,false,"steve"));let(mut rows,mut invalid)=(0,0);for l in std::str::from_utf8(&raw).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();assert_eq!(v[0],"P");let names:&[&str]=match v[1]{"low"=>&["lower"],"upper_png_no_meta"=>&["lower","upper-image"],"higher_meta_only"=>&["lower","higher-meta"],"lower_meta_excluded_higher_meta"=>&["lower","upper-image","higher-meta"],"top_meta_wins"=>&["lower","upper-image","higher-meta","top-meta"],"same_pack_overlay_png_base_meta"=>&["same-overlay-base"],"same_pack_higher_overlay_metadata"=>&["same-overlay-higher"],"same_pack_reverse_overlay_selection"=>&["same-overlay-reverse"],"invalid_section"=>&["lower","invalid-meta"],"invalid_json"=>&["lower","bad-json"],"present_empty_metadata"=>&["lower","empty-meta"],_=>panic!("{l}")};let packs=names.iter().map(|n|folder.join(n)).collect::<Vec<_>>();let mut r=crate::assets::Reference::open(&jar,None,&packs).unwrap();let(data,_)=r.selected_texture_pair("assets/minecraft/textures/entity/player/wide/steve.png").unwrap();assert_eq!(format!("{:x}",Sha256::digest(&data)),v[3]);let selected=profile.load_builtin(&mut r);if v[4]=="ERROR"{assert!(selected.is_err(),"Source malformed metadata must not fallback {l}");invalid+=1;}else{let selected=selected.unwrap();assert_eq!((selected.image.width,selected.image.height),(v[4].parse().unwrap(),v[5].parse().unwrap()));assert_eq!((selected.blur,selected.clamp),(v[6]=="true",v[7]=="true"),"{l}");let p=&selected.image.rgba[..4];assert_eq!(format!("{:08x}",u32::from_be_bytes([p[3],p[0],p[1],p[2]])),v[8]);}rows+=1;}assert_eq!((rows,invalid),(11,2));println!("original_builtin_skin_pack11_cases_size_alpha_metadata_precedence_exact malformed2_rejected=true ordinary_no_regex_filter_claim=true");}

