from pathlib import Path
import hashlib,json
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-520dev-grouped-acacia-rebase-prestage');p=q/'native-run'/'src'/'world.rs';b=p.read_bytes();a=b
old=b'"allium"|"azalea"|"azure_bluet"|"birch_sapling"';new=b'"acacia_sapling"|"allium"|"azalea"|"azure_bluet"|"birch_sapling"'
assert a.count(old)==1;a=a.replace(old,new)
# Both source tables intentionally follow the previously verified fixture schemas; preserve the entire older tests.
def duplicate_between(start, stop, changes):
 global a
 i=a.index(start);j=a.index(stop,i+1);orig=a[i:j];copy=orig
 for old,new in changes:
  assert copy.count(old)>=1,(old,copy.count(old))
  copy=copy.replace(old,new)
 assert copy!=orig
 a=a[:j]+copy+a[j:]
duplicate_between(b'    #[test]fn dry_plant_direct_fluid_when_supplied()',b'    #[test]fn direct_fluid_drop_and_lava_delay_when_supplied()',[
 (b'dry_plant_direct_fluid_when_supplied',b'acacia_sapling_direct_fluid_when_supplied'),
 (b'XYO_SOURCE_DRY_PLANT_FLUID_WASH',b'XYO_SOURCE_ACACIA_SAPLING_FLUID_WASH'),
 (b'77B3716709F13D493DCDA3F2A04F8348724B1413B213FD185F81132E591D8A92',b'AB03653719ED2D8F746F4159C9093B90C71D3F1F25158EE2D7810A11795570BC'),
 (b'assert_eq!(cases.len(),30);let sand=to_raw(SAND);',b'assert_eq!(cases.len(),20);let dirt=to_raw(DIRT);'),
 (b'(1,-1,0){sand}',b'(1,-1,0){dirt}'),
 (b'"dry flow',b'"acacia sapling flow'),(b'source_dry_plant_direct_fluid_wash=30',b'source_acacia_sapling_direct_fluid_wash=20'),
])
duplicate_between(b' #[test]fn source_dry_plant_manual_bucket_when_supplied()',b' #[test]fn source_inside_fluid_ray_when_supplied()',[
 (b'source_dry_plant_manual_bucket_when_supplied',b'source_acacia_sapling_manual_bucket_when_supplied'),
 (b'XYO_SOURCE_DRY_PLANT_MANUAL_BUCKET',b'XYO_SOURCE_ACACIA_SAPLING_MANUAL_BUCKET'),
 (b'BDE366B92B673BB6AD7AE743416CD288CCD98BE5590CC9AA71B2A705A6F46752',b'E63FB746BE3BF70F7252119E571B77967918D7F10CC5A014717F028E32F5DF67'),
 (b'assert_eq!(cases.len(),36)',b'assert_eq!(cases.len(),24)'),
 (b'false,SAND,false',b'false,DIRT,false'),
 (b'source_dry_plant_manual_bucket=36',b'source_acacia_sapling_manual_bucket=24'),
])
p.write_bytes(a)
(q/'acacia-wash-native-route-source-proof.json').write_text(json.dumps(dict(before=hashlib.sha256(b).hexdigest().upper(),after=hashlib.sha256(a).hexdigest().upper(),scope='one existing direct washed deterministic item route, two tests clone original dry fixture harness with dirt, source exact20/24',newRaw=[38,39],sourceItem=93),indent=2)+'\n')
print(hashlib.sha256(a).hexdigest().upper())