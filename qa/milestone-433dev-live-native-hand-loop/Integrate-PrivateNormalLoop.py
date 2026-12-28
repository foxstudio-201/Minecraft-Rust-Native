from pathlib import Path
import sys
q=Path(sys.argv[1]);p=q/'native-run/src/main.rs';s=p.read_text(encoding='utf8')
def once(a,b):
 global s
 assert s.count(a)==1,(a[:100],s.count(a));s=s.replace(a,b)
# Private switch only: the existing product does not silently enable incomplete item/skin/controller paths.
once('        let mut hand_skins: Option<[assets::Image;2]> = None;','        let live_hand_opt = !cfg.prototype && std::env::var_os("XYO_NATIVE_LIVE_HANDS_OPT_IN").is_some();\n        let mut hand_skins: Option<[assets::Image;2]> = None;')
once('if is_proof && (std::env::var_os("XYO_ORIGINAL_HAND_ONLY_QA").is_some()||std::env::var_os("XYO_NATIVE_LIVE_HAND_GAMEPLAY_QA").is_some())','if live_hand_opt || (is_proof && (std::env::var_os("XYO_ORIGINAL_HAND_ONLY_QA").is_some()||std::env::var_os("XYO_NATIVE_LIVE_HAND_GAMEPLAY_QA").is_some()))')
once('if is_proof && (std::env::var_os("XYO_ORIGINAL_HELD_CUBOIDS_QA").is_some()||std::env::var_os("XYO_NATIVE_LIVE_HAND_GAMEPLAY_QA").is_some())','if live_hand_opt || (is_proof && (std::env::var_os("XYO_ORIGINAL_HELD_CUBOIDS_QA").is_some()||std::env::var_os("XYO_NATIVE_LIVE_HAND_GAMEPLAY_QA").is_some()))')
once('                let mut mining_control = mining::Controller::default();','''                let mut mining_control = mining::Controller::default();
                let mut source_hands=if live_hand_opt {
                    if live_environment.is_none(){return Err("Opt-in original hand renderer requires original live light profiles".into())}
                    let skin=&hand_skins.as_ref().ok_or("Missing source skin")?[0];renderer.load_live_source_skin(skin);
                    let profile=std::env::current_exe().map_err(|e|e.to_string())?.parent().ok_or("Missing executable source root")?.join("source-data/hand-2641/source-item-hand-animation-profiles.tsv");
                    Some(live_hand_state::LiveRuntime::new(&p,live_hand_state::Profiles::load(&profile)?))
                }else{None};''')
once('                                    w.respawn(&mut p);\n                                    previous_player_position','                                    w.respawn(&mut p);\n                                    if let Some(h)=source_hands.as_mut(){h.reset_view(&p);}\n                                    previous_player_position')
once('                        } else if !inventory {\n                            p.inventory_swap(27 + p.selected, 36);','                        } else if !inventory {\n                            if let Some(h)=source_hands.as_mut(){h.swap_offhand_reference(p.selected);}\n                            p.inventory_swap(27 + p.selected, 36);')
once('                        p.yaw = (p.yaw + dx).rem_euclid(360.0);','                        if let Some(h)=source_hands.as_mut(){h.turn(dx);}\n                        p.yaw = (p.yaw + dx).rem_euclid(360.0);')
once('                            if l && !last_left && cfg.prototype {\n                                w.interact(&p, false);\n                            }','''                            if l && !last_left && cfg.prototype {
                                w.interact(&p, false);
                            }else if l&&!last_left{if let Some(h)=source_hands.as_mut(){h.attack(p.hotbar[p.selected],true)?;}}''')
a='let used = w.interact_item(&mut p, true);';assert s.count(a)>=2
# Restrict to the actual normal UI loop, not scripted or source tests.
start=s.index("'game: loop {");stop=s.index('                    last_left = l;\n                    last_right = r;\n                    if !paused',start);loop=s[start:stop];assert loop.count(a)==2
loop=loop.replace(a,'let prior=p.inventory_stack(27+p.selected);let used = w.interact_item(&mut p, true);if used{if let Some(h)=source_hands.as_mut(){let after=p.inventory_stack(27+p.selected);h.item_used(false,prior.id,prior.id!=after.id||prior.count!=after.count)?;}}');s=s[:start]+loop+s[stop:]
once('''                            w.gameplay_travel_tick(
                                &mut p,
                                f,
                                side,
                                active && down(VK_SPACE as i32),''','''                            if let Some(h)=source_hands.as_mut(){h.begin_tick(&p);}
                            w.gameplay_travel_tick(
                                &mut p,
                                f,
                                side,
                                active && down(VK_SPACE as i32),''')
once('''                            food_use.tick(&mut p, active && r && !berry_block_interaction);''','''                            let used_food_id=p.hotbar[p.selected];let used_food=food_use.tick(&mut p, active && r && !berry_block_interaction);''')
once('''                                mining_control.tick(&mut w, &mut p, active && l, loot);
                            }

                            w.tick_environment();''','''                                let held=p.hotbar[p.selected];let broke=mining_control.tick(&mut w, &mut p, active && l, loot);
                                if active&&l&&(broke||mining_control.target.is_some()){if let Some(h)=source_hands.as_mut(){h.attack(held,false)?;}}
                            }
                            if let Some(h)=source_hands.as_mut(){
                                if used_food{h.item_used(false,used_food_id,true)?;}
                                let props=[renderer.source_hand_properties(p.hotbar[p.selected])?,renderer.source_hand_properties(p.offhand.id)?];h.finish_tick(&p,props.map(|p|p.hand_animation_on_swap),food_use.ticks>0)?;
                            }

                            w.tick_environment();''')
once('''                    let render_player = Player {
                        camera_eye_override:''','''                    let mut render_player = Player {
                        camera_eye_override:''')
once('''                    if let Some(runtime) = live_environment.as_mut() {
                        runtime.refresh_camera_at(''','''                    if let Some(h)=source_hands.as_ref(){let vv=h.view(t as f32);render_player.pitch=-vv[0];render_player.yaw=(vv[1]-180.).rem_euclid(360.);renderer.set_live_world_bob(Some(h.world_bob(t as f32)));}else{renderer.set_live_world_bob(None);}
                    if let Some(runtime) = live_environment.as_mut() {
                        runtime.refresh_camera_at(''')
once('''                    renderer.draw(&w, &render_player, width, height);
                    if let Some(e) = renderer.source_oit_error()''','''                    if let Some(h)=source_hands.as_ref(){let ids=h.rendered_items();let props=[renderer.source_hand_properties(ids[0])?,renderer.source_hand_properties(ids[1])?];let eq=h.hands.equip.equip(t as f32,props.map(|p|p.swap_animation_scale));let desc=h.hands.swing.current;let swing=h.hands.swing.sample(t as f32);let mode=desc.map(|d|d.animation.kind).unwrap_or(firstperson_pose::Swing::None);let off=desc.is_some_and(|d|d.left);let eating=if food_use.ticks>0{travel::food_info(p.hotbar[p.selected]).map(|(_,_,_,duration)|(false,t as f32,duration.saturating_sub(food_use.ticks) as f32,duration as i32))}else{None};let skin=&hand_skins.as_ref().ok_or("Missing source skin")?[0];renderer.draw_source_hand_frame(&w,&render_player,width,height,skin,true,ids[0],ids[1],swing,mode,off,eating,h.composed_bob(t as f32),eq,(3*16*4).max(renderer.cloud_range()*16) as f32,false,true)?;}else{renderer.draw(&w,&render_player,width,height);}
                    if let Some(e) = renderer.source_oit_error()''')
p.write_text(s,encoding='utf8')

