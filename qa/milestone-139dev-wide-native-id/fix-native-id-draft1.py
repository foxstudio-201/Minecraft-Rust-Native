from pathlib import Path
r=Path('src')
for p in r.glob('*.rs'):
 s=p.read_text()
 if s.startswith('use crate::world::NativeId;\n'):p.write_text(s.removeprefix('use crate::world::NativeId;\n')+'\nuse crate::world::NativeId;\n')
def edit(f,a,b):
 p=r/f;s=p.read_text();assert a in s,(f,a);p.write_text(s.replace(a,b))
edit('drops.rs','cluster_offsets(id: NativeId, count: NativeId)','cluster_offsets(id: NativeId, count: u8)')
edit('farm.rs','FARMLAND_START + age','FARMLAND_START + age as NativeId')
edit('farm.rs','WHEAT_START + age','WHEAT_START + age as NativeId')
edit('farm.rs','WHEAT_START + growth_age(b - WHEAT_START, 15, growth_speed(soil, wet, crop), rng)','WHEAT_START + growth_age((b-WHEAT_START)as u8,15,growth_speed(soil,wet,crop),rng) as NativeId')
edit('fluid.rs','WATER_START + 8 - (max - 1)','WATER_START + 8 - (max - 1)as NativeId')
edit('fluid.rs','WATER_START + n - 3','WATER_START + n as NativeId - 3')
edit('ice_placement.rs','SNOW_START+snow_layer(before).unwrap_or(0).min(7)','SNOW_START+snow_layer(before).unwrap_or(0).min(7)as NativeId')
edit('ice_placement.rs','p.hotbar_counts[0],7-n','p.hotbar_counts[0],(7-n)as u8')
edit('snowball.rs','WATER_START+if g==1{8}else{(x-3i32).clamp(0,7)as u8}','WATER_START+if g==1{8}else{(x-3i32).clamp(0,7)as NativeId}')
# snowball didn't have alias import when first transform, use via world::*
edit('travel.rs','LAVA_START + level','LAVA_START + level as NativeId')
edit('travel.rs','WATER_START + level','WATER_START + level as NativeId')
edit('travel.rs','WATER_START + v - 2','WATER_START + v as NativeId - 2')
edit('travel.rs','LAVA_START + v - 18','LAVA_START + v as NativeId - 18')
edit('travel.rs','food_info(id: NativeId) -> Option<(NativeId, f32, NativeId, NativeId)>','food_info(id: NativeId) -> Option<(u8, f32, u8, u8)>')
edit('world.rs','Some((FluidKind::Water, b - WATER_START))','Some((FluidKind::Water, (b - WATER_START)as u8))')
edit('world.rs','Some((FluidKind::Lava, b - LAVA_START))','Some((FluidKind::Lava, (b - LAVA_START)as u8))')
edit('world.rs','WATER_START + level,','WATER_START + level as NativeId,')
edit('world.rs','LAVA_START + level,','LAVA_START + level as NativeId,')
edit('world.rs','let b = b.parse::<NativeId>().map_err(|e| e.to_string())?;','let b = b.parse::<u8>().map_err(|e| e.to_string())?;')
# worldgen output array typed with suffix.
p=r/'worldgen.rs';s=p.read_text();s=s.replace('vec![0u8; 16 * 384 * 16]','vec![0 as NativeId; 16 * 384 * 16]').replace('vec![0u8; 98304]','vec![0 as NativeId; 98304]')
for l in s.splitlines():
 if 'let mut out = vec!' in l and 'u8' in l:s=s.replace(l,l.replace('0u8','0 as NativeId'))
p.write_text(s)
edit('main.rs','let diff = |a: &[NativeId], b: &[NativeId]|','let diff = |a: &[u8], b: &[u8]|')
