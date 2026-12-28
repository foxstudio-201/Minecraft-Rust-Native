from pathlib import Path
def read(f):return Path(f).read_text(encoding="utf-8")
def write(f,s):Path(f).write_text(s,encoding="utf-8")
f="src/ore_feature.rs";s=read(f)+read("qa/milestone-118dev-deep-ore-reference/deep-stage.rs").lstrip("\ufeff")
s=s.replace('        "deepslate_coal_ore" => DEEPSLATE_COAL_ORE,\n        _ => return None,','''        "deepslate_coal_ore" => DEEPSLATE_COAL_ORE,
        "gold_ore"=>GOLD_ORE,"deepslate_gold_ore"=>DEEPSLATE_GOLD_ORE,
        "redstone_ore"=>REDSTONE_ORE,"deepslate_redstone_ore"=>DEEPSLATE_REDSTONE_ORE,
        "diamond_ore"=>DIAMOND_ORE,"deepslate_diamond_ore"=>DEEPSLATE_DIAMOND_ORE,
        "lapis_ore"=>LAPIS_ORE,"deepslate_lapis_ore"=>DEEPSLATE_LAPIS_ORE,
        _ => return None,''')
write(f,s)
f="src/worldgen.rs";s=read(f)
def rep(a,b,n=1):
 global s
 assert s.count(a)>=n,(a,s.count(a))
 s=s.replace(a,b,n)
rep('    blobs: Option<crate::ore_feature::BlobSet>,','    blobs: Option<crate::ore_feature::BlobSet>,\n    deep_ores: Option<crate::ore_feature::DeepSet>,')
rep('            blobs: None,','            blobs: None,\n            deep_ores: None,')
rep('''    pub fn enable_latest(self) -> Result<Self> {
        self.enable_v9()?.enable_blobs(true)
    }''','''    pub fn enable_deep_ores(mut self,enabled:bool)->Result<Self>{
        if enabled{
            if self.blobs.is_none(){return Err("Deep ore requires source blob stage".into())}
            let names=self.biomes.entries.iter().map(|b|b.name.clone()).collect::<std::collections::BTreeSet<_>>();
            self.deep_ores=Some(crate::ore_feature::DeepSet::load(&mut self.reference,names)?);
        }
        Ok(self)
    }
    pub fn enable_latest(self) -> Result<Self> {self.enable_v10()?.enable_deep_ores(true)}
    pub fn enable_v10(self) -> Result<Self> { self.enable_v9()?.enable_blobs(true) }''')
rep('        if self.blobs.is_some() {\n            "overworld_source_blobs_ore_post_v10"','        if self.deep_ores.is_some(){\n            "overworld_source_deep_ores_post_v11"\n        }else if self.blobs.is_some() {\n            "overworld_source_blobs_ore_post_v10"')
rep('''        let blobs = self.blobs.clone();
        let mut mask = 0u16;''','''        let blobs = self.blobs.clone();
        let deep=self.deep_ores.clone();
        let mut mask = 0u32;''')
rep('''                        mask |= biome_ore_mask(&self.biomes.entries[q].name)
                            .ok_or("Unknown biome ore profile")?;''','''                        mask |= biome_ore_mask(&self.biomes.entries[q].name)
                            .ok_or("Unknown biome ore profile")? as u32;''')
rep('''                                mask |= b
                                    .mask(&self.biomes.entries[q].name)
                                    .ok_or("Unknown native blob biome")?;''','''                                let name=&self.biomes.entries[q].name;
                                mask |= if let Some(d)=&deep{d.mask(name).ok_or("Unknown native deep ore biome")?}else{b.mask(name).ok_or("Unknown native blob biome")? as u32};''')
rep('''                        .ok_or("Missing source full-block biome mask")?;''','''                        .ok_or("Missing source full-block biome mask")? as u32;''')
rep('''            for i in 0..16 {''','''            let indices:&[i32]=if deep.is_some(){&DEEP_FULL_INDICES}else{&FULL_ORE_INDICES};
            for i in 0..indices.len(){''')
rep('''                r.feature_seed(d, FULL_ORE_INDICES[i], 6);
                let (ore, placement, chance) = blobs.spec(i);''','''                r.feature_seed(d, indices[i], 6);
                let (ore,mut placement,chance,range)=if let Some(deep)=&deep{deep.spec(blobs,i)}else{let(o,p,c)=blobs.spec(i);(o,p,c,None)};
                if let Some((lo,hi))=range{placement.count=lo+r.next_int(hi-lo+1);}''')
rep('''                        if blobs
                            .mask(self.biomes.get([p.0, p.1, p.2]))
                            .is_none_or(|m| m & (1 << i) == 0)''','''                        let biome=self.biomes.get([p.0,p.1,p.2]);
                        if (if let Some(d)=&deep{d.mask(biome)}else{blobs.mask(biome).map(u32::from)}).is_none_or(|m|m&(1<<i)==0)''')
