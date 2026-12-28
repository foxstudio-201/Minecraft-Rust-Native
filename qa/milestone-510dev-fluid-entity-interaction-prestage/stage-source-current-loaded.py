from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-510dev-fluid-entity-interaction-prestage\native-run\src');p=q/'travel.rs';s=p.read_text(encoding='utf8');needle='    let mut h = [0f64; 2];';i=s.index(needle,s.index('pub fn immersion_bounds'));s=s[:i]+'''    // Original hasFluidAndLoaded checks all horizontal expanded section bounds
    // before reading any cell. Normal must never generate a missing neighbor.
    if w.has_source_terrain(){for cz in (min[2]-1).div_euclid(16)..=(max[2]+1).div_euclid(16){for cx in (min[0]-1).div_euclid(16)..=(max[0]+1).div_euclid(16){if !w.chunks.contains_key(&(cx,cz)){return Immersion::default()}}}}
'''+s[i:];s+='''
#[cfg(test)]
mod source_hosted_fluid_interaction_tests;
''';p.write_text(s,encoding='utf8')
