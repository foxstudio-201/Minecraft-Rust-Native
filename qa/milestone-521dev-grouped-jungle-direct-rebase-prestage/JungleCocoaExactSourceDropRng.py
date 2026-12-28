from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage')/'native-run/src'
p=q/'cocoa.rs';s=p.read_text();a='w.spawn_drop(p,ItemStack::new(BEANS,s.beans()));';assert s.count(a)==1;s=s.replace(a,'w.spawn_fluid_block_drop(p,ItemStack::new(BEANS,s.beans()));');p.write_text(s)
p=q/'mining.rs';s=p.read_text();a='w.spawn_drop(pos, ItemStack::new(crate::cocoa::BEANS, s.beans()));';assert s.count(a)==1;s=s.replace(a,'w.spawn_fluid_block_drop(pos, ItemStack::new(crate::cocoa::BEANS, s.beans()));');p.write_text(s)
p=q/'world.rs';s=p.read_text();a='''                } else if sapling(above) {
                    self.spawn_drop(
                        (x, y + 1, z),
                        ItemStack::new(
                            if crate::jungle_tree::is_sapling(above) {
                                crate::jungle_tree::SAPLING_ITEM
                            } else if crate::acacia_tree::is_sapling(above) {'''
b='''                } else if crate::jungle_tree::is_sapling(above) {
                    self.spawn_fluid_block_drop((x,y+1,z),ItemStack::new(crate::jungle_tree::SAPLING_ITEM,1));
                } else if sapling(above) {
                    self.spawn_drop(
                        (x, y + 1, z),
                        ItemStack::new(
                            if crate::acacia_tree::is_sapling(above) {'''
assert s.count(a)==1;s=s.replace(a,b)
# Jungle randomTick takes source Level LegacyRandomSource. Preserve historic other species selector routes.
a='''        let plan = if crate::jungle_tree::is_sapling(base(p)) {
            crate::jungle_sapling::installed()?
                .random_growth(p, rng, &base, raw, self.min_y(), self.max_y())
                .map(|m| (m, None))
'''
b='''        let plan = if crate::jungle_tree::is_sapling(base(p)) {
            let mut source_rng=crate::farm::FarmRandom{selector:0,random:self.weather_rng.state};
            let plan=crate::jungle_sapling::installed()?
                .random_growth(p,&mut source_rng,&base,raw,self.min_y(),self.max_y())
                .map(|m|(m,None));
            self.weather_rng.state=source_rng.random;
            plan
'''
assert s.count(a)==1;s=s.replace(a,b);p.write_text(s)
p=q/'decorators.rs';s=p.read_text().replace('source_decorator_support_states=1055','source_decorator_support_states=1109');p.write_text(s)
print('only new Jungle/Cocoa routes use original Level RNG and Block.popResource')