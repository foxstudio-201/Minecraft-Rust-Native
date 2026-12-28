from pathlib import Path
import re,sys
p=Path(sys.argv[1]);s=p.read_text(encoding='utf-8-sig')
start=s.index('                    // Real catalog clicking through the bottom scroll page reaches all new items.')
end=s.index('                    let mut material_scene',start)
old=s[start:end]
a='                    let page = creative_max_row();';assert old.count(a)==1
old=old.replace('// Real catalog clicking through the bottom scroll page reaches all new items.','// Real catalog clicking through an actual visible page reaches all these items, even after catalog growth.')
old=old.replace(a,'''                    let ore_ids = [RAW_GOLD, REDSTONE_DUST, DIAMOND, LAPIS_LAZULI];
                    let ore_indexes = ore_ids.map(|id| CATALOG.iter().position(|&b| b == id).expect("Source ore in creative catalog"));
                    let first = *ore_indexes.iter().min().unwrap();
                    let page = (first / 9).min(creative_max_row());
                    assert!(ore_indexes.iter().all(|&i| i.checked_sub(page * 9).is_some_and(|local| local < 45)));''')
a='let local = CATALOG.iter().position(|&b| b == id).unwrap() - page * 9;';assert old.count(a)==1;old=old.replace(a,'let local = ore_indexes[slot].checked_sub(page * 9).expect("Actual visible ore slot");');s=s[:start]+old+s[end:]
# Independent dynamic bucket fixture: preserve real GUI click, no hardcoded page/row.
a='''                    assert!(render::inventory_click_page(
                        &mut actor,
                        1280,
                        720,
                        ((left + 17) * 1280 + gw - 1) / gw,
                        ((top + 26 + 4 * 18) * 720 + gh - 1) / gh,
                        false,
                        1
                    ));''';assert s.count(a)==1
b='''                    let bucket_index=CATALOG.iter().position(|&id|id==BUCKET).expect("Bucket in creative catalog");
                    let bucket_page=(bucket_index / 9).min(creative_max_row());
                    let bucket_slot=bucket_index.checked_sub(bucket_page*9).expect("Visible bucket slot");assert!(bucket_slot<45);
                    assert!(render::inventory_click_page(
                        &mut actor,1280,720,
                        ((left + 17 + 18 * (bucket_slot % 9) as i32) * 1280 + gw - 1) / gw,
                        ((top + 26 + 18 * (bucket_slot / 9) as i32) * 720 + gh - 1) / gh,
                        false,bucket_page
                    ));''';s=s.replace(a,b)
s+='''
#[test]
fn source_creative_catalog_all_pages_click_regression(){
 let world=World::new_flat(2641,world::FlatSpec{min:-64,height:384,layers:vec![STONE;65]});let mut p=world.spawn();p.selected=0;
 let(w,h)=(1280,720);let(gw,gh)=render::gui_dimensions(w,h);let(left,top)=render::inventory_origin(gw,gh);
 for (index,&id) in CATALOG.iter().enumerate(){let page=(index/9).min(creative_max_row());let local=index.checked_sub(page*9).expect("Visible index not underflowed");assert!(local<45);let x=((left+17+18*(local%9)as i32)*w+gw-1)/gw;let y=((top+26+18*(local/9)as i32)*h+gh-1)/gh;assert!(render::inventory_click_page(&mut p,w,h,x,y,false,page),"catalog index {index}, page {page}, local {local}");assert_eq!(p.hotbar[0],id,"exact selected source ID for {index}");}
 let last_page=creative_max_row();let first=last_page*9;assert!(first<CATALOG.len());let filled=CATALOG.len()-first;assert!((1..=45).contains(&filled));if filled<45{let x=((left+17+18*(filled%9)as i32)*w+gw-1)/gw;let y=((top+26+18*(filled/9)as i32)*h+gh-1)/gh;let before=p.hotbar[0];assert!(!render::inventory_click_page(&mut p,w,h,x,y,false,last_page));assert_eq!(p.hotbar[0],before);}
 let ore=[RAW_GOLD,REDSTONE_DUST,DIAMOND,LAPIS_LAZULI].map(|id|CATALOG.iter().position(|&b|b==id).unwrap());let page=(ore.iter().copied().min().unwrap()/9).min(creative_max_row());assert!(ore.into_iter().all(|i|i.checked_sub(page*9).is_some_and(|l|l<45)));println!("source_creative_actual_click_all_catalog_ids={} boundary_empty_slot_rejected=true all_four_ores_same_visible_page={page}",CATALOG.len());
}
''';p.write_text(s,encoding='utf-8',newline='\n');print('Patched actual visual fixture + all-catalog click regression', p)
