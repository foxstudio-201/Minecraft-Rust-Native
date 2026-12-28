from pathlib import Path
import re
root=Path('src')
def do(name,transform):
 p=root/name;s=p.read_text();p.write_text(transform(s))
def allid(s):return re.sub(r'\bu8\b','NativeId',s)
def linepick(s,predicate):return '\n'.join(allid(l) if predicate(i,l) else l for i,l in enumerate(s.split('\n'),1))
def world(s):
 s=s.replace('pub const CHUNK: i32','pub type NativeId=u16;\npub const CHUNK: i32')
 # Every named block/item constant and ID-returning function, but not counts or source numeric levels.
 s=re.sub(r'(pub const \w+\s*:\s*)u8\b',r'\1NativeId',s)
 s=re.sub(r'(pub const (?:CATALOG|HOTBAR): \[)u8',r'\1NativeId',s)
 # constants can share line
 s=s.replace('pub const SNOWBALL:u8','pub const SNOWBALL:NativeId')
 s=re.sub(r'\b(b|id|filled)\s*:\s*u8\b',lambda m:m[1]+': NativeId',s)
 for fn in ['crystal_id','terrain_id','redstone_unlit','dry_slab','fluid_id','furnace_id','stair_id','generated','base','get']:
  s=re.sub(r'(fn '+fn+r'\([^\n]*?\) -> (?:Option<)?)u8',r'\1NativeId',s)
 s=s.replace('EXTRA_CUBES.len() as u8','EXTRA_CUBES.len() as NativeId').replace('TERRAIN_START + i as u8','TERRAIN_START + i as NativeId').replace('(f as u8) * 2 + u8::from(wet)','(f as NativeId) * 2 + NativeId::from(wet)').replace('(f * 2) as u8 + u8::from(lit)','(f * 2) as NativeId + NativeId::from(lit)').replace('STAIR_START + facing as u8','STAIR_START + facing as NativeId')
 s=s.replace('pub id: u8','pub id:NativeId').replace('pub hotbar: [u8; 9]','pub hotbar:[NativeId;9]').replace('pub edits: BTreeMap<Pos, u8>','pub edits:BTreeMap<Pos,NativeId>').replace('random_loot: BTreeMap<u8,','random_loot: BTreeMap<NativeId,').replace('pub layers: Vec<u8>','pub layers:Vec<NativeId>')
 s=s.replace('map(u8::to_string)','map(NativeId::to_string)').replace('map(str::parse::<u8>)','map(str::parse::<NativeId>)').replace('x.parse::<u8>().map_err(|_| invalid())','x.parse::<NativeId>().map_err(|_| invalid())').replace('id.parse::<u8>()','id.parse::<NativeId>()').replace('row[1].parse::<u8>()','row[1].parse::<NativeId>()').replace('row[6].parse::<u8>()','row[6].parse::<NativeId>()').replace('v[4].parse::<u8>().map_err(|_| invalid())','v[4].parse::<NativeId>().map_err(|_| invalid())').replace('let b = b.parse::<u8>()','let b = b.parse::<NativeId>()')
 s=s.replace('then(|| b - SNOW_START + 1)','then(|| (b - SNOW_START + 1)as u8)')
 return s
do('world.rs',world)
for f in ['palette.rs','falling.rs','ice_decor.rs','springs.rs','underground.rs']:
 do(f,allid)
# Exact numeric source code in other modules stays byte-sized when not an ID.
patterns={
 'craft.rs':r'BTreeSet<u8>|Option<u8>|ids: &\[u8\]',
 'drops.rs':r'id: u8|let id = .*u8|cluster_offsets\(n\(1\)\? as u8',
 'farm.rs':r'(?:can_till|can_plant|fn block\(|wheat_roll|hydrated_state|cell_tick|FARMLAND_START \+.*as u8)',
 'flat.rs':r'id: u8|id: 200 \+ i as u8|BTreeMap::<u8, BTreeSet<Edge>>',
 'furnace.rs':r'BTreeMap<u8, SmeltRecipe>|BTreeSet<u8>|id: u8|fuel\(b: u8|let id = .*u8',
 'ice_placement.rs':r'held:u8|b:u8|Option<u8>|let b=v\[1\].parse::<u8>|let t=f\[0\].parse::<u8>|let i=v\[1\].parse::<u8>',
 'mining.rs':r'BTreeSet<u8>|BTreeMap<u8|block: u8|\bb: u8|id: u8|Option<\(Pos, u8, u8\)>|let id = .*u8|let b = .*parse::<u8>',
 'tool.rs':r'id:\s*u8',
 'assets.rs':r'^\s*b: u8,',
 'render.rs':r'tile\(b: u8|tile\(b as u8|flat_models: BTreeMap<u8|flat_ground:BTreeMap<u8|fn icon\(&self, b: u8',
 'travel.rs':r'motion_cell\(b: u8|food_info\(id: u8|slot: Option<\(usize, u8\)>|APPLE \+ n\(1\)\? as u8',
 'main.rs':r'WHEAT_START \+.*as u8|FARMLAND_START \+.*as u8|spring_due\(.*b: u8|let diff = \|a: &\[u8\], b: &\[u8\]',
 'ore_feature.rs':r'fixture_base\(|base_at: impl Fn\(Pos\) -> u8|combined_base\(|blob_output\('
}
for f,pat in patterns.items():do(f,lambda s,p=pat:linepick(s,lambda i,l:bool(re.search(p,l))))
# Restore mixed numerical byte count/bar fields.
do('tool.rs',lambda s:s.replace('-> (bool,NativeId,u32)','-> (bool,u8,u32)').replace('->(bool,NativeId,u32)','->(bool,u8,u32)'))
# fixture modes unchanged
do('ore_feature.rs',lambda s:s.replace('mode: NativeId','mode:u8'))
do('worldgen.rs',lambda s:linepick(s,lambda i,l:i>=2850))
# source legacy slab water state operations; leave oracle cell/mask as u8.
do('fluid.rs',lambda s:linepick(s,lambda i,l:647<=i<=740 or 1724<=i<=1771))
do('fluid.rs',lambda s:s.replace('fn is_water(b: NativeId) -> Option<NativeId>','fn is_water(b: NativeId) -> Option<u8>').replace('fn mask(b: NativeId) -> NativeId','fn mask(b: NativeId) -> u8').replace('count += (l == 0) as NativeId','count += (l == 0) as u8').replace('depth: NativeId','depth: u8').replace('fn reaction_native(c: NativeId)','fn reaction_native(c: u8)'))
# Add alias imports where needed (explicit imports may coexist with globs).
for p in root.glob('*.rs'):
 if p.name=='world.rs':continue
 s=p.read_text()
 if 'NativeId' in s and 'use crate::world::NativeId;' not in s:p.write_text('use crate::world::NativeId;\n'+s)
