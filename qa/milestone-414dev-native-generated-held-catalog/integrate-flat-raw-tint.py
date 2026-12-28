from pathlib import Path
import sys
root=Path(sys.argv[1])/'native-run'/'src'
def edit(p,a,b):
 s=p.read_text(encoding='utf-8-sig');assert s.count(a)==1,(p,a[:120],s.count(a));p.write_text(s.replace(a,b),encoding='utf8')
p=root/'assets.rs'
edit(p,'fn source_held_tint(r:&mut Reference,v:&Value)','pub(crate) fn source_held_tint(r:&mut Reference,v:&Value)')
# Retain original 55 source test unchanged; add separate 98 actual loaded item proof with no arbitrary observed-count expectations.
p=root/'flat.rs'
edit(p,'    pub image: Image,','    pub image: Image,\n    pub held_image: Image,\n    pub held_tint:[u8;3],\n    pub source_texture:String,\n    pub source_name:String,')
edit(p,'        let mut image = assets::png(r.read(&asset_path("textures", &layer, "png"))?)?;','''        let mut image = assets::png(r.read(&asset_path("textures", &layer, "png"))?)?;
        let held_image=image.clone();let held_tint=assets::source_held_tint(r,&initial["model"])?.ok_or_else(||format!("Unverified held generated item tint {name}"))?;''')
edit(p,'            image,\n            edges: e,','            image,\n            held_image,held_tint,source_texture:layer.clone(),source_name:name.to_string(),\n            edges: e,')
p=root/'render.rs'
edit(p,'    held_block_models: BTreeMap<NativeId, (Vec<ModelQuad>,Vec<u32>,Vec<[u8;3]>)>,','    held_block_models: BTreeMap<NativeId, (Vec<ModelQuad>,Vec<u32>,Vec<[u8;3]>)>,\n    held_flat_textures:BTreeMap<NativeId,(u32,[u8;3])>,')
edit(p,'                held_block_models: BTreeMap::new(),','                held_block_models: BTreeMap::new(),\n                held_flat_textures:BTreeMap::new(),')
edit(p,'    pub unsafe fn load_held_blocks','    pub unsafe fn load_flat_hand_render(&mut self,assets:&[crate::flat::FlatAsset]){for a in assets{self.held_flat_textures.insert(a.id,(unsafe{upload(&a.held_image)},a.held_tint));}}\n    pub unsafe fn load_held_blocks')
edit(p,'let (tex,quads,_)=self.flat_models.get(&id).unwrap();glBindTexture(GL_TEXTURE_2D,*tex);','let (_,quads,_)=self.flat_models.get(&id).unwrap();let(tex,tint)=self.held_flat_textures.get(&id).ok_or("Original held generated texture not loaded")?;let hue=tint.map(|x|x as f32/255.);glBindTexture(GL_TEXTURE_2D,*tex);')
edit(p,'let f=diffuse(n);glColor4f(rgb[0]*f,rgb[1]*f,rgb[2]*f,1.);glBegin(GL_QUADS);for v in q.v','let f=diffuse(n);glColor4f(rgb[0]*f*hue[0],rgb[1]*f*hue[1],rgb[2]*f*hue[2],1.);glBegin(GL_QUADS);for v in q.v')
p=root/'main.rs'
edit(p,'            renderer.load_flat(items);','            renderer.load_flat(items);\n            if hand_skins.is_some(){renderer.load_flat_hand_render(items);}')
