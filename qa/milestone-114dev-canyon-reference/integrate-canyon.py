from pathlib import Path
p=Path('src/carver.rs');s=p.read_text();c=Path('qa/milestone-114dev-canyon-reference/canyon-stage.rs').read_text(encoding='utf-8-sig').strip()
s=s.replace('fn ellipse(\n','fn ellipse_y(\n',1).replace('skip: impl Fn(f64, f64, f64) -> bool,','skip: impl Fn(f64, f64, f64, i32) -> bool,',1).replace('if !skip(nx, ny, nz) {','if !skip(nx, ny, nz,y) {',1)
s=s.replace('fn reach(target:', '''fn ellipse(target:(i32,i32),p:[f64;3],hr:f64,vr:f64,m:&mut Mask,skip:impl Fn(f64,f64,f64)->bool){
    ellipse_y(target,p,hr,vr,m,|x,y,z,_|skip(x,y,z))
}
fn reach(target:''',1)
s=s.replace('#[derive(Debug, PartialEq, Eq)]\npub struct Trace',c+'\n#[derive(Debug, PartialEq, Eq)]\npub struct Trace',1)
s=s.replace('    profiles: [CaveProfile; 2],','    profiles: [CaveProfile; 2],\n    canyon:Option<CanyonProfile>,',1)
s=s.replace('                CaveProfile::load(r, "cave_extra_underground")?,\n            ],','                CaveProfile::load(r, "cave_extra_underground")?,\n            ],\n            canyon:None,',1)
s=s.replace('    pub fn generate(&self,','    pub fn enable_canyon(mut self,r:&mut crate::assets::Reference)->Result<Self>{self.canyon=Some(CanyonProfile::load(r)?);Ok(self)}\n    pub fn generate(&self,',1)
a='''                }
            }
        }
        (mask, trace)'''
b='''                }
                if let Some(profile)=self.canyon.as_ref(){
                    let index=2;
                    let mut r=Legacy::feature(seed.wrapping_add(index as u64),origin.0,origin.1);
                    let start=profile.start(&mut r);
                    if start{profile.carve(&mut r,target,origin,&mut mask)}
                    trace.push(Trace{origin,index,start,next:r.long()});
                }
            }
        }
        (mask, trace)'''
assert a in s;s=s.replace(a,b,1)
a='''        for (cx, cz) in [
            (0, 0),
            (1, 0),
            (64, 176),
            (88, 144),
            (-184, 432),
            (-5, 4),
            (7, -11),
        ] {'''
b='''        let chunks=if self.canyon.is_some(){&[(-24,-17),(-24,-10),(-23,-10),(-24,8),(-24,10),(-24,11),(-24,12),(-23,7),(-23,10),(-23,16)][..]}else{&[(0,0),(1,0),(64,176),(88,144),(-184,432),(-5,4),(7,-11)][..]};
        for &(cx, cz) in chunks {'''
assert a in s;s=s.replace(a,b,1)
s=s.replace('|| v[4] != self.profiles[index].name','|| v[4] != if index==2{"canyon"}else{&self.profiles[index].name}',1)
s+='''
#[test]
fn source_canyon_mask_if_supplied(){
    let Ok(dir)=std::env::var("XYO_CANYON_CARVER_REFERENCE") else{return};
    let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r=crate::assets::Reference::open(&jar,None,&[]).unwrap();
    println!("{}",CaveCarvers::load(&mut r).unwrap().enable_canyon(&mut r).unwrap().verify(Path::new(&dir)).unwrap());
}
'''
p.write_text(s)
