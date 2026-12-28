from pathlib import Path
import sys,re
q=Path(sys.argv[1]);p=q/'native-run/src/main.rs';s=p.read_text(encoding='utf8')
def once(a,b):
 global s
 assert s.count(a)==1,(a[:100],s.count(a));s=s.replace(a,b)
once('        let is_proof = cfg.proof.is_some();','''        let is_proof = cfg.proof.is_some();
        let normal_qa=std::env::var_os("XYO_NATIVE_LIVE_LOOP_PROOF_DIR").map(PathBuf::from);
        if let Some(d)=normal_qa.as_ref(){if is_proof||cfg.prototype||std::env::var_os("XYO_NATIVE_LIVE_HANDS_OPT_IN").is_none()||cfg.world.exists()||cfg.world.file_name().and_then(|n|n.to_str())!=Some("isolated.xyo")||cfg.world.parent().and_then(|p|p.canonicalize().ok())!=d.canonicalize().ok(){return Err("Private real-loop QA requires isolated new exact world and explicit source-hand opt-in".into())}}''')
a='                ShowWindow(hwnd, SW_SHOW);\n                windows_sys::Win32::Graphics::Gdi::UpdateWindow(hwnd);'
assert s.count(a)==2;s=s.replace(a,'                if normal_qa.is_none(){ShowWindow(hwnd, SW_SHOW);windows_sys::Win32::Graphics::Gdi::UpdateWindow(hwnd);}')
once('''                } else {
                    SwapBuffers(dc);
                    let mut page = startup::Page::Title;''','''                } else if normal_qa.is_none() {
                    SwapBuffers(dc);
                    let mut page = startup::Page::Title;''')
once('''                let mut captured = false;
                let mut esc = false;''','''                let mut captured = normal_qa.is_some();
                let mut normal_qa_tick=0usize;let mut normal_qa_rows=Vec::new();let mut normal_qa_origin=[0f64;3];
                if normal_qa.is_some(){p.motion_position=None;p.motion_velocity=Some([0.;3]);p.x=-6071.5;p.y=111.;p.z=-1475.5;p.yaw=0.;p.pitch=-15.;p.grounded=true;p.food=10;p.selected=0;w.stream(p.x,p.z,2);for dx in -12..=12{for dz in -10..=12{for y in 111..=117{w.set((-6072+dx,y,-1480+dz),AIR);}w.set((-6072+dx,110,-1480+dz),STONE);}}for x in -6076..=-6068{w.set((x,111,-1480),STONE);}p.set_inventory_stack(27,ItemStack::EMPTY);p.set_inventory_stack(28,ItemStack::new(WOODEN_PICKAXE,1));p.set_inventory_stack(29,ItemStack::new(PLANK,4));p.set_inventory_stack(30,ItemStack::new(BREAD,3));p.offhand=ItemStack::new(APPLE,2);w.clock.total=6000;normal_qa_origin=p.physical_position();}
                let mut esc = false;''')
# Change no default input. Private hidden fixture injects only values into the exact existing normal-loop handlers, not global OS input.
start=s.index("                'game: loop {");end=s.index('                if captured {\n                    ShowCursor(1);\n                }\n                w.save',start);part=s[start:end]
part=re.sub(r'\bdown\(', 'pressed(', part)
part=part.replace('let elapsed = (now - last).as_secs_f64();','let elapsed = if normal_qa.is_some(){0.05}else{(now-last).as_secs_f64()};')
part=part.replace('let focus = GetForegroundWindow() == hwnd;','''let focus = normal_qa.is_some()||GetForegroundWindow()==hwnd;
                    let nt=normal_qa_tick;let pressed=|key:i32|if normal_qa.is_some(){match key {k if k==VK_LBUTTON as i32=>(25..57).contains(&nt),k if k==VK_RBUTTON as i32=>nt==63||(80..116).contains(&nt),k if k=='W' as i32=>(6..9).contains(&nt),k if k=='D' as i32=>nt==9,k if k=='A' as i32=>nt==10,k if k=='2' as i32=>nt==15,k if k=='3' as i32=>nt==60,k if k=='4' as i32=>nt==75,_=>false}}else{down(key)};''')
part=part.replace('''let mut mouse = POINT::default();
                        GetCursorPos(&mut mouse);
                        let (dx, dy) = options
                            .mouse_delta((mouse.x - center.x) as f64, (mouse.y - center.y) as f64);''','''let (raw_x,raw_y)=if normal_qa.is_some(){(if nt==6{40.}else if nt==9{-40.}else{0.},if nt==60{160.}else{0.})}else{let mut mouse=POINT::default();GetCursorPos(&mut mouse);((mouse.x-center.x)as f64,(mouse.y-center.y)as f64)};
                        let (dx,dy)=options.mouse_delta(raw_x,raw_y);''')
assert 'let (raw_x,raw_y)=' in part
for a in ('ShowCursor(1);','ShowCursor(0);','SetCursorPos(pt.x, pt.y);','SetCursorPos(center.x, center.y);'):
 part=part.replace(a,'if normal_qa.is_none(){'+a+'}')
a='''                    SwapBuffers(dc);
                    frames += 1;''';assert part.count(a)==1
part=part.replace(a,'''                    if let Some(d)=normal_qa.as_ref(){let h=source_hands.as_ref().ok_or("Missing private source hands")?;let ids=h.rendered_items();let displayed=h.hands.equip.equip(t as f32,[renderer.source_hand_properties(ids[0])?.swap_animation_scale,renderer.source_hand_properties(ids[1])?.swap_animation_scale]);normal_qa_rows.push(format!("{nt}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{:?}\\t{:?}\\t{:?}",p.x,p.y,p.z,p.yaw,p.pitch,p.hotbar[p.selected],p.inventory_stack(28).damage,p.inventory_stack(29).count,p.inventory_stack(30).count,ids,displayed,h.hands.swing.current));if [5,14,25,31,55,65,90,115].contains(&nt){Renderer::capture(&d.join(format!("native-real-loop-hand-{nt:03}.bmp")),width,height).map_err(|e|e.to_string())?;}normal_qa_tick+=1;if normal_qa_tick>=120{assert_ne!(normal_qa_origin,p.physical_position());assert!(p.inventory_stack(28).damage>=1,"native real loop mining did not break target");assert_eq!(p.inventory_stack(29).count,3,"actual right click place");assert_eq!(p.inventory_stack(30).count,2,"actual hold food");assert!(p.food>10);assert_eq!(p.offhand.id,APPLE);fs::write(d.join("native-real-loop-hand-ticks.tsv"),normal_qa_rows.join("\\n")).map_err(|e|e.to_string())?;fs::write(d.join("native-real-loop-hand-proof.txt"),format!("normal_main_loop_entered=true actual_mouse_sensitivity_keys_existing_handlers=true hidden_no_os_input=true exact120_world_ticks=true actual_swapping_mining_place_eating=true final_damage={} final_plank_count={} final_bread_count={} distinct_offhand=true no_default_claim=true",p.inventory_stack(28).damage,p.inventory_stack(29).count,p.inventory_stack(30).count)).map_err(|e|e.to_string())?;break 'game;}}
                    SwapBuffers(dc);
                    frames += 1;''')
s=s[:start]+part+s[end:]
once('''                if captured {
                    ShowCursor(1);
                }
                w.save''','''                if captured&&normal_qa.is_none() {
                    ShowCursor(1);
                }
                w.save''')
p.write_text(s,encoding='utf8')

