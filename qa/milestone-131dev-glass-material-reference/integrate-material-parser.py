from pathlib import Path
p=Path('src/assets.rs');s=p.read_text()
a='''#[derive(Clone, Default)]
struct Definition {
    textures: BTreeMap<String, String>,'''
b='''#[derive(Clone,Debug,PartialEq,Eq)]
struct MaterialRef {
    sprite:String,
    force_translucent:bool,
}
impl MaterialRef {
    fn parse(value:&Value)->Result<Self,String>{
      if let Some(sprite)=value.as_str(){return Ok(Self{sprite:sprite.into(),force_translucent:false})}
      let sprite=value["sprite"].as_str().ok_or("Invalid source material sprite")?;
      let force_translucent=value["force_translucent"].as_bool().unwrap_or(false);
      Ok(Self{sprite:sprite.into(),force_translucent})
    }
}
#[derive(Clone, Default)]
struct Definition {
    textures: BTreeMap<String, MaterialRef>,'''
assert s.count(a)==1;s=s.replace(a,b)
a='v.as_str().ok_or("Invalid texture variable")?.to_owned(),';assert s.count(a)==1;s=s.replace(a,'MaterialRef::parse(v)?,')
a='''fn texture_ref(id: &str, vars: &BTreeMap<String, String>) -> Result<String> {
    let mut value = id.to_owned();
    for _ in 0..32 {
        if let Some(k) = value.strip_prefix('#') {
            value = vars
                .get(k)
                .ok_or_else(|| format!("Missing texture variable #{k}"))?
                .clone();
        } else {
            return path(&value, "textures", "png");
        }
    }
    Err("Texture variable cycle".into())
}'''
b='''fn resolve_material(id:&str,vars:&BTreeMap<String,MaterialRef>)->Result<MaterialRef,String>{
    let mut value=MaterialRef{sprite:id.into(),force_translucent:false};
    for _ in 0..32{
      if let Some(k)=value.sprite.strip_prefix('#'){
        // Source TextureSlots resolves a reference into its actual Material.
        value=vars.get(k).ok_or_else(||format!("Missing texture variable #{k}"))?.clone();
      }else{return Ok(value)}
    }
    Err("Texture variable cycle".into())
}
fn texture_ref(id:&str,vars:&BTreeMap<String,MaterialRef>)->Result<String>{
    path(&resolve_material(id,vars)?.sprite,"textures","png")
}
'''
assert s.count(a)==1;s=s.replace(a,b)
a='''let vars = BTreeMap::from(['''
# Tests use a different formatting; update only in the test below via explicit block.
start=s.index('assert!(texture_ref("#missing", &vars).is_err());')
i=s.rfind('let vars',0,start);j=s.index(';',i)+1
original=s[i:j]
print(original)
# Preserve original string/alias test but construct typed material.
if 'BTreeMap' not in original: raise Exception(original)
s=s[:i]+'''let vars=BTreeMap::from([("a".into(),MaterialRef{sprite:"#b".into(),force_translucent:false}),("b".into(),MaterialRef{sprite:"minecraft:block/stone".into(),force_translucent:true})]);'''+s[j:]
# If original test had another path, set expected result from its existing assertion.
s=s.replace('''        assert!(texture_ref("#missing", &vars).is_err());''','''        assert!(texture_ref("#missing", &vars).is_err());
        assert!(resolve_material("#a",&vars).unwrap().force_translucent);''')
p.write_text(s)
