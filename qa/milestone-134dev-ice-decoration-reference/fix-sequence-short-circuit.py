from pathlib import Path
p=Path('src/worldgen.rs');s=p.read_text()
a='''                            for (pos, name) in ore_spans(
                                kind,'''
b='''                            let result = ore_spans(
                                kind,'''
assert s.count(a)==1
s=s.replace(a,b)
a='''                            ) {
                                let id = blob_output(name).expect("Validated source ore output");'''
b='''                            );
                            // Source SequenceFeature short-circuits if its first PlacedFeature failed.
                            // Preserve v12-v14 saves; correct this behavior for generator v15.
                            if normalize&&result.is_empty()&&ice_decor.is_some(){break;}
                            for (pos,name) in result {
                                let id = blob_output(name).expect("Validated source ore output");'''
assert s.count(a)==1
s=s.replace(a,b)
p.write_text(s)

