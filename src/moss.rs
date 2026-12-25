pub const BLOCKS:[crate::world::NativeId;2]=[crate::source_catalog::BLOCK_BASE+35829,crate::source_catalog::BLOCK_BASE+37670];
pub const NAMES:[&str;2]=["moss_block","pale_moss_block"];
pub fn is_moss(b:crate::world::NativeId)->bool{BLOCKS.contains(&b)}
pub fn id(name:&str)->Option<crate::world::NativeId>{let name=name.strip_prefix("minecraft:").unwrap_or(name);NAMES.iter().position(|n|*n==name).map(|i|BLOCKS[i])}
pub fn name(b:crate::world::NativeId)->Option<&'static str>{BLOCKS.iter().position(|n|*n==b).map(|i|NAMES[i])}
#[test]
fn source_moss_blocks_when_supplied(){
 use crate::world::*;let Ok(dir)=std::env::var("XYO_MOSS_BLOCK_REFERENCE")else{return};
 let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let mut r=crate::assets::Reference::open(&jar,None,&[]).unwrap();let catalog=crate::source_catalog::installed().unwrap();let loot=crate::mining::Loot::load(&mut r);let mut n=(0,0,0,0);
 for l in std::fs::read_to_string(std::path::Path::new(&dir).join("source-moss-block.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let b=id(v[1]).unwrap();let name=format!("minecraft:{}",v[1]);match v[0]{
 "B"=>{assert_eq!(b,crate::source_catalog::BLOCK_BASE+v[2].parse::<NativeId>().unwrap());assert_eq!(catalog.source_item_id(&name),Some(crate::source_catalog::ITEM_BASE+v[3].parse::<NativeId>().unwrap()));assert_eq!(crate::mining::hardness(&name),Some((v[4].parse().unwrap(),true)));assert_eq!(&v[5..10],&["0","15","true","true","true"]);assert_eq!(crate::palette::gameplay(&crate::palette::game_state(b).clone()),Some(b));assert_eq!(crate::craft::item_id(&name),Some(b));assert!(item_valid(b));assert_eq!(bounds(b),Some(([0.;3],[1.;3])));n.0+=1;},
 "D"=>{assert_eq!(v[3],"true");let i=["east","west","north","south","up","down"].iter().position(|x|*x==v[2]).unwrap();assert_eq!(crate::ice_placement::source_sturdy_face(b,i),Some(true));n.1+=1;},
 "L"=>{let supported=match v[2]{"air"=>Some(AIR),"wooden_hoe"=>Some(WOODEN_HOE),"wooden_pickaxe"=>Some(WOODEN_PICKAXE),"wooden_shovel"=>Some(WOODEN_SHOVEL),"shears"=>Some(crate::lichen::SHEARS),"stone_hoe"|"iron_hoe"=>None,_=>panic!("Unknown source tool")};if let Some(t)=supported{assert_eq!(crate::tool::profile_for(t,&name),Some((v[3].parse().unwrap(),v[4].parse().unwrap())));assert_eq!(v[5],format!("{}:1",v[1]));assert_eq!(loot.drops(b),Some(&[ItemStack::new(b,1)][..]));n.2+=1;}else{n.3+=1;}},
 _=>panic!("Unexpected oracle row {l}")
 }}
 assert_eq!(n,(2,12,10,4));let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;65]});let p=(0,111,0);assert!(w.set(p,BLOCKS[0]));assert!(w.set((1,111,0),BLOCKS[1]));assert!(crate::grass_gen::supports_short_grass(BLOCKS[0]));assert!(crate::grass_gen::supports_short_grass(BLOCKS[1]));assert_eq!(w.collision_boxes(p)[0],Some(([0.;3],[1.;3])));for (i,&b) in BLOCKS.iter().enumerate(){let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;65]});let q=(8,111,8);w.set((8,110,8),STONE);let mut player=w.spawn();player.x=8.5;player.z=8.5;player.y=113.;player.yaw=0.;player.pitch=-89.;player.selected=0;player.set_inventory_stack(27,ItemStack::new(b,2));assert!(w.interact_item(&mut player,true));assert_eq!(player.inventory_stack(27).count,1);assert_eq!(w.get(q.0,q.1,q.2),b);let path=std::env::temp_dir().join(format!("source-moss-{}-{i}.xyo",std::process::id()));w.save(&path,&player).unwrap();let(mut w,mut player)=World::restore(&path).unwrap();w.load_chunk((0,0));assert_eq!(w.get(q.0,q.1,q.2),b);assert_eq!(player.inventory_stack(27),ItemStack::new(b,1));player.x=8.5;player.z=12.;player.y=111.4-1.62;player.yaw=0.;player.pitch=0.;player.set_inventory_stack(27,ItemStack::EMPTY);let mut mining=crate::mining::Controller::default();for _ in 0..10{if mining.tick(&mut w,&mut player,true,&loot){break}}assert_eq!(w.get(q.0,q.1,q.2),AIR);assert_eq!(w.drops.iter().filter(|d|d.stack.id==b).map(|d|d.stack.count as u32).sum::<u32>(),1);std::fs::remove_file(path).unwrap();}
println!("source_moss_blocks=2 sturdy_faces=12 supported_tool_loot_rows=10 higher_tier_hoe_rows_deferred=4 full_cube=true original_plant_support=true actual_right_click_mining_and_save_reopen=true");
}



