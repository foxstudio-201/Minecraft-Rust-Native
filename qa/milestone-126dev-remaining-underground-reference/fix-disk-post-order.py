from pathlib import Path
p=Path('src/underground.rs');s=p.read_text();s=s.replace('use std::collections::{BTreeMap, BTreeSet};','use std::collections::BTreeMap;').replace('post: &mut BTreeSet<Pos>','post: &mut Vec<Pos>').replace('post.insert(m);','post.push(m);');p.write_text(s)
p=Path('src/worldgen.rs');s=p.read_text()
def once(a,b):
 global s
 assert s.count(a)==1,(a[:60],s.count(a));s=s.replace(a,b)
once('decoration_post: std::collections::BTreeSet<crate::ore_feature::Pos>,','decoration_post: Vec<crate::ore_feature::Pos>,')
once('''                if (x.div_euclid(16), z.div_euclid(16)) == k && !result.contains(&[x, y, z]) {
                    result.push([x, y, z]);
                }
            }
        }''','''                if (x.div_euclid(16),z.div_euclid(16))==k {result.push([x,y,z]);}
            }
            // Original ProtoChunk stores marks per section, including duplicates;
            // original LevelChunk processes sections in ascending Y, insertion order within section.
            result.sort_by_key(|p|p[1].div_euclid(16));
        }''')
once('''                if !self.decoration_post.insert(p) {
                    return Err("Duplicate disk post".into());
                }''','''                self.decoration_post.push(p);''')
once('''        ("ocean", 0, 0),''','''        ("ocean", 0, 0),
        ("ocean-disk", 2, -1),''')
once('''let path = dir.join(format!("source-underground-{region}-{label}.tsv"));''','''let path = dir.join(format!("source-underground-{region}-{label}-post.tsv"));''')
idx=s.index('fn source_remaining_underground_when_supplied()')
a=s[:idx];b=s[idx:]
b=b.replace('let mut expected = BTreeMap::new();','let mut expected = BTreeMap::new();\n            let mut expected_post=Vec::new();',1)
b=b.replace('''                } else {
                    panic!("Unknown source row {l}")
                }''','''                }else if p[0]=="P"{expected_post.push((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap()));}
                else {panic!("Unknown source row {l}")}''',1)
b=b.replace('''            let saved = t.encode_decoration();''','''            let mut actual_post=t.decoration_post.iter().copied().filter(|p|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).collect::<Vec<_>>();
            actual_post.sort_by_key(|p|(p.0.div_euclid(16),p.1.div_euclid(16)));
            assert_eq!(actual_post,expected_post,"Source post marks including duplicates/order {region} {label}");
            let saved = t.encode_decoration();''',1)
s=a+b;p.write_text(s)
p=Path('src/weather.rs');s=p.read_text()
s=s.replace('''&std::path::PathBuf::from(dir).join("source-weather-height-states.tsv"),''','''&std::path::PathBuf::from(std::env::var("XYO_WEATHER_HEIGHT_REFERENCE").unwrap_or(dir)).join("source-weather-height-states.tsv"),''',1).replace('297 source predicates mapped to','301 source predicates mapped to');p.write_text(s)
