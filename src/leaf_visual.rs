use crate::{assets::{self,Reference},world::{World,Pos,NativeId}};
use std::collections::{BTreeMap,HashMap};

#[derive(Default)]
pub(crate) struct Colors { biome: BTreeMap<String,[u8;3]> }
impl Colors {
    pub(crate) fn load(r:&mut Reference)->Result<Self,String>{
        let image=assets::png(r.read("assets/minecraft/textures/colormap/foliage.png")?)?;
        if image.width!=256 || image.height!=256 {return Err("Source foliage colormap must be 256x256".into());}
        let mut biome=BTreeMap::new();
        for path in r.base_biome_paths(){
            let data=r.base_json(&path)?;
            let name=format!("minecraft:{}",path.strip_prefix("data/minecraft/worldgen/biome/").unwrap().strip_suffix(".json").unwrap());
            let rgb=if let Some(hex)=data["effects"]["foliage_color"].as_str(){
                let n=u32::from_str_radix(hex.trim_start_matches('#'),16).map_err(|e|e.to_string())?;
                [(n>>16) as u8,(n>>8) as u8,n as u8]
            }else{
                let t=(data["temperature"].as_f64().ok_or("No biome temperature")? as f32).clamp(0.,1.) as f64;
                let h=(data["downfall"].as_f64().ok_or("No biome downfall")? as f32).clamp(0.,1.) as f64*t;
                let x=((1.-t)*255.) as usize;
                let y=((1.-h)*255.) as usize;
                image.rgba[(y*256+x)*4..][..3].try_into().unwrap()
            };
            biome.insert(name,rgb);
        }
        let result=Self{biome};
        if let Ok(path)=std::env::var("XYO_LEAF_COLOR_REFERENCE"){
            let rows=std::fs::read_to_string(path).map_err(|e|e.to_string())?;
            let mut count=0;
            for row in rows.lines().filter(|r|r.starts_with("minecraft:")){
                let fields:Vec<_>=row.split('\t').collect();
                if fields.len()!=5{return Err(format!("Invalid Java leaf color row {row}"));}
                let rgb=result.uniform(fields[0]);
                let expected=format!("{:02x}{:02x}{:02x}",rgb[0],rgb[1],rgb[2]);
                if expected!=fields[4]{return Err(format!("Biome foliage color mismatch {} native {} Java {}",fields[0],expected,fields[4]));}
                let (item,world)=match fields[1]{
                    "Block{minecraft:oak_leaves}"=>("48b518",expected.as_str()),
                    "Block{minecraft:birch_leaves}"=>("80a755","80a755"),
                    "Block{minecraft:spruce_leaves}"=>("619961","619961"),
                    _=>return Err(format!("Unknown leaf oracle {}",fields[1]))
                };
                if item!=fields[2]||world!=fields[3]{return Err(format!("Leaf tint mismatch {row} native item={item} world={world}"));}
                count+=1;
            }
            if count!=result.biome.len()*3{return Err(format!("Incomplete leaf color oracle {count}/{}",result.biome.len()*3));}
            eprintln!("source_leaf_color_java_match={count}");
        }
        if let Ok(path)=std::env::var("XYO_ACACIA_LEAF_COLOR_REFERENCE"){
            let rows=std::fs::read_to_string(path).map_err(|e|e.to_string())?;let mut count=0;let mut seen=std::collections::BTreeSet::new();
            for row in rows.lines(){let f=row.split('\t').collect::<Vec<_>>();if f.len()!=5||f[1]!="Block{minecraft:acacia_leaves}"||f[2]!="48b518"||!seen.insert(f[0])||!result.biome.contains_key(f[0]){return Err(format!("Unexpected acacia tint source row {row}"))}
                let rgb=result.uniform(f[0]);let expected=format!("{:02x}{:02x}{:02x}",rgb[0],rgb[1],rgb[2]);if expected!=f[3]||expected!=f[4]{return Err(format!("Acacia biome color mismatch: {row} native={expected}"))}count+=1;
            }if count!=result.biome.len(){return Err("Incomplete acacia source biome colors".into())}eprintln!("source_acacia_leaf_color_java_match={count}");
        }
        if let Ok(path)=std::env::var("XYO_JUNGLE_LEAF_COLOR_REFERENCE"){
            let rows=std::fs::read_to_string(path).map_err(|e|e.to_string())?;let mut count=0;let mut seen=std::collections::BTreeSet::new();
            for row in rows.lines(){let f=row.split('\t').collect::<Vec<_>>();if f.len()!=5||f[1]!="Block{minecraft:jungle_leaves}"||f[2]!="48b518"||!seen.insert(f[0])||!result.biome.contains_key(f[0]){return Err(format!("Unexpected jungle tint source row {row}"))}
                let rgb=result.uniform(f[0]);let expected=format!("{:02x}{:02x}{:02x}",rgb[0],rgb[1],rgb[2]);if expected!=f[3]||expected!=f[4]{return Err(format!("Jungle biome color mismatch: {row} native={expected}"))}count+=1;
            }if count!=result.biome.len(){return Err("Incomplete jungle source biome colors".into())}eprintln!("source_jungle_leaf_color_java_match={count}");
        }
        if let Ok(path)=std::env::var("XYO_VINE_COLOR_REFERENCE"){
            let rows=std::fs::read_to_string(path).map_err(|e|e.to_string())?;let mut count=0;
            for row in rows.lines(){let f=row.split('\t').collect::<Vec<_>>();if f.len()!=5||f[1]!="Block{minecraft:vine}"||f[2]!="48b518"{return Err(format!("Unexpected vine tint source row {row}"))}
                let rgb=result.uniform(f[0]);let expected=format!("{:02x}{:02x}{:02x}",rgb[0],rgb[1],rgb[2]);if expected!=f[3]||expected!=f[4]{return Err(format!("Vine biome color mismatch: {row} native={expected}"))}count+=1;
            }if count!=result.biome.len(){return Err("Incomplete vine source biome colors".into())}eprintln!("source_vine_color_java_match={count}");
        }
        Ok(result)
    }
    pub(crate) fn uniform(&self,biome:&str)->[u8;3]{
        *self.biome.get(biome).unwrap_or(&[72,181,24])
    }
    pub(crate) fn world(&self,w:&World,p:Pos,b:NativeId,cache:&mut HashMap<Pos,[u8;3]>)->[f32;3]{
        let state=crate::palette::game_state(b);
        let rgb=match state.name.as_str(){
            "minecraft:oak_leaves"|"minecraft:acacia_leaves"|"minecraft:jungle_leaves"|"minecraft:vine"=>{
                let mut sum=[0u32;3];
                for z in p.2-2..=p.2+2 {for x in p.0-2..=p.0+2{
                    let rgb=*cache.entry((x,p.1,z)).or_insert_with(||{
                        let biome=w.visual_biome(x,p.1,z).unwrap_or_else(||"minecraft:plains".into());
                        self.uniform(&biome)
                    });
                    for k in 0..3{sum[k]+=rgb[k] as u32;}
                }}
                sum.map(|v|(v/25) as u8)
            },
            "minecraft:birch_leaves"=>[128,167,85],
            "minecraft:spruce_leaves"=>[97,153,97], "minecraft:azalea_leaves"|"minecraft:flowering_azalea_leaves"=>[255;3],
            other=>panic!("Unsupported source leaf tint {other}")
        };
        rgb.map(|v|v as f32/255.)
    }
}

