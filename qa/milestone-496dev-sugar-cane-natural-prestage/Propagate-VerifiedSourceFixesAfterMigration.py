import pathlib,hashlib,json,shutil
r=pathlib.Path(r'D:\dev\26.4.1 Rust\qa')
base=r/'milestone-493dev-dripleaf-runtime-prestage/native-run/src'
prior_cane=r/'milestone-495dev-sugar-cane-runtime-prestage/native-run/src'
cane=r/'milestone-496dev-sugar-cane-natural-prestage'
cactus=r/'milestone-497dev-cactus-runtime-prestage'
proof=(cane/'private-source-worldgen-wrapper.stdout.log').read_text(encoding='utf8-sig')
assert 'PRIVATE_SUGAR_CANE_V38_Worldgen_PASS test=224A6F0DEDB54196218AA635BA73417655EA5C47CA527627FABCD0D11366CFEE tests=2' in proof
for n in ('combined','migration'): assert (cane/f'private-source-{n}-exit.txt').read_text().strip()=='0'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
norm=lambda p:p.read_bytes().decode('utf-8-sig').replace('\r\n','\n')
def dump(m):return (json.dumps(m,indent=2,ensure_ascii=False)+'\n').encode('utf8')
def replace_once(s,old,new):
    assert s.count(old)==1,(old[:100],s.count(old));return s.replace(old,new)