rep('''                    ) || self.blobs.is_some() && matches!(*b, DIRT | GRAVEL | 27 | 29 | 31 | 127)''','''                    ) || self.blobs.is_some() && matches!(*b, DIRT | GRAVEL | 27 | 29 | 31 | 127)
                        || self.deep_ores.is_some() && deep_ore_name(*b).is_some()''')
# retain exact previous test
idx=s.index('fn source_blobs_ore_if_supplied()')
old=s[idx:].replace('.enable_latest()', '.enable_v10()')
s=s[:idx]+old
new=old.replace('source_blobs_ore_if_supplied','source_deep_ore_if_supplied').replace('XYO_BLOB_REFERENCE','XYO_DEEP_ORE_REFERENCE').replace('source-blob-ore-','source-deep-ore-').replace('.enable_v10()', '.enable_latest()').replace('180','300').replace('9763','9982').replace('Source blob','Source deep ore')
s+='\n#[test]\n'+new
write(f,s)
f="src/world.rs";s=read(f)
rep('pub const MAX_STATE: u8 = 146;','''pub const GOLD_ORE:u8=147;
pub const DEEPSLATE_GOLD_ORE:u8=148;
pub const REDSTONE_ORE:u8=149;
pub const DEEPSLATE_REDSTONE_ORE:u8=150;
pub const DIAMOND_ORE:u8=151;
pub const DEEPSLATE_DIAMOND_ORE:u8=152;
pub const LAPIS_ORE:u8=153;
pub const DEEPSLATE_LAPIS_ORE:u8=154;
pub const MAX_STATE:u8=154;
pub fn deep_ore_name(b:u8)->Option<&'static str>{
    (GOLD_ORE..=DEEPSLATE_LAPIS_ORE).contains(&b).then(||["gold_ore","deepslate_gold_ore","redstone_ore","deepslate_redstone_ore","diamond_ore","deepslate_diamond_ore","lapis_ore","deepslate_lapis_ore"][(b-GOLD_ORE) as usize])
}''')
rep('''        POWDER_SNOW => Some("cube/powder_snow".into()),''','''        POWDER_SNOW => Some("cube/powder_snow".into()),
        b if deep_ore_name(b).is_some()=>Some(format!("cube/{}",deep_ore_name(b).unwrap())),''')
rep('self.edits.values().any(|&id| id == POWDER_SNOW)','self.edits.values().any(|&id| id == POWDER_SNOW || deep_ore_name(id).is_some())')
s=s.replace('| "overworld_source_blobs_ore_post_v10"','| "overworld_source_blobs_ore_post_v10"\n                                | "overworld_source_deep_ores_post_v11"')
# previous chained explicit enable_blobs string
s=s.replace('t.enable_blobs(g == "overworld_source_blobs_ore_post_v10")','t.enable_blobs(matches!(g,"overworld_source_blobs_ore_post_v10"|"overworld_source_deep_ores_post_v11"))')
needle='t.enable_blobs(matches!(g,"overworld_source_blobs_ore_post_v10"|"overworld_source_deep_ores_post_v11"))'
# formatter may put simple expression in single line. inspect actual and handle if needed.
assert needle in s
idx=s.index(needle)
stop=s.index('.map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;',idx)
s=s[:stop]+'.and_then(|t|t.enable_deep_ores(g=="overworld_source_deep_ores_post_v11"))\n                    '+s[stop:]
write(f,s)
f="src/palette.rs";s=read(f)
rep('                    POWDER_SNOW => ("powder_snow", props(&[])),','''                    POWDER_SNOW => ("powder_snow", props(&[])),
                    b if deep_ore_name(b).is_some()=>(deep_ore_name(b).unwrap(),if matches!(b,REDSTONE_ORE|DEEPSLATE_REDSTONE_ORE){props(&[("lit","false")])}else{props(&[])}),''')
write(f,s)
f="src/assets.rs";s=read(f)
rep('''            crate::world::POWDER_SNOW,
        ])
    {''','''            crate::world::POWDER_SNOW,
        ]).chain(crate::world::GOLD_ORE..=crate::world::DEEPSLATE_LAPIS_ORE)
    {''')
write(f,s)
f="src/main.rs";s=read(f)
rep('text.contains("generator overworld_source_blobs_ore_post_v10")','text.contains("generator overworld_source_deep_ores_post_v11")')
rep('let mut blob_after = new_normal_world(&cfg, 2641)?;','let mut blob_after = World::new_source(open_source_terrain(&cfg,2641)?.enable_v10()?);')
write(f,s)
