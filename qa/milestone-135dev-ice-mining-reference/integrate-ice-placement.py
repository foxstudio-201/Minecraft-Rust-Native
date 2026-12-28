from pathlib import Path
def edit(p,a,b,n=1):
 p=Path(p);s=p.read_text();assert s.count(a)==n,(p,a,s.count(a));p.write_text(s.replace(a,b))
edit('src/main.rs','mod ice_decor;','mod ice_decor;\nmod ice_placement;')
edit('src/world.rs','if item == AIR || item >= 200 && item != OAK_SAPLING_ITEM {','if item == AIR || item >= 200 && !matches!(item,OAK_SAPLING_ITEM|ICE_CRYSTAL_ITEM) {')
edit('src/world.rs','if wet_slab(self.get(h.block.0, h.block.1, h.block.2)) {\n                    WATER_START','if wet_slab(self.get(h.block.0, h.block.1, h.block.2)) || crystal_state(self.get(h.block.0,h.block.1,h.block.2)).is_some_and(|(_,wet)|wet) {\n                    WATER_START')
edit('src/world.rs','if held == AIR || bucket_item(held) || food_item(held) || held == STICK {','if held == AIR || bucket_item(held) || food_item(held) || held == STICK || tool_item(held) || held==SNOWBALL {')
edit('src/world.rs','        let current = self.get(h.block.0, h.block.1, h.block.2);\n        let mut neighbor = (','''        if matches!(held,SNOW_START|ICE_CRYSTAL_ITEM){
            let candidate=crate::ice_placement::placement(self,h.block,h.face,held);
            if !candidate.can_place{return false}
            if let Some(target)=candidate.block{
                let before=self.get(candidate.p.0,candidate.p.1,candidate.p.2);
                if !self.set(candidate.p,target){return false}
                if !crate::collision::pose_fits(self,p.physical_position(),p.pose){self.set(candidate.p,before);return false}
                return true
            }
            return false
        }
        let current = self.get(h.block.0, h.block.1, h.block.2);
        let mut neighbor = (''')
edit('src/world.rs','        if held == SLAB_BOTTOM {\n            let side','        if snow_layer(current)==Some(1){neighbor=h.block;}\n        if held == SLAB_BOTTOM {\n            let side')
edit('src/world.rs','        if before != AIR\n            && !(fluid_state(before).is_some()','        if before != AIR\n            && snow_layer(before)!=Some(1)\n            && !(fluid_state(before).is_some()')
edit('src/render.rs','if let Some(model) = generic_cube_key(drop.stack.id)','if let Some(model) = (if drop.stack.id==SNOW_START {Some("snow/1".into())} else {generic_cube_key(drop.stack.id)})')
edit('src/render.rs','if b == STAIR_START || b == FENCE || generic_cube_key(b).is_some() {','if b == STAIR_START || b == FENCE || b==SNOW_START || generic_cube_key(b).is_some() {')
edit('src/render.rs','                } else if b == STAIR_START {','                } else if b==SNOW_START { "snow/1".into()\n                } else if b == STAIR_START {')