main=norm(base/'main.rs');new_main=next(l.strip() for l in main.splitlines() if 'Original full block placement obstructed by actor must reject' in l).encode()
old_main=b'w.set((powers[0].0,111,z),STONE);for q in powers{actor.selected=2;aim_down(&mut actor,(q.0,q.1-1,q.2));assert_eq!(w.hit(actor.eye(),actor.direction(),4.5).unwrap().block,(q.0,q.1-1,q.2));assert!(w.interact_item(&mut actor,true));assert_eq!(w.get(q.0,q.1,q.2),red::BLOCK);}assert_eq!(actor.inventory_stack(29).count,1);'
world=norm(base/'world.rs');ws=world.index('        // Original BlockItem.canPlace rejects an obstructed placement before');we=world.index('        if !self.set(',ws);world_patch=world[ws:we].encode()
col=norm(base/'collision.rs');cs=col.index('/// Source BlockItem.canPlace uses placement-entity obstruction BEFORE block');ce=col.index('pub fn sweep(',cs);collision_patch=col[cs:ce].encode()
assets=norm(prior_cane/'assets.rs');hs=assets.index('/// Original authored variants used by the actual world atlas loader.');he=assets.index('fn source_cube(',hs);helper=assets[hs:he].encode()
vs=assets.index('if let Some((model,angle,faces,culls))=dripleaf_source_variant(b){');ve=assets.index('else if name == "powder_snow" {',vs);validator=(assets[vs:ve]+'else if name == "powder_snow" {').encode()
ds=assets.index('  // Bind all 56 actual raw state routes');de=assets.index('assert_eq!((groups.len(),count,total),(24,264,1056));',ds);driptest=assets[ds:de].encode()
ss=assets.index('  let expected=&groups[&("sugar_cane".to_owned(),0)]');se=assets.index('assert_eq!((groups.len(),count,total),(1,4,16));',ss);canetest=assets[ss:se].encode()
changed=['src\\assets.rs','src\\main.rs','src\\redstone_power.rs','src\\collision.rs','src\\world.rs']
def pathfor(root,k):return root/pathlib.PureWindowsPath(k).as_posix()
for q,is_cane in [(cane,True),(cactus,False)]:
    src=q/'native-run/src';archive=q/'historical-before-verified-dripleaf-fixes';archive.mkdir(exist_ok=True)
    mapfile=q/('staged-sugar-natural-v38-source-lineage.json' if is_cane else 'staged-cactus-runtime-source-lineage.json')
    mapping=json.loads(mapfile.read_text(encoding='utf8-sig'));files=list((q/'native-run').rglob('*'));actual=[p for p in files if p.is_file()]
    assert len(actual)==len(mapping)
    for p in actual:assert sha(p)==mapping[str(pathlib.PureWindowsPath(p.relative_to(q/'native-run')))],p
    proposed={}
    for n in ['assets.rs','main.rs','redstone_power.rs','collision.rs','world.rs']:
        if (archive/n).exists():assert sha(archive/n)==sha(src/n)
        else:shutil.copy2(src/n,archive/n)
    shutil.copy2(mapfile,archive/'source-lineage.json')
    p=src/'assets.rs'
    if is_cane:
        assert sha(p)=='72FBB21F6F7987B9E7AB39E3CE987D3FB43452BFA30F0CA71A4583277D4059DF'
        proposed[p]=(prior_cane/'assets.rs').read_bytes()
    else:
        b=p.read_bytes();b=replace_once(b,b'fn source_cube(',helper+b'fn source_cube(');b=replace_once(b,b'if name == "powder_snow" {',validator)
        # Insert after the original leading indent, preserving all other bytes.
        b=replace_once(b,b'assert_eq!((groups.len(),count,total),(24,264,1056));',driptest.strip(b' ')+b'assert_eq!((groups.len(),count,total),(24,264,1056));')
        b=replace_once(b,b'assert_eq!((groups.len(),count,total),(1,4,16));',canetest.strip(b' ')+b'assert_eq!((groups.len(),count,total),(1,4,16));')
        proposed[p]=b
    p=src/'main.rs';b=replace_once(p.read_bytes(),old_main,new_main);b=replace_once(b,b'actual_head_and_stem_side_redstone_placement=true',b'actual_head_and_stem_side_redstone_placement=true obstructed_full_cube_no_consume_then_clear_actual_click2=true');proposed[p]=b
    p=src/'redstone_power.rs';proposed[p]=(base/p.name).read_bytes()
    p=src/'collision.rs';needle=b'pub fn sweep(b: Bounds, d: [f64; 3], boxes: &[Bounds]) -> [f64; 3] {';proposed[p]=replace_once(p.read_bytes(),needle,collision_patch+needle)
    p=src/'world.rs';b=p.read_bytes();needle=b'        if !self.set(\n            neighbor,' if b.count(b'        if !self.set(\n            neighbor,')==1 else b'        if !self.set(\r\n            neighbor,';proposed[p]=replace_once(b,needle,world_patch+needle)
    oldmapsha=sha(archive/'source-lineage.json')
    for p,b in proposed.items():mapping['src\\'+p.name]=hashlib.sha256(b).hexdigest().upper()
    newmap=q/('staged-after-dripleaf-atlas-fix-lineage.json' if is_cane else 'staged-cactus-runtime-source-lineage.json');proposed[newmap]=dump(mapping)
    prior=(r/'milestone-495dev-sugar-cane-runtime-prestage') if is_cane else cane
    pmfile=q/('prior-sugar-runtime-lineage.json' if is_cane else 'prior-sugar-natural-lineage.json');pm=json.loads(pmfile.read_text(encoding='utf8-sig'))
    for k in changed:pm[k]=sha(pathfor(prior/'native-run',k))
    proposed[pmfile]=dump(pm)
    if is_cane:
        rc=q/'historical-private-proof-atlas-delta.json';m=dict(stage=q.name,historicalPrivateTestSha256='224A6F0DEDB54196218AA635BA73417655EA5C47CA527627FABCD0D11366CFEE',historicalSourceMapSha256=oldmapsha,correctedSourceProofSha256='5C91B7F8B896B67C83CDBB2F5E987DA8976F9295A476E062DEAC32F3958F340C',correctedSourcePrecheckProofSha256='68000AB86F0549136D3D1B9C42C0E744CBC86EDB69A0475E2D9744E40C11276F',oldAssetsSha256=sha(archive/'assets.rs'),newAssetsSha256=mapping['src\\assets.rs'],onlyChangedSource=changed,actualSourceObstructionOracleSha256='30E399CED60F378720609B4CF35E25ABB4D2BA28AC4865A24E4E5E0301E3BC40',sourceDeltaScope='Original partial world atlas routes; narrow redstone pre-mutation player obstruction guard/fixture. No generator or save algorithm changes. Historical private v38 proof not new exact artifact; all new official exact source/full/GPU gates mandatory.');proposed[rc]=dump(m)
        w=q/'Run-AfterVerifiedSugarCaneCanonical-Preview.draft.ps1';a=norm(w);a=replace_once(a,'$q\\staged-sugar-natural-v38-source-lineage.json','$q\\staged-after-dripleaf-atlas-fix-lineage.json')
        guard='$historical=gc "$q\\historical-private-proof-atlas-delta.json" -Raw|ConvertFrom-Json;$historicalMap="$q\\historical-before-verified-dripleaf-fixes\\source-lineage.json";if($historical.historicalPrivateTestSha256-ne$privateHash-or(Get-FileHash $historicalMap).Hash-ne$historical.historicalSourceMapSha256-or(Get-FileHash "$candidateSource\\src\\assets.rs").Hash-ne$historical.newAssetsSha256){throw "Historical private proof scope mismatch"};$oldMap=gc $historicalMap -Raw|ConvertFrom-Json -AsHashtable;$diff=@($checked.Keys|Where-Object {$checked[$_]-ne$oldMap[$_]});if($diff.Count-ne5-or@($diff|Where-Object {$_-notin$historical.onlyChangedSource}).Count-or$oldMap.Count-ne$checked.Count){throw "Historical source delta exceeds scope"}\n'
        a=replace_once(a,'$m=gc "$q\\source-fixture-',guard+'$m=gc "$q\\source-fixture-');a=replace_once(a,"foreach($marker in '","foreach($marker in 'source_dripleaf_production_atlas56_states624_quads_actual_route_exact=true','source_sugar_cane_production_atlas16_states64_quads_actual_route_exact=true','source_redstone_actual_obstructed_vs_clear_rightclick2_each_no_consume_then_exact_placement=true','source_redstone_obstructed_tilt_pending_rng_no_transient_mutation_and_clear_positive_exact=true',");proposed[w]=a.encode()
        ff=q/'Run-PreviewFull.draft.ps1';a=norm(ff);line='$env:XYO_DRIPLEAF_OBSTRUCTED_PLACEMENT_DIR="D:\\dev\\26.4.1 Rust\\qa\\visual-source-leaf-audit";$env:XYO_DRIPLEAF_OBSTRUCTED_PLACEMENT_REFERENCE="$env:XYO_DRIPLEAF_OBSTRUCTED_PLACEMENT_DIR\\source-dripleaf-obstructed-placement-v2.tsv";if((Get-FileHash $env:XYO_DRIPLEAF_OBSTRUCTED_PLACEMENT_REFERENCE).Hash-ne\'30E399CED60F378720609B4CF35E25ABB4D2BA28AC4865A24E4E5E0301E3BC40\'){throw \'Original actual obstruction oracle changed\'};\n';proposed[ff]=replace_once(a,'$env:XYO_DRIPLEAF_STEM_POWER_REFERENCE=',line+'$env:XYO_DRIPLEAF_STEM_POWER_REFERENCE=').encode()
    mf=q/('source-fixture-sugar-cane-natural.preview.json' if is_cane else 'source-fixture-cactus-runtime.preview.json');m=json.loads(mf.read_text(encoding='utf8-sig'));assert not any(e['env']=='XYO_DRIPLEAF_OBSTRUCTED_PLACEMENT_DIR' for e in m['envs']);m['envs'].append(dict(env='XYO_DRIPLEAF_OBSTRUCTED_PLACEMENT_DIR',relative=r'qa\visual-source-leaf-audit',files=[dict(file='source-dripleaf-obstructed-placement-v2.tsv',sha256='30E399CED60F378720609B4CF35E25ABB4D2BA28AC4865A24E4E5E0301E3BC40')]));proposed[mf]=dump(m)
    for p,b in proposed.items():
        backup=archive/('before-'+p.name)
        if p.exists() and not backup.exists():shutil.copy2(p,backup)
    for p,b in proposed.items():p.write_bytes(b)
    print(q.name,'source-scoped verified inheritance only, prior worldgen historical')