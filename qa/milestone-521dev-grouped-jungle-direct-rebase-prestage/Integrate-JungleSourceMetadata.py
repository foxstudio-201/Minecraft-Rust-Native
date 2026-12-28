from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage')
m={
 'decorators':{'490306a6416e8e6bdf7cd1471b6f4ca12326487722bded5ea21a1a5aefa8c58c':'1D449180E054CE0CC2E9D9EEB77E52CC574358779ADEB6E7C660F98C184AE41E'.lower(),'(1055,272)':'(1109,272)'},
 'freeze_gen':{'ee85857b71e195c04758b4255dcc44d8a4b27ad789b7cd618241d1fa21c740e3':'3C4ADDED7E8ACE86929B76F7C66F314461B1721F9C5E9C8CE15474D55D856C5E'.lower(),'d038eb61abcf5131ec6abb1eb8b0981d2d7ff589983e27ae1e7a265ee4b95dc9':'020B0BD2978B952EEECB3E6CB4D0F256C0B5A1F33220EEE28404749859E4E524'.lower()},
 'ice_block':{'c0e3704a9c94d599f599b2f833243dfa39b99d42161682a6b46577af337f52e2':'5483CFBF7000AA6DE62F0EB62B460195BCC4C12C20254AC5243354097F727293'.lower(),'SOURCE_ICE_PROFILE_ROWS: usize = 1055':'SOURCE_ICE_PROFILE_ROWS: usize = 1109'},
 'ice_decor':{'d038eb61abcf5131ec6abb1eb8b0981d2d7ff589983e27ae1e7a265ee4b95dc9':'020B0BD2978B952EEECB3E6CB4D0F256C0B5A1F33220EEE28404749859E4E524'.lower(),'all.len() != 1055':'all.len() != 1109'},
 'ice_placement':{'9a3a8d4eb80df0c9406a3b769a0ccc0603e091b371219840937c2f4ac4937391':'84AB8F2C2E92CC644D51A2A4B0FFEDA35363521CE27DECFF5583D7F54F89CDA1'.lower(),'d038eb61abcf5131ec6abb1eb8b0981d2d7ff589983e27ae1e7a265ee4b95dc9':'020B0BD2978B952EEECB3E6CB4D0F256C0B5A1F33220EEE28404749859E4E524'.lower(),'out.len()!=1055':'out.len()!=1109'},
 'lichen':{'f5a3edbdca5b94bd60785a295fe0ec7f9afe8393845802026f00a7591f190b45':'24DAA67C555C9109C9DA9F68E07194F447BBCDC875F1DE1FC5280429E826319F'.lower(),'d.support.len()!=1055':'d.support.len()!=1109'},
 'lightblocks':{'79c40fc0cd968760b1617adef27d61acc9d0ee0402917917bd63f8f0deca1724':'F9C93FF5921E71854DEBDBE9157DC8286E7A0D3C955808D46B1431294ECA626A'.lower(),'8280daf14aee18e81759952aff92a7b4f97f07f735a47794bab972284b13609c':'F6E79A5B45285286C146F84D0D6868479F4344EB4BE95D423F719CFAA272CEDF'.lower(),'SOURCE_RUNTIME_LIGHT_ROWS: usize = 1055':'SOURCE_RUNTIME_LIGHT_ROWS: usize = 1109','(1055,98,5376,207936)':'(1109,110,5376,207936)','actual_production_installed_fluid_runtime_profiles=1055 shapes98':'actual_production_installed_fluid_runtime_profiles=1109 shapes110','installed_profile_count(),1055':'installed_profile_count(),1109','actual_production_installed_manual_bucket_profiles=1055':'actual_production_installed_manual_bucket_profiles=1109','profiles=1055,1055':'profiles=1109,1109','shadows.len(),1055':'shadows.len(),1109','ground_shadow_profiles=1055':'ground_shadow_profiles=1109'},
 'weather':{'ee85857b71e195c04758b4255dcc44d8a4b27ad789b7cd618241d1fa21c740e3':'3C4ADDED7E8ACE86929B76F7C66F314461B1721F9C5E9C8CE15474D55D856C5E'.lower(),'profiles.len() !=1055':'profiles.len() !=1109'},
 'shadow_support':{'e66a9269060a094e2de543060463df2f1c785cc7a8f94ad78e65df02f9582a67':'A1A744B34D48882EF6E69423733DAA18E7D5D5CDC7F4BA814C7177875A39EE56'.lower(),'1055':'1109','340':'380'}
}
for name,changes in m.items():
 p=q/'native-run/src'/f'{name}.rs';s=p.read_text()
 for a,b in changes.items():
  assert a in s,(name,a)
  s=s.replace(a,b)
 # keep earlier source test override paths and add current profile first
 if 'std::env::var("XYO_ACACIA_PROFILE_REFERENCE")' in s:
  s=s.replace('std::env::var("XYO_ACACIA_PROFILE_REFERENCE")','std::env::var("XYO_JUNGLE_COCOA_PROFILE_REFERENCE").or_else(|_|std::env::var("XYO_ACACIA_PROFILE_REFERENCE"))')
 p.write_text(s)
 print(name)