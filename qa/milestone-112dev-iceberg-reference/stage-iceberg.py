from pathlib import Path
p=Path('src/worldgen.rs');s=p.read_text()
key='pub struct SourceTerrain {'
assert s.count(key)==1
s=s.replace(key,'''// Original 26.4.1 fixed-seed 2D simplex for the frozen biome temperature
// modifier: LegacyRandomSource 3456 (three layers), 2345 (one layer).
struct LegacyBiomeRandom(u64);
impl LegacyBiomeRandom {
    fn new(seed:u64)->Self{Self((seed^0x5deece66d)&((1<<48)-1))}
    fn bits(&mut self,n:u32)->u32{self.0=(self.0.wrapping_mul(0x5deece66d).wrapping_add(11))&((1<<48)-1);(self.0>>(48-n))as u32}
    fn int(&mut self,b:u32)->u32{if b.is_power_of_two(){return ((b as u64*self.bits(31)as u64)>>31)as u32;}loop{let i=self.bits(31);let n=i%b;if(i.wrapping_sub(n).wrapping_add(b-1)as i32)>=0{return n;}}}
}
struct LegacySimplex([u8;256]);
impl LegacySimplex{
    fn new(r:&mut LegacyBiomeRandom)->Self{
        // GradientNoise consumes 3 doubles even when legacy offset scale is zero.
        for _ in 0..3{r.bits(26);r.bits(27);}
        let mut p=std::array::from_fn(|i|i as u8);
        for i in 0..256{let j=i+r.int((256-i)as u32)as usize;p.swap(i,j);}
        Self(p)
    }
    fn get(&self,x:f64,z:f64)->f32{
        let f=(3f64.sqrt()-1.)*0.5;let g=(3.-3f64.sqrt())/6.;
        let skew=(x+z)*f;let i=(x+skew).floor()as i32;let j=(z+skew).floor()as i32;
        let off=(i+j)as f64*g;let x0=x-(i as f64-off);let z0=z-(j as f64-off);
        let(i1,j1)=if x0>z0{(1,0)}else{(0,1)};
        let p=|v:i32|self.0[(v&255)as usize] as i32;
        let c=|i:i32,j:i32,x:f64,z:f64|->f64{
            const G:[[f64;2];12]=[[1.,1.],[-1.,1.],[1.,-1.],[-1.,-1.],[1.,0.],[-1.,0.],[1.,0.],[-1.,0.],[0.,1.],[0.,-1.],[0.,1.],[0.,-1.]];
            let t=0.5-x*x-z*z;if t<0.{return 0.;}let t=t*t;let grad=G[(p(i+p(j))%12)as usize];t*t*(grad[0]*x+grad[1]*z)
        };
        (70.*(c(i,j,x0,z0)+c(i+i1,j+j1,x0-i1 as f64+g,z0-j1 as f64+g)+c(i+1,j+1,x0-1.+2.*g,z0-1.+2.*g)))as f32
    }
}
struct IcebergTemperature{layers:[LegacySimplex;3],info:LegacySimplex}
impl IcebergTemperature{
    fn new()->Self{let mut r=LegacyBiomeRandom::new(3456);Self{layers:std::array::from_fn(|_|LegacySimplex::new(&mut r)),info:LegacySimplex::new(&mut LegacyBiomeRandom::new(2345))}}
    fn values(&self,x:i32,z:i32)->[f32;3]{
        let(x,z)=(x as f64,z as f64);let mut f=0f32;
        for (i,(freq,amp)) in [(1.,0.14285715f32),(0.5,0.2857143),(0.25,0.5714286)].into_iter().enumerate(){f+=amp*self.layers[i].get(x*0.05*freq,z*0.05*freq);}
        [f,self.info.get(x*0.2,z*0.2),self.info.get(x*0.09,z*0.09)]
    }
    fn melt(&self,x:i32,z:i32,deep:bool)->bool{
        if deep{return true;}
        let [a,b,c]=self.values(x,z);((a*7.)as f64+b as f64)<0.3&&(c as f64)<0.8
    }
    fn verify(&self,path:&Path)->Result<String>{
        let(mut rows,mut melts)=(0,0);
        for line in std::fs::read_to_string(path).map_err(|e|e.to_string())?.lines(){let v=line.split_whitespace().collect::<Vec<_>>();
            let(x,z)=(v[0].parse::<i32>().map_err(|e|e.to_string())?,v[1].parse::<i32>().map_err(|e|e.to_string())?);
            for(i,a)in self.values(x,z).iter().enumerate(){let b=v[i+2].parse::<f32>().map_err(|e|e.to_string())?;if (a-b).abs()>0.0000001{return Err(format!("Iceberg temperature source mismatch {line} {i}: {a}/{b}"));}}
            if self.melt(x,z,false)!=(v[5]=="true")||self.melt(x,z,true)!=(v[6]=="true"){return Err(format!("Iceberg temperature decision {line}"));}
            rows+=1;melts+=usize::from(self.melt(x,z,false));
        }
        if(rows,melts)!=(81,43){return Err("Iceberg temperature fixture count".into());}
        Ok(format!("source_iceberg_temperature_points={rows}\\nsource_iceberg_temperature_mismatches=0\\n"))
    }
}
'''+key,1)
# extend struct with optional runtime source noise and fixed modifier
s=s.replace('    badlands_noise: Option<[Normal; 3]>,','    badlands_noise: Option<[Normal; 3]>,\n    iceberg: Option<([Normal;3],IcebergTemperature)>,',1)
s=s.replace('            badlands_noise: None,','            badlands_noise: None,\n            iceberg: None,',1)
key='    pub fn enable_latest(self) -> Result<Self> {'
s=s.replace(key,'''    pub fn enable_iceberg(mut self,enabled:bool)->Result<Self>{
        self.iceberg=if enabled{Some(([Normal::source(&mut self.reference,"iceberg_surface",self.seed)?,Normal::source(&mut self.reference,"iceberg_pillar",self.seed)?,Normal::source(&mut self.reference,"iceberg_pillar_roof",self.seed)?],IcebergTemperature::new()))}else{None};Ok(self)
    }
'''+key,1)
# source v6 both extensions; test old v5 explicit
s=s.replace('.enable_badlands(true)\n    }\n    pub fn generator_marker','.enable_badlands(true)?\n            .enable_iceberg(true)\n    }\n    pub fn generator_marker',1)
s=s.replace('        if self.badlands_noise.is_some() && self.ordered_enabled {','        if self.iceberg.is_some() && self.ordered_enabled {\n            "overworld_source_surface_extensions_ore_v6"\n        }else if self.badlands_noise.is_some() && self.ordered_enabled {',1)
key='        if self.ordered_enabled {\n            self.source_biome_masks.insert((cx, cz), source_mask);\n        }'
assert s.count(key)==1
s=s.replace(key,'''        // Original fillChunk extends frozen ocean after material-rule filling.
        if let Some((n,temp))=self.iceberg.as_ref(){
            use crate::world::*;
            const SEA:i32=63;
            for x in 0..16usize{for z in 0..16usize{
                let(bx,bz)=(x0+x as i32,z0+z as i32);
                let ystart=tops[x*16+z]-63;
                let biome=self.biomes.get([bx,ystart.clamp(-64,319),bz]);
                let deep=matches!(biome,"minecraft:deep_frozen_ocean"|"deep_frozen_ocean");
                if !deep&&!matches!(biome,"minecraft:frozen_ocean"|"frozen_ocean"){continue;}
                let(xf,zf)=(bx as f64,bz as f64);
                let v=(n[0].get(xf,0.,zf)as f64*8.25).abs().min((n[1].get(xf*1.28,0.,zf*1.28)*15.)as f64);
                if v<=1.8{continue;}
                let roof=(n[2].get(xf*1.17,0.,zf*1.17)as f64*1.5).abs();
                let mut height=(v*v*1.2).min((roof*40.).ceil()+14.);
                if temp.melt(bx,bz,deep){height-=2.;}
                if height<=2.{continue;}
                let floor=(SEA as f64-height-7.)as i32;let top=(height+SEA as f64)as i32;
                let mut r=rng_at(self.surface.root_random,[bx,0,bz]);
                let snowmax=2+r.next_int(4);let snowline=SEA+18+r.next_int(10)as i32;
                let mut snow=0;
                let (_,min_surface,_)=self.surface.context(bx,bz);
                for y in min_surface.max(-64)..=ystart.max(top+1).min(319){}
                for y in (min_surface.max(-64)..=ystart.max(top+1).min(319)).rev(){
                    let cell=&mut out[at(x,z,(y+64)as usize)];
                    let fill=(*cell==AIR&&y<top&&r.next_double()>0.01)||(*cell==WATER_START&&y>floor&&y<SEA&&r.next_double()>0.15);
                    if fill{
                        if snow<=snowmax&&y>snowline{*cell=136;snow+=1;}else{*cell=PACKED_ICE;}
                    }
                }
            }}
        }
'''+key,1)
# drop accidental empty range loop
s=s.replace('                for y in min_surface.max(-64)..=ystart.max(top+1).min(319){}\n','')
key='    pub fn block(&mut self, x: i32, y: i32, z: i32) -> Result<u8> {'
s=s.replace(key,'''    pub fn verify_iceberg(pre:&mut Self,post:&mut Self,dir:&Path)->Result<String>{
        let temp=&post.iceberg.as_ref().ok_or("Missing iceberg source stage")?.1;
        let report=temp.verify(&dir.join("source-iceberg-temp.tsv"))?;
        let(mut cells,mut changed,mut ice,mut snow,mut melts,mut tops)=(0usize,0usize,0usize,0usize,0usize,0usize);
        for(cx,cz)in[(-184,432),(-183,432),(-184,433)]{
            let a=pre.raw_chunk((cx,cz))?;let b=post.raw_chunk((cx,cz))?;
            let ap=std::fs::read_to_string(dir.join(format!("pre_{cx}_{cz}.tsv"))).map_err(|e|e.to_string())?;
            let bp=std::fs::read_to_string(dir.join(format!("full_{cx}_{cz}.tsv"))).map_err(|e|e.to_string())?;
            let ar=ap.lines().collect::<Vec<_>>();let br=bp.lines().collect::<Vec<_>>();
            if ar.len()!=a.len()||br.len()!=b.len(){return Err("Iceberg source volume size".into());}
            for i in 0..a.len(){let av=crate::palette::game_state(a[i]);let bv=crate::palette::game_state(b[i]);let an=av.name.strip_prefix("minecraft:").unwrap_or(&av.name);let bn=bv.name.strip_prefix("minecraft:").unwrap_or(&bv.name);
                if an!=ar[i]||bn!=br[i]{return Err(format!("Iceberg source cell mismatch ({cx},{cz}) x{} y{} z{}: pre {an}/{} full {bn}/{}",i/6144,i%384 as i32-64,(i/384)%16,ar[i],br[i]));}
                cells+=2;if an!=bn{changed+=1;if bn=="packed_ice"{ice+=1;}else if bn=="snow_block"{snow+=1;}}
            }
            let tr=std::fs::read_to_string(dir.join(format!("top_{cx}_{cz}.tsv"))).map_err(|e|e.to_string())?;
            for(i,row)in tr.lines().enumerate(){let r=row.split_whitespace().collect::<Vec<_>>();let start=i*384;let top=a[start..start+384].iter().rposition(|&b|b!=crate::world::AIR).map(|i|i as i32-64).unwrap_or(-65);
                if r[2].parse::<i32>().ok()!=Some(top){return Err(format!("Iceberg source top {row} {top}"));}
                let(x,z)=(r[0].parse::<i32>().unwrap(),r[1].parse::<i32>().unwrap());
                let biome=post.biomes.get([x,top+1,z]);let deep=matches!(biome,"minecraft:deep_frozen_ocean"|"deep_frozen_ocean");let frozen=deep||matches!(biome,"minecraft:frozen_ocean"|"frozen_ocean");let melt=post.iceberg.as_ref().unwrap().1.melt(x,z,deep);
                if frozen!=(r[3]=="true")||melt!=(r[4]=="true"){return Err(format!("Iceberg source biome/melt {row} {frozen}/{melt}"));}
                tops+=1;melts+=usize::from(melt);
            }
        }
        if(cells,changed,ice,snow,tops,melts)!=(589824,12381,12101,280,768,737){return Err(format!("Iceberg source counts {cells}/{changed}/{ice}/{snow}/{tops}/{melts}"));}
        Ok(report+&format!("source_iceberg_pre_post_cells={cells}\\nsource_iceberg_changed_cells={changed}\\nsource_iceberg_packed_ice={ice}\\nsource_iceberg_snow={snow}\\nsource_iceberg_columns={tops}\\nsource_iceberg_mismatches=0\\n"))
    }
'''+key,1)
s+='''
#[test]
fn source_iceberg_extension_if_supplied(){
 let Ok(dir)=std::env::var("XYO_ICEBERG_REFERENCE")else{return;};
 let dir=std::path::PathBuf::from(dir);let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let table=dir.with_file_name("milestone-39dev-biome-reference");
 let mut pre=SourceTerrain::open(&jar,None,&table,2641).unwrap();let mut post=SourceTerrain::open(&jar,None,&table,2641).unwrap().enable_iceberg(true).unwrap();println!("{}",SourceTerrain::verify_iceberg(&mut pre,&mut post,&dir).unwrap());
}
'''
p.write_text(s)
