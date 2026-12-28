from pathlib import Path
p=Path("src/world.rs");s=p.read_text()
a=s.index("        for (kind, events) in [(FluidKind::Water, water), (FluidKind::Lava, lava)] {")
b=s.index("        due\n    }",a)
t=s[a:b];start=t.index("                if !contained_fluid");end=t.rindex("            }\n        }")
body=t[start:end]
# Replace top-level loop continuations only; the write loop's internal match retains continue.
body=body.replace("                    continue;", "                    return;",3)
# The top-level no longer drains or advances a scheduler clock itself.
func='''    pub(crate) fn process_fluid_event(&mut self,kind:crate::fluid::FluidKind,(x,y,z):Pos){
        use crate::fluid::{Cell,FluidKind};
        let (_,drop)=crate::fluid::delay_and_drop(kind,self.fast_lava);
        let slope=if kind==FluidKind::Lava&&!self.fast_lava{2}else{4};
'''+body+'''    }
'''
s=s[:a]+'''        for (kind,events) in [(FluidKind::Water,water),(FluidKind::Lava,lava)]{
            for p in events{due.push(p);self.process_fluid_event(kind,p);}
        }
'''+s[b:]
a=s.index("        due\n    }",a)+len("        due\n    }")
s=s[:a]+"\n"+func+s[a:]
s=s.replace("use crate::fluid::{Cell, FluidKind};\n        if !self.water_running","use crate::fluid::FluidKind;\n        if !self.water_running",1)
# Actual source-derived positive event verification, using the identical live helper.
s+='''\n#[cfg(test)]
#[test]
fn source_generated_event_if_supplied(){
    let Ok(p)=std::env::var("XYO_SOURCE_GENERATION_POST") else{return};
    println!("{}",verify_generated_events(Path::new(&p).parent().unwrap()).unwrap());
}
pub fn verify_generated_events(dir:&std::path::Path)->Result<String,String>{
    use crate::fluid::FluidKind;
    let name=|b:u8|->String{
        let s=crate::palette::game_state(b);
        let key=s.name.strip_prefix("minecraft:").unwrap_or(&s.name);
        if let Some((_,l))=fluid_state(b){format!("{key}:{l}")}else{key.into()}
    };
    let mut cases=0;let mut cells=0;let mut queue_count=0;let mut actual_writes=0;
    for f in ["source-generation-event.tsv","source-generation-event-controlled.tsv"]{
        let text=std::fs::read_to_string(dir.join(f)).map_err(|e|e.to_string())?;
        let rows=text.lines().collect::<Vec<_>>();
        for batch in rows.chunks_exact(3){
            let c=batch[0].split_whitespace().collect::<Vec<_>>();let a=batch[1].split_whitespace().collect::<Vec<_>>();let q=batch[2].split_whitespace().collect::<Vec<_>>();
            if c.len()!=680||a.len()!=677||c[0]!="C"||a[0]!="A"||q[0]!="Q"{return Err("Generated event fixture columns".into())}
            let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![AIR]});
            let mut idx=4;
            // Native coordinates map source-centered fixture to the same cross-chunk seam as Java.
            for y in -2..=1{for z in -6..=6{for x in -6..=6{
                let key=c[idx];let b=if key=="water"{WATER_START}else if key=="lava"{LAVA_START}else{crate::craft::item_id(&format!("minecraft:{key}")).ok_or_else(||format!("Source event unsupported {key}"))?};
                w.edits.insert((15+x,100+y,8+z),b);idx+=1;
            }}}
            w.water_running=true;
            let kind=fluid_state(w.get(15,100,8)).ok_or("Source event center is not fluid")?.0;
            w.process_fluid_event(kind,(15,100,8));
            idx=1;
            for y in -2..=1{for z in -6..=6{for x in -6..=6{
                let got=name(w.get(15+x,100+y,8+z));
                if got!=a[idx]{return Err(format!("Source generated event {f} case {cases} {x}/{y}/{z}: {got}/{}",a[idx]))}
                let old=c[idx+3];let old=if old=="water"{"water:0"}else if old=="lava"{"lava:0"}else{old};
                actual_writes+=usize::from(old!=got);
                cells+=1;idx+=1;
            }}}
            let got=w.water_queue.pending.iter().map(|(&(due,_),&(x,y,z))|format!("{},{},{},water,{due}",x-15,y-100,z-8)).chain(w.lava_queue.pending.iter().map(|(&(due,_),&(x,y,z))|format!("{},{},{},lava,{due}",x-15,y-100,z-8))).collect::<Vec<_>>();
            if got.iter().map(String::as_str).collect::<Vec<_>>()!=q[1..]{return Err(format!("Generated fluid queue {f} case {cases}: {got:?}/{:?}",&q[1..]))}
            queue_count+=got.len();cases+=1;
        }
    }
    Ok(format!("source_generation_immediate_events={cases}\\nsource_generation_immediate_cells={cells}\\nsource_generation_immediate_writes={actual_writes}\\nsource_generation_immediate_queue={queue_count}\\nsource_generation_immediate_mismatches=0\\n"))
}
'''
p.write_text(s)
