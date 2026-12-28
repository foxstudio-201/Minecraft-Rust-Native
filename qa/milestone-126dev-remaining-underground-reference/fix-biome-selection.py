from pathlib import Path
p=Path('src/worldgen.rs');s=p.read_text()
def once(a,b):
 global s
 assert s.count(a)==1,(a[:60],s.count(a))
 s=s.replace(a,b)
once('    source_biome_masks: std::collections::HashMap<(i32, i32), u16>,','    source_biome_masks: std::collections::HashMap<(i32, i32), u16>,\n    source_full_feature_masks:std::collections::HashMap<(i32,i32),u64>,')
once('            source_biome_masks: Default::default(),','            source_biome_masks: Default::default(),\n            source_full_feature_masks:Default::default(),')
once('        let mut source_mask = 0u16;','        let mut source_mask = 0u16;\n        let mut full_feature_mask=0u64;let mut full_feature_biomes=std::collections::HashSet::<String>::new();')
once('                    let biome = self.biomes.get(p);','''                    let biome = self.biomes.get(p);
                    if let(Some(r),Some(i))=(&self.remaining,&self.ice_ores){
                      if !full_feature_biomes.contains(biome){
                       full_feature_mask|=r.mask(biome).ok_or("Source full-block remaining biome")?|i.mask(biome).ok_or("Source full-block ice biome")?;
                       full_feature_biomes.insert(biome.to_owned());
                      }
                    }''')
once('            self.source_biome_masks.insert((cx, cz), source_mask);','            self.source_biome_masks.insert((cx, cz), source_mask);\n            if self.remaining.is_some(){self.source_full_feature_masks.insert((cx,cz),full_feature_mask);}')
once('                self.source_biome_masks.remove(&c);','                self.source_biome_masks.remove(&c);\n                self.source_full_feature_masks.remove(&c);')
once('                if let Some(b) = &blobs {\n                    // Original FeatureSorter collects all biome IDs stored in nearby chunk sections.','''                if remaining.is_some(){
                    // In 26.4.1, CachedChunkBiomeResolver upscales to actual block
                    // biome palettes; raw quart-only selection misses border biomes.
                    mask|=*self.source_full_feature_masks.get(&(cx,cz)).ok_or("Missing source full-block feature mask")?;
                } else if let Some(b) = &blobs {
                    // Older native generator versions keep their established raw quart selection.''')
p.write_text(s)
