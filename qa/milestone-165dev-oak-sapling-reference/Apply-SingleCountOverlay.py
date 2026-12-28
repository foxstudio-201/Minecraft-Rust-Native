from pathlib import Path
import sys,re,shutil
r=Path(r'D:\dev\26.4.1 Rust\qa');q=r/'milestone-165dev-oak-sapling-reference'
stage=Path(sys.argv[1]);out=Path(sys.argv[2]);assert stage.is_dir() and not out.exists();assert stage.resolve().is_relative_to(r.resolve()) and out.resolve().is_relative_to(r.resolve())
out.mkdir();shutil.copytree(stage/'src',out/'src')
for n in ['Cargo.toml','Cargo.lock']:shutil.copyfile(stage/n,out/n)
p=out/'src'
f=p/'startup.rs';s=f.read_text()
a=s.index('    pub unsafe fn draw_food_counts(');b=s.index('    pub unsafe fn draw_table_text(',a);s=s[:a]+s[b:]
for method,loop,nextmethod in [('draw_table_text','            for slot in 0..46 {','draw_furnace_text'),('draw_furnace_text','            for slot in 0..39 {','draw_survival_text'),('draw_survival_text','            for i in 0..37 {','draw_death')]:
 a=s.index('    pub unsafe fn '+method+'(');b=s.index('    pub unsafe fn '+nextmethod+'(',a);part=s[a:b];c=part.index(loop);part=part[:c]+'        }\n    }\n';part=part.replace('        p: &crate::world::Player,','        _p: &crate::world::Player,').replace('        mouse: (i32, i32),','        _mouse: (i32, i32),').replace('        result: crate::world::ItemStack,','        _result: crate::world::ItemStack,').replace('        f: &crate::furnace::Furnace,','        _f: &crate::furnace::Furnace,');s=s[:a]+part+s[b:]
assert 'draw_food_counts' not in s and '.count.to_string()' not in s;f.write_text(s,encoding='utf-8')
f=p/'main.rs';s=f.read_text()
s=re.sub(r'^([ \t]*)if let Some\(ui\) = startup_ui\.as_ref\(\) \{\n\s*ui\.draw_food_counts\([^\n]+\);\n\1\}\n','',s,flags=re.M)
s=re.sub(r'^\s*ui\.draw_food_counts\([^\n]+\);\n','\n',s,flags=re.M)
assert 'draw_food_counts' not in s
old='sapling_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;'
pat=r'(?<![A-Za-z_])'+re.escape(old);assert len(re.findall(pat,s))==1;s=re.sub(pat,'sapling_world_proof(&cfg, &mut renderer, startup_ui.as_ref().ok_or("Missing source UI")?, dir, env, sky, moon)?;',s)
a=s.index('unsafe fn sapling_world_proof(');b=s.index('    dir: &std::path::Path,',a);s=s[:b]+'    ui: &startup::StartupUi,\n'+s[b:]
a=s.index('unsafe fn sapling_world_proof(');before=s[:a];tail=s[a:]
for label in ['before','after']:
 # rustfmt may split call or capture line differently; match the actual block through the unique filename.
 pattern=r'        renderer\.draw_survival_inventory\(&p,\s*1280,\s*720,\s*\(0,\s*0\),\s*ItemStack::EMPTY\);\s*Renderer::capture\(\s*&dir\.join\("native-sapling-inventory-'+label+r'\.bmp"\),\s*1280,\s*720,?\s*\)\s*\.map_err\(\|e\|\s*e\.to_string\(\)\)\?;'
 m=list(re.finditer(pattern,tail));assert len(m)==1,(label,len(m))
 rep=f'''        renderer.draw_survival_inventory(&p,1280,720,(0,0),ItemStack::EMPTY);
        ui.draw_survival_text(&p,1280,720,(0,0),ItemStack::EMPTY);
        Renderer::capture(&dir.join("native-sapling-inventory-{label}.bmp"),1280,720).map_err(|e|e.to_string())?;
        let mut baseline=p;
        baseline.set_inventory_stack(27,ItemStack::new(crate::lichen_interactions::BONE_MEAL,1));
        renderer.draw(&w,&baseline,1280,720);
        Renderer::capture(&dir.join("native-sapling-hud-{label}-baseline-one.bmp"),1280,720).map_err(|e|e.to_string())?;
        renderer.draw_survival_inventory(&baseline,1280,720,(0,0),ItemStack::EMPTY);
        ui.draw_survival_text(&baseline,1280,720,(0,0),ItemStack::EMPTY);
        Renderer::capture(&dir.join("native-sapling-inventory-{label}-baseline-one.bmp"),1280,720).map_err(|e|e.to_string())?;'''
 tail=tail[:m[0].start()]+rep+tail[m[0].end():]
s=before+tail;f.write_text(s,encoding='utf-8')
print('SINGLE_COUNT_OVERLAY_READY',out)
