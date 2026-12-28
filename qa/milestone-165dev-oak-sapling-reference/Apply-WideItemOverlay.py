from pathlib import Path
import sys,re,shutil,difflib
root=Path(r'D:\dev\26.4.1 Rust\qa')
a=root/'milestone-165dev-oak-sapling-reference'
base=a/'visual-mean-padded-camera-run/src'
fix=a/'visual-wide-item-final-run/src'
stage=Path(sys.argv[1]);out=Path(sys.argv[2]);assert stage.is_dir() and not out.exists()
assert stage.resolve().is_relative_to(root.resolve()) and out.resolve().is_relative_to(root.resolve())
out.mkdir();shutil.copytree(stage/'src',out/'src')
for n in ['Cargo.toml','Cargo.lock']:shutil.copyfile(stage/n,out/n)
p=out/'src'
def one(s,a,b):
 n=s.count(a);assert n==1,(n,a[:180]);return s.replace(a,b)
# Shared source font is unchanged by content milestones.
if (p/'startup.rs').read_bytes()==(base/'startup.rs').read_bytes():shutil.copyfile(fix/'startup.rs',p/'startup.rs')
else:
 f=p/'startup.rs';s=f.read_text();s=one(s,'struct Font {','pub(crate) struct Font {');s=one(s,'    unsafe fn load(r: &mut Reference) -> Result<Self> {\n        let spec: Value =','    pub(crate) unsafe fn load(r: &mut Reference) -> Result<Self> {\n        let spec: Value =');s=one(s,'    fn width(&self, text: &str) -> i32 {','    pub(crate) fn width(&self, text: &str) -> i32 {');s=one(s,'    unsafe fn draw(&self, text: &str, x: f32, y: f32, color: [f32; 4], shadow: bool) {','    pub(crate) unsafe fn draw(&self, text: &str, x: f32, y: f32, color: [f32; 4], shadow: bool) {');f.write_text(s,encoding='utf-8')
f=p/'render.rs';s=f.read_text();fixed=(fix/'render.rs').read_text()
s=one(s,'    hud: Option<HudTextures>,','    hud: Option<HudTextures>,\n    stack_font: Option<crate::startup::Font>,')
s=one(s,'                flat_models: BTreeMap::new(),','                stack_font: None,\n                flat_models: BTreeMap::new(),')
a0=fixed.index('    pub fn set_stack_font');b0=fixed.index('    pub unsafe fn load_flat',a0);methods=fixed[a0:b0]
s=one(s,'    pub unsafe fn load_flat(&mut self, assets: &[crate::flat::FlatAsset]) {',methods+'    pub unsafe fn load_flat(&mut self, assets: &[crate::flat::FlatAsset]) {')
a0=s.index('    unsafe fn stack_icon(');b0=s.index('    unsafe fn icon(',a0);a1=fixed.index('    unsafe fn stack_icon(');b1=fixed.index('    unsafe fn icon(',a1)
s=s[:a0]+fixed[a1:b1]+s[b0:]
a0=s.index('            if (RAW_COPPER..=NETHERITE_SHOVEL)',s.index('    unsafe fn icon('));b0=s.index('            if tool_item(b)',a0)
a1=fixed.index('            // All resolved generated items');b1=fixed.index('            if tool_item(b)',a1)
s=s[:a0]+fixed[a1:b1]+s[b0:]
a0=s.index('            if b == STAIR_START',s.index('    unsafe fn icon('));b0=s.index('                if let Some(model)',a0)
s=s[:a0]+'            if let Some(model_key) = Self::catalog_model_key(b) {\n'+s[b0:]
s=one(s,'            for (f, shade) in [(4, 0.82), (0, 0.65), (2, 1.0)] {','            if b > BEDROCK && b != SLAB_BOTTOM { eprintln!("unresolved source item icon: {b}"); return; }\n            for (f, shade) in [(4, 0.82), (0, 0.65), (2, 1.0)] {')
s=one(s,'                self.icon(\n                    p.crafting[i].id,','                self.stack_icon(\n                    p.crafting[i],')
s=one(s,'self.icon(result.id, [(left + 154 + 8) as f32, (top + 28 + 8) as f32]);','self.stack_icon(result, [(left + 154 + 8) as f32, (top + 28 + 8) as f32]);')
f.write_text(s,encoding='utf-8')
f=p/'main.rs';s=f.read_text();s=one(s,'        let mut flat_items = None;','        let mut flat_items = None;\n        let mut stack_font = None;')
s=one(s,'            flat_items = Some(flat::load(&mut reference)?);','            flat_items = Some(flat::load(&mut reference)?);\n            stack_font = Some(startup::Font::load(&mut reference)?);')
s=one(s,'        renderer.set_fluid_visuals(fluid_visuals);','        renderer.set_fluid_visuals(fluid_visuals);\n        renderer.set_stack_font(stack_font);')
s=one(s,'        if let Some(items) = flat_items.as_ref() {\n            renderer.load_flat(items);\n        }','''        if let Some(items) = flat_items.as_ref() {
            renderer.load_flat(items);
            let catalog=renderer.verify_catalog_icons()?;
            if let Some(dir)=cfg.proof.as_ref() {
                fs::write(dir.join("source-catalog-icon-routes.tsv"), catalog).map_err(|e|e.to_string())?;
            }
        }''')
# Preserve old targeted source HUD proof in every later checkpoint.
a0=(base/'main.rs').read_text();a1=(fix/'main.rs').read_text()
for image in ['native-sapling-before-bonemeal.bmp','native-sapling-after-bonemeal.bmp']:
 x='        Renderer::capture(&dir.join("'+image+'"), 1280, 720)\n            .map_err(|e| e.to_string())?;'
 i=a1.index(x)+len(x)
 if 'before' in image:
  j=a1.index('        p.x =',i)
 else:
  j=a1.index('        w.flush_source_tree_runtime();',i)
 s=one(s,x,x+a1[i:j])
f.write_text(s,encoding='utf-8')
print('WIDE_ITEM_OVERLAY_READY',out)
