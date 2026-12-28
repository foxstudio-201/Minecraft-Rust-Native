from pathlib import Path
from re import sub
def edit(name, pairs):
 p=Path("src")/name;s=p.read_text()
 for a,b in pairs:
  if a not in s:raise RuntimeError(f"{name}: missing {a}")
  s=s.replace(a,b,1)
 p.write_text(s)
edit("world.rs",[
 ("pub const MAX_STATE: u8 = 145;","pub const POWDER_SNOW:u8=146;\npub const MAX_STATE:u8=146;"),
 ("pub const IRON_PICKAXE: u8 = 221;","pub const IRON_PICKAXE: u8 = 221;\npub const POWDER_SNOW_BUCKET:u8=222;"),
 ('DEEPSLATE_COPPER_ORE => Some("cube/deepslate_copper_ore".into()),','DEEPSLATE_COPPER_ORE => Some("cube/deepslate_copper_ore".into()),\n        POWDER_SNOW=>Some("cube/powder_snow".into()),'),
 ("matches!(b, BUCKET | WATER_BUCKET | LAVA_BUCKET)","matches!(b, BUCKET | WATER_BUCKET | LAVA_BUCKET | POWDER_SNOW_BUCKET)"),
 ("pub const CATALOG: [u8; 97]","pub const CATALOG: [u8; 98]"),
 ("    FURNACE_START,\n];","    FURNACE_START,\n    POWDER_SNOW_BUCKET,\n];"),
 ("WATER_BUCKET | LAVA_BUCKET | WOODEN_PICKAXE","WATER_BUCKET | LAVA_BUCKET | POWDER_SNOW_BUCKET | WOODEN_PICKAXE"),
 ("        || b == LEAVES\n","        || b == LEAVES\n        || b == POWDER_SNOW\n"),
])
edit("palette.rs", [('DEEPSLATE_COPPER_ORE => ("deepslate_copper_ore", props(&[])),','DEEPSLATE_COPPER_ORE => ("deepslate_copper_ore", props(&[])),\n                    POWDER_SNOW=>("powder_snow",props(&[])),')])
edit("craft.rs",[('"water_bucket" => Some(WATER_BUCKET),','"water_bucket" => Some(WATER_BUCKET),\n        "powder_snow"=>Some(POWDER_SNOW),\n        "powder_snow_bucket"=>Some(POWDER_SNOW_BUCKET),')])
edit("assets.rs",[('.chain([crate::world::DEEPSLATE_COPPER_ORE])','.chain([crate::world::DEEPSLATE_COPPER_ORE,crate::world::POWDER_SNOW])')])
edit("flat.rs",[('pub const NAMES: [&str; 22]','pub const NAMES: [&str; 23]'),('"iron_pickaxe",\n];','"iron_pickaxe",\n    "powder_snow_bucket",\n];'),('(200..=221).contains(&id)','(200..=222).contains(&id)')])
edit("fluid.rs",[('    match contained_fluid(block) {\n        Some((FluidKind::Water, 0)) => Some(WATER_BUCKET),','    if block==POWDER_SNOW{return Some(POWDER_SNOW_BUCKET)}\n    match contained_fluid(block) {\n        Some((FluidKind::Water, 0)) => Some(WATER_BUCKET),'),('        LAVA_BUCKET => Some(fluid_id(FluidKind::Lava, 0)),','        LAVA_BUCKET => Some(fluid_id(FluidKind::Lava, 0)),\n        POWDER_SNOW_BUCKET=>Some(POWDER_SNOW),')])
edit("render.rs",[('if occludes(neighbor, f ^ 1, range) {','if b==POWDER_SNOW&&neighbor==POWDER_SNOW||occludes(neighbor, f ^ 1, range) {')])
edit("collision.rs",[
 ('pub(crate) fn groups(w: &World, b: Bounds, filter: bool) -> Vec<Bounds> {','''pub(crate) fn groups(w:&World,b:Bounds,filter:bool)->Vec<Bounds>{groups_snow(w,b,filter,None)}
fn groups_snow(w: &World, b: Bounds, filter: bool, context:Option<(f64,f64,bool,bool)>) -> Vec<Bounds> {'''),
 ('                if plant(v) {','''                if v==POWDER_SNOW{
                    let height=context.map_or(0.,|(feet,fall,boots,descending)|crate::powder::collision_height(fall,feet-y as f64,boots,descending,false,false));
                    if height>0.{
                        let a=Bounds{min:[x as f64,y as f64,z as f64],max:[x as f64+1.,y as f64+height,z as f64+1.]};
                        if !filter||b.intersects(a){out.push(a)}
                    }
                    continue;
                }
                if plant(v) {'''),
 ('pub fn resolve(w: &World, b: Bounds, d: [f64; 3], ground: bool, max_step: f32) -> [f64; 3] {','''pub fn resolve(w:&World,b:Bounds,d:[f64;3],ground:bool,max_step:f32)->[f64;3]{resolve_snow(w,b,d,ground,max_step,None)}
pub fn resolve_snow(w:&World,b:Bounds,d:[f64;3],ground:bool,max_step:f32,context:Option<(f64,f64,bool,bool)>)->[f64;3]{'''),
 ('let boxes = groups(w, b.expanded(d), true);','let boxes=groups_snow(w,b.expanded(d),true,context);'),
 ('let step_boxes = groups(w, broad, true);','let step_boxes=groups_snow(w,broad,true,context);'),
])
edit("main.rs",[("mod carver;","mod carver;\nmod powder;")])
edit("assets.rs",[('validated_cube(&mesh).map_err(|e| format!("{name}: {e}"))?;', '''if name=="powder_snow"{
            // Source model has six thin two-sided walls, not one opaque full cube.
            if mesh.len()!=12 || (0..6).any(|f|mesh.iter().filter(|q|q.cull_face==Some(f)).count()!=2){return Err("Unexpected powder snow source shell".into())}
        }else{validated_cube(&mesh).map_err(|e|format!("{name}: {e}"))?;}''')])
edit("mining.rs",[('        "deepslate_copper_ore" => Some((4.5, false)),','        "deepslate_copper_ore" => Some((4.5, false)),\n        "powder_snow"=>Some((0.25,true)),'),
('                let mut drops = vec![];\n                for pool in data["pools"].as_array()? {','                let mut drops = vec![];\n                if name=="powder_snow"&&data.get("pools").is_none()&&data["random_sequence"]=="minecraft:blocks/powder_snow"{return Some(drops)}\n                for pool in data["pools"].as_array()? {')])
edit("world.rs",[('                    if plant(block) {','                    if plant(block)||block==POWDER_SNOW {')])
edit("flat.rs",[('        221 => Some(1070),','        221 => Some(1070),\n        222=>Some(1154),')])
