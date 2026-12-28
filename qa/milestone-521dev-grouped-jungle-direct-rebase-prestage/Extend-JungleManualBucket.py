from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage')
p=q/'native-run/src/manual_bucket.rs';s=p.read_text()
def r(a,b,n=1):
 global s
 assert s.count(a)==n,(a,s.count(a),n)
 s=s.replace(a,b)
r('const SHA:&str="7996E9540CB5DBE125A64BC137EFF81AE82E0488F5A9E6B7FA1EBD685C7F0098";','const LEGACY_1055_SHA:&str="7996E9540CB5DBE125A64BC137EFF81AE82E0488F5A9E6B7FA1EBD685C7F0098";\n const SHA:&str="DCE0BB94C063CFD5E41589D87F8C56B367D64DBBA0A6DC6774743DA98C00621C";')
r('assert_eq!(v[1],"1055")','assert_eq!(v[1],"1109")')
r('assert_eq!(count,1055)','assert_eq!(count,1109)')
r('for raw in [2365,2368,2369,38,39]','for raw in [2365,2368,2369,36,37,38,39].into_iter().chain(11628..=11639)')
r('for raw in 151..=153','for raw in (148..=153).chain(183..=185).chain(219..=221).chain(246..=248)')
r('for raw in 379..=406{let e','for raw in 351..=406{let e')
r('assert_eq!(t.iter().flatten().count(),1055)','assert_eq!(t.iter().flatten().count(),1109)')
r('assert_eq!(new.lines().filter(|l|acacia(l)).count(),33);assert_eq!(new.lines().filter(|l|!acacia(l)&&!l.starts_with("END\\t")).collect::<Vec<_>>(),prior1022','let old1055=std::fs::read(std::env::var("XYO_SOURCE_MANUAL_BUCKET_PROFILE_1055").expect("Exact original1055 bucket source required")).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&old1055)),LEGACY_1055_SHA);let prior1055=std::str::from_utf8(&old1055).unwrap();assert_eq!(prior1055.lines().filter(|l|acacia(l)).count(),33);assert_eq!(prior1055.lines().filter(|l|!acacia(l)&&!l.starts_with("END\\t")).collect::<Vec<_>>(),prior1022')
r('let pure=t[89].unwrap();','let jungle=|l:&str|l.starts_with("B\\t")&&l.split(\'\\t\').nth(1).and_then(|v|v.parse::<u32>().ok()).is_some_and(|raw|matches!(raw,36|37|148..=150|183..=185|219..=221|246..=248|351..=378|11628..=11639));assert_eq!(new.lines().filter(|l|jungle(l)).count(),54);assert_eq!(new.lines().filter(|l|!jungle(l)&&!l.starts_with("END\\t")).collect::<Vec<_>>(),prior1055.lines().filter(|l|!l.starts_with("END\\t")).collect::<Vec<_>>());for raw in 351..=378{assert_eq!(&b_rows[&raw][2..11],&b_rows[&(raw-84)][2..11]);}let pure=t[89].unwrap();')
r('println!("source_manual_bucket_eligibility_profiles=1055 exact_historical1022_new33_acacia_leaf28_oak_peer=true");','println!("source_manual_bucket_eligibility_profiles=1055 exact_historical1022_new33_acacia_leaf28_oak_peer=true");println!("source_manual_bucket_eligibility_profiles=1109 exact_historical1055_new54_jungle_cocoa=true");')
p.write_text(s)
print('manual updated',len(s))