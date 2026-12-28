from pathlib import Path
import hashlib,json
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-520dev-grouped-acacia-rebase-prestage');p=q/'native-run'/'src'/'world.rs';b=p.read_bytes();a=b
start=a.index(b'#[test]\nfn source_birch_native_lifecycle_when_supplied()') if b'#[test]\nfn source_birch_native_lifecycle_when_supplied()' in a else a.index(b'#[test]\r\nfn source_birch_native_lifecycle_when_supplied()')
end=a.index(b'\n}',start)+2 if b'\n}' in a[start:] else 0
# End is the top-level terminator (inner braces indented).
orig=a[start:end]
assert b'birch_native_cross_chunk_leaf_queue=true' in orig
copy=orig.replace(b'source_birch_native_lifecycle_when_supplied',b'source_acacia_native_leaf_lifecycle_when_supplied').replace(b'XYO_BIRCH_REFERENCE',b'XYO_ACACIA_LEAF_REFERENCE').replace(b'birch_tree as birch',b'acacia_tree as acacia').replace(b'birch::',b'acacia::').replace(b'acacia::leaf_profile',b'acacia::profile').replace(b'birch-leaf',b'acacia-leaf').replace(b'Actual birch leaf',b'Actual acacia leaf').replace(b'birch_native_cross_chunk_leaf_queue',b'acacia_native_cross_chunk_leaf_queue').replace(b'shears_yield_birch',b'shears_yield_acacia')
anchor=b'    assert!(w.decay_leaf_at(dry));'
assert copy.count(anchor)==1
copy=copy.replace(anchor,b'''    // Original Acacia's source D/R table preserves the wet bit when distance
    // rises after support removal, and only random decay restores source water.
    assert_eq!(acacia::profile(w.get(wet.0,wet.1,wet.2)),Some(leaf::Leaf{distance:7,persistent:false,wet:true}));
    assert_eq!(contained_fluid(w.get(wet.0,wet.1,wet.2)),Some((crate::fluid::FluidKind::Water,0)));
'''+anchor)
a=a[:end]+b'\n\n'+copy+a[end:]
p.write_bytes(a)
(q/'acacia-wet-leaf-lifecycle-native-control.json').write_text(json.dumps(dict(before=hashlib.sha256(b).hexdigest().upper(),after=hashlib.sha256(a).hexdigest().upper(),scope='source-confirmed 28-state Acacia D/R lifecycle, same prior tested World source queue across seam, retains wet bit at distance7 until decay, shears/RNG/save',newTest='world::source_acacia_native_leaf_lifecycle_when_supplied'),indent=2)+'\n')
print(hashlib.sha256(a).hexdigest().upper())