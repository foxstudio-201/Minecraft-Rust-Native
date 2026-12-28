from pathlib import Path
import re
r=Path('qa/milestone-492dev-rooted-azalea-natural-prestage/native-run/src')
old=Path('qa/milestone-218dev-rooted-azalea-worldgen-reference/natural-run/src')
def one(s,a,b):
 assert s.count(a)==1,(a[:100],s.count(a))
 return s.replace(a,b)
def read(n):return (r/n).read_text(encoding='utf-8-sig')
def write(n,s):(r/n).write_text(s,encoding='utf8')
write('rooted_azalea.rs',(old/'rooted_azalea.rs').read_text(encoding='utf-8-sig'))
s=read('main.rs');write('main.rs',one(s,'mod azalea_tree;','mod azalea_tree;\nmod rooted_azalea;'))
s=read('moss_feature.rs');s=one(s,'    classic: bool,\n}', '    classic: bool,\n    rooted: Option<crate::rooted_azalea::RootSpec>,\n}');s=one(s,'            classic: false,','            classic: false,\n            rooted: None,');o=(old/'moss_feature.rs').read_text(); methods='\n'.join(l for l in o.splitlines() if any(k in l for k in ['pub fn enable_rooted','pub fn rooted_enabled','pub fn rooted_placed']));assert methods.count('pub fn ')==3
write('moss_feature.rs',one(s,'pub fn classic_enabled(&self)->bool{self.classic}','pub fn classic_enabled(&self)->bool{self.classic}\n'+methods))
s=read('grass_gen.rs');write('grass_gen.rs',one(s,'(29,"classic_vines_cave_feature")]','(29,"classic_vines_cave_feature"),(30,"rooted_azalea_tree")]'))
s=read('worldgen.rs');s=one(s,'assert!((9..=35).contains(&version));','assert!((9..=36).contains(&version));');s=one(s,'let stages:[fn(Self)->Result<Self>;34]=[','let stages:[fn(Self)->Result<Self>;35]=[');s=one(s,'Self::enable_standalone_vines,Self::enable_classic_vines\n','Self::enable_standalone_vines,Self::enable_classic_vines,Self::enable_rooted_azalea\n')
o=(old/'worldgen.rs').read_text();start=o.index('pub fn enable_rooted_azalea(');end=o.index(' pub fn enable_v36',start);method=o[start:end]
s=one(s,'pub fn enable_latest(self)->Result<Self>{self.enable_v35()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_classic_vines_v35";',method+' pub fn enable_v36(self)->Result<Self>{self.enable_through_version(36)} pub fn enable_latest(self)->Result<Self>{self.enable_v36()} pub const LATEST_GENERATOR: &\'static str = "overworld_source_rooted_azalea_v36";')
s=one(s,'if self.moss_gen.as_ref().is_some_and(|g|g.classic_enabled()){Self::LATEST_GENERATOR}', 'if self.moss_gen.as_ref().is_some_and(|g|g.rooted_enabled()){Self::LATEST_GENERATOR}else if self.moss_gen.as_ref().is_some_and(|g|g.classic_enabled()){"overworld_source_classic_vines_v35"}')
s=one(s,'if self.moss_gen.as_ref().is_some_and(|m|m.classic_enabled()){1073741823}','if self.moss_gen.as_ref().is_some_and(|m|m.rooted_enabled()){2147483647}else if self.moss_gen.as_ref().is_some_and(|m|m.classic_enabled()){1073741823}')
start=o.index(' if i==0&&moss.rooted_enabled()');end=o.index(' if i==0&&moss.spore_enabled()',start);s=one(s,' if i==0&&moss.spore_enabled()',o[start:end]+' if i==0&&moss.spore_enabled()')
s=one(s,'                                || crate::falling::gravity_block(*b)\n                        })', '                                || self.moss_gen.as_ref().is_some_and(|g|g.rooted_enabled())&&matches!(*b,crate::azalea_leaf::END|crate::azalea_leaf::FLOWER_END)\n                                || crate::falling::gravity_block(*b)\n                        })')
test=next(l for l in o.splitlines() if l.startswith('#[test]fn source_rooted_azalea_worldgen_combined_when_supplied'))
s+='\n'+test+'\n';write('worldgen.rs',s)
s=read('world.rs');a=s.index('fn source_classic_v35_migration_when_supplied');front=s[:a];tail=s[a:];front=front.replace('| "overworld_source_classic_vines_v35"','| "overworld_source_classic_vines_v35" | "overworld_source_rooted_azalea_v36"').replace('|"overworld_source_classic_vines_v35")','|"overworld_source_classic_vines_v35"|"overworld_source_rooted_azalea_v36")');front=one(front,'.and_then(|t|if g=="overworld_source_classic_vines_v35"{t.enable_classic_vines()}else{Ok(t)})','.and_then(|t|if matches!(g,"overworld_source_classic_vines_v35"|"overworld_source_rooted_azalea_v36"){t.enable_classic_vines()}else{Ok(t)})\n                    .and_then(|t|if g=="overworld_source_rooted_azalea_v36"{t.enable_rooted_azalea()}else{Ok(t)})')
o=(old/'world.rs').read_text();i=o.index('#[test]fn source_rooted_azalea_v36_migration_when_supplied()');test=o[i:];assert test.count('#[test]')==1
write('world.rs',front+tail+'\n'+test)
print('ROOTED_AZALEA_STAGED_V36_SOURCE')
