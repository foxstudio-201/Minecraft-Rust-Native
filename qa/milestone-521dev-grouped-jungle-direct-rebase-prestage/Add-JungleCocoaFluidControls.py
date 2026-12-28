from pathlib import Path
p=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage\native-run\src\world.rs')
s=p.read_text()
a=s.index('    #[test]\n    fn acacia_sapling_direct_fluid_when_supplied()'); b=s.index('    #[test]',a+12)
t=s[a:b]
t=t.replace('acacia_sapling_direct_fluid_when_supplied','jungle_cocoa_direct_fluid_when_supplied').replace('XYO_SOURCE_ACACIA_SAPLING_FLUID_WASH','XYO_SOURCE_JUNGLE_COCOA_FLUID_WASH').replace('AB03653719ED2D8F746F4159C9093B90C71D3F1F25158EE2D7810A11795570BC','BE9926414927D6F6A7F8A228B22686DC5FD23214A6FF79F1F462200548EEFDDC').replace('cases.len(), 20','cases.len(), 44').replace('acacia sapling flow','jungle cocoa flow').replace('source_acacia_sapling_direct_fluid_wash=20','source_jungle_cocoa_direct_fluid_wash=44')
t=t.replace('let (mut w, before) = fixture(c.key_seed, c.seed, |p| {','let cocoa = crate::cocoa::Cocoa::decode(to_native(c.target).unwrap());\n            let dx=if cocoa.is_some_and(|v|v.facing==crate::cocoa::Dir::West){-1}else{1};\n            let support=cocoa.map(|v|{let d=v.facing.vector();(dx+d.0,d.1,d.2)});\n            let (mut w, before) = fixture(c.key_seed, c.seed, |p| {')
t=t.replace('p == (1, 0, 0)','p == (dx, 0, 0)').replace('p == (1, -1, 0)','cocoa.is_none()&&p == (dx, -1, 0)').replace('} else if p.1 == -1 {','} else if Some(p)==support {\n                    149\n                } else if p.1 == -1 {').replace('w.get(O.0 + 1, O.1, O.2)','w.get(O.0 + dx, O.1, O.2)')
s=s[:b]+t+s[b:]
a=s.index('    #[test]\n    fn source_acacia_sapling_manual_bucket_when_supplied()'); b=s.index('    #[test]',a+12)
t=s[a:b]
t=t.replace('source_acacia_sapling_manual_bucket_when_supplied','source_jungle_cocoa_manual_bucket_when_supplied').replace('XYO_SOURCE_ACACIA_SAPLING_MANUAL_BUCKET','XYO_SOURCE_JUNGLE_COCOA_MANUAL_BUCKET').replace('E63FB746BE3BF70F7252119E571B77967918D7F10CC5A014717F028E32F5DF67','38AC87C12B101B4538ECF1C48321C89EE614E827C81C1B7F19E8A8898446518D').replace('cases.len(), 24','cases.len(), 168').replace('source_acacia_sapling_manual_bucket=24','source_jungle_cocoa_manual_bucket=168')
t=t.replace('let (mut w, before) = fixture(n(6) as u32, false, DIRT, false);','let (mut w, mut before) = fixture(n(6) as u32, false, DIRT, false);\n            let cocoa=crate::cocoa::Cocoa::decode(native(n(6) as u32));\n            if let Some(c)=cocoa { let d=c.facing.vector();let pp=at(d);assert!(w.set(pp,crate::jungle_tree::LOG_Y));before.insert(d,raw(&w,pp));assert!(block_queue(&w).is_empty()); }')
t=t.replace('p.z = 8.03;\n            }','p.z = 8.03;\n            } else if let Some(c)=cocoa {let d=c.facing.vector();p.x+=d.0 as f64*0.3125;p.z+=d.2 as f64*0.3125;}')
# remove unsupported extra assertion on block_queue in manual fixture where different namespace; queue checked by inventory comparator
t=t.replace('assert!(block_queue(&w).is_empty());','')
s=s[:b]+t+s[b:]
a=s.index('fn all_current_source_loot_rng_save_reopen_no_stale_limit()'); b=s.index('\n#[test]',a)
t=s[a:b];t=t.replace('ids.len(), 27','ids.len(), 28').replace('loot_rngs 28\\n','loot_rngs 29\\n').replace('format!("loot_rngs 29\\n{line}\\n")','format!("loot_rngs 30\\n{line}\\n")').replace('source_loot_rng_save_restore=28','source_loot_rng_save_restore=29')
s=s[:a]+t+s[b:]
p.write_text(s)
print('added exact source direct44/manual168')