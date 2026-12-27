 //! Exact original Java BlockState.canBeReplaced(Fluid) and LiquidBlockContainer
 //! eligibility, distinct from FlowingFluid natural spread and WASHED tags.
 use crate::{fluid::FluidKind,fluid_runtime::RuntimeBlock};
 const LEGACY_SHA:&str="D086FF5F31195B18C3B369C4647D215C062C6DC110EEF7BF04FFABE9B70A0B03";
 const SHA:&str="CC60584616F030F5F9E2D68A2EDBEAB441DBB5F1B31DF8D9E1888C52EFE0EC2F";
 #[derive(Clone,Copy,Debug)]pub struct Eligibility{pub air:bool,pub replace:[bool;2],pub container:bool,pub fill:[bool;2],pub pickup:bool,pub source:bool,pub liquid:bool}
 impl Eligibility{pub fn can_replace(self,k:FluidKind)->bool{self.replace[index(k)]}pub fn can_fill(self,k:FluidKind)->bool{self.container&&self.fill[index(k)]}}
 fn index(k:FluidKind)->usize{if k==FluidKind::Water{0}else{1}}
 fn installed()->&'static Vec<Option<Eligibility>>{static TABLE:std::sync::OnceLock<Vec<Option<Eligibility>>>=std::sync::OnceLock::new();TABLE.get_or_init(||{
   use sha2::{Sha256,Digest};
   #[cfg(test)]let override_path=std::env::var_os("XYO_SOURCE_MANUAL_BUCKET_PROFILE").map(std::path::PathBuf::from);
   #[cfg(not(test))]let override_path:Option<std::path::PathBuf>=None;
   let path=override_path.unwrap_or_else(||std::env::current_exe().unwrap().parent().unwrap().join("source-data/fluid-runtime-2641/source-manual-bucket-profile.tsv"));
   let bytes=std::fs::read(path).expect("Exact original manual bucket eligibility required");assert_eq!(format!("{:X}",Sha256::digest(&bytes)),SHA);
   let mut table=vec![None;37840];let mut count=0;let mut end=false;
   for row in std::str::from_utf8(&bytes).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();if v[0]=="END"{assert_eq!(v[1],"1019");end=true;continue}assert_eq!(v[0],"B");assert_eq!(v.len(),12);let id=v[1].parse::<usize>().unwrap();let f=|i:usize|v[i].parse::<bool>().unwrap();assert!(table[id].replace(Eligibility{air:f(2),replace:[f(3),f(4)],container:f(5),fill:[f(6),f(7)],pickup:f(8),source:f(9),liquid:f(10)}).is_none());count+=1;}
   assert!(end);assert_eq!(count,1019);for raw in 17647..=17654{let e=table[raw].unwrap();assert!(!e.air&&!e.replace[0]&&!e.replace[1]&&!e.container&&!e.fill[0]&&!e.fill[1]&&!e.pickup&&!e.source&&!e.liquid);}table
 })}
 pub fn eligibility(b:RuntimeBlock)->Eligibility{installed()[b.raw as usize].expect("Original manual bucket eligibility for current supported raw state")}
 #[test]fn original_manual_bucket_eligibility_when_supplied(){if std::env::var_os("XYO_SOURCE_MANUAL_BUCKET_PROFILE").is_none(){return}let t=installed();assert_eq!(t.iter().flatten().count(),1019);use sha2::{Sha256,Digest};let old=std::fs::read(std::env::var("XYO_SOURCE_MANUAL_BUCKET_PROFILE_LEGACY").expect("Exact historical bucket source required")).unwrap();let new=std::fs::read(std::env::var("XYO_SOURCE_MANUAL_BUCKET_PROFILE").unwrap()).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&old)),LEGACY_SHA);assert_eq!(format!("{:X}",Sha256::digest(&new)),SHA);let added=|l:&str|l.starts_with("B\t")&&l.split('\t').nth(1).and_then(|v|v.parse::<u32>().ok()).is_some_and(|id|(17647..=17654).contains(&id));let new=std::str::from_utf8(&new).unwrap();let old=std::str::from_utf8(&old).unwrap();assert_eq!(new.lines().filter(|l|added(l)).count(),8);assert_eq!(new.lines().filter(|l|!added(l)&&!l.starts_with("END\t")).collect::<Vec<_>>(),old.lines().filter(|l|!l.starts_with("END\t")).collect::<Vec<_>>());let pure=t[89].unwrap();assert!(pure.source&&pure.pickup&&pure.can_replace(FluidKind::Lava));let cactus=t[9010].unwrap();assert!(!cactus.can_replace(FluidKind::Water));let cane=t[9028].unwrap();assert!(cane.can_replace(FluidKind::Water));for raw in [9077,9079,5473,5474]{let e=t[raw].unwrap();assert!(e.container&&e.pickup&&e.can_fill(FluidKind::Water)&&!e.can_fill(FluidKind::Lava));}println!("source_manual_bucket_eligibility_profiles=1011 exact");println!("source_manual_bucket_eligibility_profiles=1019 exact_historical1011_subsets_new8_cracking_ice_ineligible=true");}
 pub fn installed_profile_count()->usize{installed().iter().flatten().count()}
