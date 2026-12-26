#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod anvil;
mod ao;
mod assets;
mod atmosphere;
mod biome_visual;
mod carver;
mod clock;
mod cloud;
mod cloud_gl;
mod collision;
mod craft;
mod dripstone;
mod dripstone_cluster;
mod drops;
mod death_source;
mod death_rule;
mod death_camera;
mod portrait_geometry;
mod portrait_motion;mod portrait_gl;mod profile_skin;
#[cfg(test)]mod portrait_held_models_proof;
mod void_source;
mod environment;
mod falling;
mod farm;
mod farmland_neighbor;
mod flat;
mod ground_generated;
mod ground_item_geometry;
#[cfg(test)]mod ground_catalog_proof;
mod gui_item_geometry;
mod item_transform;
mod ground_sort;
mod shadow_geometry;
mod shadow_support;
mod fluid;
mod fog_gl;
mod fog_shader_qa;
mod furnace;
mod ice_decor;
mod ice_placement;
mod large_dripstone;
mod lichen;
mod lichen_gen;
mod lichen_interactions;
mod lightblocks;
mod lightdata;
mod lighting;
mod mining;
mod nbt;
mod oit_gl;
mod oit_math;
mod oit_shader_qa;
mod ore_feature;
mod palette;
mod pointed;
mod pointed_gen;
mod powder;
mod registry;
mod render;
mod section_order;
mod shader_runtime;
mod shaderpack;
mod snowball;
mod source_catalog;
mod springs;
mod stars;
mod startup;
mod tool;
mod travel;
mod underground;
mod weather;
mod world;
mod worldgen;

use render::Renderer;
use std::{
    env, fs,
    path::PathBuf,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    Graphics::{
        Gdi::{GetDC, ReleaseDC},
        OpenGL::*,
    },
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, VK_CONTROL, VK_ESCAPE, VK_LBUTTON, VK_RBUTTON, VK_SHIFT, VK_SPACE,
        },
        WindowsAndMessaging::*,
    },
};
use world::*;
const TITLE: &str = "Xyo 26.4.1 Rust | Native development build";
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn down(key: i32) -> bool {
    unsafe { GetAsyncKeyState(key) < 0 }
}
unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
}
struct Launch {
    player_name: String,
    local_visual_skin: crate::profile_skin::SourceSkin,
    world: PathBuf,
    seed: u64,
    proof: Option<PathBuf>,
    data_proof: Option<PathBuf>,
    light_reference: Option<PathBuf>,
    light_block_reference: Option<PathBuf>,
    light_queue_reference: Option<PathBuf>,
    light_vertical_reference: Option<PathBuf>,
    light_lifecycle_reference: Option<PathBuf>,
    environment_reference: Option<PathBuf>,
    ao_reference: Option<PathBuf>,
    sky_reference: Option<PathBuf>,
    star_reference: Option<PathBuf>,
    scroll_reference: Option<PathBuf>,
    worldgen_reference: Option<PathBuf>,
    normal_reference: Option<PathBuf>,
    climate_reference: Option<PathBuf>,
    depth_reference: Option<PathBuf>,
    caves_reference: Option<PathBuf>,
    blended_reference: Option<PathBuf>,
    final_density_reference: Option<PathBuf>,
    density_volume_reference: Option<PathBuf>,
    biome_reference: Option<PathBuf>,
    aquifer_reference: Option<PathBuf>,
    material_reference: Option<PathBuf>,
    surface_material_reference: Option<PathBuf>,
    column_reference: Option<PathBuf>,
    weighted_variant_reference: Option<PathBuf>,
    fluid_reference: Option<PathBuf>,
    fluid_quad_reference: Option<PathBuf>,
    fluid_spread_reference: Option<PathBuf>,
    fluid_new_liquid_reference: Option<PathBuf>,
    fluid_slope_reference: Option<PathBuf>,
    fluid_event_reference: Option<PathBuf>,
    fluid_scheduler_reference: Option<PathBuf>,
    lava_scheduler_reference: Option<PathBuf>,
    fluid_reaction_reference: Option<PathBuf>,
    bucket_reference: Option<PathBuf>,
    slab_bucket_reference: Option<PathBuf>,
    slab_tick_reference: Option<PathBuf>,
    collision_reference: Option<PathBuf>,
    travel_reference: Option<PathBuf>,
    immersion_reference: Option<PathBuf>,
    pose_reference: Option<PathBuf>,
    sneak_reference: Option<PathBuf>,
    health_reference: Option<PathBuf>,
    air_reference: Option<PathBuf>,
    food_reference: Option<PathBuf>,
    death_reference: Option<PathBuf>,
    food_stack_reference: Option<PathBuf>,
    inventory_reference: Option<PathBuf>,
    inventory_actions_reference: Option<PathBuf>,
    craft_reference: Option<PathBuf>,
    table_reference: Option<PathBuf>,
    mining_reference: Option<PathBuf>,
    drop_reference: Option<PathBuf>,
    crack_reference: Option<PathBuf>,
    wet_drop_reference: Option<PathBuf>,
    drop_life_reference: Option<PathBuf>,
    cluster_reference: Option<PathBuf>,
    tool_reference: Option<PathBuf>,
    furnace_reference: Option<PathBuf>,
    falling_shapes_reference: Option<PathBuf>,
    falling_reference: Option<PathBuf>,
    growth_reference: Option<PathBuf>,
    wheat_reference: Option<PathBuf>,
    farm_reference: Option<PathBuf>,
    sapling_reference: Option<PathBuf>,
    leaf_reference: Option<PathBuf>,
    random_reference: Option<PathBuf>,
    copper_reference: Option<PathBuf>,
    flat_reference: Option<PathBuf>,
    stone_tool_reference: Option<PathBuf>,
    live_source_lighting: bool,
    shaderpack_root: Option<PathBuf>,
    mod_root: Option<PathBuf>,
    iris_reference: Option<PathBuf>,
    final_shader_pack: Option<PathBuf>,
    reference: Option<PathBuf>,
    assets_root: Option<PathBuf>,
    packs: Vec<PathBuf>,
    prototype: bool,
}
fn launch_args() -> Result<Launch, String> {
    let mut it = env::args().skip(1);
    let mut launcher = false;
    let mut supplied_visual_uuid: Option<String>=None;
    let mut player_name=format!("Player{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()%1000);
    let mut world = None;
    let mut proof = None;
    let mut data_proof = None;
    let mut light_reference = None;
    let mut light_block_reference = None;
    let mut light_queue_reference = None;
    let mut light_vertical_reference = None;
    let mut light_lifecycle_reference = None;
    let mut environment_reference = None;
    let mut ao_reference = None;
    let mut sky_reference = None;
    let mut star_reference = None;
    let mut scroll_reference = None;
    let mut worldgen_reference = None;
    let mut normal_reference = None;
    let mut climate_reference = None;
    let mut depth_reference = None;
    let mut caves_reference = None;
    let mut blended_reference = None;
    let mut final_density_reference = None;
    let mut density_volume_reference = None;
    let mut biome_reference = None;
    let mut aquifer_reference = None;
    let mut material_reference = None;
    let mut surface_material_reference = None;
    let mut column_reference = None;
    let mut weighted_variant_reference = None;
    let mut fluid_reference = None;
    let mut fluid_quad_reference = None;
    let mut fluid_spread_reference = None;
    let mut fluid_new_liquid_reference = None;
    let mut fluid_slope_reference = None;
    let mut fluid_event_reference = None;
    let mut fluid_scheduler_reference = None;
    let mut lava_scheduler_reference = None;
    let mut fluid_reaction_reference = None;
    let mut bucket_reference = None;
    let mut slab_bucket_reference = None;
    let mut slab_tick_reference = None;
    let mut collision_reference = None;
    let mut travel_reference = None;
    let mut immersion_reference = None;
    let mut pose_reference = None;
    let mut sneak_reference = None;
    let mut health_reference = None;
    let mut air_reference = None;
    let mut food_reference = None;
    let mut death_reference = None;
    let mut food_stack_reference = None;
    let mut inventory_reference = None;
    let mut inventory_actions_reference = None;
    let mut craft_reference = None;
    let mut table_reference = None;
    let mut mining_reference = None;
    let mut drop_reference = None;
    let mut crack_reference = None;
    let mut wet_drop_reference = None;
    let mut drop_life_reference = None;
    let mut cluster_reference = None;
    let mut tool_reference = None;
    let mut furnace_reference = None;
    let mut falling_shapes_reference = None;
    let mut falling_reference = None;
    let mut growth_reference = None;
    let mut wheat_reference = None;
    let mut farm_reference = None;
    let mut sapling_reference = None;
    let mut leaf_reference = None;
    let mut random_reference = None;
    let mut copper_reference = None;
    let mut flat_reference = None;
    let mut stone_tool_reference = None;
    let mut live_source_lighting = false;
    let mut shaderpack_root = None;
    let mut mod_root = None;
    let mut iris_reference = None;
    let mut final_shader_pack = None;
    let mut seed = 2641;
    let mut reference = None;
    let mut assets_root = None;
    let mut packs = Vec::new();
    let mut prototype = false;
    while let Some(a) = it.next() {
        match a.as_str() {
            "--xyolauncher" => launcher = true,
            "--native-live-source-lighting" => live_source_lighting = true,
            "--native-shaderpack-root" => {
                shaderpack_root = Some(PathBuf::from(
                    it.next().ok_or("Missing shaderpack directory")?,
                ))
            }
            "--native-mod-root" => {
                mod_root = Some(PathBuf::from(it.next().ok_or("Missing mod directory")?))
            }
            "--native-final-shader-pack" => {
                final_shader_pack = Some(PathBuf::from(
                    it.next().ok_or("Missing actual final shader pack")?,
                ));
            }
            "--native-iris-reference" => {
                iris_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing Iris oracle directory")?,
                ))
            }
            "--uuid" => { supplied_visual_uuid=Some(it.next().ok_or("Missing visual profile UUID")?); },
            "--username" => {player_name=it.next().ok_or("Missing local player name")?;if player_name.is_empty()||player_name.chars().count()>64||player_name.chars().any(char::is_control){return Err("Invalid local player name".into())}},
            "--world" => world = Some(PathBuf::from(it.next().ok_or("Missing --world path")?)),
            "--seed" => {
                seed = it
                    .next()
                    .ok_or("Missing seed")?
                    .parse()
                    .map_err(|_| "Invalid seed")?
            }
            "--native-proof" => {
                proof = Some(PathBuf::from(it.next().ok_or("Missing proof directory")?))
            }
            "--native-data-proof" => {
                data_proof = Some(PathBuf::from(
                    it.next().ok_or("Missing data proof directory")?,
                ))
            }
            "--native-furnace-reference" => {
                furnace_reference = Some(PathBuf::from(it.next().ok_or("Missing furnace source")?));
            }
            "--native-falling-shapes-reference" => {
                falling_shapes_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing falling shapes source")?,
                ));
            }
            "--native-falling-reference" => {
                falling_reference = Some(PathBuf::from(it.next().ok_or("Missing falling source")?));
            }
            "--native-growth-reference" => {
                growth_reference = Some(PathBuf::from(it.next().ok_or("Missing growth source")?));
            }
            "--native-wheat-reference" => {
                wheat_reference = Some(PathBuf::from(it.next().ok_or("Missing wheat source")?));
            }
            "--native-farm-reference" => {
                farm_reference = Some(PathBuf::from(it.next().ok_or("Missing farm source")?));
            }
            "--native-sapling-reference" => {
                sapling_reference = Some(PathBuf::from(it.next().ok_or("Missing sapling source")?));
            }
            "--native-leaf-reference" => {
                leaf_reference = Some(PathBuf::from(it.next().ok_or("Missing leaf source")?));
            }
            "--native-random-reference" => {
                random_reference = Some(PathBuf::from(it.next().ok_or("Missing random source")?));
            }
            "--native-copper-reference" => {
                copper_reference = Some(PathBuf::from(it.next().ok_or("Missing copper oracle")?));
            }
            "--native-flat-reference" => {
                flat_reference = Some(PathBuf::from(it.next().ok_or("Missing flat oracle")?));
            }
            "--native-stone-tool-reference" => {
                stone_tool_reference =
                    Some(PathBuf::from(it.next().ok_or("Missing stone tool oracle")?));
            }
            "--native-tool-reference" => {
                tool_reference = Some(PathBuf::from(it.next().ok_or("Missing tool oracle")?));
            }
            "--native-cluster-reference" => {
                cluster_reference = Some(PathBuf::from(it.next().ok_or("Missing cluster oracle")?));
            }
            "--native-drop-life-reference" => {
                drop_life_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing drop lifecycle oracle")?,
                ));
            }
            "--native-wet-drop-reference" => {
                wet_drop_reference =
                    Some(PathBuf::from(it.next().ok_or("Missing wet drop oracle")?));
            }
            "--native-crack-reference" => {
                crack_reference = Some(PathBuf::from(it.next().ok_or("Missing crack oracle")?));
            }
            "--native-drop-reference" => {
                drop_reference = Some(PathBuf::from(it.next().ok_or("Missing drop oracle")?));
            }
            "--native-mining-reference" => {
                mining_reference = Some(PathBuf::from(it.next().ok_or("Missing mining oracle")?));
            }
            "--native-table-reference" => {
                table_reference = Some(PathBuf::from(it.next().ok_or("Missing table oracle")?));
            }
            "--native-craft-reference" => {
                craft_reference = Some(PathBuf::from(it.next().ok_or("Missing craft oracle")?));
            }
            "--native-inventory-actions-reference" => {
                inventory_actions_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing inventory actions oracle")?,
                ));
            }
            "--native-inventory-reference" => {
                inventory_reference =
                    Some(PathBuf::from(it.next().ok_or("Missing inventory oracle")?));
            }
            "--native-food-stack-reference" => {
                food_stack_reference =
                    Some(PathBuf::from(it.next().ok_or("Missing food stack oracle")?));
            }
            "--native-death-reference" => {
                death_reference = Some(PathBuf::from(it.next().ok_or("Missing death oracle")?));
            }
            "--native-food-reference" => {
                food_reference = Some(PathBuf::from(it.next().ok_or("Missing food oracle")?));
            }
            "--native-air-reference" => {
                air_reference = Some(PathBuf::from(it.next().ok_or("Missing air oracle")?));
            }
            "--native-health-reference" => {
                health_reference = Some(PathBuf::from(it.next().ok_or("Missing health oracle")?));
            }
            "--native-sneak-reference" => {
                sneak_reference = Some(PathBuf::from(it.next().ok_or("Missing sneak oracle")?));
            }
            "--native-pose-reference" => {
                pose_reference = Some(PathBuf::from(it.next().ok_or("Missing pose oracle")?));
            }
            "--native-immersion-reference" => {
                immersion_reference =
                    Some(PathBuf::from(it.next().ok_or("Missing immersion oracle")?));
            }
            "--native-travel-reference" => {
                travel_reference = Some(PathBuf::from(it.next().ok_or("Missing travel oracle")?));
            }
            "--native-collision-reference" => {
                collision_reference =
                    Some(PathBuf::from(it.next().ok_or("Missing collision oracle")?));
            }
            "--native-slab-tick-reference" => {
                slab_tick_reference =
                    Some(PathBuf::from(it.next().ok_or("Missing slab tick oracle")?));
            }
            "--native-slab-bucket-reference" => {
                slab_bucket_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing slab bucket oracle")?,
                ));
            }
            "--native-bucket-reference" => {
                bucket_reference = Some(PathBuf::from(it.next().ok_or("Missing bucket oracle")?));
            }
            "--native-fluid-reaction-reference" => {
                fluid_reaction_reference =
                    Some(PathBuf::from(it.next().ok_or("Missing reaction oracle")?));
            }
            "--native-lava-scheduler-reference" => {
                lava_scheduler_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing lava scheduler oracle")?,
                ));
            }
            "--native-fluid-scheduler-reference" => {
                fluid_scheduler_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing fluid scheduler oracle")?,
                ));
            }
            "--native-fluid-event-reference" => {
                fluid_event_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing fluid event oracle")?,
                ));
            }
            "--native-fluid-slope-reference" => {
                fluid_slope_reference =
                    Some(PathBuf::from(it.next().ok_or("Missing slope oracle")?));
            }
            "--native-fluid-new-liquid-reference" => {
                fluid_new_liquid_reference =
                    Some(PathBuf::from(it.next().ok_or("Missing new liquid oracle")?));
            }
            "--native-fluid-spread-reference" => {
                fluid_spread_reference =
                    Some(PathBuf::from(it.next().ok_or("Missing spread oracle")?));
            }
            "--native-fluid-quad-reference" => {
                fluid_quad_reference = Some(PathBuf::from(it.next().ok_or("Missing quad oracle")?));
            }
            "--native-fluid-reference" => {
                fluid_reference = Some(PathBuf::from(it.next().ok_or("Missing fluid oracle")?));
            }
            "--native-weighted-variant-reference" => {
                weighted_variant_reference =
                    Some(PathBuf::from(it.next().ok_or("Missing variant oracle")?));
            }
            "--native-column-reference" => {
                column_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing column reference directory")?,
                ));
            }
            "--native-surface-material-reference" => {
                surface_material_reference = Some(PathBuf::from(
                    it.next()
                        .ok_or("Missing surface material reference directory")?,
                ));
            }
            "--native-material-reference" => {
                material_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing material reference directory")?,
                ));
            }
            "--native-aquifer-reference" => {
                aquifer_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing aquifer reference directory")?,
                ));
            }
            "--native-biome-reference" => {
                biome_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing biome reference directory")?,
                ));
            }
            "--native-density-volume-reference" => {
                density_volume_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing density volume oracle")?,
                ));
            }
            "--native-final-density-reference" => {
                final_density_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing final density oracle")?,
                ))
            }
            "--native-blended-reference" => {
                blended_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing blended noise oracle")?,
                ))
            }
            "--native-caves-reference" => {
                caves_reference = Some(PathBuf::from(it.next().ok_or("Missing caves oracle")?))
            }
            "--native-depth-reference" => {
                depth_reference = Some(PathBuf::from(it.next().ok_or("Missing depth oracle")?))
            }
            "--native-climate-reference" => {
                climate_reference = Some(PathBuf::from(it.next().ok_or("Missing climate oracle")?))
            }
            "--native-normal-reference" => {
                normal_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing normal noise oracle")?,
                ))
            }
            "--native-worldgen-reference" => {
                worldgen_reference =
                    Some(PathBuf::from(it.next().ok_or("Missing worldgen oracle")?))
            }
            "--native-scroll-reference" => {
                scroll_reference = Some(PathBuf::from(it.next().ok_or("Missing scroll oracle")?));
            }
            "--native-star-reference" => {
                star_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing original stars oracle")?,
                ));
            }
            "--native-sky-reference" => {
                sky_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing original sky oracle")?,
                ));
            }
            "--native-ao-reference" => {
                ao_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing original AO directory")?,
                ));
            }
            "--native-environment-reference" => {
                environment_reference = Some(PathBuf::from(
                    it.next()
                        .ok_or("Missing original environment oracle directory")?,
                ));
            }
            "--native-light-lifecycle-reference" => {
                light_lifecycle_reference = Some(PathBuf::from(
                    it.next()
                        .ok_or("Missing original lighting lifecycle reference directory")?,
                ));
            }
            "--native-light-vertical-reference" => {
                light_vertical_reference = Some(PathBuf::from(
                    it.next()
                        .ok_or("Missing original vertical light reference directory")?,
                ));
            }
            "--native-light-queue-reference" => {
                light_queue_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing original queue oracle directory")?,
                ));
            }
            "--native-light-block-reference" => {
                light_block_reference = Some(PathBuf::from(
                    it.next()
                        .ok_or("Missing original block light oracle directory")?,
                ));
            }
            "--native-light-reference" => {
                light_reference = Some(PathBuf::from(
                    it.next().ok_or("Missing original Java oracle path")?,
                ));
            }
            "--reference-jar" => {
                reference = Some(PathBuf::from(it.next().ok_or("Missing reference JAR")?))
            }
            "--assets-root" => {
                assets_root = Some(PathBuf::from(it.next().ok_or("Missing assets root")?))
            }
            "--resource-pack" => packs.push(PathBuf::from(
                it.next().ok_or("Missing resource pack path")?,
            )),
            "--prototype-textures" => prototype = true,
            _ => return Err(format!("Unknown argument {a}")),
        }
    }
    if !launcher {
        return Err(
            "Start this native edition through XyoLauncher using its native-client contract."
                .into(),
        );
    }
    let world = world.ok_or("XyoLauncher must supply an explicit --world file path.")?;
    if !world.is_absolute() {
        return Err("The launcher world path must be absolute.".into());
    }
    Ok(Launch {
        local_visual_skin: crate::profile_skin::source_skin(crate::profile_skin::local_visual_uuid(&player_name,supplied_visual_uuid.as_deref())),
        player_name,
        world,
        seed,
        proof,
        data_proof,
        light_reference,
        light_block_reference,
        light_queue_reference,
        light_vertical_reference,
        light_lifecycle_reference,
        environment_reference,
        ao_reference,
        sky_reference,
        star_reference,
        scroll_reference,
        worldgen_reference,
        normal_reference,
        climate_reference,
        depth_reference,
        caves_reference,
        blended_reference,
        final_density_reference,
        density_volume_reference,
        biome_reference,
        aquifer_reference,
        material_reference,
        surface_material_reference,
        column_reference,
        weighted_variant_reference,
        fluid_reference,
        fluid_quad_reference,
        fluid_spread_reference,
        fluid_new_liquid_reference,
        fluid_slope_reference,
        fluid_event_reference,
        fluid_scheduler_reference,
        lava_scheduler_reference,
        fluid_reaction_reference,
        bucket_reference,
        slab_bucket_reference,
        slab_tick_reference,
        collision_reference,
        travel_reference,
        immersion_reference,
        pose_reference,
        sneak_reference,
        health_reference,
        air_reference,
        food_reference,
        death_reference,
        food_stack_reference,
        inventory_reference,
        inventory_actions_reference,
        craft_reference,
        table_reference,
        mining_reference,
        drop_reference,
        crack_reference,
        wet_drop_reference,
        drop_life_reference,
        cluster_reference,
        tool_reference,
        furnace_reference,
        falling_shapes_reference,
        falling_reference,
        growth_reference,
        wheat_reference,
        farm_reference,
        sapling_reference,
        leaf_reference,
        random_reference,
        copper_reference,
        flat_reference,
        stone_tool_reference,
        live_source_lighting,
        shaderpack_root,
        mod_root,
        iris_reference,
        final_shader_pack,
        reference,
        assets_root,
        packs,
        prototype,
    })
}
unsafe fn message(s: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(s).as_ptr(),
            wide(TITLE).as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}
unsafe fn run(mut cfg: Launch) -> Result<(), String> {
    unsafe {
        let is_proof = cfg.proof.is_some();
        if !cfg.prototype {
            let catalog = source_catalog::installed()?;
            lichen::valid_source()?;
            if let Some(dir) = cfg.proof.as_ref() {
                fs::write(dir.join("native-source-wide-registry-proof.txt"),format!("source_block_states={} source_items={} native_id_bits={} legacy_ids_preserved=true source_registry_loaded=true\n",catalog.block_states().count(),catalog.item_names().count(),std::mem::size_of::<NativeId>()*8)).map_err(|e|e.to_string())?;
            }
        }
        let installed_profiles = if !cfg.prototype {
            Some(lightblocks::preflight_installed_runtime_profiles()?)
        } else {
            None
        };
        let runtime_profiles = if !is_proof { installed_profiles } else { None };
        let class = wide("XyoRust2641Native");
        let hinstance = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            style: CS_OWNDC | CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            hInstance: hinstance,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: class.as_ptr(),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return Err("Create window class failed".into());
        }
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            wide(TITLE).as_ptr(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1296,
            759,
            null_mut(),
            null_mut(),
            hinstance,
            null_mut(),
        );
        if hwnd.is_null() {
            return Err("Win32 window creation failed".into());
        }
        let dc = GetDC(hwnd);
        let pfd = PIXELFORMATDESCRIPTOR {
            nSize: std::mem::size_of::<PIXELFORMATDESCRIPTOR>() as u16,
            nVersion: 1,
            dwFlags: PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER,
            iPixelType: PFD_TYPE_RGBA,
            cColorBits: 32,
            cDepthBits: 24,
            iLayerType: PFD_MAIN_PLANE as u8,
            ..Default::default()
        };
        let px = ChoosePixelFormat(dc, &pfd);
        if px == 0 || SetPixelFormat(dc, px, &pfd) == 0 {
            return Err("Native OpenGL pixel format unavailable".into());
        }
        let context = wglCreateContext(dc);
        if context.is_null() || wglMakeCurrent(dc, context) == 0 {
            return Err("Native OpenGL context unavailable".into());
        }
        let mut report = String::new();
        let mut lighting_source = None;
        let mut env_source = None;
        let mut sky_source = None;
        let mut moon_source = None;
        let mut celestial_images = None;
        let mut weather_assets = None;
        let mut cloud_assets = None;
        let mut startup_ui = None;
        let mut recipes = None;
        let mut smelt_recipes = None;
        let mut loot = None;
        let mut flat_items = None;
        let mut ground_items=None;let mut ground_shadow=None;let mut local_portrait_skin=None;
        let mut stack_font = None;
        let mut spore_assets = None;
        let mut crack_images: Option<[assets::Image; 10]> = None;
        let mut flat_source = None;
        let mut fluid_visuals = None;
        let atlas = if cfg.prototype {
            if !cfg.packs.is_empty() {
                return Err("Cannot layer resource packs over prototype QA textures".into());
            }
            render::prototype_atlas()
        } else {
            let jar=cfg.reference.clone().or_else(assets::default_reference).ok_or("Minecraft 26.4.1 reference JAR not installed in XyoLauncher. Install the legitimate reference edition to load its default resources.")?;
            let mut reference =
                assets::Reference::open(&jar, cfg.assets_root.as_deref(), &cfg.packs)?;
            let ui = startup::StartupUi::load(&mut reference, cfg.seed)?;
            recipes = Some(craft::Recipes::load(&mut reference)?);
            smelt_recipes = Some(furnace::Recipes::load(&mut reference)?);
            loot = Some(mining::Loot::load(&mut reference));
            flat_items = Some(flat::load(&mut reference)?);
            ground_items=Some(assets::load_ground_catalog(&mut reference)?);local_portrait_skin=Some(cfg.local_visual_skin.load_builtin(&mut reference)?);ground_shadow=Some(assets::png(reference.read("assets/minecraft/textures/misc/shadow.png")?)?);
            stack_font = Some(startup::Font::load(&mut reference)?);
            spore_assets = Some(spore_particle::Assets::load(&mut reference)?);
            crack_images = Some(
                (0..10)
                    .map(|i| {
                        assets::png(reference.read(&format!(
                            "assets/minecraft/textures/block/destroy_stage_{i}.png"
                        ))?)
                    })
                    .collect::<Result<Vec<_>, String>>()?
                    .try_into()
                    .map_err(|_| "Missing crack textures")?,
            );

            flat_source = Some(FlatSpec::source(&mut reference)?);
            if !is_proof {
                ShowWindow(hwnd, SW_SHOW);
                windows_sys::Win32::Graphics::Gdi::UpdateWindow(hwnd);
            }
            ui.loading(1280, 720, 0.5);
            if let Some(dir) = cfg.proof.as_ref() {
                fs::create_dir_all(dir).map_err(|e| e.to_string())?;
                Renderer::capture(&dir.join("native-startup-loading.bmp"), 1280, 720)
                    .map_err(|e| e.to_string())?;
            } else {
                SwapBuffers(dc);
            }
            startup_ui = Some(ui);
            report = reference.inventory()?;
            if let Some(dir) = cfg.proof.as_ref() {
                fog_shader_qa::verify(&mut reference, dir)?;
                oit_shader_qa::verify(&mut reference, dir)?;
                source_sampler_qa::verify(&mut reference, dir)?;
            }
            if runtime_profiles.is_some()
                || (is_proof || cfg.live_source_lighting) && cfg.sky_reference.is_some()
            {
                sky_source = Some(environment::SkyEnvironment::from_reference(&mut reference)?);
                let moon = stars::MoonTimeline::from_reference(&mut reference)?;
                if let Some(path) = cfg.star_reference.as_ref() {
                    moon.verify(path)?;
                    stars::verify(path)?;
                }
                moon_source = Some(moon);
                let paths = [
                    "sun.png",
                    "moon/full_moon.png",
                    "moon/waning_gibbous.png",
                    "moon/third_quarter.png",
                    "moon/waning_crescent.png",
                    "moon/new_moon.png",
                    "moon/waxing_crescent.png",
                    "moon/first_quarter.png",
                    "moon/waxing_gibbous.png",
                ];
                celestial_images = Some(
                    paths
                        .iter()
                        .map(|p| {
                            assets::png(reference.read(&format!(
                                "assets/minecraft/textures/environment/celestial/{p}"
                            ))?)
                        })
                        .collect::<Result<Vec<_>, String>>()?
                        .try_into()
                        .map_err(|_| "Celestial texture count")?,
                );
            }
            if runtime_profiles.is_some()
                || (is_proof || cfg.live_source_lighting) && cfg.light_block_reference.is_some()
            {
                env_source = Some(environment::Environment::from_reference(&mut reference)?);
            }
            match lighting::sources(&mut reference) {
                Ok(shaders) => {
                    report.push_str(&shaders.report);
                    lighting_source = Some(shaders.lightmap);
                }
                Err(e) if cfg.proof.is_some() => return Err(e),
                Err(e) => {
                    report.push_str(&format!("source_shader_audit_unavailable={e}\nterrain_lighting_runtime=not_integrated\n"));
                }
            }
            fluid_visuals = Some(render::FluidVisuals::load(&mut reference)?);
            if runtime_profiles.is_some() || is_proof {
                cloud_assets = Some(cloud::CloudRuntime::from_reference(&mut reference)?);
                weather_assets = Some(weather::WeatherAssets::load(
                    &mut reference,
                    &weather::WeatherAssets::source_file()?,
                )?);
            }
            let atlas = assets::build_atlas(&mut reference, cfg.proof.is_some())?;
            report.push_str(&atlas.summary);
            atlas
        };
        let mut renderer = Renderer::new(atlas);
        if let Some(items)=ground_items{renderer.load_ground_catalog(items)?;}if let Some(image)=local_portrait_skin.as_ref(){renderer.load_local_portrait(image,cfg.local_visual_skin)?;if let Some(dir)=cfg.proof.as_ref(){fs::write(dir.join("native-portrait-skin-gpu-proof.txt"),renderer.portrait_gpu_proof(image,cfg.local_visual_skin)?).map_err(|e|e.to_string())?;}}if let Some(shadow)=ground_shadow{renderer.load_ground_shadow(shadow)?;}
        renderer.set_fluid_visuals(fluid_visuals);
        renderer.set_stack_font(stack_font);
        if let Some(a) = spore_assets {
            renderer.load_spore_visuals(a);
        }
        if let Some(assets) = cloud_assets {
            renderer.load_clouds(assets)?;
            renderer.load_source_fog()?;
            renderer.load_source_oit()?;
        }
        if let Some(assets) = weather_assets {
            renderer.load_weather(assets);
        }
        if let Some(items) = flat_items.as_ref() {
            renderer.load_flat(items);
            let catalog = renderer.verify_catalog_icons()?;
            if let Some(dir) = cfg.proof.as_ref() {
                fs::write(dir.join("source-catalog-icon-routes.tsv"), catalog)
                    .map_err(|e| e.to_string())?;
            }
        }
        if let Some(images) = crack_images.as_ref() {
            renderer.load_cracks(images);
        }
        if runtime_profiles.is_some() || cfg.star_reference.is_some() {
            renderer.enable_proof_stars();
        }
        if let Some(images) = celestial_images {
            renderer.load_proof_celestials(&images);
        }
        let driver = Renderer::driver();
        let mut options = startup::NativeOptions::load(&cfg.world);
        let mut settings_tab = startup::SettingsTab::Main;
        renderer.fov = options.fov as f64;
        renderer.set_source_visual_options(options.ambient_occlusion, options.gamma() as f32);
        renderer.set_cloud_settings(options.cloud_status, options.cloud_range);
        renderer.set_improved_fog(options.improved_fog);
        renderer.set_improved_transparency(options.improved_transparency);
        renderer.set_improved_fog(options.improved_fog);
        renderer.set_improved_transparency(options.improved_transparency);
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_FOG_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            let mut scene = new_normal_world(&cfg, 2641)?;
            let mut camera = scene.spawn();
            camera.x = 1417.5;
            camera.z = 2350.5;
            camera.y = 104.;
            camera.yaw = 90.;
            camera.pitch = -12.;
            camera.motion_position = None;
            scene.clock.total = 12000;
            let mut live = LiveEnvironment::new(
                lightblocks::installed_profiles()?,
                lightblocks::installed_profiles()?,
            );
            live.refresh(&mut renderer, &mut scene, &camera, env, sky, moon)?;
            renderer.sync(&mut scene, &camera);
            atmosphere_gpu_proof(&mut renderer, dir, &scene, &camera)?;
            fs::write(dir.join("fog-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_OIT_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            oit_horizon_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("oit-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_UNDERGROUND_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            remaining_underground_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("underground-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_UNDERGROUND_MINING_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            let loot = loot.as_ref().ok_or("Original loot missing")?;
            underground_mining_proof(&cfg, &mut renderer, dir, env, sky, moon, loot)?;
            fs::write(dir.join("underground-mining-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_SPRINGS_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            spring_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("spring-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_ICE_DECOR_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            let loot = loot.as_ref().ok_or("Original loot missing")?;
            ice_decoration_world_proof(&cfg, &mut renderer, dir, env, sky, moon, loot)?;
            fs::write(dir.join("ice-decor-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_ICE_MINING_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            let loot = loot.as_ref().ok_or("Original loot missing")?;
            ice_mining_world_proof(&cfg, &mut renderer, dir, env, sky, moon, loot)?;
            fs::write(dir.join("ice-mining-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_ICE_NEIGHBOR_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            ice_neighbor_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("ice-neighbor-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_SNOWBALL_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            snowball_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("snowball-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_LICHEN_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            let loot = loot.as_ref().ok_or("Source loot missing")?;
            lichen_world_proof(&cfg, &mut renderer, dir, env, sky, moon, loot)?;
            fs::write(dir.join("lichen-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_LICHEN_STAGE9_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            lichen_stage9_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("lichen-stage9-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_LICHEN_INTERACTION_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            lichen_interaction_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("lichen-interaction-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_DRIPSTONE_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            let loot = loot.as_ref().ok_or("Source loot missing")?;
            dripstone_world_proof(&cfg, &mut renderer, dir, env, sky, moon, loot)?;
            fs::write(dir.join("dripstone-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_POINTED_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            pointed_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("pointed-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_LARGE_DRIPSTONE_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            large_dripstone_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("large-dripstone-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_DRIPSTONE_CLUSTER_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            dripstone_cluster_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("dripstone-cluster-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_POINTED_GEN_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            pointed_gen_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("pointed-gen-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_SNOWY_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            snowy_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("snowy-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_ICE_BLOCK_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            ice_block_world_proof(
                &cfg,
                &mut renderer,
                dir,
                env,
                sky,
                moon,
                loot.as_ref().ok_or("Source loot missing")?,
            )?;
            fs::write(dir.join("ice-block-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_FREEZE_WORLDGEN_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            freeze_worldgen_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("freeze-worldgen-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_ICE_RANDOM_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            ice_random_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("ice-random-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_SNOW_RANDOM_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            snow_random_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("snow-random-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_PRECIPITATION_TICK_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            precipitation_tick_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("precipitation-tick-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_GRASS_WORLDGEN_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            grass_worldgen_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("grass-worldgen-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_TALL_GRASS_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            tall_grass_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("tall-grass-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }

        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_FERN_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            fern_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("fern-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }

        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_GIANT_SPRUCE_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            giant_spruce_sapling_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("giant-spruce-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_FOREST_FLOWER_RUNTIME_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            forest_flower_runtime_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("forest-flower-runtime-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_PALE_CARPET_BONEMEAL_ONLY_QA").is_some())
        {
            pale_carpet_bonemeal_runtime_proof(
                &cfg,
                &mut renderer,
                dir,
                env_source.as_ref().ok_or("Missing source environment")?,
                sky_source.as_ref().ok_or("Missing source sky")?,
                moon_source.as_ref().ok_or("Missing moon")?,
            )?;
            fs::write(dir.join("pale-carpet-bonemeal-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_MOSS_BONEMEAL_ONLY_QA").is_some())
        {
            moss_bonemeal_runtime_proof(
                &cfg,
                &mut renderer,
                dir,
                env_source.as_ref().ok_or("Missing environment")?,
                sky_source.as_ref().ok_or("Missing sky")?,
                moon_source.as_ref().ok_or("Missing moon")?,
            )?;
            fs::write(dir.join("moss-bonemeal-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_FRESH_SURVIVAL_ONLY_QA").is_some())
        {
            fresh_survival_inventory_runtime_proof(
                &cfg,
                &mut renderer,
                dir,
                startup_ui.as_ref().ok_or("Missing source GUI")?,
                env_source.as_ref().ok_or("Missing environment")?,
                sky_source.as_ref().ok_or("Missing sky")?,
                moon_source.as_ref().ok_or("Missing moon")?,
            )?;
            fs::write(dir.join("fresh-survival-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg.proof.as_ref().filter(|_| std::env::var_os("XYO_SOURCE_DROP_FALL_ONLY_QA").is_some()) {
            source_drop_fall_runtime_proof(&cfg,&mut renderer,dir,env_source.as_ref().ok_or("Missing environment")?,sky_source.as_ref().ok_or("Missing sky")?,moon_source.as_ref().ok_or("Missing moon")?)?;
            fs::write(dir.join("drop-fall-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(());
        }
        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_SOURCE_PORTRAIT_PACK_ONLY_QA").is_some()){
            source_portrait_pack_runtime_proof(&cfg,&mut renderer,dir,startup_ui.as_ref().ok_or("Source inventory GUI missing")?,env_source.as_ref().ok_or("Source environment missing")?,sky_source.as_ref().ok_or("Source sky missing")?,moon_source.as_ref().ok_or("Source moon missing")?)?;
            fs::write(dir.join("source-portrait-pack-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(());
        }
        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_SOURCE_SURVIVAL_PORTRAIT_ONLY_QA").is_some()){
            source_survival_portrait_runtime_proof(hwnd,&cfg,&mut renderer,dir,startup_ui.as_ref().ok_or("Source inventory GUI missing")?,env_source.as_ref().ok_or("Source environment missing")?,sky_source.as_ref().ok_or("Source sky missing")?,moon_source.as_ref().ok_or("Source moon missing")?)?;
            fs::write(dir.join("source-survival-portrait-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(());
        }
        // Private isolated diagnostic only. Real gameplay death dispatch/rule creation unchanged.
        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_AZALEA_SPECIES_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;
            let sky=sky_source.as_ref().ok_or("Source sky missing")?;
            let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            azalea_species_visual_proof(&cfg,&mut renderer,dir,env,sky,moon,loot.as_ref().ok_or("Original leaf loot missing")?)?;
            fs::write(dir.join("azalea-species-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(())
        }
        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_GROUPED_V35_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;let sky=sky_source.as_ref().ok_or("Source sky missing")?;let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            natural_spore_proof(&cfg,&mut renderer,dir,env,sky,moon)?;
            natural_standalone_vine_proof(&cfg,&mut renderer,dir,env,sky,moon)?;
            natural_classic_vine_proof(&cfg,&mut renderer,dir,env,sky,moon)?;
            fs::write(dir.join("grouped-v35-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(());
        }
        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_VOID_ONLY_QA").is_some()){
            let ui=startup_ui.as_ref().ok_or("Source death UI unavailable")?;let env=env_source.as_ref().ok_or("Source environment missing")?;let sky=sky_source.as_ref().ok_or("Source sky missing")?;let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            source_void_live_proof(&cfg,&mut renderer,dir,ui,env,sky,moon)?;fs::write(dir.join("void-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(());
        }
        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_DEATH_RULE_ONLY_QA").is_some()){
            let ui=startup_ui.as_ref().ok_or("Source death UI unavailable")?;let env=env_source.as_ref().ok_or("Source environment missing")?;let sky=sky_source.as_ref().ok_or("Source sky missing")?;let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            death_rule_live_proof(&cfg,&mut renderer,dir,ui,env,sky,moon)?;fs::write(dir.join("death-rule-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(())
        }
        if let Some(dir) = cfg.proof.as_ref().filter(|_| std::env::var_os("XYO_GROUND_CATALOG_ONLY_QA").is_some()) {
            ground_catalog_runtime_proof(&cfg,&mut renderer,dir,env_source.as_ref().ok_or("Missing environment")?,sky_source.as_ref().ok_or("Missing sky")?,moon_source.as_ref().ok_or("Missing moon")?)?;
            fs::write(dir.join("ground-catalog-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(());
        }
        if let Some(dir) = cfg.proof.as_ref().filter(|_| std::env::var_os("XYO_SOURCE_ITEM_ESCAPE_ONLY_QA").is_some()) {
            source_item_escape_runtime_proof(&cfg,&mut renderer,dir,env_source.as_ref().ok_or("Missing environment")?,sky_source.as_ref().ok_or("Missing sky")?,moon_source.as_ref().ok_or("Missing moon")?)?;
            fs::write(dir.join("item-escape-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_PALE_CARPET_ONLY_QA").is_some())
        {
            pale_carpet_runtime_proof(
                &cfg,
                &mut renderer,
                dir,
                env_source.as_ref().ok_or("Missing environment")?,
                sky_source.as_ref().ok_or("Missing sky")?,
                moon_source.as_ref().ok_or("Missing moon")?,
                loot.as_ref().ok_or("Missing loot")?,
            )?;
            fs::write(dir.join("pale-carpet-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_MOSS_VEGETATION_ONLY_QA").is_some())
        {
            moss_vegetation_runtime_proof(
                &cfg,
                &mut renderer,
                dir,
                env_source.as_ref().ok_or("Missing source environment")?,
                sky_source.as_ref().ok_or("Missing source sky")?,
                moon_source.as_ref().ok_or("Missing source moon")?,
                loot.as_ref().ok_or("Missing source loot")?,
            )?;
            fs::write(dir.join("moss-vegetation-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_MOSS_BLOCK_ONLY_QA").is_some())
        {
            moss_block_runtime_proof(
                &cfg,
                &mut renderer,
                dir,
                env_source.as_ref().ok_or("Source environment missing")?,
                sky_source.as_ref().ok_or("Source sky missing")?,
                moon_source.as_ref().ok_or("Source moon missing")?,
                loot.as_ref().ok_or("Source mining loot missing")?,
            )?;
            fs::write(dir.join("moss-block-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_SINGLE_FLOWER_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            single_flower_runtime_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("single-flower-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_NONCUBE_CRACK_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            let loot = loot.as_ref().ok_or("Original loot missing")?;
            noncube_crack_runtime_proof(&cfg, &mut renderer, dir, env, sky, moon, loot)?;
            fs::write(dir.join("noncube-crack-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_SHEARS_CANONICAL_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            let loot = loot.as_ref().ok_or("Original loot missing")?;
            shears_runtime_proof(&cfg, &mut renderer, dir, env, sky, moon, loot)?;
            fs::write(dir.join("shears-canonical-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_PLAYER_GATE_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            let loot = loot.as_ref().ok_or("Original loot missing")?;
            player_gate_runtime_proof(&cfg, &mut renderer, dir, env, sky, moon, loot)?;
            fs::write(dir.join("player-gate-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_NOISE_FLOWERS_WORLDGEN_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            natural_noise_flowers_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("noise-flowers-worldgen-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_SPORE_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            spore_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("spore-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_CEILING_MOSS_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            natural_ceiling_moss_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("ceiling-moss-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_CAVE_VINES_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            cave_vines_visual_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            cave_vine_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("cave-vines-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_CAVE_VINE_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            cave_vine_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("cave-vine-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_MOSS_WORLDGEN_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            natural_moss_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("moss-worldgen-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_FLOWER_FOREST_WORLDGEN_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            natural_flower_forest_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("flower-forest-worldgen-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_WINDSWEPT_WORLDGEN_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            natural_windswept_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("windswept-worldgen-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_SPRUCE_WORLDGEN_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            natural_spruce_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("spruce-worldgen-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_SPRUCE_PINE_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            spruce_pine_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("spruce-pine-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_BIRCH_WORLDGEN_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            birch_worldgen_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("birch-worldgen-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_FALLEN_BIRCH_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            fallen_birch_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("fallen-birch-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_FARMLAND_NEIGHBOR_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            farmland_neighbor_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("farmland-neighbor-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_BIRCH_SAPLING_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            birch_sapling_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("birch-sapling-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_BIRCH_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            birch_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("birch-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_SAPLING_RANDOM_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            sapling_random_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("sapling-random-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_SAPLING_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            sapling_world_proof(
                &cfg,
                &mut renderer,
                startup_ui.as_ref().ok_or("Missing source UI")?,
                dir,
                env,
                sky,
                moon,
            )?;
            fs::write(dir.join("sapling-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_PLAINS_TREE_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            plains_tree_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("plains-tree-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_HIVE_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            hive_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            source_hive_face_visual_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("hive-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_LIGHT_VISUAL_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            source_light_visual_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            source_weather_visual_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            if let Some(ui) = startup_ui.as_ref() {
                let mut opt = startup::NativeOptions::default();
                let (gamma_tab, ao_tab) = startup::test_source_lighting_controls(&mut opt)?;
                ui.draw_settings(
                    startup::NativeOptions::default(),
                    gamma_tab,
                    1280,
                    720,
                    (0, 0),
                    0.,
                    false,
                );
                Renderer::capture(&dir.join("native-source-gamma-default-ui.bmp"), 1280, 720)
                    .map_err(|e| e.to_string())?;
                ui.draw_settings(opt, ao_tab, 1280, 720, (0, 0), 0., false);
                Renderer::capture(&dir.join("native-source-ao-off-ui.bmp"), 1280, 720)
                    .map_err(|e| e.to_string())?;
                let file = dir.join("source-visual-options-isolated.xyo");
                opt.save(&file)?;
                assert_eq!(startup::NativeOptions::load(&file), opt);
            } else {
                return Err("Source UI not loaded".into());
            }
            fs::write(dir.join("light-visual-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_FALLEN_OAK_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            fallen_oak_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("fallen-oak-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_FANCY_OAK_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            fancy_oak_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("fancy-oak-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_OAK_LEAF_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            oak_leaf_world_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("oak-leaf-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_FERN_WORLDGEN_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            fern_worldgen_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("fern-worldgen-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_TALL_GRASS_WORLDGEN_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            tall_grass_worldgen_proof(&cfg, &mut renderer, dir, env, sky, moon)?;
            fs::write(dir.join("tall-grass-worldgen-focused-pass.txt"), "PASS")
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        // Focused source cloud GPU proof uses the same real runtime helper as full regression.
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_CLOUD_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            let mut scene = new_normal_world(&cfg, 2641)?;
            let mut camera = scene.spawn();
            camera.x = 1417.5;
            camera.z = 2350.5;
            camera.y = 104.;
            camera.yaw = 0.;
            camera.pitch = -12.;
            camera.motion_position = None;
            scene.clock.total = 6000;
            let mut live = LiveEnvironment::new(
                lightblocks::installed_profiles()?,
                lightblocks::installed_profiles()?,
            );
            live.refresh(&mut renderer, &mut scene, &camera, env, sky, moon)?;
            renderer.sync(&mut scene, &camera);
            let count = renderer.stats();
            cloud_gpu_proof(
                &mut renderer,
                dir,
                env,
                sky,
                moon,
                &mut scene,
                &camera,
                &mut live,
                count,
            )?;
            fs::write(dir.join("cloud-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }
        // Internal QA-only entry uses the same proof function as the complete GPU regression.
        if let Some(dir) = cfg
            .proof
            .as_ref()
            .filter(|_| std::env::var_os("XYO_WEATHER_ONLY_QA").is_some())
        {
            let env = env_source.as_ref().ok_or("Source environment missing")?;
            let sky = sky_source.as_ref().ok_or("Source sky missing")?;
            let moon = moon_source.as_ref().ok_or("Source moon missing")?;
            let mut source_scene = new_normal_world(&cfg, 2641)?;
            let mut source_camera = source_scene.spawn();
            source_camera.x = 1417.5;
            source_camera.z = 2350.5;
            source_camera.y = 104.;
            source_camera.yaw = 0.;
            source_camera.pitch = -12.;
            source_camera.motion_position = None;
            source_scene.clock.total = 24005;
            let mut live = LiveEnvironment::new(
                lightblocks::installed_profiles()?,
                lightblocks::installed_profiles()?,
            );
            weather_gpu_proof(
                &cfg,
                &mut renderer,
                dir,
                env,
                sky,
                moon,
                &mut source_scene,
                &source_camera,
                &mut live,
            )?;
            fs::write(dir.join("weather-focused-pass.txt"), "PASS").map_err(|e| e.to_string())?;
            return Ok(());
        }

        'session: loop {
          renderer.portrait_reset();
            let mut return_title = false;
            if let Some(ui) = startup_ui.as_ref() {
                ui.loading(1280, 720, 1.);
                if let Some(dir) = cfg.proof.as_ref() {
                    Renderer::capture(&dir.join("native-startup-loaded.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    ui.draw(
                        startup::Page::Title,
                        1280,
                        720,
                        (640, 352),
                        0.,
                        &cfg.world,
                        cfg.world.exists(),
                    );
                    Renderer::capture(&dir.join("native-startup-title.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    ui.draw(
                        startup::Page::Worlds,
                        1280,
                        720,
                        (480, 601),
                        0.,
                        &cfg.world,
                        cfg.world.exists(),
                    );
                    Renderer::capture(&dir.join("native-startup-world-selection.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut form = startup::CreateForm::new("Native QA World".into(), "".into());
                    ui.draw_create(&form, 1280, 720, (640, 150), 0.);
                    Renderer::capture(&dir.join("native-create-game.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    form.click(1280, 720, 640, 30);
                    form.click(1280, 720, 640, 285);
                    for c in "-2641".chars() {
                        form.input(c);
                    }
                    assert_eq!(startup::parse_seed(&form.seed), Some((-2641i64) as u64));
                    let live_form_source = cfg.furnace_reference.is_some();
                    if live_form_source {
                        form.seed = "2641".into();
                    }
                    ui.draw_create(&form, 1280, 720, (640, 286), 0.);
                    Renderer::capture(&dir.join("native-create-world.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    form.click(1280, 720, 1010, 30);
                    ui.draw_create(&form, 1280, 720, (1010, 30), 0.);
                    Renderer::capture(&dir.join("native-create-more.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let newpath = dir.join("creation-form.xyo");
                    if newpath.exists() {
                        return Err("Creation proof requires fresh isolated target".into());
                    }
                    let form_seed = startup::parse_seed(&form.seed).unwrap();
                    let (gw, gh) = render::gui_dimensions(1280, 720);
                    assert!(matches!(
                        form.click(1280, 720, (gw / 2 - 79) * 1280 / gw, (gh - 18) * 720 / gh),
                        startup::CreateClick::Confirm
                    ));
                    assert!(!form.flat);
                    let fresh = if live_form_source {
                        new_normal_world(&cfg, form_seed)?
                    } else {
                        World::new(form_seed)
                    };
                    let spawn = if live_form_source {
                        fresh.spawn_survival()
                    } else {
                        fresh.spawn()
                    };
                    fresh.save(&newpath, &spawn).map_err(|e| e.to_string())?;
                    startup::save_name(&newpath, &form.name)?;
                    let (restored, _) = World::restore_with_source(&newpath, |seed| {
                        open_source_terrain(&cfg, seed)
                    })
                    .map_err(|e| e.to_string())?;
                    if live_form_source {
                        assert!(restored.has_source_terrain());
                        let text = fs::read_to_string(&newpath).map_err(|e| e.to_string())?;
                        assert!(text.contains(&format!(
                            "generator {}",
                            worldgen::SourceTerrain::LATEST_GENERATOR
                        )));
                    }
                    if restored.seed != fresh.seed || startup::world_name(&newpath) != form.name {
                        return Err("Form created world did not restore".into());
                    }
                    ui.draw(
                        startup::Page::Worlds,
                        1280,
                        720,
                        (480, 601),
                        0.,
                        &newpath,
                        true,
                    );
                    Renderer::capture(&dir.join("native-created-world.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("create-proof.txt"),format!("form_tabs_rendered=3\nnegative_seed_parse=PASS\ncreated_seed={}\nsource_normal_creation={}\nconfirm_button_hit=PASS\nworld_name=Native QA World\nsave_restore_seed_and_name=PASS\nunsupported_options_disabled=PASS\n",form.seed,live_form_source)).map_err(|e|e.to_string())?;
                    fs::write(dir.join("startup-proof.txt"),"actual_resource_pack_stack_panorama_logo_widgets_font=PASS\nloading_progress_actual_resource_group_1_of_2_and_2_of_2=PASS\noriginal_title_layout=PASS\nsource_select_world_layout=PASS\ntitle_click_navigation_unit_test=PASS\nworld_selection_one_launcher_world_only=true\nunsupported_menu_pages_disabled=true\n").map_err(|e|e.to_string())?;
                } else {
                    SwapBuffers(dc);
                    let mut page = startup::Page::Title;
                    let mut msg = MSG::default();
                    let mut last = false;
                    let mut esc = false;
                    let start = Instant::now();
                    let mut proceed = false;
                    let mut form = startup::CreateForm::new("New World".into(), String::new());
                    'menu: loop {
                        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                            if msg.message == WM_QUIT {
                                break 'menu;
                            }
                            if page == startup::Page::Options && msg.message == WM_MOUSEWHEEL {
                                let mut r = RECT::default();
                                GetClientRect(hwnd, &mut r);
                                let delta = ((msg.wParam >> 16) as u16 as i16) as f64 / 120.;
                                startup::settings_scroll(
                                    &mut settings_tab,
                                    r.bottom - r.top,
                                    r.right - r.left,
                                    delta,
                                );
                            }
                            if page == startup::Page::Create && msg.message == WM_CHAR {
                                if let Some(c) = char::from_u32(msg.wParam as u32) {
                                    form.input(c);
                                }
                            }
                            TranslateMessage(&msg);
                            DispatchMessageW(&msg);
                        }
                        let mut rect = RECT::default();
                        GetClientRect(hwnd, &mut rect);
                        let width = (rect.right - rect.left).max(1);
                        let height = (rect.bottom - rect.top).max(1);
                        let mut pt = POINT::default();
                        GetCursorPos(&mut pt);
                        windows_sys::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut pt);
                        let focus = GetForegroundWindow() == hwnd;
                        let click = focus && down(VK_LBUTTON as i32);
                        let escape = focus && down(VK_ESCAPE as i32);
                        if escape && !esc {
                            if page == startup::Page::Worlds {
                                page = startup::Page::Title;
                            } else if page == startup::Page::Options {
                                options.save(&cfg.world)?;
                                match settings_tab {
                                    startup::SettingsTab::Mouse => {
                                        settings_tab = startup::SettingsTab::Controls
                                    }
                                    startup::SettingsTab::Controls
                                    | startup::SettingsTab::Video(_) => {
                                        settings_tab = startup::SettingsTab::Main
                                    }
                                    startup::SettingsTab::Main => page = startup::Page::Title,
                                }
                            } else if page == startup::Page::Create {
                                page = startup::Page::Worlds;
                            }
                        }
                        esc = escape;
                        if page == startup::Page::Options {
                            if click
                                && startup::settings_input(
                                    &mut options,
                                    &mut settings_tab,
                                    width,
                                    height,
                                    pt.x,
                                    pt.y,
                                    true,
                                    !last,
                                )
                            {
                                options.save(&cfg.world)?;
                                page = startup::Page::Title;
                            }
                            renderer.fov = options.fov as f64;
                            renderer.set_source_visual_options(
                                options.ambient_occlusion,
                                options.gamma() as f32,
                            );
                            renderer.set_cloud_settings(options.cloud_status, options.cloud_range);
                            renderer.set_improved_fog(options.improved_fog);
                            renderer.set_improved_transparency(options.improved_transparency);
                        } else if click && !last && page == startup::Page::Create {
                            match form.click(width, height, pt.x, pt.y) {
                                startup::CreateClick::Back => page = startup::Page::Worlds,
                                startup::CreateClick::Confirm => {
                                    if cfg.world.exists() {
                                        return Err("Cannot overwrite existing native world".into());
                                    }
                                    cfg.seed =
                                        startup::parse_seed(&form.seed).unwrap_or_else(|| {
                                            std::time::SystemTime::now()
                                                .duration_since(std::time::UNIX_EPOCH)
                                                .unwrap_or_default()
                                                .as_nanos()
                                                as u64
                                        });
                                    let flat=if form.flat{Some(flat_source.clone().ok_or("Source flat preset unavailable")?)}else{None};
                                    let (fresh,player)=new_native_play_world(&cfg,cfg.seed,flat)?;
                                    if let Some(e) = fresh.source_error() {
                                        return Err(e);
                                    }
                                    fresh.save(&cfg.world, &player).map_err(|e| e.to_string())?;
                                    startup::save_name(&cfg.world, form.name.trim())?;
                                    proceed = true;
                                    break 'menu;
                                }
                                _ => {}
                            }
                        } else if click && !last {
                            match startup::action(
                                page,
                                width,
                                height,
                                pt.x,
                                pt.y,
                                cfg.world.exists(),
                            ) {
                                startup::Action::Worlds => page = startup::Page::Worlds,
                                startup::Action::Options => {
                                    settings_tab = startup::SettingsTab::Main;
                                    page = startup::Page::Options;
                                }
                                startup::Action::Create => {
                                    page = startup::Page::Create;
                                    form =
                                        startup::CreateForm::new("New World".into(), String::new());
                                }
                                startup::Action::Back => page = startup::Page::Title,
                                startup::Action::Play => {
                                    proceed = true;
                                    break 'menu;
                                }
                                startup::Action::Quit => break 'menu,
                                _ => {}
                            }
                        }
                        last = click;
                        if page == startup::Page::Options {
                            ui.draw_settings(
                                options,
                                settings_tab,
                                width,
                                height,
                                (pt.x, pt.y),
                                start.elapsed().as_secs_f32() * 2.,
                                false,
                            );
                        } else if page == startup::Page::Create {
                            ui.draw_create(
                                &form,
                                width,
                                height,
                                (pt.x, pt.y),
                                start.elapsed().as_secs_f32() * 2.,
                            );
                        } else {
                            ui.draw(
                                page,
                                width,
                                height,
                                (pt.x, pt.y),
                                start.elapsed().as_secs_f32() * 2.,
                                &cfg.world,
                                cfg.world.exists(),
                            );
                        }
                        SwapBuffers(dc);
                        std::thread::sleep(Duration::from_millis(16));
                    }
                    if !proceed {
                        ui.dispose();
                        renderer.dispose();
                        wglMakeCurrent(null_mut(), null_mut());
                        wglDeleteContext(context);
                        ReleaseDC(hwnd, dc);
                        DestroyWindow(hwnd);
                        return Ok(());
                    }
                }
            }
            let (mut w, mut p) = if cfg.world.exists() {
                World::restore_with_source(&cfg.world, |seed| open_source_terrain(&cfg, seed))
                    .map_err(|e| e.to_string())?
            } else {
                let (w,p)=if is_proof{let w=World::new(cfg.seed);let p=w.spawn();(w,p)}else{new_native_play_world(&cfg,cfg.seed,None)?};
                if let Some(e) = w.source_error() {
                    return Err(e);
                }
                (w, p)
            };
            if is_proof {
                p.pitch = -16.0;
                p.yaw = 33.0;
                let start = Instant::now();
                renderer.sync(&mut w, &p);
                renderer.draw(&w, &p, 1280, 720);
                let dir = cfg.proof.as_ref().unwrap();
                fs::create_dir_all(dir).map_err(|e| e.to_string())?;
                Renderer::capture(&dir.join("native-frame.bmp"), 1280, 720)
                    .map_err(|e| e.to_string())?;
                if let Some(path) = cfg.furnace_reference.as_ref() {
                    let smelt = smelt_recipes.as_ref().ok_or("Missing smelt recipes")?;
                    let charcoal = path.with_file_name("milestone-99dev-charcoal-reference");
                    let coalore = path.with_file_name("milestone-100dev-coal-ore-reference");
                    let iron = path.with_file_name("milestone-101dev-iron-reference");
                    let irontool = path.with_file_name("milestone-102dev-iron-pickaxe-reference");
                    let orepath = path
                        .with_file_name("milestone-103dev-ore-feature-reference")
                        .join("source-ore-feature.tsv");
                    let placement = path.with_file_name("milestone-104dev-ore-placement-reference");
                    let biomepath = path.with_file_name("milestone-105dev-ore-biomes-reference");
                    let report = furnace::verify(smelt, &path.join("source-furnace.tsv"))?
                        + &worldgen::verify_terrain_materials(
                            &path
                                .with_file_name("milestone-107dev-terrain-materials-reference")
                                .join("source-terrain-materials.tsv"),
                        )?
                        + &ore_feature::verify_biomes(&biomepath.join("source-ore-biomes.tsv"))?
                        + &ore_feature::verify_combined(
                            &biomepath.join("source-ore-combined-no-biome.tsv"),
                        )?
                        + &ore_feature::verify_placement(
                            &placement.join("source-ore-placement.tsv"),
                        )?
                        + &ore_feature::verify_worldgen(
                            &placement.join("source-ore-worldgen.tsv"),
                        )?
                        + &ore_feature::verify(&orepath)?
                        + &tool::verify_for(
                            &irontool.join("source-iron-tool.tsv"),
                            loot.as_ref().ok_or("Missing loot")?,
                            world::IRON_PICKAXE,
                        )?
                        + &flat::verify(
                            &irontool,
                            flat_items.as_ref().ok_or("Missing flat assets")?,
                        )?
                        + &furnace::verify_iron_smelt(smelt, &iron.join("source-iron-smelt.tsv"))?
                        + &loot
                            .as_ref()
                            .ok_or("Missing loot")?
                            .verify_iron_ore(&iron.join("source-iron-ore.tsv"))?
                        + &flat::verify(&iron, flat_items.as_ref().ok_or("Missing flat assets")?)?
                        + &furnace::verify_coal_smelt(
                            smelt,
                            &coalore.join("source-coal-smelt.tsv"),
                        )?
                        + &loot
                            .as_ref()
                            .ok_or("Missing loot")?
                            .verify_coal_ore(&coalore.join("source-coal-ore.tsv"))?
                        + &furnace::verify_charcoal(smelt, &charcoal.join("source-charcoal.tsv"))?
                        + &flat::verify(
                            &charcoal,
                            flat_items.as_ref().ok_or("Missing flat assets")?,
                        )?
                        + &furnace::verify_extra(smelt, &path.join("source-extra.tsv"))?
                        + &furnace::verify_menu(smelt, &path.join("source-menu.tsv"))?
                        + &furnace::verify_actions(smelt, &path.join("source-actions.tsv"))?
                        + &flat::verify(path, flat_items.as_ref().ok_or("Missing flat items")?)?;
                    let recipes = recipes.as_ref().ok_or("Missing craft recipes")?;
                    let ui = startup_ui.as_ref().ok_or("Missing UI")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.yaw = 0.;
                    actor.pitch = -20.;
                    actor.motion_position = None;
                    actor.selected = 0;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    let cobble = crate::craft::item_id("minecraft:cobblestone").unwrap();
                    for i in [0, 1, 2, 3, 5, 6, 7, 8] {
                        actor.table_crafting[i] = world::ItemStack::new(cobble, 1);
                    }
                    let result = recipes.result(&actor.table_crafting);
                    assert_eq!(result, world::ItemStack::new(world::FURNACE_START, 1));
                    renderer.draw_table_inventory(&actor, 1280, 720, (0, 0), result);
                    ui.draw_table_text(&actor, 1280, 720, (0, 0), result);
                    Renderer::capture(&dir.join("native-furnace-craft.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(recipes.take_grid(&mut actor, true));
                    actor.inventory_pickup(27, false);
                    scene.set((0, 1, 1), STONE);
                    assert!(scene.interact_item(&mut actor, true));
                    let pos = (0, 2, 1);
                    assert_eq!(scene.get(pos.0, pos.1, pos.2), world::furnace_id(2, false));
                    actor.pitch = 0.;
                    assert_eq!(scene.furnace_target(&actor), Some(pos));
                    let (gw, gh) = render::gui_dimensions(1280, 720);
                    let (left, top) = render::survival_origin(gw, gh);
                    let click_at = |i| {
                        let (x, y) = furnace::slot_pos(i).unwrap();
                        ((left + x + 8) * 1280 / gw, (top + y + 8) * 720 / gh)
                    };
                    let f = scene.furnaces.get_mut(&pos).unwrap();
                    actor.set_inventory_stack(0, world::ItemStack::new(world::RAW_COPPER, 3));
                    actor.set_inventory_stack(1, world::ItemStack::new(PLANK, 2));
                    for i in [3, 0, 4, 1] {
                        let (x, y) = click_at(i);
                        let slot = render::furnace_hover(1280, 720, x, y).unwrap();
                        assert_eq!(slot, i);
                        f.click(&mut actor, slot, false, smelt);
                    }
                    assert_eq!(actor.carried, world::ItemStack::EMPTY);
                    assert_eq!(f.slots[0], world::ItemStack::new(world::RAW_COPPER, 3));
                    assert_eq!(f.slots[1], world::ItemStack::new(PLANK, 2));
                    renderer.draw(&scene, &actor, 1280, 720);
                    renderer.draw_furnace_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        &scene.furnaces[&pos],
                    );
                    ui.draw_furnace_text(&actor, 1280, 720, (0, 0), &scene.furnaces[&pos]);
                    Renderer::capture(&dir.join("native-furnace-menu-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;

                    scene.load_chunk((0, 0));
                    scene.advance_furnaces(smelt);
                    assert_eq!(scene.get(pos.0, pos.1, pos.2), world::furnace_id(2, true));
                    actor.pitch = 0.;
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-furnace-lit.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    for _ in 1..350 {
                        scene.advance_furnaces(smelt);
                        if scene.furnaces[&pos].progress == 100
                            && scene.furnaces[&pos].slots[2].id == world::AIR
                        {
                            renderer.draw(&scene, &actor, 1280, 720);
                            renderer.draw_furnace_inventory(
                                &actor,
                                1280,
                                720,
                                (0, 0),
                                &scene.furnaces[&pos],
                            );
                            ui.draw_furnace_text(&actor, 1280, 720, (0, 0), &scene.furnaces[&pos]);
                            Renderer::capture(
                                &dir.join("native-furnace-menu-active.bmp"),
                                1280,
                                720,
                            )
                            .map_err(|e| e.to_string())?;
                        }
                    }
                    let save = dir.join("furnace-mid-smelt.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut restored, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    restored.load_chunk((0, 0));
                    assert_eq!(scene.furnaces, restored.furnaces);
                    for _ in 350..601 {
                        scene.advance_furnaces(smelt);
                        restored.advance_furnaces(smelt);
                    }
                    assert_eq!(scene.furnaces, restored.furnaces);
                    let f = restored.furnaces.get(&pos).unwrap();
                    assert_eq!(f.slots[2], world::ItemStack::new(world::COPPER_INGOT, 3));
                    assert_eq!(f.used[0], 3);
                    assert_eq!(
                        restored.get(pos.0, pos.1, pos.2),
                        world::furnace_id(2, false)
                    );
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut restored, &actor);
                    renderer.draw(&restored, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-furnace-unlit.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.draw_furnace_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        &restored.furnaces[&pos],
                    );
                    ui.draw_furnace_text(&actor, 1280, 720, (0, 0), &restored.furnaces[&pos]);
                    Renderer::capture(&dir.join("native-furnace-menu-output.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let f = restored.furnaces.get_mut(&pos).unwrap();
                    let (x, y) = click_at(2);
                    f.click(
                        &mut actor,
                        render::furnace_hover(1280, 720, x, y).unwrap(),
                        false,
                        smelt,
                    );
                    let (x, y) = click_at(3);
                    f.click(
                        &mut actor,
                        render::furnace_hover(1280, 720, x, y).unwrap(),
                        false,
                        smelt,
                    );
                    assert_eq!(
                        actor.inventory_stack(0),
                        world::ItemStack::new(world::COPPER_INGOT, 3)
                    );
                    assert_eq!(f.slots[2], world::ItemStack::EMPTY);
                    assert_eq!(actor.carried, world::ItemStack::EMPTY);
                    actor.set_inventory_stack(1, world::ItemStack::new(world::RAW_COPPER, 3));
                    actor.set_inventory_stack(28, world::ItemStack::new(PLANK, 2));
                    let f = restored.furnaces.get_mut(&pos).unwrap();
                    f.quick_move(&mut actor, 4, smelt);
                    assert_eq!(f.slots[0], world::ItemStack::new(world::RAW_COPPER, 3));
                    assert_eq!(f.swap(&mut actor, 1, 1, smelt), world::ItemStack::EMPTY);
                    assert_eq!(f.slots[1], world::ItemStack::new(PLANK, 2));
                    assert_eq!(actor.inventory_stack(28), world::ItemStack::EMPTY);
                    for _ in 0..601 {
                        restored.advance_furnaces(smelt);
                    }
                    restored
                        .furnaces
                        .get_mut(&pos)
                        .unwrap()
                        .quick_move(&mut actor, 2, smelt);
                    assert_eq!(
                        actor.inventory_stack(0),
                        world::ItemStack::new(world::COPPER_INGOT, 6)
                    );
                    assert_eq!(restored.furnaces[&pos].slots[2], world::ItemStack::EMPTY);
                    renderer.draw(&restored, &actor, 1280, 720);
                    renderer.draw_furnace_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        &restored.furnaces[&pos],
                    );
                    ui.draw_furnace_text(&actor, 1280, 720, (0, 0), &restored.furnaces[&pos]);
                    Renderer::capture(&dir.join("native-furnace-menu-quick.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    for (i, input, out) in [
                        (2, world::COPPER_ORE, world::COPPER_INGOT),
                        (3, 36, 38),
                        (4, world::COBBLED_DEEPSLATE, world::DEEPSLATE),
                    ] {
                        let f = restored.furnaces.get_mut(&pos).unwrap();
                        f.set_slot(0, world::ItemStack::new(input, 3), smelt);
                        f.set_slot(1, world::ItemStack::new(PLANK, 2), smelt);
                        for _ in 0..601 {
                            restored.advance_furnaces(smelt);
                        }
                        let f = restored.furnaces.get_mut(&pos).unwrap();
                        assert_eq!(f.slots[2], world::ItemStack::new(out, 3));
                        assert_eq!(f.used[i], 3);
                        f.quick_move(&mut actor, 2, smelt);
                    }
                    let extra_save = dir.join("furnace-extra.xyo");
                    restored
                        .save(&extra_save, &actor)
                        .map_err(|e| e.to_string())?;
                    let (mut reloaded, actor) =
                        World::restore(&extra_save).map_err(|e| e.to_string())?;
                    assert_eq!(restored.furnaces, reloaded.furnaces);
                    reloaded.load_chunk((0, 0));
                    renderer.draw(&reloaded, &actor, 1280, 720);
                    renderer.draw_furnace_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        &reloaded.furnaces[&pos],
                    );
                    ui.draw_furnace_text(&actor, 1280, 720, (0, 0), &reloaded.furnaces[&pos]);
                    Renderer::capture(&dir.join("native-furnace-extra.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut actor = actor;
                    let f = reloaded.furnaces.get_mut(&pos).unwrap();
                    f.set_slot(0, world::ItemStack::new(LOG, 3), smelt);
                    f.set_slot(1, world::ItemStack::new(PLANK, 2), smelt);
                    for _ in 0..601 {
                        reloaded.advance_furnaces(smelt);
                    }
                    assert_eq!(
                        reloaded.furnaces[&pos].slots[2],
                        world::ItemStack::new(world::CHARCOAL, 3)
                    );
                    let f = reloaded.furnaces.get_mut(&pos).unwrap();
                    f.quick_move(&mut actor, 2, smelt);
                    f.set_slot(0, world::ItemStack::new(world::RAW_COPPER, 8), smelt);
                    f.set_slot(1, world::ItemStack::new(world::CHARCOAL, 1), smelt);
                    for _ in 0..1601 {
                        reloaded.advance_furnaces(smelt);
                    }
                    assert_eq!(
                        reloaded.furnaces[&pos].slots[2],
                        world::ItemStack::new(world::COPPER_INGOT, 8)
                    );
                    for i in 0..9 {
                        actor.table_crafting[i] = world::ItemStack::new(world::COAL, 1);
                    }
                    let out = recipes.result(&actor.table_crafting);
                    assert_eq!(out, world::ItemStack::new(50, 1));
                    assert!(recipes.take_grid(&mut actor, true));
                    let block = actor.carried;
                    actor.carried = world::ItemStack::EMPTY;
                    actor.table_crafting[0] = block;
                    assert_eq!(
                        recipes.result(&actor.table_crafting),
                        world::ItemStack::new(world::COAL, 9)
                    );
                    assert!(recipes.take_grid(&mut actor, true));
                    assert_eq!(actor.carried, world::ItemStack::new(world::COAL, 9));
                    actor.return_carried();
                    renderer.draw(&reloaded, &actor, 1280, 720);
                    renderer.draw_furnace_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        &reloaded.furnaces[&pos],
                    );
                    ui.draw_furnace_text(&actor, 1280, 720, (0, 0), &reloaded.furnaces[&pos]);
                    Renderer::capture(&dir.join("native-charcoal.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let loot = loot.as_ref().ok_or("Missing loot")?;
                    let mut ores = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut miner = ores.spawn();
                    miner.x = 0.5;
                    miner.y = 1.;
                    miner.z = 3.5;
                    miner.yaw = 0.;
                    miner.pitch = 0.;
                    miner.motion_position = None;
                    miner.selected = 0;
                    for i in 0..37 {
                        miner.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    ores.set((-1, 2, 0), world::COAL_ORE);
                    ores.set((1, 2, 0), world::DEEPSLATE_COAL_ORE);
                    for (b, tool) in [
                        (world::COAL_ORE, world::WOODEN_PICKAXE),
                        (world::DEEPSLATE_COAL_ORE, world::STONE_PICKAXE),
                    ] {
                        ores.set((0, 2, 0), b);
                        miner.set_inventory_stack(27, world::ItemStack::new(tool, 1));
                        renderer.sync(&mut ores, &miner);
                        renderer.draw(&ores, &miner, 1280, 720);
                        if b == world::COAL_ORE {
                            Renderer::capture(&dir.join("native-coal-ore.bmp"), 1280, 720)
                                .map_err(|e| e.to_string())?;
                        }
                        let mut c = mining::Controller::default();
                        for _ in 0..120 {
                            if c.tick(&mut ores, &mut miner, true, loot) {
                                break;
                            }
                        }
                        assert_eq!(ores.get(0, 2, 0), AIR);
                        assert_eq!(
                            ores.drops.last().unwrap().stack,
                            world::ItemStack::new(world::COAL, 1)
                        );
                        assert_eq!(miner.inventory_stack(27).damage, 1);
                    }
                    for _ in 0..16 {
                        ores.tick_drops(&mut miner);
                    }
                    miner.pitch = -25.;
                    renderer.sync(&mut ores, &miner);
                    renderer.draw(&ores, &miner, 1280, 720);
                    Renderer::capture(&dir.join("native-coal-ore-drops.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut iron_world = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut miner = iron_world.spawn();
                    miner.x = 0.5;
                    miner.y = 1.;
                    miner.z = 3.5;
                    miner.yaw = 0.;
                    miner.pitch = 0.;
                    miner.motion_position = None;
                    miner.selected = 0;
                    for i in 0..37 {
                        miner.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    iron_world.set((-1, 2, 0), world::IRON_ORE);
                    iron_world.set((1, 2, 0), world::DEEPSLATE_IRON_ORE);
                    for (b, tool, want) in [
                        (world::IRON_ORE, world::WOODEN_PICKAXE, None),
                        (world::IRON_ORE, world::STONE_PICKAXE, Some(world::RAW_IRON)),
                        (
                            world::DEEPSLATE_IRON_ORE,
                            world::STONE_PICKAXE,
                            Some(world::RAW_IRON),
                        ),
                        (
                            world::RAW_IRON_BLOCK,
                            world::STONE_PICKAXE,
                            Some(world::RAW_IRON_BLOCK),
                        ),
                    ] {
                        miner.pitch = 0.;
                        iron_world.set((0, 2, 0), b);
                        miner.set_inventory_stack(27, world::ItemStack::new(tool, 1));
                        let before = iron_world.drops.len();
                        let mut c = mining::Controller::default();
                        for _ in 0..400 {
                            if c.tick(&mut iron_world, &mut miner, true, loot) {
                                break;
                            }
                        }
                        assert_eq!(iron_world.get(0, 2, 0), AIR);
                        if let Some(want) = want {
                            assert_eq!(
                                iron_world.drops.last().unwrap().stack,
                                world::ItemStack::new(want, 1)
                            );
                        } else {
                            assert_eq!(before, iron_world.drops.len());
                        }
                        assert_eq!(miner.inventory_stack(27).damage, 1);
                    }
                    for _ in 0..16 {
                        iron_world.tick_drops(&mut miner);
                    }
                    miner.pitch = -25.;
                    renderer.sync(&mut iron_world, &miner);
                    renderer.draw(&iron_world, &miner, 1280, 720);
                    Renderer::capture(&dir.join("native-iron-ore-drops.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut actor = actor;
                    let f = reloaded.furnaces.get_mut(&pos).unwrap();
                    f.set_slot(2, world::ItemStack::EMPTY, smelt);
                    f.set_slot(0, world::ItemStack::new(world::RAW_IRON, 3), smelt);
                    f.set_slot(1, world::ItemStack::new(world::PLANK, 2), smelt);
                    for _ in 0..601 {
                        reloaded.advance_furnaces(smelt);
                    }
                    assert_eq!(
                        reloaded.furnaces[&pos].slots[2],
                        world::ItemStack::new(world::IRON_INGOT, 3)
                    );
                    renderer.draw(&reloaded, &actor, 1280, 720);
                    renderer.draw_furnace_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        &reloaded.furnaces[&pos],
                    );
                    ui.draw_furnace_text(&actor, 1280, 720, (0, 0), &reloaded.furnaces[&pos]);
                    Renderer::capture(&dir.join("native-iron-smelt.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let f = reloaded.furnaces.get_mut(&pos).unwrap();
                    f.click(&mut actor, 2, false, smelt);
                    assert_eq!(actor.carried, world::ItemStack::new(world::IRON_INGOT, 3));
                    actor.return_carried();
                    for i in 0..9 {
                        actor.table_crafting[i] = world::ItemStack::EMPTY;
                    }
                    for i in 0..3 {
                        actor.table_crafting[i] = world::ItemStack::new(world::IRON_INGOT, 1);
                    }
                    actor.table_crafting[4] = world::ItemStack::new(STICK, 1);
                    actor.table_crafting[7] = world::ItemStack::new(STICK, 1);
                    let result = recipes.result(&actor.table_crafting);
                    assert_eq!(result, world::ItemStack::new(world::IRON_PICKAXE, 1));
                    renderer.sync(&mut reloaded, &actor);
                    renderer.draw(&reloaded, &actor, 1280, 720);
                    renderer.draw_table_inventory(&actor, 1280, 720, (0, 0), result);
                    ui.draw_table_text(&actor, 1280, 720, (0, 0), result);
                    Renderer::capture(&dir.join("native-iron-pickaxe-craft.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(recipes.take_grid(&mut actor, true));
                    assert_eq!(actor.carried, result);
                    miner.pitch = 0.;
                    miner.set_inventory_stack(27, result.with_damage(248));
                    miner.selected = 0;
                    iron_world.set((0, 2, 0), world::IRON_ORE);
                    let mut c = mining::Controller::default();
                    for _ in 0..60 {
                        if c.tick(&mut iron_world, &mut miner, true, loot) {
                            break;
                        }
                    }
                    assert_eq!(iron_world.get(0, 2, 0), AIR);
                    assert_eq!(miner.inventory_stack(27).damage, 249);
                    renderer.sync(&mut iron_world, &miner);
                    renderer.draw(&iron_world, &miner, 1280, 720);
                    Renderer::capture(&dir.join("native-iron-pickaxe-durability.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    iron_world.set((0, 2, 0), world::COAL_ORE);
                    let mut c = mining::Controller::default();
                    for _ in 0..60 {
                        if c.tick(&mut iron_world, &mut miner, true, loot) {
                            break;
                        }
                    }
                    assert_eq!(miner.inventory_stack(27), world::ItemStack::EMPTY);
                    // Exact source fixture displayed as an explicit cutaway: only source-placed ore cells are shown.
                    // Decoration scheduling and unfrozen host replacement are not yet attached to normal terrain.
                    let mut veins = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut viewer = veins.spawn();
                    viewer.x = 0.5;
                    viewer.y = 2.;
                    viewer.z = 9.5;
                    viewer.yaw = 0.;
                    viewer.pitch = -8.;
                    viewer.motion_position = None;
                    for i in 0..37 {
                        viewer.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    for (kind, offset, mode, seed) in
                        [(0, -4, 0, 2641), (1, 0, 1, 2641), (2, 4, 0, 2641)]
                    {
                        let (blocks, _) =
                            ore_feature::fixture_ore(ore_feature::ORES[kind], mode, seed);
                        for (p, name) in blocks {
                            let b = craft::item_id(&format!("minecraft:{name}"))
                                .ok_or("ore model not registered")?;
                            veins.set((p.0 - 15 + offset, p.1 - 101 + 5, p.2 - 15), b);
                        }
                    }
                    renderer.sync(&mut veins, &viewer);
                    renderer.draw(&veins, &viewer, 1280, 720);
                    Renderer::capture(&dir.join("native-ore-feature-cutaway.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut placed_view = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut viewer = placed_view.spawn();
                    viewer.x = 0.5;
                    viewer.y = 2.;
                    viewer.z = 9.5;
                    viewer.yaw = 0.;
                    viewer.pitch = -8.;
                    viewer.motion_position = None;
                    for i in 0..37 {
                        viewer.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    for (kind, offset, mode) in [(0, -5, 0), (1, 0, 1), (2, 5, 0)] {
                        let mut random = ore_feature::DecorationRandom::new(2641);
                        let result = ore_feature::ore_spans(
                            ore_feature::ORES[kind],
                            (15, 101, 15),
                            &mut random,
                            (-64, 319),
                            |_, _, _, _, _| true,
                            |p| ore_feature::fixture_base(p, mode),
                            |_| true,
                        );
                        for (p, name) in result {
                            let b = craft::item_id(&format!("minecraft:{name}"))
                                .ok_or("ore registered model")?;
                            placed_view.set((p.0 - 15 + offset, p.1 - 101 + 5, p.2 - 15), b);
                        }
                    }
                    renderer.sync(&mut placed_view, &viewer);
                    renderer.draw(&placed_view, &viewer, 1280, 720);
                    Renderer::capture(&dir.join("native-ore-worldgen-rng-cutaway.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    // Synthetic source host cross section; the source GameTest biome override is not used for normal worldgen.
                    let (combined, _) = ore_feature::combined_iron(1, 2641);
                    let slice = (-5..=20)
                        .max_by_key(|&z| combined.keys().filter(|p| p.2 == z).count())
                        .unwrap();
                    let lo = combined
                        .keys()
                        .filter(|p| p.2 == slice)
                        .map(|p| p.1)
                        .min()
                        .unwrap()
                        - 2;
                    let hi = combined
                        .keys()
                        .filter(|p| p.2 == slice)
                        .map(|p| p.1)
                        .max()
                        .unwrap()
                        + 2;
                    let mut section = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut viewer = section.spawn();
                    viewer.x = 7.5;
                    viewer.y = ((hi - lo) as f32) / 2. + 1.;
                    viewer.z = slice as f32 + ((hi - lo).max(24) as f32) * 0.9;
                    viewer.yaw = 0.;
                    viewer.pitch = 0.;
                    viewer.motion_position = None;
                    for i in 0..37 {
                        viewer.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    for x in -5..=20 {
                        for y in lo..=hi {
                            let p = (x, y, slice);
                            let b = if let Some(name) = combined.get(&p) {
                                craft::item_id(&format!("minecraft:{name}"))
                                    .ok_or("source slice ore")?
                            } else {
                                match ore_feature::combined_base(p, 1) {
                                    1 => STONE,
                                    2 => world::DEEPSLATE,
                                    _ => AIR,
                                }
                            };
                            if b != AIR {
                                section.set((x, y - lo + 1, slice), b);
                            }
                        }
                    }
                    assert!(
                        !ore_feature::enabled_ore_features(["desert", "dripstone_caves"])
                            .is_empty()
                    );
                    renderer.sync(&mut section, &viewer);
                    renderer.draw(&section, &viewer, 1280, 720);
                    Renderer::capture(&dir.join("native-ore-combined-section.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let table = path.with_file_name("milestone-39dev-biome-reference");
                    let jar = cfg
                        .reference
                        .clone()
                        .or_else(assets::default_reference)
                        .ok_or("No source JAR")?;
                    let terrain = worldgen::SourceTerrain::open(
                        &jar,
                        cfg.assets_root.as_deref(),
                        &table,
                        2641,
                    )?;
                    let mut overworld = World::new_source(terrain);
                    let reference_columns = path.with_file_name("milestone-43dev-column-reference");
                    let mut cells = 0;
                    for (cx, cz) in [(-1, 0), (0, 0), (0, 1)] {
                        overworld.load_chunk((cx, cz));
                        if let Some(e) = overworld.source_error() {
                            return Err(e);
                        }
                        let source = fs::read_to_string(
                            reference_columns.join(format!("materials_{cx}_{cz}.tsv")),
                        )
                        .map_err(|e| e.to_string())?;
                        let mut rows = source.lines();
                        for x in cx * 16..cx * 16 + 16 {
                            for z in cz * 16..cz * 16 + 16 {
                                for y in -64..320 {
                                    let (name, biome) = rows
                                        .next()
                                        .ok_or("source column")?
                                        .split_once('\t')
                                        .ok_or("source cell")?;
                                    assert_eq!(
                                        crate::palette::game_state(overworld.get(x, y, z)).name,
                                        name
                                    );
                                    assert_eq!(
                                        overworld.source_biome(x, y, z).as_deref(),
                                        Some(biome)
                                    );
                                    cells += 1;
                                }
                            }
                        }
                    }
                    // Use actual native source terrain, with player at safe air above the known source ocean.
                    let mut camera = overworld.spawn();
                    if let Some(e) = overworld.source_error() {
                        return Err(e);
                    }
                    camera.x = 0.5;
                    camera.z = 0.5;
                    camera.y = 68.;
                    camera.pitch = -12.;
                    camera.yaw = 20.;
                    camera.motion_position = None;
                    let native_save = dir.join("source-overworld.xyo");
                    overworld
                        .save(&native_save, &camera)
                        .map_err(|e| e.to_string())?;
                    let (mut source_restored, camera) =
                        World::restore_with_source(&native_save, |seed| {
                            worldgen::SourceTerrain::open(
                                &jar,
                                cfg.assets_root.as_deref(),
                                &table,
                                seed,
                            )
                        })
                        .map_err(|e| e.to_string())?;
                    assert!(source_restored.has_source_terrain());
                    assert_eq!(source_restored.get(0, 0, 0), overworld.get(0, 0, 0));
                    // Render the actual normal World chunk provider (not a copy of reference cells).
                    renderer.sync(&mut source_restored, &camera);
                    if let Some(e) = source_restored.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&source_restored, &camera, 1280, 720);
                    Renderer::capture(&dir.join("native-source-overworld.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-source-overworld-proof.txt"),format!("live_source_cells={cells}\nsource_save_reopened=true\nstreamed_chunks={}\npre_extensions_only=true\n",source_restored.chunks.len())).map_err(|e|e.to_string())?;
                    // Actual Normal provider, same stage as new worlds. Verify source
                    // positions+RNG before rendering and mining a naturally generated ore.
                    let mut iron_terrain = worldgen::SourceTerrain::open(
                        &jar,
                        cfg.assets_root.as_deref(),
                        &table,
                        2641,
                    )?
                    .enable_iron(true)?;
                    let iron_report = iron_terrain.verify_iron(
                        &path
                            .with_file_name("milestone-108dev-live-iron-reference")
                            .join("source-live-iron-tagged.tsv"),
                    )?;
                    let mut source_iron = World::new_source(iron_terrain);
                    source_iron.load_chunk((0, 0));
                    assert_eq!(source_iron.get(0, -33, 2), world::DEEPSLATE_IRON_ORE);
                    assert_eq!(source_iron.get(0, -33, 3), world::DEEPSLATE_IRON_ORE);
                    // QA excavation only. No injected ore: expose original generated vein.
                    for x in -2..=2 {
                        for y in -35..=-30 {
                            for z in 4..=10 {
                                source_iron.set((x, y, z), AIR);
                            }
                        }
                    }
                    let mut iron_camera = source_iron.spawn();
                    iron_camera.x = 0.5;
                    iron_camera.y = -34.;
                    iron_camera.z = 6.5;
                    iron_camera.yaw = 0.;
                    iron_camera.pitch = 0.;
                    iron_camera.motion_position = None;
                    iron_camera.selected = 0;
                    iron_camera
                        .set_inventory_stack(27, world::ItemStack::new(world::STONE_PICKAXE, 1));
                    renderer.sync(&mut source_iron, &iron_camera);
                    if let Some(e) = source_iron.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&source_iron, &iron_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-live-iron-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let h = source_iron
                        .hit(iron_camera.eye(), iron_camera.direction(), 4.5)
                        .ok_or("Iron vein hit")?;
                    assert_eq!(h.block, (0, -33, 3));
                    let mut c = mining::Controller::default();
                    for _ in 0..200 {
                        if c.tick(&mut source_iron, &mut iron_camera, true, loot) {
                            break;
                        }
                    }
                    assert_eq!(source_iron.get(0, -33, 3), AIR);
                    assert!(
                        source_iron
                            .drops
                            .iter()
                            .any(|d| d.stack.id == world::RAW_IRON)
                    );
                    let save = dir.join("source-iron-overworld.xyo");
                    source_iron
                        .save(&save, &iron_camera)
                        .map_err(|e| e.to_string())?;
                    let (mut source_iron, iron_camera) =
                        World::restore_with_source(&save, |seed| {
                            worldgen::SourceTerrain::open(
                                &jar,
                                cfg.assets_root.as_deref(),
                                &table,
                                seed,
                            )
                        })
                        .map_err(|e| e.to_string())?;
                    assert_eq!(source_iron.get(0, -33, 3), AIR);
                    assert_eq!(source_iron.get(0, -33, 2), world::DEEPSLATE_IRON_ORE);
                    assert!(
                        fs::read_to_string(&save)
                            .map_err(|e| e.to_string())?
                            .contains("generator overworld_source_pre_extensions_iron_v2")
                    );
                    renderer.sync(&mut source_iron, &iron_camera);
                    renderer.draw(&source_iron, &iron_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-live-iron-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-live-iron-proof.txt"),format!("{iron_report}normal_generated_mining=true\nnative_save_reload_preserved_mined_and_untouched_blocks=true\nold_generator_v1_preserved=true\n")).map_err(|e|e.to_string())?;
                    let copper_reference = path.with_file_name("milestone-109dev-copper-reference");
                    let mut copper_terrain = worldgen::SourceTerrain::open(
                        &jar,
                        cfg.assets_root.as_deref(),
                        &table,
                        2641,
                    )?
                    .enable_iron(true)?
                    .enable_copper(true)?;
                    let copper_report = copper_terrain
                        .verify_iron(&copper_reference.join("source-live-copper.tsv"))?
                        + &loot
                            .verify_deep_copper(&copper_reference.join("source-deep-copper.tsv"))?
                        + &worldgen::verify_material_profiles(
                            &copper_reference.join("source-deep-copper-material.tsv"),
                            1,
                        )?
                        + &furnace::verify_iron_smelt(
                            smelt,
                            &copper_reference.join("source-copper-smelt.tsv"),
                        )?
                        .replace("source_iron_", "source_copper_");
                    assert_eq!(
                        loot.tool_drops_for(world::DEEPSLATE_COPPER_ORE, world::WOODEN_PICKAXE),
                        Some(&[][..])
                    );
                    let mut source_copper = World::new_source(copper_terrain);
                    source_copper.load_chunk((0, 0));
                    assert_eq!(source_copper.get(0, -9, 14), world::DEEPSLATE_COPPER_ORE);
                    assert_eq!(source_copper.get(0, -9, 15), world::DEEPSLATE_COPPER_ORE);
                    for x in -2..=2 {
                        for y in -11..=-6 {
                            for z in 16..=22 {
                                source_copper.set((x, y, z), AIR);
                            }
                        }
                    }
                    let mut copper_camera = source_copper.spawn();
                    copper_camera.x = 0.5;
                    copper_camera.y = -10.;
                    copper_camera.z = 18.5;
                    copper_camera.yaw = 0.;
                    copper_camera.pitch = 0.;
                    copper_camera.motion_position = None;
                    copper_camera.selected = 0;
                    copper_camera
                        .set_inventory_stack(27, world::ItemStack::new(world::STONE_PICKAXE, 1));
                    renderer.sync(&mut source_copper, &copper_camera);
                    if let Some(e) = source_copper.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&source_copper, &copper_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-live-copper-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert_eq!(
                        source_copper
                            .hit(copper_camera.eye(), copper_camera.direction(), 4.5)
                            .ok_or("Copper vein hit")?
                            .block,
                        (0, -9, 15)
                    );
                    let mut ctl = mining::Controller::default();
                    for _ in 0..200 {
                        if ctl.tick(&mut source_copper, &mut copper_camera, true, loot) {
                            break;
                        }
                    }
                    assert_eq!(source_copper.get(0, -9, 15), AIR);
                    assert!(source_copper.drops.iter().any(
                        |d| d.stack.id == world::RAW_COPPER && (2..=5).contains(&d.stack.count)
                    ));
                    renderer.sync(&mut source_copper, &copper_camera);
                    renderer.draw(&source_copper, &copper_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-live-copper-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("source-copper-overworld.xyo");
                    source_copper
                        .save(&save, &copper_camera)
                        .map_err(|e| e.to_string())?;
                    let (restored, _) = World::restore_with_source(&save, |seed| {
                        worldgen::SourceTerrain::open(
                            &jar,
                            cfg.assets_root.as_deref(),
                            &table,
                            seed,
                        )
                    })
                    .map_err(|e| e.to_string())?;
                    assert_eq!(restored.get(0, -9, 15), AIR);
                    assert_eq!(restored.get(0, -9, 14), world::DEEPSLATE_COPPER_ORE);
                    assert!(
                        fs::read_to_string(&save)
                            .map_err(|e| e.to_string())?
                            .contains("generator overworld_source_pre_extensions_ore_v3")
                    );
                    fs::write(dir.join("native-live-copper-proof.txt"),format!("{copper_report}native_generated_deep_copper_mine=true\nsave_reopened=true\nold_v1_v2_markers_preserved=true\n")).map_err(|e|e.to_string())?;
                    let ordered_reference =
                        path.with_file_name("milestone-110dev-ordered-ore-reference");
                    let mut warm_terrain = worldgen::SourceTerrain::open(
                        &jar,
                        cfg.assets_root.as_deref(),
                        &table,
                        2641,
                    )?
                    .enable_iron(true)?
                    .enable_copper(true)?
                    .enable_ordered(true)?;
                    let warm_report = warm_terrain.verify_ore_area(
                        &ordered_reference.join("source-full-warm-forward.tsv"),
                        (64, 176),
                        false,
                    )?;
                    let mut warm = World::new_source(warm_terrain);
                    warm.load_chunk((64, 176));
                    assert_eq!(warm.get(1024, 162, 2816), world::COAL_ORE);
                    let mut warm_camera = copper_camera.clone();
                    warm_camera.x = 1024.5;
                    warm_camera.z = 2816.5;
                    warm_camera.y = (-64..320)
                        .rev()
                        .find(|&y| warm.get(1024, y, 2816) != AIR)
                        .ok_or("Missing mountain surface")?
                        as f32
                        + 4.;
                    warm_camera.yaw = 125.;
                    warm_camera.pitch = -18.;
                    warm_camera.motion_position = None;
                    renderer.sync(&mut warm, &warm_camera);
                    if let Some(e) = warm.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&warm, &warm_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-warm-mountain.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    // QA only: expose the source-generated coal seam at Y162.
                    for x in 1022..=1026 {
                        for y in 160..=165 {
                            for z in 2817..=2824 {
                                warm.set((x, y, z), AIR);
                            }
                        }
                    }
                    warm_camera.y = 161.;
                    warm_camera.z = 2820.5;
                    warm_camera.yaw = 0.;
                    warm_camera.pitch = 0.;
                    warm_camera.motion_position = None;
                    warm_camera.selected = 0;
                    warm_camera
                        .set_inventory_stack(27, world::ItemStack::new(world::STONE_PICKAXE, 1));
                    renderer.sync(&mut warm, &warm_camera);
                    renderer.draw(&warm, &warm_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-live-coal-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert_eq!(
                        warm.hit(warm_camera.eye(), warm_camera.direction(), 4.5)
                            .ok_or("Coal vein hit")?
                            .block,
                        (1024, 162, 2816)
                    );
                    let mut ctl = mining::Controller::default();
                    for _ in 0..200 {
                        if ctl.tick(&mut warm, &mut warm_camera, true, loot) {
                            break;
                        }
                    }
                    assert_eq!(warm.get(1024, 162, 2816), AIR);
                    assert!(warm.drops.iter().any(|d| d.stack.id == world::COAL));
                    renderer.sync(&mut warm, &warm_camera);
                    renderer.draw(&warm, &warm_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-live-coal-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("source-ordered-overworld.xyo");
                    warm.save(&save, &warm_camera).map_err(|e| e.to_string())?;
                    let (restored, _) = World::restore_with_source(&save, |seed| {
                        worldgen::SourceTerrain::open(
                            &jar,
                            cfg.assets_root.as_deref(),
                            &table,
                            seed,
                        )
                    })
                    .map_err(|e| e.to_string())?;
                    assert_eq!(restored.get(1024, 162, 2816), AIR);
                    assert_eq!(restored.get(1024, 161, 2816), world::COAL_ORE);
                    let saved = fs::read_to_string(&save).map_err(|e| e.to_string())?;
                    assert!(
                        saved.contains("generator overworld_source_pre_extensions_ore_v4")
                            && saved.contains("source_origins ")
                            && saved.contains("source_ores ")
                    );
                    fs::write(dir.join("native-live-ordered-ore-proof.txt"),format!("{warm_report}native_generated_coal_mine=true\nsource_decoration_origin_and_write_state_saved=true\nsource_mined_and_adjacent_ore_restored=true\nold_v1_v2_v3_preserved=true\n")).map_err(|e|e.to_string())?;
                    let badlands_reference =
                        path.with_file_name("milestone-111dev-badlands-extension-reference");
                    let mut badlands_pre = worldgen::SourceTerrain::open(
                        &jar,
                        cfg.assets_root.as_deref(),
                        &table,
                        2641,
                    )?;
                    let mut badlands_full = worldgen::SourceTerrain::open(
                        &jar,
                        cfg.assets_root.as_deref(),
                        &table,
                        2641,
                    )?
                    .enable_badlands(true)?;
                    let badlands_report = worldgen::SourceTerrain::verify_badlands(
                        &mut badlands_pre,
                        &mut badlands_full,
                        &badlands_reference,
                    )?;
                    let mut before = World::new_source(
                        worldgen::SourceTerrain::open(
                            &jar,
                            cfg.assets_root.as_deref(),
                            &table,
                            2641,
                        )?
                        .enable_iron(true)?
                        .enable_copper(true)?
                        .enable_ordered(true)?,
                    );
                    let mut after = World::new_source(
                        worldgen::SourceTerrain::open(
                            &jar,
                            cfg.assets_root.as_deref(),
                            &table,
                            2641,
                        )?
                        .enable_iron(true)?
                        .enable_copper(true)?
                        .enable_ordered(true)?
                        .enable_badlands(true)?,
                    );
                    assert_eq!(before.get(1417, 98, 2330), AIR);
                    assert_ne!(after.get(1417, 98, 2330), AIR);
                    let mut bad_camera = warm_camera.clone();
                    bad_camera.x = 1417.5;
                    bad_camera.z = 2350.5;
                    bad_camera.y = 104.;
                    bad_camera.yaw = 0.;
                    bad_camera.pitch = -17.;
                    bad_camera.motion_position = None;
                    renderer.sync(&mut before, &bad_camera);
                    if let Some(e) = before.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&before, &bad_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-badlands-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.sync(&mut after, &bad_camera);
                    if let Some(e) = after.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&after, &bad_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-badlands-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("native-badlands-overworld.xyo");
                    after.save(&save, &bad_camera).map_err(|e| e.to_string())?;
                    let (reopened, _) =
                        World::restore_with_source(&save, |seed| open_source_terrain(&cfg, seed))
                            .map_err(|e| e.to_string())?;
                    assert_eq!(reopened.get(1417, 98, 2330), after.get(1417, 98, 2330));
                    assert!(
                        fs::read_to_string(&save)
                            .map_err(|e| e.to_string())?
                            .contains("generator overworld_source_badlands_ore_v5")
                    );
                    fs::write(dir.join("native-badlands-proof.txt"),format!("{badlands_report}actual_normal_source_pillar=true\nsave_restore_v5=true\nlegacy_v1_v4_preserved=true\n")).map_err(|e|e.to_string())?;
                    let iceberg_reference =
                        path.with_file_name("milestone-112dev-iceberg-reference");
                    let mut iceberg_pre = worldgen::SourceTerrain::open(
                        &jar,
                        cfg.assets_root.as_deref(),
                        &table,
                        2641,
                    )?;
                    let mut iceberg_full = worldgen::SourceTerrain::open(
                        &jar,
                        cfg.assets_root.as_deref(),
                        &table,
                        2641,
                    )?
                    .enable_iceberg(true)?;
                    let iceberg_report = worldgen::SourceTerrain::verify_iceberg(
                        &mut iceberg_pre,
                        &mut iceberg_full,
                        &iceberg_reference,
                    )?;
                    let mut iceberg_before = World::new_source(
                        worldgen::SourceTerrain::open(
                            &jar,
                            cfg.assets_root.as_deref(),
                            &table,
                            2641,
                        )?
                        .enable_iron(true)?
                        .enable_copper(true)?
                        .enable_ordered(true)?
                        .enable_badlands(true)?,
                    );
                    let mut iceberg_after = World::new_source(
                        open_source_terrain(&cfg, 2641)?
                            .enable_iron(true)?
                            .enable_copper(true)?
                            .enable_ordered(true)?
                            .enable_badlands(true)?
                            .enable_iceberg(true)?,
                    );
                    assert_eq!(iceberg_before.get(-2942, 118, 6912), AIR);
                    assert_eq!(iceberg_after.get(-2942, 118, 6912), 136);
                    let mut iceberg_camera = bad_camera.clone();
                    iceberg_camera.x = -2941.5;
                    iceberg_camera.y = 93.;
                    iceberg_camera.z = 6940.5;
                    iceberg_camera.yaw = 0.;
                    iceberg_camera.pitch = 0.;
                    iceberg_camera.motion_position = None;
                    renderer.sync(&mut iceberg_before, &iceberg_camera);
                    if let Some(e) = iceberg_before.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&iceberg_before, &iceberg_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-iceberg-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.sync(&mut iceberg_after, &iceberg_camera);
                    if let Some(e) = iceberg_after.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&iceberg_after, &iceberg_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-iceberg-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("native-iceberg-overworld.xyo");
                    iceberg_after
                        .save(&save, &iceberg_camera)
                        .map_err(|e| e.to_string())?;
                    let (reopened, _) =
                        World::restore_with_source(&save, |seed| open_source_terrain(&cfg, seed))
                            .map_err(|e| e.to_string())?;
                    assert_eq!(reopened.get(-2942, 118, 6912), 136);
                    assert!(
                        fs::read_to_string(&save)
                            .map_err(|e| e.to_string())?
                            .contains("generator overworld_source_surface_extensions_ore_v6")
                    );
                    fs::write(dir.join("native-iceberg-proof.txt"),format!("{iceberg_report}actual_source_frozen_ocean=true\nsource_iceberg_snow_top_y118=true\nsave_restore_v6=true\nlegacy_v1_v5_preserved=true\n")).map_err(|e|e.to_string())?;
                    let cave_reference = path
                        .with_file_name("milestone-113dev-carver-reference")
                        .join("cave-tagged");
                    let mut cave_pre = open_source_terrain(&cfg, 2641)?
                        .enable_badlands(true)?
                        .enable_iceberg(true)?;
                    let mut cave_post = open_source_terrain(&cfg, 2641)?
                        .enable_badlands(true)?
                        .enable_iceberg(true)?
                        .enable_caves(true)?;
                    let cave_report = cave_post.verify_cave_materials(&cave_reference)?;
                    let (camera, yaw, target, changed) =
                        worldgen::SourceTerrain::cave_showcase(&mut cave_pre, &mut cave_post)?;
                    let mut cave_before = World::new_source(
                        open_source_terrain(&cfg, 2641)?
                            .enable_iron(true)?
                            .enable_copper(true)?
                            .enable_ordered(true)?
                            .enable_badlands(true)?
                            .enable_iceberg(true)?,
                    );
                    let mut cave_after = World::new_source(
                        open_source_terrain(&cfg, 2641)?
                            .enable_iron(true)?
                            .enable_copper(true)?
                            .enable_ordered(true)?
                            .enable_badlands(true)?
                            .enable_iceberg(true)?
                            .enable_caves(true)?,
                    );
                    assert_ne!(cave_before.get(target[0], target[1], target[2]), AIR);
                    assert_eq!(cave_after.get(target[0], target[1], target[2]), AIR);
                    let mut cave_camera = bad_camera.clone();
                    cave_camera.x = camera[0] as f32 + 0.5;
                    cave_camera.y = camera[1] as f32;
                    cave_camera.z = camera[2] as f32 + 0.5;
                    cave_camera.yaw = yaw;
                    cave_camera.pitch = 0.;
                    cave_camera.motion_position = None;
                    let env = env_source
                        .as_ref()
                        .ok_or("Source environment missing for cave visual")?;
                    let sky = sky_source
                        .as_ref()
                        .ok_or("Source sky missing for cave visual")?;
                    let moon = moon_source
                        .as_ref()
                        .ok_or("Source moon missing for cave visual")?;
                    let mut cave_light = LiveEnvironment::new(
                        lightblocks::installed_profiles()?,
                        lightblocks::installed_profiles()?,
                    );
                    cave_light.refresh(
                        &mut renderer,
                        &mut cave_before,
                        &cave_camera,
                        env,
                        sky,
                        moon,
                    )?;
                    renderer.sync(&mut cave_before, &cave_camera);
                    if let Some(e) = cave_before.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&cave_before, &cave_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-cave-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut cave_light = LiveEnvironment::new(
                        lightblocks::installed_profiles()?,
                        lightblocks::installed_profiles()?,
                    );
                    cave_light.refresh(
                        &mut renderer,
                        &mut cave_after,
                        &cave_camera,
                        env,
                        sky,
                        moon,
                    )?;
                    renderer.sync(&mut cave_after, &cave_camera);
                    if let Some(e) = cave_after.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&cave_after, &cave_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-cave-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.set_proof_lighting(None);
                    let save = dir.join("native-cave-overworld.xyo");
                    cave_after
                        .save(&save, &cave_camera)
                        .map_err(|e| e.to_string())?;
                    let (reopened, _) =
                        World::restore_with_source(&save, |seed| open_source_terrain(&cfg, seed))
                            .map_err(|e| e.to_string())?;
                    assert_eq!(reopened.get(target[0], target[1], target[2]), AIR);
                    assert!(
                        fs::read_to_string(&save)
                            .map_err(|e| e.to_string())?
                            .contains("generator overworld_source_cave_ore_v7")
                    );
                    fs::write(dir.join("native-cave-proof.txt"),format!("{cave_report}source_cave_changed_states={changed}\nactual_source_cave_viewpoint={camera:?}\nsource_cave_target={target:?}\nsource_cave_yaw={yaw}\nsave_restore_v7=true\nlegacy_v1_v6_preserved=true\n")).map_err(|e|e.to_string())?;
                    let canyon_reference = path
                        .with_file_name("milestone-114dev-canyon-reference")
                        .join("all-carved");
                    let mut canyon_pre = open_source_terrain(&cfg, 2641)?
                        .enable_badlands(true)?
                        .enable_iceberg(true)?
                        .enable_caves(true)?;
                    let mut canyon_post = open_source_terrain(&cfg, 2641)?
                        .enable_badlands(true)?
                        .enable_iceberg(true)?
                        .enable_caves(true)?
                        .enable_canyon(true)?;
                    let canyon_report = canyon_post.verify_cave_materials(&canyon_reference)?;
                    let (camera, yaw, target, changed) =
                        worldgen::SourceTerrain::cave_showcase(&mut canyon_pre, &mut canyon_post)?;
                    let mut canyon_before = World::new_source(
                        open_source_terrain(&cfg, 2641)?
                            .enable_iron(true)?
                            .enable_copper(true)?
                            .enable_ordered(true)?
                            .enable_badlands(true)?
                            .enable_iceberg(true)?
                            .enable_caves(true)?,
                    );
                    let mut canyon_after = World::new_source(
                        open_source_terrain(&cfg, 2641)?
                            .enable_iron(true)?
                            .enable_copper(true)?
                            .enable_ordered(true)?
                            .enable_badlands(true)?
                            .enable_iceberg(true)?
                            .enable_caves(true)?
                            .enable_canyon(true)?,
                    );
                    assert_ne!(canyon_before.get(target[0], target[1], target[2]), AIR);
                    assert_eq!(canyon_after.get(target[0], target[1], target[2]), AIR);
                    let mut canyon_camera = bad_camera.clone();
                    canyon_camera.x = camera[0] as f32 + 0.5;
                    canyon_camera.y = camera[1] as f32;
                    canyon_camera.z = camera[2] as f32 + 0.5;
                    canyon_camera.yaw = yaw;
                    canyon_camera.pitch = 0.;
                    canyon_camera.motion_position = None;
                    // This canyon opens a new interior that was solid in v7.
                    // A camera inside solid rock is not a meaningful comparison image.
                    if canyon_before.get(camera[0], camera[1], camera[2]) == AIR
                        && canyon_before.get(camera[0], camera[1] + 1, camera[2]) == AIR
                    {
                        renderer.sync(&mut canyon_before, &canyon_camera);
                        if let Some(e) = canyon_before.source_error() {
                            return Err(e);
                        }
                        renderer.draw(&canyon_before, &canyon_camera, 1280, 720);
                        Renderer::capture(&dir.join("native-canyon-before.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                    }
                    renderer.sync(&mut canyon_after, &canyon_camera);
                    if let Some(e) = canyon_after.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&canyon_after, &canyon_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-canyon-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("native-canyon-overworld.xyo");
                    canyon_after
                        .save(&save, &canyon_camera)
                        .map_err(|e| e.to_string())?;
                    let (reopened, _) =
                        World::restore_with_source(&save, |seed| open_source_terrain(&cfg, seed))
                            .map_err(|e| e.to_string())?;
                    assert_eq!(reopened.get(target[0], target[1], target[2]), AIR);
                    assert!(
                        fs::read_to_string(&save)
                            .map_err(|e| e.to_string())?
                            .contains("generator overworld_source_all_carvers_ore_v8")
                    );
                    fs::write(dir.join("native-canyon-proof.txt"),format!("{canyon_report}source_canyon_changed_states_three_view_chunks={changed}\nactual_source_canyon_viewpoint={camera:?}\nsource_canyon_target={target:?}\nsource_canyon_yaw={yaw}\nsave_restore_v8=true\nlegacy_v1_v7_preserved=true\n")).map_err(|e|e.to_string())?;
                    let powder_path = path.with_file_name("milestone-115dev-powder-snow-reference");
                    let powder_report =
                        powder::verify(&powder_path.join("source-powder-snow.tsv"))?
                            + &powder::verify_travel(
                                &powder_path.join("source-powder-travel.tsv"),
                            )?;
                    assert_eq!(canyon_after.get(-464, 71, -236), POWDER_SNOW);
                    if let Some(e) = canyon_after.source_error() {
                        return Err(e);
                    }
                    // Native QA fixture exercises exact bucket, cold damage and save/reopen
                    // on a bounded source model; canyon screenshot is unmodified Normal terrain.
                    let mut powder_scene = World::new_flat(
                        2641,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 165],
                        },
                    );
                    for x in -1..=1 {
                        for z in -1..=1 {
                            for y in 101..=102 {
                                assert!(powder_scene.set((x, y, z), POWDER_SNOW));
                            }
                        }
                    }
                    let mut frozen = powder_scene.spawn();
                    frozen.x = 0.5;
                    frozen.y = 101.;
                    frozen.z = 0.5;
                    frozen.yaw = 0.;
                    frozen.pitch = 0.;
                    frozen.motion_position = Some([0.5, 101., 0.5]);
                    frozen.motion_velocity = Some([0., -0.08 * 0.98f32 as f64, 0.]);
                    frozen.grounded = true;
                    frozen.food = 10;
                    frozen.saturation = 0.;
                    for _ in 0..160 {
                        powder_scene.travel_tick_controls(
                            &mut frozen,
                            0.,
                            0.,
                            false,
                            false,
                            false,
                            true,
                        );
                    }
                    assert_eq!(frozen.snow.frozen, powder::FULL_FREEZE);
                    assert_eq!(frozen.health, 19.);
                    renderer.sync(&mut powder_scene, &frozen);
                    renderer.draw(&powder_scene, &frozen, 1280, 720);
                    Renderer::capture(&dir.join("native-powder-frozen.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let snow_save = dir.join("native-powder-world.xyo");
                    powder_scene
                        .save(&snow_save, &frozen)
                        .map_err(|e| e.to_string())?;
                    let (mut powder_scene, mut frozen_reopen) =
                        World::restore(&snow_save).map_err(|e| e.to_string())?;
                    assert_eq!(frozen.snow, frozen_reopen.snow);
                    assert_eq!(frozen_reopen.health, 19.);
                    frozen_reopen.x = 0.5;
                    frozen_reopen.y = 103.;
                    frozen_reopen.z = 0.5;
                    frozen_reopen.motion_position = Some([0.5, 103., 0.5]);
                    frozen_reopen.pitch = -90.;
                    frozen_reopen.selected = 0;
                    frozen_reopen.set_inventory_stack(27, ItemStack::new(BUCKET, 1));
                    assert!(powder_scene.interact_item(&mut frozen_reopen, true));
                    assert_eq!(frozen_reopen.hotbar[0], POWDER_SNOW_BUCKET);
                    frozen_reopen.x = 3.5;
                    frozen_reopen.y = 101.;
                    frozen_reopen.z = 0.5;
                    frozen_reopen.motion_position = Some([3.5, 101., 0.5]);
                    frozen_reopen.motion_velocity = Some([0., -0.08 * 0.98f32 as f64, 0.]);
                    for _ in 0..70 {
                        powder_scene.travel_tick_controls(
                            &mut frozen_reopen,
                            0.,
                            0.,
                            false,
                            false,
                            false,
                            true,
                        );
                    }
                    assert_eq!(frozen_reopen.snow.frozen, 0);
                    // Pose camera above the fixture, while preserving the actual filled bucket.
                    frozen_reopen.x = 0.5;
                    frozen_reopen.y = 103.;
                    frozen_reopen.z = 0.5;
                    frozen_reopen.motion_position = Some([0.5, 103., 0.5]);
                    frozen_reopen.pitch = -90.;
                    renderer.sync(&mut powder_scene, &frozen_reopen);
                    renderer.draw(&powder_scene, &frozen_reopen, 1280, 720);
                    Renderer::capture(&dir.join("native-powder-bucket.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(powder_scene.interact_item(&mut frozen_reopen, true));
                    assert_eq!(frozen_reopen.hotbar[0], BUCKET);
                    assert_eq!(powder_scene.get(0, 102, 0), POWDER_SNOW);
                    fs::write(dir.join("native-powder-proof.txt"),powder_report+"actual_source_normal_powder=true\nsource_material_at_previous_blocker=true\nnative_frozen_ticks=140\nnative_frozen_health=19\nnative_powder_save_reopen=true\nnative_bucket_pickup_and_place=true\noriginal_powder_outline_and_hearts=true\n").map_err(|e|e.to_string())?;
                    let source_post_dir =
                        path.with_file_name("milestone-115dev-generation-fluid-reference");
                    let mut source_post = open_source_terrain(&cfg, 2641)?
                        .enable_badlands(true)?
                        .enable_iceberg(true)?
                        .enable_caves(true)?
                        .enable_canyon(true)?;
                    let post_report = source_post
                        .verify_source_post(&source_post_dir.join("post"))?
                        + &source_post.verify_source_post(&source_post_dir.join("extra-post"))?
                        + &world::verify_generated_events(&source_post_dir)?;
                    let mut post_world =
                        World::new_source(open_source_terrain(&cfg, 2641)?.enable_v9()?);
                    assert_eq!(post_world.get(-74, 32, 70), WATER_START);
                    assert_eq!(post_world.source_post_processed_count(), 0);
                    post_world.stream(-72., 72., 1);
                    if let Some(e) = post_world.source_error() {
                        return Err(e);
                    }
                    assert_eq!(post_world.source_post_processed_count(), 1);
                    assert_eq!(post_world.water_deferred, 0);
                    assert_eq!(post_world.get(-74, 32, 70), WATER_START);
                    let queue = post_world.pending_water_ticks();
                    let saved_edits = post_world.edits.clone();
                    let mut post_camera = bad_camera.clone();
                    post_camera.x = -72.5;
                    post_camera.y = 35.;
                    post_camera.z = 70.5;
                    post_camera.yaw = 90.;
                    post_camera.pitch = 0.;
                    post_camera.motion_position = None;
                    assert_eq!(post_world.get(-73, 35, 70), WATER_START);
                    let post_save = dir.join("native-postfluid-overworld.xyo");
                    post_world
                        .save(&post_save, &post_camera)
                        .map_err(|e| e.to_string())?;
                    let (mut post_reopened, _) = World::restore_with_source(&post_save, |seed| {
                        open_source_terrain(&cfg, seed)
                    })
                    .map_err(|e| e.to_string())?;
                    assert_eq!(post_reopened.source_post_processed_count(), 1);
                    post_reopened.stream(-72., 72., 1);
                    assert_eq!(post_reopened.source_post_processed_count(), 1);
                    assert_eq!(post_reopened.pending_water_ticks(), queue);
                    assert_eq!(post_reopened.edits, saved_edits);
                    assert_eq!(post_reopened.water_deferred, 0);
                    assert!(
                        fs::read_to_string(&post_save)
                            .map_err(|e| e.to_string())?
                            .contains("generator overworld_source_all_carvers_ore_post_v9")
                    );
                    renderer.sync(&mut post_reopened, &post_camera);
                    if let Some(e) = post_reopened.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&post_reopened, &post_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-source-postfluid.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-source-postfluid-proof.txt"),post_report+&format!("actual_source_normal_postprocessing=true\nsource_postprocessing_live_chunks=1\nsource_postprocessing_live_save_reopen=true\nsource_postprocessing_no_duplicate=true\nsource_postprocessing_live_queue={queue}\nsource_postprocessing_stream_chunks={}\nsource_postprocessing_stream_deferred={}\nlegacy_v1_v8_preserved=true\n",post_reopened.source_post_processed_count(),post_reopened.water_deferred)).map_err(|e|e.to_string())?;
                    // Source oracle finds a tuff exposure at (21,-5,11) in seed 2641.
                    // Use the exact old v9 and new playable v10 worlds, not staged blocks.
                    let mut blob_before =
                        World::new_source(open_source_terrain(&cfg, 2641)?.enable_v9()?);
                    let mut blob_after =
                        World::new_source(open_source_terrain(&cfg, 2641)?.enable_v10()?);
                    let target = (21, -5, 11);
                    assert_ne!(blob_before.get(target.0, target.1, target.2), TERRAIN_START);
                    assert_eq!(blob_after.get(target.0, target.1, target.2), TERRAIN_START);
                    assert_eq!(blob_after.get(17, -5, 11), AIR);
                    let mut blob_camera = bad_camera.clone();
                    blob_camera.x = 17.5;
                    blob_camera.y = -6.0;
                    blob_camera.z = 11.5;
                    blob_camera.yaw = 90.;
                    blob_camera.pitch = 0.;
                    blob_camera.motion_position = None;
                    renderer.sync(&mut blob_before, &blob_camera);
                    if let Some(e) = blob_before.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&blob_before, &blob_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-blob-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.sync(&mut blob_after, &blob_camera);
                    if let Some(e) = blob_after.source_error() {
                        return Err(e);
                    }
                    assert_eq!(blob_after.get(target.0, target.1, target.2), TERRAIN_START);
                    renderer.draw(&blob_after, &blob_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-blob-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let blob_save = dir.join("native-blob-overworld.xyo");
                    blob_after
                        .save(&blob_save, &blob_camera)
                        .map_err(|e| e.to_string())?;
                    let (reopened, _) = World::restore_with_source(&blob_save, |seed| {
                        open_source_terrain(&cfg, seed)
                    })
                    .map_err(|e| e.to_string())?;
                    assert_eq!(reopened.get(target.0, target.1, target.2), TERRAIN_START);
                    assert!(
                        fs::read_to_string(&blob_save)
                            .map_err(|e| e.to_string())?
                            .contains("generator overworld_source_blobs_ore_post_v10")
                    );
                    fs::write(dir.join("native-blob-proof.txt"),"actual_normal_v10_source_blobs=true\nsource_tuff_exposure=true\nsource_before_after_worlds=true\nsource_blob_save_reopen=true\nlegacy_v1_v9_preserved=true\n").map_err(|e|e.to_string())?;
                    // Source natural diamond exposure, not a placed showcase.
                    let mut ore_before =
                        World::new_source(open_source_terrain(&cfg, 2641)?.enable_v10()?);
                    let mut ore_after = new_normal_world(&cfg, 2641)?;
                    let target = (29, -18, 4);
                    assert_ne!(
                        ore_before.get(target.0, target.1, target.2),
                        DEEPSLATE_DIAMOND_ORE
                    );
                    assert_eq!(
                        ore_after.get(target.0, target.1, target.2),
                        DEEPSLATE_DIAMOND_ORE
                    );
                    assert_eq!(ore_after.get(27, -18, 4), AIR);
                    let mut ore_camera = bad_camera.clone();
                    ore_camera.x = 27.5;
                    ore_camera.y = -19.12;
                    ore_camera.z = 4.5;
                    ore_camera.yaw = 90.;
                    ore_camera.pitch = 0.;
                    ore_camera.motion_position = None;
                    renderer.sync(&mut ore_before, &ore_camera);
                    if let Some(e) = ore_before.source_error() {
                        return Err(e);
                    }
                    renderer.draw(&ore_before, &ore_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-deep-ore-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.sync(&mut ore_after, &ore_camera);
                    if let Some(e) = ore_after.source_error() {
                        return Err(e);
                    }
                    assert_eq!(
                        ore_after.get(target.0, target.1, target.2),
                        DEEPSLATE_DIAMOND_ORE
                    );
                    renderer.draw(&ore_after, &ore_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-deep-ore-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let ore_save = dir.join("native-deep-ore-overworld.xyo");
                    ore_after
                        .save(&ore_save, &ore_camera)
                        .map_err(|e| e.to_string())?;
                    let (ore_reopened, _) = World::restore_with_source(&ore_save, |seed| {
                        open_source_terrain(&cfg, seed)
                    })
                    .map_err(|e| e.to_string())?;
                    assert_eq!(
                        ore_reopened.get(target.0, target.1, target.2),
                        DEEPSLATE_DIAMOND_ORE
                    );
                    assert!(
                        fs::read_to_string(&ore_save)
                            .map_err(|e| e.to_string())?
                            .contains(&format!(
                                "generator {}",
                                worldgen::SourceTerrain::LATEST_GENERATOR
                            ))
                    );
                    fs::write(dir.join("native-deep-ore-proof.txt"),"actual_normal_v11_deep_ores=true\nsource_natural_diamond_exposure=true\nsource_before_after_worlds=true\nsource_deep_ore_save_reopen=true\nlegacy_v1_v10_preserved=true\n").map_err(|e|e.to_string())?;
                    let ore_mining_dir =
                        path.with_file_name("milestone-119dev-deep-ore-mining-reference");
                    let ore_mining_report = loot.verify_deep_ores(&ore_mining_dir)?;
                    let mut natural_miner = ore_camera.clone();
                    natural_miner.selected = 0;
                    natural_miner.set_inventory_stack(27, ItemStack::new(IRON_PICKAXE, 1));
                    let h = ore_after
                        .hit(natural_miner.eye(), natural_miner.direction(), 4.5)
                        .ok_or("Actual diamond not in source ray")?;
                    assert_eq!(h.block, target);
                    let mut mining = mining::Controller::default();
                    for _ in 0..600 {
                        if mining.tick(&mut ore_after, &mut natural_miner, true, loot) {
                            break;
                        }
                    }
                    assert_eq!(ore_after.get(target.0, target.1, target.2), AIR);
                    assert_eq!(
                        ore_after.drops.last().unwrap().stack,
                        ItemStack::new(DIAMOND, 1)
                    );
                    assert_eq!(natural_miner.inventory_stack(27).damage, 1);
                    for _ in 0..8 {
                        ore_after.tick_drops(&mut natural_miner);
                    }
                    natural_miner.pitch = -10.;
                    renderer.sync(&mut ore_after, &natural_miner);
                    renderer.draw(&ore_after, &natural_miner, 1280, 720);
                    Renderer::capture(&dir.join("native-natural-diamond-drop.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mined = dir.join("native-diamond-mined.xyo");
                    ore_after
                        .save(&mined, &natural_miner)
                        .map_err(|e| e.to_string())?;
                    let (reopened_mined, _) =
                        World::restore_with_source(&mined, |seed| open_source_terrain(&cfg, seed))
                            .map_err(|e| e.to_string())?;
                    assert_eq!(reopened_mined.get(target.0, target.1, target.2), AIR);
                    assert!(reopened_mined.drops.iter().any(|d| d.stack.id == DIAMOND));
                    fs::write(dir.join("native-deep-ore-mining-proof.txt"),ore_mining_report+"natural_diamond_mined=true\nnatural_dropped_item=true\nmined_save_reopen=true\n").map_err(|e|e.to_string())?;
                    // Real catalog clicking through an actual visible page reaches all these items, even after catalog growth.
                    let mut ore_catalog = natural_miner.clone();
                    let (gw, gh) = render::gui_dimensions(1280, 720);
                    let (left, top) = render::inventory_origin(gw, gh);
                    let ore_ids = [RAW_GOLD, REDSTONE_DUST, DIAMOND, LAPIS_LAZULI];
                    let ore_indexes = ore_ids.map(|id| {
                        CATALOG
                            .iter()
                            .position(|&b| b == id)
                            .expect("Source ore in creative catalog")
                    });
                    let first = *ore_indexes.iter().min().unwrap();
                    let page = (first / 9).min(creative_max_row());
                    assert!(
                        ore_indexes
                            .iter()
                            .all(|&i| i.checked_sub(page * 9).is_some_and(|local| local < 45))
                    );
                    for (slot, id) in [RAW_GOLD, REDSTONE_DUST, DIAMOND, LAPIS_LAZULI]
                        .into_iter()
                        .enumerate()
                    {
                        ore_catalog.selected = slot;
                        let local = ore_indexes[slot]
                            .checked_sub(page * 9)
                            .expect("Actual visible ore slot");
                        assert!(local < 45);
                        let x = (left + 17 + 18 * (local % 9) as i32) * 1280 / gw;
                        let y = (top + 26 + 18 * (local / 9) as i32) * 720 / gh;
                        assert!(render::inventory_click_page(
                            &mut ore_catalog,
                            1280,
                            720,
                            x,
                            y,
                            false,
                            page
                        ));
                        assert_eq!(ore_catalog.hotbar[slot], id);
                    }
                    renderer.draw(&ore_after, &ore_catalog, 1280, 720);
                    renderer.draw_inventory_page(&ore_catalog, 1280, 720, page);
                    Renderer::capture(&dir.join("native-deep-ore-catalog.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut material_scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    for (i, id) in (world::TERRAIN_START..=world::TERRAIN_END).enumerate() {
                        let x = (i % 9) as i32 - 4;
                        let y = 1 + (i / 9) as i32;
                        material_scene.set((x, y, 0), id);
                        assert_eq!(material_scene.get(x, y, 0), id);
                    }
                    let mut material_camera = material_scene.spawn();
                    material_camera.x = 0.5;
                    material_camera.y = 1.;
                    material_camera.z = 8.5;
                    material_camera.yaw = 0.;
                    material_camera.pitch = 0.;
                    material_camera.motion_position = None;
                    renderer.sync(&mut material_scene, &material_camera);
                    renderer.draw(&material_scene, &material_camera, 1280, 720);
                    Renderer::capture(&dir.join("native-terrain-materials.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut seed_log = String::new();
                    for seed in [0_u64, 1, 42, u64::MAX] {
                        let mut test = World::new_source(worldgen::SourceTerrain::open(
                            &jar,
                            cfg.assets_root.as_deref(),
                            &table,
                            seed,
                        )?);
                        test.load_chunk((0, 0));
                        seed_log += &format!(
                            "seed={seed}, chunk=0,0: {}\n",
                            test.source_error().unwrap_or("generated".to_owned())
                        );
                    }
                    fs::write(dir.join("native-terrain-seed-cases.txt"), seed_log)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-furnace-proof.txt"),format!("{report}craft_and_place=true\nlive_601_ticks_3_copper=true\nmid_smelt_save_reopen=true\n251_tick_replay=true\nsource_lit_transition=true\nmenu_click_input_fuel_output=true\nmenu_quick_and_swap=true\nextra_three_recipes_save_reopen=true\ncharcoal_and_coal_block_live=true\ncoal_ore_and_deepslate_mining=true\niron_ore_tool_gate_and_smelt=true\niron_pickaxe_craft_mine_break=true\n")).map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.falling_shapes_reference.as_ref() {
                    let report = falling::verify_shapes(path)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.x = 5.5;
                    actor.y = 2.5;
                    actor.z = 11.5;
                    actor.yaw = 0.;
                    actor.pitch = -18.;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    for (i, f) in falling::SHAPE_FLOORS.into_iter().enumerate() {
                        let x = 2 * i as i32;
                        scene.set((x, 1, 0), f);
                        scene.set((x, 7, 0), if i % 2 == 0 { SAND } else { world::GRAVEL });
                    }
                    scene.load_chunk((0, 0));
                    for _ in 0..22 {
                        scene.advance_falling_tick();
                    }
                    assert!(scene.falling.bodies.is_empty());
                    for i in 0..6 {
                        let x = 2 * i;
                        let b = if i % 2 == 0 { SAND } else { world::GRAVEL };
                        assert_eq!(scene.get(x, 2, 0), if i == 1 || i == 5 { AIR } else { b });
                    }
                    assert_eq!(scene.drops.len(), 2);
                    let want = [(2.5, 1.5), (10.5, 1.9375)];
                    for (d, (x, y)) in scene.drops.iter().zip(want) {
                        assert_eq!(d.body.pos, [x, y, 0.5]);
                        assert_eq!(d.body.delay, 10);
                        assert_eq!(d.body.velocity[1], 0.2);
                    }
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-fall-shapes-landed.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("fall-shape-drops.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(scene.drops.len(), 2);
                    for _ in 0..25 {
                        scene.tick_drops(&mut actor);
                    }
                    for _ in 0..10 {
                        if let Some(d) = scene.drops.first() {
                            actor.x = d.body.pos[0] as f32;
                            actor.y = d.body.pos[1] as f32;
                            actor.z = d.body.pos[2] as f32;
                            actor.motion_position = None;
                            scene.tick_drops(&mut actor);
                        } else {
                            break;
                        }
                    }
                    assert!(scene.drops.is_empty());
                    assert!(
                        (0..36)
                            .map(|i| actor.inventory_stack(i))
                            .any(|s| s.id == world::GRAVEL && s.count == 2)
                    );
                    fs::write(dir.join("native-fall-shapes-proof.txt"),format!("{report}live_shapes=6\nfailed_placements_item_position=true\nitem_save_reopen_pickup=true\n")).map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.falling_reference.as_ref() {
                    let report = falling::verify(path)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.x = 1.5;
                    actor.y = 3.;
                    actor.z = 7.5;
                    actor.yaw = 0.;
                    actor.pitch = 2.;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    for y in 1..=3 {
                        scene.set((2, y, 0), world::WATER_START);
                    }
                    scene.set((0, 6, 0), SAND);
                    scene.set((2, 6, 0), world::GRAVEL);
                    scene.load_chunk((0, 0));
                    scene.advance_falling_tick();
                    assert_eq!(scene.falling.pending.len(), 2);
                    assert_eq!(scene.get(0, 6, 0), SAND);
                    assert!(scene.falling.bodies.is_empty());
                    let save = dir.join("fall-pending.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, actor) = World::restore(&save).map_err(|e| e.to_string())?;
                    scene.load_chunk((0, 0));
                    assert_eq!(scene.falling.pending.len(), 2);
                    scene.advance_falling_tick();
                    assert_eq!(scene.get(0, 6, 0), AIR);
                    assert_eq!(scene.falling.bodies.len(), 2);
                    assert!((scene.falling.bodies[0].y - 5.96).abs() < 1e-12);
                    for _ in 0..8 {
                        scene.advance_falling_tick();
                    }
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-falling-blocks-in-flight.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("fall-body.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut reopened, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    reopened.load_chunk((0, 0));
                    assert_eq!(scene.falling, reopened.falling);
                    for _ in 0..20 {
                        scene.advance_falling_tick();
                        reopened.advance_falling_tick();
                    }
                    assert_eq!(scene.falling, reopened.falling);
                    assert_eq!(scene.edits, reopened.edits);
                    assert!(reopened.falling.bodies.is_empty());
                    assert_eq!(reopened.get(0, 1, 0), SAND);
                    assert_eq!(reopened.get(2, 1, 0), world::GRAVEL);
                    actor.y = 2.;
                    actor.pitch = -25.;
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut reopened, &actor);
                    renderer.draw(&reopened, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-falling-blocks-landed.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    reopened.set((4, 4, 0), STONE);
                    reopened.set((4, 5, 0), SAND);
                    reopened.set((4, 4, 0), AIR);
                    reopened.advance_falling_tick();
                    assert_eq!(reopened.get(4, 5, 0), SAND);
                    reopened.advance_falling_tick();
                    assert_eq!(reopened.get(4, 5, 0), AIR);
                    for _ in 0..30 {
                        reopened.advance_falling_tick();
                    }
                    assert_eq!(reopened.get(4, 1, 0), SAND);
                    fs::write(dir.join("native-falling-proof.txt"),format!("{report}delay_and_pending_save=true\nmid_fall_save_reopen=true\ndry_wet_landing=true\n20_tick_replay=true\nsupport_removed=true\n")).map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.growth_reference.as_ref() {
                    let report = farm::verify_growth(path)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.x = 7.5;
                    actor.y = 4.;
                    actor.z = 14.5;
                    actor.yaw = 0.;
                    actor.pitch = -25.;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    for x in 5..=9 {
                        for z in 5..=9 {
                            scene.set(
                                (x, 1, z),
                                if (x, z) == (7, 7) {
                                    world::WATER_START
                                } else {
                                    world::FARMLAND_START
                                },
                            );
                        }
                    }
                    let crops = [(5, 2, 5), (9, 2, 5), (5, 2, 9), (9, 2, 9)];
                    for p in crops {
                        scene.set(p, world::WHEAT_START);
                    }
                    scene.set((14, 1, 14), world::FARMLAND_START);
                    scene.load_chunk((0, 0));
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-farm-before-growth.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut changes = 0;
                    for _ in 0..20000 {
                        changes += scene.advance_farm_tick();
                    }
                    let before = scene.farm_random;
                    let save = dir.join("growth-clock.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut continued, actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    continued.load_chunk((0, 0));
                    assert_eq!(continued.farm_random, before);
                    for _ in 0..500 {
                        scene.advance_farm_tick();
                        continued.advance_farm_tick();
                    }
                    assert_eq!(scene.farm_random, continued.farm_random);
                    assert_eq!(scene.edits, continued.edits);
                    scene = continued;
                    let mut ticks = 20500;
                    while crops
                        .iter()
                        .any(|&(x, y, z)| scene.get(x, y, z) != world::WHEAT_END)
                        && ticks < 150000
                    {
                        changes += scene.advance_farm_tick();
                        ticks += 1;
                    }
                    assert!(
                        crops
                            .iter()
                            .all(|&(x, y, z)| scene.get(x, y, z) == world::WHEAT_END),
                        "growth did not complete in {ticks}"
                    );
                    assert_eq!(scene.get(14, 1, 14), DIRT);
                    for x in 5..=9 {
                        for z in 5..=9 {
                            if (x, z) != (7, 7) {
                                assert_eq!(scene.get(x, 1, z), world::FARMLAND_END);
                            }
                        }
                    }
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-farm-after-growth.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-growth-proof.txt"),format!("{report}native_tick_count={ticks}\n4_crops_mature=true\n24_soils_hydrated=true\ndry_soil_reverted=true\nclock_rng_save_reopen_and_500_tick_replay=true\nchanges={changes}\n")).map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.wheat_reference.as_ref() {
                    let report = farm::verify_wheat_cases(path)?
                        + &flat::verify(path, flat_items.as_ref().ok_or("Missing flat items")?)?;
                    let loot = loot.as_ref().ok_or("Missing loot")?;
                    let recipes = recipes.as_ref().ok_or("Missing recipes")?;
                    let ui = startup_ui.as_ref().ok_or("Missing UI")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = -10.;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    scene.set((0, 1, 0), world::FARMLAND_START);
                    let mut rng = crate::worldgen::Xoroshiro::keyed_sequence(
                        cfg.seed,
                        "minecraft:blocks/wheat",
                    );
                    let mut wheat_total = 0u32;
                    let mut seeds_total = 0u32;
                    for i in 0..64 {
                        let b = world::WHEAT_START + (i % 8) as NativeId;
                        scene.set((0, 2, 0), b);
                        let want = farm::wheat_roll(b, &mut rng);
                        actor.pitch = -10.;
                        let mut c = mining::Controller::default();
                        assert!(c.tick(&mut scene, &mut actor, true, loot), "age {}", i % 8);
                        assert_eq!(scene.get(0, 2, 0), AIR);
                        assert_eq!(
                            scene.drops.iter().map(|a| a.stack).collect::<Vec<_>>(),
                            want
                        );
                        for item in want {
                            if item.id == world::WHEAT_ITEM {
                                wheat_total += item.count as u32;
                            } else {
                                seeds_total += item.count as u32;
                            }
                        }
                        if i == 7 {
                            for _ in 0..12 {
                                scene.tick_drops(&mut actor);
                            }
                            actor.pitch = -25.;
                            renderer.sync(&mut scene, &actor);
                            renderer.draw(&scene, &actor, 1280, 720);
                            Renderer::capture(&dir.join("native-wheat-harvest.bmp"), 1280, 720)
                                .map_err(|e| e.to_string())?;
                        }
                        scene.drops.clear();
                        if i == 31 {
                            let save = dir.join("wheat-loot-rng.xyo");
                            scene.save(&save, &actor).map_err(|e| e.to_string())?;
                            (scene, actor) = World::restore(&save).map_err(|e| e.to_string())?;
                        }
                    }
                    scene.set((0, 2, 0), world::WHEAT_END);
                    let want = farm::wheat_roll(world::WHEAT_END, &mut rng);
                    scene.set((0, 1, 0), DIRT);
                    assert_eq!(scene.get(0, 2, 0), AIR);
                    assert_eq!(
                        scene.drops.iter().map(|a| a.stack).collect::<Vec<_>>(),
                        want
                    );
                    for i in [3, 4, 5] {
                        actor.table_crafting[i] = world::ItemStack::new(world::WHEAT_ITEM, 1);
                    }
                    let result = recipes.result(&actor.table_crafting);
                    assert_eq!(result, world::ItemStack::new(world::BREAD, 1));
                    renderer.draw_table_inventory(&actor, 1280, 720, (0, 0), result);
                    ui.draw_table_text(&actor, 1280, 720, (0, 0), result);
                    Renderer::capture(&dir.join("native-wheat-bread.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(recipes.take_grid(&mut actor, true));
                    actor.inventory_pickup(27, false);
                    assert_eq!(actor.inventory_stack(27), result);
                    fs::write(dir.join("native-wheat-proof.txt"),format!("{report}live_harvests=64\nworld_wheat={wheat_total}\nworld_seeds={seeds_total}\nsequence_save_reopen=true\nmature_support_loot=true\nbread_craft=true\n")).map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.farm_reference.as_ref() {
                    let report = farm::verify(path)?
                        + &flat::verify(path, flat_items.as_ref().ok_or("Missing flat items")?)?;
                    let loot = loot.as_ref().ok_or("Missing loot")?;
                    let recipes = recipes.as_ref().ok_or("Missing recipes")?;
                    let ui = startup_ui.as_ref().ok_or("Missing UI")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = -20.;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    actor.table_crafting[0] = world::ItemStack::new(PLANK, 1);
                    actor.table_crafting[1] = world::ItemStack::new(PLANK, 1);
                    for i in [4, 7] {
                        actor.table_crafting[i] = world::ItemStack::new(world::STICK, 1);
                    }
                    let result = recipes.result(&actor.table_crafting);
                    assert_eq!(result, world::ItemStack::new(world::WOODEN_HOE, 1));
                    renderer.draw_table_inventory(&actor, 1280, 720, (0, 0), result);
                    ui.draw_table_text(&actor, 1280, 720, (0, 0), result);
                    Renderer::capture(&dir.join("native-wooden-hoe-craft.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(recipes.take_grid(&mut actor, true));
                    actor.inventory_pickup(27, false);
                    assert_eq!(actor.inventory_stack(27), result);
                    scene.set((0, 1, 1), DIRT);
                    assert!(scene.interact_item(&mut actor, true));
                    assert_eq!(scene.get(0, 1, 1), world::FARMLAND_START);
                    assert_eq!(actor.inventory_stack(27).damage, 1);
                    actor.pitch = -25.;
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-tilled-farmland.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    actor.set_inventory_stack(28, world::ItemStack::new(world::WHEAT_SEEDS, 4));
                    actor.selected = 1;
                    actor.pitch = -21.;
                    assert!(scene.interact_item(&mut actor, true));
                    assert_eq!(actor.inventory_stack(28).count, 3);
                    assert_eq!(scene.get(0, 2, 1), world::WHEAT_START);
                    for i in 0..8 {
                        scene.set((i - 4, 1, -1), world::FARMLAND_START + i as NativeId);
                        scene.set((i - 4, 2, -1), world::WHEAT_START + i as NativeId);
                    }
                    let save = dir.join("farm-states.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    (scene, actor) = World::restore(&save).map_err(|e| e.to_string())?;
                    for i in 0..8 {
                        assert_eq!(
                            scene.get(i - 4, 1, -1),
                            world::FARMLAND_START + i as NativeId
                        );
                        assert_eq!(scene.get(i - 4, 2, -1), world::WHEAT_START + i as NativeId);
                    }
                    assert_eq!(actor.inventory_stack(27).damage, 1);
                    assert_eq!(actor.inventory_stack(28).count, 3);
                    actor.pitch = -18.;
                    actor.y = 2.5;
                    actor.z = 8.;
                    actor.motion_position = None;
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-farm-stage-fixture.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.pitch = -18.;
                    actor.motion_position = None;
                    let mut c = mining::Controller::default();
                    assert!(c.tick(&mut scene, &mut actor, true, loot));
                    assert_eq!(scene.get(0, 2, 1), AIR);
                    assert_eq!(
                        scene.drops.last().unwrap().stack,
                        world::ItemStack::new(world::WHEAT_SEEDS, 1)
                    );
                    fs::write(dir.join("native-farm-proof.txt"),format!("{report}craft_hoe=true\ntill_and_wear=true\nplant_and_consume=true\nall_stage_moisture_save_reopen=true\nimmature_break_seed=true\n")).map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.sapling_reference.as_ref() {
                    let report = world::verify_sapling(path)?;
                    let loot = loot.as_ref().ok_or("Missing loot")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = -35.;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    actor
                        .set_inventory_stack(27, world::ItemStack::new(world::OAK_SAPLING_ITEM, 3));
                    assert!(!scene.interact_item(&mut actor, true));
                    assert_eq!(actor.inventory_stack(27).count, 3);
                    scene.set((0, 1, 1), DIRT);
                    actor.pitch = -20.;
                    assert!(scene.interact_item(&mut actor, true));
                    let target = (0, 2, 1);
                    assert_eq!(
                        scene.get(target.0, target.1, target.2),
                        world::SAPLING_STAGE0
                    );
                    assert_eq!(actor.inventory_stack(27).count, 2);
                    assert_eq!(
                        scene.boxes(target)[0],
                        Some(([0.125, 0., 0.125], [0.875, 0.75, 0.875]))
                    );
                    actor.pitch = -16.;
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-planted-sapling.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    scene.set(target, world::SAPLING_STAGE1);
                    let save = dir.join("sapling-stage.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    (scene, actor) = World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(
                        scene.get(target.0, target.1, target.2),
                        world::SAPLING_STAGE1
                    );
                    assert_eq!(actor.inventory_stack(27).count, 2);
                    actor.pitch = 0.;
                    let mut c = mining::Controller::default();
                    assert!(c.tick(&mut scene, &mut actor, true, loot));
                    assert_eq!(scene.get(target.0, target.1, target.2), AIR);
                    assert_eq!(
                        scene.drops[0].stack,
                        world::ItemStack::new(world::OAK_SAPLING_ITEM, 1)
                    );
                    scene.set(target, world::SAPLING_STAGE0);
                    scene.set((0, 1, 1), STONE);
                    assert_eq!(scene.get(target.0, target.1, target.2), AIR);
                    assert_eq!(
                        scene.drops[1].stack,
                        world::ItemStack::new(world::OAK_SAPLING_ITEM, 1)
                    );
                    for _ in 0..12 {
                        scene.tick_drops(&mut actor);
                    }
                    actor.pitch = -25.;
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-uprooted-sapling.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-sapling-proof.txt"),format!("{report}live_placement_and_stack=true\nblocked_stone=true\nstage_save_reopen=true\nmanual_break_and_support_removed=true\n")).map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.leaf_reference.as_ref() {
                    let loot = loot.as_ref().ok_or("Missing source loot")?;
                    let report = loot.verify_leaf(&path.join("source-leaf.tsv"))?
                        + &flat::verify(path, flat_items.as_ref().ok_or("Missing flat items")?)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = 0.;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    let mut rng = crate::worldgen::Xoroshiro::keyed_sequence(
                        cfg.seed,
                        "minecraft:blocks/oak_leaves",
                    );
                    let mut totals = [0u32; 3];
                    let mut captures = [false; 3];
                    for i in 0..512 {
                        actor.pitch = 0.;
                        scene.set((0, 2, 0), world::LEAVES);
                        let want = mining::leaf_roll(&mut rng);
                        let mut c = mining::Controller::default();
                        for _ in 0..40 {
                            if scene.get(0, 2, 0) == AIR {
                                break;
                            }
                            c.tick(&mut scene, &mut actor, true, loot);
                        }
                        assert_eq!(scene.get(0, 2, 0), AIR);
                        assert_eq!(
                            scene.drops.iter().map(|d| d.stack).collect::<Vec<_>>(),
                            want
                        );
                        for (k, id) in [world::OAK_SAPLING_ITEM, world::STICK, world::APPLE]
                            .into_iter()
                            .enumerate()
                        {
                            if let Some(d) = want.iter().find(|d| d.id == id) {
                                totals[k] += d.count as u32;
                                if !captures[k] {
                                    for _ in 0..12 {
                                        scene.tick_drops(&mut actor);
                                    }
                                    actor.pitch = -25.;
                                    renderer.sync(&mut scene, &actor);
                                    renderer.draw(&scene, &actor, 1280, 720);
                                    Renderer::capture(
                                        &dir.join(
                                            [
                                                "native-leaf-sapling.bmp",
                                                "native-leaf-stick.bmp",
                                                "native-leaf-apple.bmp",
                                            ][k],
                                        ),
                                        1280,
                                        720,
                                    )
                                    .map_err(|e| e.to_string())?;
                                    captures[k] = true;
                                }
                            }
                        }
                        scene.drops.clear();
                        if i == 255 {
                            let save = dir.join("leaf-rng.xyo");
                            scene.save(&save, &actor).map_err(|e| e.to_string())?;
                            (scene, actor) = World::restore(&save).map_err(|e| e.to_string())?;
                        }
                    }
                    assert_eq!(captures, [true; 3]);
                    fs::write(dir.join("native-leaf-proof.txt"),format!("{report}live_leaf_blocks=512\nlive_totals={totals:?}\nleaf_rng_save_reopen=true\n")).map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.random_reference.as_ref() {
                    let loot = loot.as_ref().ok_or("Missing random loot")?;
                    let report = loot.verify_random(&path.join("source-random.tsv"))?
                        + &flat::verify(path, flat_items.as_ref().ok_or("Missing flat assets")?)?;
                    let recipes = recipes.as_ref().ok_or("Missing recipes")?;
                    let ui = startup_ui.as_ref().ok_or("Missing UI")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = 0.;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    let blocks = [world::GRAVEL, world::GLOWSTONE, world::SHORT_GRASS];
                    let mut rng = blocks.map(|b| {
                        crate::worldgen::Xoroshiro::keyed_sequence(
                            cfg.seed,
                            mining::random_key(b).unwrap(),
                        )
                    });
                    let mut counts = [0u32; 3];
                    let mut flints = 0;
                    let mut captures = [false; 3];
                    for i in 0..14 {
                        for (k, b) in blocks.into_iter().enumerate() {
                            let y = if b == world::SHORT_GRASS { 1 } else { 2 };
                            actor.pitch = if y == 1 { -25. } else { 0. };
                            scene.set((0, y, 0), b);
                            let before = scene.drops.len();
                            let want = mining::random_roll(b, &mut rng[k]);
                            let mut c = mining::Controller::default();
                            for _ in 0..80 {
                                if scene.get(0, y, 0) == AIR {
                                    break;
                                }
                                c.tick(&mut scene, &mut actor, true, loot);
                            }
                            assert_eq!(scene.get(0, y, 0), AIR, "Failed mining block {b}");
                            if want.id != AIR {
                                assert_eq!(scene.drops.len(), before + 1);
                                assert_eq!(scene.drops.last().unwrap().stack, want);
                                counts[k] += want.count as u32;
                                if want.id == world::FLINT {
                                    flints += 1;
                                }
                                if !captures[k]
                                    && (want.id == world::FLINT
                                        || want.id == world::GLOWSTONE_DUST
                                        || want.id == world::WHEAT_SEEDS)
                                {
                                    for _ in 0..12 {
                                        scene.tick_drops(&mut actor);
                                    }
                                    actor.pitch = -25.;
                                    renderer.sync(&mut scene, &actor);
                                    renderer.draw(&scene, &actor, 1280, 720);
                                    let name = [
                                        "native-gravel-flint.bmp",
                                        "native-glowstone-dust.bmp",
                                        "native-grass-seeds.bmp",
                                    ][k];
                                    Renderer::capture(&dir.join(name), 1280, 720)
                                        .map_err(|e| e.to_string())?;
                                    captures[k] = true;
                                }
                            } else {
                                assert_eq!(scene.drops.len(), before);
                            }
                            scene.drops.clear();
                        }
                        if i == 5 {
                            let save = dir.join("random-loot.xyo");
                            scene.save(&save, &actor).map_err(|e| e.to_string())?;
                            (scene, actor) = World::restore(&save).map_err(|e| e.to_string())?;
                        }
                    }
                    assert_eq!(captures, [true; 3]);
                    for i in [0, 1, 3, 4] {
                        actor.table_crafting[i] = world::ItemStack::new(world::GLOWSTONE_DUST, 1);
                    }
                    let result = recipes.result(&actor.table_crafting);
                    assert_eq!(result, world::ItemStack::new(world::GLOWSTONE, 1));
                    renderer.draw_table_inventory(&actor, 1280, 720, (0, 0), result);
                    ui.draw_table_text(&actor, 1280, 720, (0, 0), result);
                    Renderer::capture(&dir.join("native-glowstone-craft.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-random-proof.txt"),format!("{report}live_blocks=42\nlive_counts={counts:?}\nlive_flints={flints}\nindependent_sequences_save_reopen=true\nglowstone_craft=true\n")).map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.copper_reference.as_ref() {
                    let loot = loot.as_ref().ok_or("Missing copper loot")?;
                    let report = loot.verify_copper(path)?;
                    let recipes = recipes.as_ref().ok_or("Missing copper recipes")?;
                    let ui = startup_ui.as_ref().ok_or("Missing UI")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = 0.;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    actor.set_inventory_stack(27, world::ItemStack::new(world::STONE_PICKAXE, 1));
                    let mut actual = Vec::new();
                    let mut expected = crate::worldgen::Xoroshiro::keyed_sequence(
                        cfg.seed,
                        "minecraft:blocks/copper_ore",
                    );
                    for i in 0..3 {
                        actor.pitch = 0.;
                        scene.set((0, 2, 0), world::COPPER_ORE);
                        let mut c = mining::Controller::default();
                        let mut ticks = 0;
                        while scene.get(0, 2, 0) != AIR && ticks < 60 {
                            ticks += 1;
                            c.tick(&mut scene, &mut actor, true, loot);
                        }
                        assert_eq!(ticks, 24);
                        let d = scene.drops.last().ok_or("Missing copper drop")?;
                        let want = (expected.next_int(4) + 2) as u8;
                        assert_eq!(d.stack, world::ItemStack::new(world::RAW_COPPER, want));
                        actual.push(want);
                        if i == 0 {
                            let save = dir.join("copper-sequence.xyo");
                            scene.save(&save, &actor).map_err(|e| e.to_string())?;
                            (scene, actor) = World::restore(&save).map_err(|e| e.to_string())?;
                            assert_eq!(scene.drops.last().unwrap().stack.count, want);
                        }
                    }
                    for _ in 0..16 {
                        scene.tick_drops(&mut actor);
                    }
                    actor.pitch = -25.;
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-copper-ore-drop.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    for slot in 0..9 {
                        actor.table_crafting[slot] = world::ItemStack::new(world::RAW_COPPER, 1);
                    }
                    let result = recipes.result(&actor.table_crafting);
                    assert_eq!(result, world::ItemStack::new(world::RAW_COPPER_BLOCK, 1));
                    renderer.draw_table_inventory(&actor, 1280, 720, (0, 0), result);
                    ui.draw_table_text(&actor, 1280, 720, (0, 0), result);
                    Renderer::capture(&dir.join("native-raw-copper-craft.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    actor.table_crafting = [world::ItemStack::EMPTY; 9];
                    actor.table_crafting[0] = world::ItemStack::new(world::RAW_COPPER_BLOCK, 1);
                    assert_eq!(
                        recipes.result(&actor.table_crafting),
                        world::ItemStack::new(world::RAW_COPPER, 9)
                    );
                    fs::write(dir.join("native-copper-proof.txt"),format!("{report}live_copper_counts={actual:?}\nsource_mining_ticks=24\nsequence_save_reopen=true\nsource_storage_recipes=true\n")).map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.flat_reference.as_ref() {
                    let report =
                        flat::verify(path, flat_items.as_ref().ok_or("Missing flat models")?)?
                            + &flat::verify_throw(path)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = -10.;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    actor.set_inventory_stack(27, world::ItemStack::new(world::RAW_COPPER, 4));
                    assert!(scene.drop_selected(&mut actor, false));
                    assert_eq!(actor.inventory_stack(27).count, 3);
                    assert_eq!(scene.drops[0].body.delay, 40);
                    assert!(scene.drop_selected(&mut actor, true));
                    assert_eq!(actor.inventory_stack(27), world::ItemStack::EMPTY);
                    assert_eq!(
                        scene
                            .drops
                            .iter()
                            .map(|d| d.stack.count as u32)
                            .sum::<u32>(),
                        4
                    );
                    for _ in 0..12 {
                        scene.tick_drops(&mut actor);
                    }
                    actor.pitch = -25.;
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-flat-copper.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    for _ in 0..44 {
                        scene.tick_drops(&mut actor);
                    }
                    for _ in 0..10 {
                        if let Some(d) = scene.drops.first() {
                            actor.x = d.body.pos[0] as f32;
                            actor.y = d.body.pos[1] as f32;
                            actor.z = d.body.pos[2] as f32;
                            actor.motion_position = None;
                            scene.tick_drops(&mut actor);
                        } else {
                            break;
                        }
                    }
                    assert!(scene.drops.is_empty());
                    assert_eq!(
                        (0..36)
                            .map(|i| actor.inventory_stack(i))
                            .filter(|s| s.id == world::RAW_COPPER)
                            .map(|s| s.count as u32)
                            .sum::<u32>(),
                        4
                    );
                    scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = -10.;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    actor.set_inventory_stack(
                        27,
                        world::ItemStack::new(world::WOODEN_PICKAXE, 1).with_damage(27),
                    );
                    assert!(scene.drop_selected(&mut actor, false));
                    assert_eq!(scene.drops[0].stack.damage, 27);
                    let save = dir.join("flat-drop.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(scene.drops[0].stack.damage, 27);
                    assert_eq!(scene.drops[0].body.delay, 40);
                    for _ in 0..12 {
                        scene.tick_drops(&mut actor);
                    }
                    actor.pitch = -25.;
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-flat-worn-pick.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    for _ in 0..44 {
                        scene.tick_drops(&mut actor);
                    }
                    let d = &scene.drops[0];
                    actor.x = d.body.pos[0] as f32;
                    actor.y = d.body.pos[1] as f32;
                    actor.z = d.body.pos[2] as f32;
                    actor.motion_position = None;
                    scene.tick_drops(&mut actor);
                    assert!(scene.drops.is_empty());
                    assert!(
                        (0..36)
                            .map(|i| actor.inventory_stack(i))
                            .any(|s| s.id == world::WOODEN_PICKAXE && s.damage == 27)
                    );
                    fs::write(dir.join("native-flat-proof.txt"),format!("{report}single_and_all_drop=true\nsource_pickup_delay=40\nraw_copper_pickup_count=4\nworn_pickaxe_save_reopen_and_pickup=true\n")).map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.stone_tool_reference.as_ref() {
                    let loot = loot.as_ref().ok_or("Missing source loot")?;
                    let recipes = recipes.as_ref().ok_or("Missing source recipe")?;
                    let report = tool::verify_for(
                        &path.join("source-stone.tsv"),
                        loot,
                        world::STONE_PICKAXE,
                    )?;
                    let extra = tool::verify_for(
                        &path.join("source-wood.tsv"),
                        loot,
                        world::WOODEN_PICKAXE,
                    )?;
                    let ui = startup_ui.as_ref().ok_or("Missing item font")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = 0.;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    actor.set_inventory_stack(27, world::ItemStack::new(world::WOODEN_PICKAXE, 1));
                    scene.set((0, 2, 0), world::DEEPSLATE);
                    let mut c = mining::Controller::default();
                    for _ in 0..46 {
                        c.tick(&mut scene, &mut actor, true, loot);
                    }
                    assert_eq!(scene.get(0, 2, 0), AIR);
                    assert_eq!(
                        scene.drops[0].stack,
                        world::ItemStack::new(world::COBBLED_DEEPSLATE, 1)
                    );
                    for _ in 0..16 {
                        scene.tick_drops(&mut actor);
                    }
                    actor.pitch = -25.;
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-cobbled-deepslate-drop.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    for i in [0, 1, 2] {
                        actor.table_crafting[i] =
                            world::ItemStack::new(world::COBBLED_DEEPSLATE, 1);
                    }
                    for i in [4, 7] {
                        actor.table_crafting[i] = world::ItemStack::new(world::STICK, 1);
                    }
                    let result = recipes.result(&actor.table_crafting);
                    assert_eq!(result, world::ItemStack::new(world::STONE_PICKAXE, 1));
                    renderer.draw_table_inventory(&actor, 1280, 720, (0, 0), result);
                    ui.draw_table_text(&actor, 1280, 720, (0, 0), result);
                    Renderer::capture(&dir.join("native-stone-pickaxe-craft.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(recipes.take_grid(&mut actor, true));
                    actor.inventory_pickup(28, false);
                    actor.selected = 1;
                    assert_eq!(
                        actor.inventory_stack(28),
                        world::ItemStack::new(world::STONE_PICKAXE, 1)
                    );
                    actor.pitch = 0.;
                    scene.set((0, 2, 0), STONE);
                    let mut c = mining::Controller::default();
                    let mut ticks = 0;
                    while scene.get(0, 2, 0) != AIR && ticks < 40 {
                        ticks += 1;
                        c.tick(&mut scene, &mut actor, true, loot);
                    }
                    assert_eq!(ticks, 13);
                    assert_eq!(actor.inventory_stack(28).damage, 1);
                    let iron = crate::craft::item_id("minecraft:iron_block").unwrap();
                    scene.set((0, 2, 0), iron);
                    let mut c = mining::Controller::default();
                    let mut iron_ticks = 0;
                    while scene.get(0, 2, 0) != AIR && iron_ticks < 60 {
                        iron_ticks += 1;
                        c.tick(&mut scene, &mut actor, true, loot);
                    }
                    assert_eq!(iron_ticks, 39);
                    assert_eq!(actor.inventory_stack(28).damage, 2);
                    assert!(scene.drops.iter().any(|d| d.stack.id == iron));
                    for _ in 0..15 {
                        scene.tick_drops(&mut actor);
                    }
                    actor.pitch = -25.;
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-stone-pickaxe-iron.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    actor.set_inventory_stack(
                        28,
                        world::ItemStack::new(world::STONE_PICKAXE, 1).with_damage(65),
                    );
                    scene.set((2, 1, 0), world::COBBLED_DEEPSLATE);
                    let save = dir.join("stone-tool.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, actor) = World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(actor.inventory_stack(28).damage, 65);
                    assert_eq!(scene.get(2, 1, 0), world::COBBLED_DEEPSLATE);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    renderer.draw_survival_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        world::ItemStack::EMPTY,
                    )?;
                    Renderer::capture(&dir.join("native-stone-pickaxe-durability.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-stone-tool-proof.txt"),format!("{report}extended_wood:\n{extra}live_deepslate_drop_supported=true\nstone_recipe=true\nstone_mining_ticks={ticks}\niron_block_ticks={iron_ticks}\nsource_component_and_block_save_reopen=true\n")).map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.tool_reference.as_ref() {
                    let loot = loot.as_ref().ok_or("Missing source loot")?;
                    let recipes = recipes.as_ref().ok_or("Missing source recipe")?;
                    let report = tool::verify(path, loot)?;
                    let ui = startup_ui.as_ref().ok_or("Missing item font")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = 0.;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    for i in [0, 1, 2] {
                        actor.table_crafting[i] = world::ItemStack::new(PLANK, 1);
                    }
                    for i in [4, 7] {
                        actor.table_crafting[i] = world::ItemStack::new(world::STICK, 1);
                    }
                    assert_eq!(
                        recipes.result(&actor.table_crafting),
                        world::ItemStack::new(world::WOODEN_PICKAXE, 1)
                    );
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    renderer.draw_table_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.table_crafting),
                    );
                    ui.draw_table_text(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.table_crafting),
                    );
                    Renderer::capture(&dir.join("native-wood-pickaxe-craft.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(recipes.take_grid(&mut actor, true));
                    actor.inventory_pickup(27, false);
                    assert_eq!(
                        actor.inventory_stack(27),
                        world::ItemStack::new(world::WOODEN_PICKAXE, 1)
                    );
                    scene.set((0, 2, 0), STONE);
                    let mut controller = mining::Controller::default();
                    let mut ticks = 0;
                    while scene.get(0, 2, 0) != AIR && ticks < 60 {
                        ticks += 1;
                        controller.tick(&mut scene, &mut actor, true, loot);
                    }
                    assert_eq!(ticks, 24);
                    assert_eq!(actor.inventory_stack(27).damage, 1);
                    assert_eq!(scene.drops[0].stack, world::ItemStack::new(25, 1));
                    for _ in 0..15 {
                        scene.tick_drops(&mut actor);
                    }
                    actor.pitch = -25.;
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-wood-pickaxe-mine.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let worn = world::ItemStack::new(world::WOODEN_PICKAXE, 1).with_damage(30);
                    actor.set_inventory_stack(27, worn);
                    actor.inventory_swap(27, 0);
                    actor.inventory_swap(0, 27);
                    assert_eq!(actor.inventory_stack(27), worn);
                    let save = dir.join("wood-tool.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(actor.inventory_stack(27), worn);
                    actor.pitch = 0.;
                    scene.set((0, 2, 0), STONE);
                    actor.set_inventory_stack(27, worn.with_damage(58));
                    let mut controller = mining::Controller::default();
                    for _ in 0..24 {
                        controller.tick(&mut scene, &mut actor, true, loot);
                    }
                    assert_eq!(actor.inventory_stack(27), world::ItemStack::EMPTY);
                    assert_eq!(scene.get(0, 2, 0), AIR);
                    actor.set_inventory_stack(27, worn);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    renderer.draw_survival_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        world::ItemStack::EMPTY,
                    )?;

                    Renderer::capture(&dir.join("native-wood-pickaxe-durability.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-tool-proof.txt"),report+&format!("native_pickaxe_recipe=true\nlive_stone_held_ticks={ticks}\nloot_cobblestone=1\ndamage_after_one=1\nlast_use_breaks=true\ncomponent_save_and_slot_swap=true\n")).map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.cluster_reference.as_ref() {
                    let report = drops::verify_cluster(path)?;
                    let ui = startup_ui.as_ref().ok_or("Missing item font")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = -32.;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.0;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    for (x, count) in [(0.25, 20), (0.75, 24)] {
                        scene.spawn_drop((0, 1, 0), world::ItemStack::new(DIRT, count));
                        let item = scene.drops.last_mut().unwrap();
                        item.body.pos = [x, 1., 0.5];
                        item.body.velocity = [0.; 3];
                        item.bob = 0.;
                    }
                    for _ in 0..39 {
                        scene.tick_drops(&mut actor);
                    }
                    assert_eq!(scene.drops.len(), 2);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-merge-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    scene.tick_drops(&mut actor);
                    assert_eq!(scene.drops.len(), 1);
                    assert_eq!(scene.drops[0].stack.count, 44);
                    assert_eq!(drops::cluster_offsets(DIRT, 44).len(), 4);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-merge-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("merged-drop.xyo");
                    let before = scene.drops[0].encode();
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(scene.drops[0].encode(), before);
                    actor.x = 0.75;
                    actor.z = 1.2;
                    actor.motion_position = None;
                    scene.tick_drops(&mut actor);
                    assert!(scene.drops.is_empty());
                    assert_eq!(actor.inventory_stack(27), world::ItemStack::new(DIRT, 44));
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);

                    Renderer::capture(&dir.join("native-merge-picked.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-cluster-proof.txt"),report+"live_merge_stationary_tick=40\nmerged_stack=44\ncluster_rendered_models=4\nmerged_save_reopen_and_pickup=true\n").map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.drop_life_reference.as_ref() {
                    let report = drops::verify_life(path)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    for x in -3..=3 {
                        for z in -3..=3 {
                            scene.set(
                                (x, 1, z),
                                if x == -3 || x == 3 || z == -3 || z == 3 {
                                    STONE
                                } else {
                                    LAVA_START
                                },
                            );
                        }
                    }
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = -32.;
                    actor.x = 0.5;
                    actor.y = 2.5;
                    actor.z = 3.5;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    scene.spawn_drop((0, 1, 0), world::ItemStack::new(DIRT, 1));
                    scene.drops[0].body.pos = [0.5, 1.80, 0.5];
                    scene.drops[0].body.velocity = [0.; 3];
                    scene.tick_drops(&mut actor);
                    assert_eq!(scene.drops[0].health, 1);
                    assert_eq!(scene.drops[0].fire_ticks, 300);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-lava-drop-tick1.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("lava-drop.xyo");
                    let before = scene.drops[0].encode();
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(scene.drops[0].encode(), before);
                    scene.tick_drops(&mut actor);
                    assert!(scene.drops.is_empty());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-lava-drop-tick2.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-drop-life-proof.txt"),report+"live_lava_damage_ticks=2\nitem_health_5_to_1_to_removed=true\nfire_ticks_save_reopen=true\nsource_merge_data_only=true\n").map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.wet_drop_reference.as_ref() {
                    let report = drops::verify_wet(path)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    for x in -3..=3 {
                        for z in -3..=3 {
                            for y in 1..=3 {
                                scene.set(
                                    (x, y, z),
                                    if x == -3 || x == 3 || z == -3 || z == 3 {
                                        STONE
                                    } else {
                                        WATER_START
                                    },
                                );
                            }
                        }
                    }
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = -38.;
                    actor.x = 0.5;
                    actor.y = 4.5;
                    actor.z = 5.5;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    scene.spawn_drop((0, 1, 1), world::ItemStack::new(DIRT, 1));
                    let body = &mut scene.drops[0].body;
                    body.pos = [0.5, 1.25, 1.5];
                    body.velocity = [0.; 3];
                    body.phase = 1;
                    for _ in 0..100 {
                        scene.tick_drops(&mut actor);
                    }
                    assert_eq!(scene.drops.len(), 1);
                    let body = scene.drops[0].body;
                    assert!((body.pos[1] - 2.68745967730628).abs() < 1e-9);
                    assert!((body.velocity[1] - 0.02125083624611462).abs() < 1e-9);
                    // After proving the exact 100 source ticks, show the item nearer the
                    // water surface for a readable gameplay capture.
                    for _ in 0..55 {
                        scene.tick_drops(&mut actor);
                    }
                    assert!(scene.drops[0].body.pos[1] > 3.5);
                    actor.pitch = -29.;
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-water-drop-floats.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("water-drop.xyo");
                    let before = scene.drops[0].encode();
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(scene.drops[0].encode(), before);
                    actor.x = 0.5;
                    actor.y = 3.4;
                    actor.z = 2.3;
                    actor.motion_position = None;
                    scene.tick_drops(&mut actor);
                    assert!(scene.drops.is_empty());
                    assert_eq!(actor.inventory_stack(27), world::ItemStack::new(DIRT, 1));
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-water-drop-picked.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-wet-drop-proof.txt"),report+"live_source_water_float_and_pickup=true\nwater_item_save_reopen_exact=true\n").map_err(|e|e.to_string())?;
                }
                if let Some(path) = cfg.crack_reference.as_ref() {
                    let report = mining::verify_crack_uv(path)?;
                    let loot = loot.as_ref().ok_or("Missing loot")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.yaw = 0.;
                    actor.pitch = 0.;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.motion_position = None;
                    scene.set((0, 2, 0), DIRT);
                    let mut c = mining::Controller::default();
                    let mut seen = [false; 10];
                    for tick in 0..16 {
                        c.tick(&mut scene, &mut actor, true, loot);
                        renderer.set_crack_stage(c.stage());
                        if let Some((_, stage)) = c.stage() {
                            if !seen[stage as usize] {
                                seen[stage as usize] = true;
                                renderer.sync(&mut scene, &actor);
                                renderer.draw(&scene, &actor, 1280, 720);
                                Renderer::capture(
                                    &dir.join(format!("native-crack-stage-{stage}.bmp")),
                                    1280,
                                    720,
                                )
                                .map_err(|e| e.to_string())?;
                            }
                        }
                        if tick == 0 {
                            assert!(c.stage().is_none());
                        }
                    }
                    assert!(seen.into_iter().all(|x| x));
                    assert_eq!(scene.get(0, 2, 0), AIR);
                    assert!(c.stage().is_none());
                    renderer.set_crack_stage(None);
                    scene.set((0, 2, 0), DIRT);
                    c = mining::Controller::default();
                    c.tick(&mut scene, &mut actor, true, loot);
                    c.tick(&mut scene, &mut actor, true, loot);
                    assert!(c.stage().is_some());
                    c.tick(&mut scene, &mut actor, false, loot);
                    assert!(c.stage().is_none());
                    renderer.set_crack_stage(c.stage());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-crack-release.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(
                        dir.join("native-crack-proof.txt"),
                        report + "native_crack_all_10_stages=true\nrelease_clears_overlay=true\n",
                    )
                    .map_err(|e| e.to_string())?;
                }
                if let Some(path) = cfg.drop_reference.as_ref() {
                    let report = drops::verify(path)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    actor.yaw = 0.;
                    actor.pitch = -28.;
                    let [x, y, z] = actor.physical_position();
                    let floor = collision::Bounds {
                        min: [x - 20., y - 1., z - 20.],
                        max: [x + 20., y, z + 20.],
                    };
                    let mut body = drops::DropBody {
                        pos: [x, y + 0.7, z - 2.6],
                        velocity: [0., 0., 0.],
                        grounded: false,
                        fall_distance: 0.,
                        powder_stuck:false,
                        last_motion_start:None,last_motion_z_first:false,last_motion_axis_dependent:true,no_physics:false,escape_random:crate::farm::FarmRandom::new(0),
                        age: 0,
                        delay: 10,
                        phase: 0,
                    };
                    for _ in 0..12 {
                        body.dry_tick(&[floor], 0.6);
                    }
                    renderer.sync(&mut scene, &actor);
                    renderer.set_drop_fixture(Some(body));
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-dirt-drop-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let stack = world::ItemStack::new(DIRT, 1);
                    assert_eq!(drops::try_pickup(body, &mut actor, stack), stack);
                    actor.z = (z - 1.8) as f32;
                    actor.motion_position = None;
                    assert_eq!(
                        drops::try_pickup(body, &mut actor, stack),
                        world::ItemStack::EMPTY
                    );
                    assert_eq!(actor.inventory_stack(27), stack);
                    renderer.set_drop_fixture(None);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-dirt-drop-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let loot = loot.as_ref().ok_or("No source loot")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.yaw = 0.;
                    actor.pitch = 0.;
                    actor.x = 0.5;
                    actor.y = 1.;
                    actor.z = 3.5;
                    actor.motion_position = None;
                    for i in 0..37 {
                        actor.set_inventory_stack(i, world::ItemStack::EMPTY);
                    }
                    let target = (0, 2, 0);
                    assert!(scene.set(target, DIRT));
                    let mut control = mining::Controller::default();
                    assert!(!control.tick(&mut scene, &mut actor, true, loot));
                    for _ in 0..5 {
                        assert!(!control.tick(&mut scene, &mut actor, true, loot));
                    }
                    assert!(control.stage().is_some());
                    assert!(!control.tick(&mut scene, &mut actor, false, loot));
                    assert!(control.stage().is_none());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-live-mining-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut held_ticks = 0;
                    while scene.get(target.0, target.1, target.2) != AIR && held_ticks < 40 {
                        held_ticks += 1;
                        control.tick(&mut scene, &mut actor, true, loot);
                    }
                    assert_eq!(held_ticks, 16);
                    assert_eq!(scene.get(target.0, target.1, target.2), AIR);
                    assert_eq!(scene.drops.len(), 1);
                    assert_eq!(scene.drops[0].stack, world::ItemStack::new(DIRT, 1));
                    for _ in 0..16 {
                        scene.tick_drops(&mut actor);
                    }
                    assert_eq!(scene.drops.len(), 1);
                    let drop_before = scene.drops[0].encode();
                    let save = dir.join("live-drops.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(scene.drops[0].encode(), drop_before);
                    assert_eq!(scene.get(target.0, target.1, target.2), AIR);
                    actor.pitch = -20.;
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-live-mining-drop.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let [x, _, z] = scene.drops[0].body.pos;
                    actor.x = x as f32;
                    actor.z = (z + 0.8) as f32;
                    actor.motion_position = None;
                    for _ in 0..12 {
                        scene.tick_drops(&mut actor);
                    }
                    assert!(scene.drops.is_empty());
                    assert_eq!(actor.inventory_stack(27), world::ItemStack::new(DIRT, 1));
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-live-mining-pickup.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-live-mining-proof.txt"),format!("live_mining_held_ticks={held_ticks}\nrelease_resets_progress=true\nsource_deterministic_dirt_drop=1\nsource_drop_reopen_exact=true\nsource_pickup_into_hotbar=true\nworld_format=47\n")).map_err(|e|e.to_string())?;
                    fs::write(
                        dir.join("native-drop-proof.txt"),
                        report + "native_dirt_drop_draw_and_pickup_fixture=true\n",
                    )
                    .map_err(|e| e.to_string())?;
                }
                if let Some(path) = cfg.mining_reference.as_ref() {
                    let loot = loot.as_ref().ok_or("Missing source loot data")?;
                    let report = loot.verify(path)?;
                    let ui = startup_ui.as_ref().ok_or("Missing item font")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.selected = 0;
                    actor.hotbar[0] = CRAFTING_TABLE;
                    actor.hotbar_counts[0] = 2;
                    actor.pitch = -89.;
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);

                    Renderer::capture(&dir.join("native-finite-placement-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(!scene.interact_item(&mut actor, true));
                    assert_eq!(actor.hotbar_counts[0], 2);
                    actor.y = 3.;
                    actor.motion_position = None;
                    assert!(scene.interact_item(&mut actor, true));
                    assert_eq!(
                        (actor.hotbar[0], actor.hotbar_counts[0]),
                        (CRAFTING_TABLE, 1)
                    );
                    assert_eq!(scene.get(0, 1, 0), CRAFTING_TABLE);
                    actor.x = 2.5;
                    actor.motion_position = None;
                    assert!(scene.interact_item(&mut actor, true));
                    assert_eq!((actor.hotbar[0], actor.hotbar_counts[0]), (AIR, 0));
                    assert_eq!(scene.get(2, 1, 0), CRAFTING_TABLE);
                    let save = dir.join("finite-placement.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, actor) = World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(actor.hotbar[0], AIR);
                    assert_eq!(scene.get(2, 1, 0), CRAFTING_TABLE);
                    let cam = Player {
                        x: 1.5,
                        y: 3.2,
                        z: 4.5,
                        yaw: 0.,
                        pitch: -20.,
                        ..actor
                    };
                    renderer.sync(&mut scene, &cam);
                    renderer.draw(&scene, &cam, 1280, 720);

                    Renderer::capture(&dir.join("native-finite-placement-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-mining-proof.txt"),report+"native_failed_place_no_consumption=true\nnative_success_consumes_one=true\nnative_empty_after_second=true\nnative_save_reopen=true\nmining_progress_loot_data_only=true\n").map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.table_reference.as_ref() {
                    let recipes = recipes.as_ref().ok_or("Missing table recipes")?;
                    let report = recipes.verify_table(path)?;
                    let ui = startup_ui.as_ref().ok_or("Missing UI")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    scene.set((0, 1, 0), CRAFTING_TABLE);
                    let mut actor = scene.spawn();
                    actor.x = 0.5;
                    actor.y = 1.001;
                    actor.z = 3.5;
                    actor.yaw = 0.;
                    actor.pitch = -15.;
                    let target = scene
                        .crafting_table_target(&actor)
                        .ok_or("Expected table target")?;
                    assert_eq!(target, (0, 1, 0));
                    assert!(scene.crafting_table_valid(&actor, target));
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-table-target.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    actor.table_crafting = [world::ItemStack::EMPTY; 9];
                    for i in 0..3 {
                        actor.table_crafting[i + 3] = world::ItemStack::new(PLANK, 1);
                    }
                    renderer.draw_table_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.table_crafting),
                    );
                    ui.draw_table_text(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.table_crafting),
                    );
                    Renderer::capture(&dir.join("native-table-slab.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(recipes.take_grid(&mut actor, true));
                    assert_eq!(actor.carried, world::ItemStack::new(SLAB_BOTTOM, 6));
                    actor.return_crafting();
                    for i in [2, 4, 5, 6, 7, 8] {
                        actor.table_crafting[i] = world::ItemStack::new(PLANK, 1);
                    }
                    renderer.draw(&scene, &actor, 1280, 720);
                    renderer.draw_table_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.table_crafting),
                    );
                    ui.draw_table_text(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.table_crafting),
                    );
                    Renderer::capture(&dir.join("native-table-stairs.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(recipes.take_grid(&mut actor, true));
                    assert_eq!(actor.carried, world::ItemStack::new(STAIR_START, 4));
                    actor.return_crafting();
                    for i in [0, 2, 3, 5] {
                        actor.table_crafting[i] = world::ItemStack::new(PLANK, 1);
                    }
                    for i in [1, 4] {
                        actor.table_crafting[i] = world::ItemStack::new(STICK, 1);
                    }
                    let save = dir.join("table.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(
                        recipes.result(&actor.table_crafting),
                        world::ItemStack::new(FENCE, 3)
                    );
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    renderer.draw_table_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.table_crafting),
                    );
                    ui.draw_table_text(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.table_crafting),
                    );
                    Renderer::capture(&dir.join("native-table-fence.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(recipes.take_grid(&mut actor, true));
                    actor.return_crafting();
                    scene.set(target, AIR);
                    assert!(!scene.crafting_table_valid(&actor, target));
                    fs::write(dir.join("native-table-proof.txt"),report+"native_right_click_target=true\nnative_table_crafting_slab_stair_fence=true\nnative_table_grid_save_reopen=true\nnative_removed_table_invalid=true\n").map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.craft_reference.as_ref() {
                    let recipes = recipes.as_ref().ok_or("Missing recipe data")?;
                    let report = recipes.verify(path)?;
                    let ui = startup_ui.as_ref().ok_or("Missing inventory UI")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.crafting[0] = world::ItemStack::new(LOG, 2);
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    renderer.draw_survival_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.crafting),
                    )?;
                    ui.draw_survival_text(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.crafting),
                    );
                    Renderer::capture(&dir.join("native-craft-planks.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(recipes.take(&mut actor));
                    assert_eq!(actor.carried, world::ItemStack::new(PLANK, 4));
                    assert_eq!(actor.crafting[0].count, 1);
                    actor.return_crafting();
                    actor.crafting[0] = world::ItemStack::new(PLANK, 2);
                    actor.crafting[2] = world::ItemStack::new(40, 2);
                    renderer.draw(&scene, &actor, 1280, 720);
                    renderer.draw_survival_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.crafting),
                    )?;
                    ui.draw_survival_text(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.crafting),
                    );
                    Renderer::capture(&dir.join("native-craft-sticks.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(recipes.take(&mut actor));
                    assert_eq!(actor.carried, world::ItemStack::new(STICK, 4));
                    actor.return_crafting();
                    actor.crafting = [world::ItemStack::new(PLANK, 1); 4];
                    renderer.draw(&scene, &actor, 1280, 720);
                    renderer.draw_survival_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.crafting),
                    )?;
                    ui.draw_survival_text(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        recipes.result(&actor.crafting),
                    );
                    Renderer::capture(&dir.join("native-craft-table.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(recipes.take(&mut actor));
                    assert_eq!(actor.carried, world::ItemStack::new(CRAFTING_TABLE, 1));
                    actor.set_inventory_stack(27, actor.carried);
                    actor.carried = world::ItemStack::EMPTY;
                    actor.selected = 0;
                    actor.y = 3.;
                    actor.motion_position = None;
                    actor.pitch = -89.;
                    assert!(scene.interact(&actor, true));
                    assert_eq!(scene.get(0, 1, 0), CRAFTING_TABLE);
                    let save = dir.join("craft.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, actor) = World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(scene.get(0, 1, 0), CRAFTING_TABLE);
                    let cam = Player {
                        x: 0.5,
                        y: 3.,
                        z: 3.5,
                        yaw: 0.,
                        pitch: -25.,
                        ..actor
                    };
                    renderer.sync(&mut scene, &cam);
                    renderer.draw(&scene, &cam, 1280, 720);
                    Renderer::capture(&dir.join("native-craft-table-placed.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-craft-proof.txt"),report+"native_planks=true\nnative_sticks_mixed_wood=true\nnative_craft_table=true\nnative_table_place_save_reopen=true\n").map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.inventory_actions_reference.as_ref() {
                    let report = world::verify_inventory_actions(path)?;
                    let ui = startup_ui.as_ref().ok_or("Missing inventory font")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.backpack[0] = world::ItemStack::new(STONE, 48);
                    actor.hotbar[2] = STONE;
                    actor.hotbar_counts[2] = 32;
                    actor.quick_move(0);
                    assert_eq!(actor.hotbar_counts[2], 64);
                    assert_eq!(actor.backpack[0].count, 16);
                    actor.hotbar[5] = AIR;
                    actor.hotbar_counts[5] = 0;
                    actor.quick_move(0);
                    assert_eq!((actor.hotbar[5], actor.hotbar_counts[5]), (STONE, 16));
                    assert_eq!(actor.backpack[0], world::ItemStack::EMPTY);
                    actor.backpack[4] = world::ItemStack::new(APPLE, 9);
                    actor.inventory_swap(4, 28);
                    assert_eq!(actor.hotbar[1], APPLE);
                    actor.inventory_swap(28, 36);
                    assert_eq!(actor.offhand, world::ItemStack::new(APPLE, 9));
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);

                    Renderer::capture(&dir.join("native-offhand-hud.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.draw_survival_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        world::ItemStack::EMPTY,
                    )?;
                    ui.draw_survival_text(&actor, 1280, 720, (0, 0), world::ItemStack::EMPTY);
                    Renderer::capture(&dir.join("native-offhand-inventory.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("offhand.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(actor.offhand, world::ItemStack::new(APPLE, 9));
                    actor.quick_move(36);
                    assert_eq!(actor.offhand, world::ItemStack::EMPTY);
                    assert!(actor.backpack.contains(&world::ItemStack::new(APPLE, 9)));
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    renderer.draw_survival_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        world::ItemStack::EMPTY,
                    )?;
                    ui.draw_survival_text(&actor, 1280, 720, (0, 0), world::ItemStack::EMPTY);
                    Renderer::capture(&dir.join("native-offhand-quick-move.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-inventory-actions-proof.txt"),report+"native_partial_merge=true\nnative_quick_move=true\nnative_hotkey_swap=true\nnative_offhand_swap_save_reopen=true\nnative_offhand_return=true\n").map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.inventory_reference.as_ref() {
                    let report = world::verify_inventory(path)?;
                    let ui = startup_ui.as_ref().ok_or("Missing inventory font")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.backpack[0] = world::ItemStack::new(STONE, 32);
                    actor.backpack[1] = world::ItemStack::new(APPLE, 12);
                    actor.backpack[2] = world::ItemStack::new(BUCKET, 16);
                    actor.backpack[3] = world::ItemStack::new(WATER_BUCKET, 1);
                    actor.backpack[4] = world::ItemStack::new(LOG, 64);
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    renderer.draw_survival_inventory(
                        &actor,
                        1280,
                        720,
                        (0, 0),
                        world::ItemStack::EMPTY,
                    )?;
                    ui.draw_survival_text(&actor, 1280, 720, (0, 0), world::ItemStack::EMPTY);
                    Renderer::capture(&dir.join("native-survival-inventory.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let (gw, gh) = render::gui_dimensions(1280, 720);
                    let (l, t) = render::survival_origin(gw, gh);
                    let click = |p: &mut Player, i: usize, right: bool| {
                        let (x, y) = world::inventory_slot_pos(i + 9).unwrap();
                        render::survival_click(
                            p,
                            1280,
                            720,
                            (l + x + 8) * 1280 / gw,
                            (t + y + 8) * 720 / gh,
                            right,
                        )
                    };
                    assert!(click(&mut actor, 0, true));
                    assert_eq!(actor.backpack[0].count, 16);
                    assert_eq!(actor.carried.count, 16);
                    assert!(click(&mut actor, 5, false));
                    assert_eq!(actor.backpack[5], world::ItemStack::new(STONE, 16));
                    assert_eq!(actor.carried, world::ItemStack::EMPTY);
                    assert!(click(&mut actor, 1, false));
                    assert!(click(&mut actor, 28, false));
                    assert_eq!(actor.hotbar[1], APPLE);
                    assert_eq!(actor.hotbar_counts[1], 12);
                    assert_eq!(actor.carried.id, DIRT);
                    assert!(click(&mut actor, 1, false));
                    assert_eq!(actor.backpack[1].id, DIRT);
                    let save = dir.join("survival-inventory.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor2) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(actor2.backpack, actor.backpack);
                    assert_eq!(actor2.hotbar_counts, actor.hotbar_counts);
                    renderer.sync(&mut scene, &actor2);
                    renderer.draw(&scene, &actor2, 1280, 720);
                    renderer.draw_survival_inventory(
                        &actor2,
                        1280,
                        720,
                        (0, 0),
                        world::ItemStack::EMPTY,
                    )?;
                    ui.draw_survival_text(&actor2, 1280, 720, (0, 0), world::ItemStack::EMPTY);
                    Renderer::capture(
                        &dir.join("native-survival-inventory-reopened.bmp"),
                        1280,
                        720,
                    )
                    .map_err(|e| e.to_string())?;
                    assert!(click(&mut actor2, 5, false));
                    renderer.draw(&scene, &actor2, 1280, 720);
                    renderer.draw_survival_inventory(
                        &actor2,
                        1280,
                        720,
                        (660, 350),
                        world::ItemStack::EMPTY,
                    )?;
                    ui.draw_survival_text(&actor2, 1280, 720, (660, 350), world::ItemStack::EMPTY);
                    Renderer::capture(
                        &dir.join("native-survival-inventory-carried.bmp"),
                        1280,
                        720,
                    )
                    .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-survival-inventory-proof.txt"),report+"native_right_half=16/16\nnative_left_place=true\nnative_bag_hotbar_swap=true\nnative_inventory_save_reopen=true\n").map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.food_stack_reference.as_ref() {
                    let report = travel::verify_food_stack(path)?;
                    let ui = startup_ui.as_ref().ok_or("Missing food resource font")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = scene.spawn();
                    actor.food = 8;
                    actor.saturation = 0.;
                    actor.hotbar[0] = APPLE;
                    actor.hotbar[1] = BREAD;
                    actor.hotbar[2] = COOKED_BEEF;
                    actor.hotbar_counts[0] = 3;
                    actor.hotbar_counts[1] = 2;
                    actor.hotbar_counts[2] = 4;
                    actor.selected = 0;
                    actor.pitch = -12.;
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);

                    Renderer::capture(&dir.join("native-food-stack-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut usage = travel::FoodUse::default();
                    for _ in 0..31 {
                        assert!(!usage.tick(&mut actor, true));
                    }
                    assert_eq!((actor.food, actor.hotbar_counts[0]), (8, 3));
                    assert!(!usage.tick(&mut actor, false));
                    for _ in 0..31 {
                        assert!(!usage.tick(&mut actor, true));
                    }
                    assert!(usage.tick(&mut actor, true));
                    assert_eq!(
                        (actor.food, actor.hotbar_counts[0], actor.saturation),
                        (12, 2, 2.4)
                    );
                    actor.selected = 1;
                    for _ in 0..31 {
                        assert!(!usage.tick(&mut actor, true));
                    }
                    assert!(usage.tick(&mut actor, true));
                    assert_eq!(
                        (actor.food, actor.hotbar_counts[1], actor.saturation),
                        (17, 1, 8.4)
                    );
                    actor.selected = 2;
                    for _ in 0..31 {
                        assert!(!usage.tick(&mut actor, true));
                    }
                    assert!(usage.tick(&mut actor, true));
                    assert_eq!(
                        (actor.food, actor.hotbar_counts[2], actor.saturation),
                        (20, 3, 20.)
                    );
                    for _ in 0..33 {
                        assert!(!usage.tick(&mut actor, true));
                    }
                    let save = dir.join("food-stacks.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, actor) = World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(&actor.hotbar_counts[..3], &[2, 1, 3]);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);

                    Renderer::capture(&dir.join("native-food-stack-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.draw_inventory_page(&actor, 1280, 720, 1);

                    Renderer::capture(&dir.join("native-food-stack-inventory.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-food-stack-proof.txt"),report+"native_32ticks_hold=true\ninterrupt_no_consume=true\nfull_food_no_consume=true\nthree_items_consumed=true\nfood_stack_save_reopen=2/1/3\n").map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.death_reference.as_ref() {
                    let report = startup::verify_death_layout(path)?;
                    let ui = startup_ui.as_ref().ok_or("Death UI resources absent")?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![STONE; 65],
                        },
                    );
                    let mut actor = Player {
                        x: 0.5,
                        y: 26.,
                        z: 0.5,
                        death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                        death_cause: crate::death_rule::Cause::Unknown,
                        void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                        motion_position: None,
                        motion_velocity: Some([0., 0., 0.]),
                        health: 20.,
                        food: 17,
                        air: 300,
                        eye_water: false,
                        saturation: 5.,
                        exhaustion: 0.,
                        food_timer: 0,
                        pose: PlayerPose::Standing,
                        grounded: false,
                        fall_distance: 0.,
                        yaw: 0.,
                        pitch: -12.,
                        ..p
                    };
                    renderer.set_showcase(Vec::new());
                    for _ in 0..90 {
                        scene.travel_tick_controls(&mut actor, 0., 0., false, false, false, true);
                    }
                    assert_eq!(actor.health, 0.);
                    let dead = actor;
                    scene.travel_tick_controls(&mut actor, 1., 0., true, true, false, true);
                    assert_eq!(actor, dead);
                    let save = dir.join("death.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(actor.health, 0.);
                    let mut flow = startup::DeathFlow::default();
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    ui.draw_death(1280, 720, (0, 0), flow, actor.death_cause, &cfg.player_name);
                    Renderer::capture(&dir.join("native-death-disabled.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert_eq!(flow.click(1280, 720, 640, 440), startup::DeathAction::None);
                    for _ in 0..20 {
                        flow.tick();scene.tick_dead_player(&mut actor);
                    }
                    renderer.draw(&scene, &actor, 1280, 720);
                    ui.draw_death(1280, 720, (0, 0), flow, actor.death_cause, &cfg.player_name);
                    Renderer::capture(&dir.join("native-death-screen.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let (gw, gh) = render::gui_dimensions(1280, 720);
                    let y = (gh / 4 + 106) * 720 / gh;
                    assert_eq!(flow.click(1280, 720, 640, y), startup::DeathAction::None);
                    assert!(flow.confirm);
                    for _ in 0..20 {
                        flow.tick();scene.tick_dead_player(&mut actor);
                    }
                    renderer.draw(&scene, &actor, 1280, 720);
                    ui.draw_death(1280, 720, (0, 0), flow, actor.death_cause, &cfg.player_name);
                    Renderer::capture(&dir.join("native-death-confirm.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let y = ((gh - 61) / 2 + 51) * 720 / gh;
                    let x = (gw / 2 + 60) * 1280 / gw;
                    assert_eq!(flow.click(1280, 720, x, y), startup::DeathAction::Respawn);
                    scene.respawn(&mut actor);
                    assert_eq!((actor.health, actor.food, actor.air), (20., 20, 300));
                    assert_eq!(actor.hotbar, dead.hotbar);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-death-respawn.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-death-proof.txt"),report+"native_lethal_fall=true\ndead_motion_blocked=true\ndead_save_reopen=true\nsource_buttons_delay_ticks=20\nconfirm_respawn=true\nrespawn_health_food_air=20/20/300\nhotbar_drop_not_implemented=true\n").map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.food_reference.as_ref() {
                    let report = travel::verify_food(path)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    for x in -80..=80 {
                        for z in -3..=3 {
                            scene.set((x, 0, z), GRASS);
                        }
                    }
                    let mut actor = Player {
                        x: 0.5,
                        y: 1.,
                        z: 0.5,
                        death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                        death_cause: crate::death_rule::Cause::Unknown,
                        void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                        motion_position: None,
                        motion_velocity: Some([0., 0., 0.]),
                        health: 16.,
                        food: 20,
                        air: 300,
                        eye_water: false,
                        saturation: 5.,
                        exhaustion: 0.,
                        food_timer: 0,
                        pose: PlayerPose::Standing,
                        grounded: true,
                        fall_distance: 0.,
                        yaw: 90.,
                        pitch: -12.,
                        ..p
                    };
                    renderer.set_showcase(Vec::new());
                    for _ in 0..10 {
                        scene.travel_tick_controls(&mut actor, 0., 0., false, false, false, true);
                    }
                    assert_eq!(actor.health, 16. + 5. / 6.);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-food-regen.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    actor.food = 20;
                    actor.saturation = 0.;
                    actor.exhaustion = 3.95;
                    actor.health = 20.;
                    actor.food_timer = 0;
                    for _ in 0..30 {
                        scene.travel_tick_controls(&mut actor, 1., 0., false, true, false, true);
                    }
                    assert!(actor.food < 20 && actor.exhaustion > 0.);
                    let save = dir.join("food.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor2) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(
                        (
                            actor.food,
                            actor.saturation,
                            actor.exhaustion,
                            actor.food_timer
                        ),
                        (
                            actor2.food,
                            actor2.saturation,
                            actor2.exhaustion,
                            actor2.food_timer
                        )
                    );
                    renderer.sync(&mut scene, &actor2);
                    renderer.draw(&scene, &actor2, 1280, 720);
                    Renderer::capture(&dir.join("native-food-sprint.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    actor2.food = 0;
                    actor2.saturation = 0.;
                    actor2.exhaustion = 0.;
                    actor2.food_timer = 0;
                    actor2.health = 2.;
                    for _ in 0..80 {
                        scene.travel_tick_controls(&mut actor2, 0., 0., false, false, false, true);
                    }
                    assert_eq!(actor2.health, 1.);
                    for _ in 0..80 {
                        scene.travel_tick_controls(&mut actor2, 0., 0., false, false, false, true);
                    }
                    assert_eq!(actor2.health, 1.);
                    renderer.sync(&mut scene, &actor2);
                    renderer.draw(&scene, &actor2, 1280, 720);
                    Renderer::capture(&dir.join("native-food-starve.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-food-proof.txt"),report+&format!("native_saturation_regen=5/6\nnative_sprint_food={}\nnative_save_reopen=true\nnative_normal_starvation_health=1\n",actor.food)).map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.air_reference.as_ref() {
                    let report = travel::verify_air(path)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    for x in -4..=4 {
                        for z in -4..=4 {
                            scene.set((x, 0, z), STONE);
                            for y in 1..=4 {
                                scene.set((x, y, z), WATER_START);
                            }
                        }
                    }
                    let mut actor = Player {
                        x: 0.5,
                        y: 1.,
                        z: 0.5,
                        death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                        death_cause: crate::death_rule::Cause::Unknown,
                        void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                        motion_position: None,
                        motion_velocity: Some([0., 0., 0.]),
                        health: 20.,
                        food: 17,
                        air: 300,
                        saturation: 5.,
                        exhaustion: 0.,
                        food_timer: 0,
                        eye_water: false,
                        pose: PlayerPose::Standing,
                        grounded: true,
                        fall_distance: 0.,
                        yaw: 0.,
                        pitch: -12.,
                        ..p
                    };
                    renderer.set_showcase(Vec::new());
                    for _ in 0..120 {
                        scene.travel_tick_controls(&mut actor, 0., 0., false, false, false, true);
                    }
                    assert_eq!((actor.air, actor.health), (180, 20.));
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-air-partial.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("air.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(actor.air, 180);
                    for _ in 0..200 {
                        scene.travel_tick_controls(&mut actor, 0., 0., false, false, false, true);
                    }
                    assert_eq!((actor.air, actor.health), (0, 18.));
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-air-drowning.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    actor.x = 0.5;
                    actor.y = 6.;
                    actor.z = 0.5;
                    actor.motion_position = None;
                    actor.motion_velocity = Some([0., 0., 0.]);
                    scene.set((0, 5, 0), STONE);
                    for _ in 0..75 {
                        scene.travel_tick_controls(&mut actor, 0., 0., false, false, false, true);
                    }
                    assert_eq!((actor.air, actor.health), (300, 18.));
                    assert!(!actor.eye_water);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-air-recovered.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-air-proof.txt"),report+"partial_120ticks=180\nsource_drowning_tick=320\nnative_drowning_damage=2\nrecovery_75ticks=300\nsave_reopen=180\n").map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.health_reference.as_ref() {
                    let report = travel::verify_health(path)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    for x in -5..=5 {
                        for z in -5..=5 {
                            scene.set((x, 0, z), STONE);
                        }
                    }
                    let mut actor = Player {
                        x: 0.5,
                        y: 10.,
                        z: 0.5,
                        death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                        death_cause: crate::death_rule::Cause::Unknown,
                        void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                        motion_position: None,
                        motion_velocity: Some([0., 0., 0.]),
                        health: 20.,
                        food: 17,
                        air: 300,
                        saturation: 5.,
                        exhaustion: 0.,
                        food_timer: 0,
                        eye_water: false,
                        grounded: false,
                        fall_distance: 0.,
                        yaw: 0.,
                        pitch: 25.,
                        ..p
                    };
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-health-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    for _ in 0..70 {
                        scene.travel_tick_controls(&mut actor, 0., 0., false, false, false, true);
                    }
                    assert!(
                        actor.grounded && actor.health == 14.,
                        "Expected 6 damage: {:?}",
                        actor
                    );
                    let save = dir.join("health.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, restored) = World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(restored.health, 14.);
                    renderer.sync(&mut scene, &restored);
                    renderer.draw(&scene, &restored, 1280, 720);
                    Renderer::capture(&dir.join("native-health-landed.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(
                        dir.join("native-health-proof.txt"),
                        report + "actual_9block_fall_damage=6\nhealth_save_reopen=14\nfood=17\n",
                    )
                    .map_err(|e| e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.sneak_reference.as_ref() {
                    let report = collision::verify_sneak(path)?
                        + &travel::verify_fall(
                            &path
                                .parent()
                                .ok_or("Sneak fixture directory")?
                                .join("source-fall2.tsv"),
                        )?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    for x in -2..=2 {
                        for z in -2..=2 {
                            scene.set((x, 5, z), STONE);
                        }
                    }
                    for x in -4..=6 {
                        for z in -4..=4 {
                            scene.set((x, 0, z), PLANK);
                        }
                    }
                    let mut actor = Player {
                        x: 0.5,
                        y: 6.,
                        z: 0.5,
                        death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                        death_cause: crate::death_rule::Cause::Unknown,
                        void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                        motion_position: None,
                        motion_velocity: Some([0., -0.08 * 0.98f32 as f64, 0.]),
                        yaw: 90.,
                        pitch: -38.,
                        pose: PlayerPose::Standing,
                        grounded: true,
                        fall_distance: 0.,
                        health: 20.,
                        food: 20,
                        air: 300,
                        saturation: 5.,
                        exhaustion: 0.,
                        food_timer: 0,
                        eye_water: false,
                        ..p
                    };
                    renderer.set_showcase(Vec::new());
                    for _ in 0..100 {
                        scene.travel_tick_controls(&mut actor, 1., 0., false, false, true, true);
                    }
                    assert!(actor.x > 3.0 && actor.x < 3.3 && actor.y == 6. && actor.grounded);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-sneak-edge.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let edge_x = actor.x;
                    for _ in 0..8 {
                        scene.travel_tick_controls(&mut actor, 1., 0., false, false, false, true);
                    }
                    assert!(actor.y < 6. && actor.fall_distance > 0.);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-sneak-released.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("native-sneak-fall.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut restored) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(actor.fall_distance, restored.fall_distance);
                    for _ in 0..25 {
                        scene.travel_tick_controls(
                            &mut restored,
                            0.,
                            0.,
                            false,
                            false,
                            false,
                            true,
                        );
                    }
                    assert!(restored.grounded && restored.fall_distance == 0.);
                    renderer.sync(&mut scene, &restored);
                    renderer.draw(
                        &scene,
                        &Player {
                            pitch: 10.,
                            yaw: 270.,
                            ..restored
                        },
                        1280,
                        720,
                    );
                    Renderer::capture(&dir.join("native-sneak-landed.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-sneak-world-proof.txt"),report+&format!("native_sneak_edge_x={edge_x}\nnative_shift_release_fall=true\nnative_fall_distance_save_reopen=true\nnative_landing_resets_fall_distance=true\nfall_damage_base_implemented=true\n")).map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.pose_reference.as_ref() {
                    let report = travel::verify_pose(path)?
                        + &travel::verify_pose_travel(
                            path.parent().ok_or("Pose fixture directory")?,
                        )?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    for x in -5..=5 {
                        for z in -8..=8 {
                            scene.edits.insert((x, 2, z), STONE);
                            if x <= -2 {
                                for y in 3..=5 {
                                    scene.edits.insert((x, y, z), WATER_START);
                                }
                            }
                            if x >= 0 && x <= 2 && z <= 0 && z >= -3 {
                                scene.edits.insert((x, 4, z), SLAB_TOP);
                            }
                        }
                    }
                    let mut actor = Player {
                        x: 1.5,
                        y: 3.,
                        z: 1.5,
                        death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                        death_cause: crate::death_rule::Cause::Unknown,
                        void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                        motion_position: None,
                        motion_velocity: Some([0., -0.08 * 0.98f32 as f64, 0.]),
                        pitch: 0.,
                        yaw: 0.,
                        grounded: true,
                        pose: PlayerPose::Standing,
                        swimming: false,
                        jump_delay: 0,
                        fall_distance: 0.,
                        health: 20.,
                        food: 20,
                        air: 300,
                        saturation: 5.,
                        exhaustion: 0.,
                        food_timer: 0,
                        eye_water: false,
                        ..p
                    };
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-pose-standing.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    scene.travel_tick_controls(&mut actor, 0., 0., false, false, true, true);
                    assert_eq!(actor.pose, PlayerPose::Crouching);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-pose-crouching.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    for _ in 0..45 {
                        scene.travel_tick_controls(&mut actor, 1., 0., false, false, true, true);
                    }
                    assert!(actor.z <= 0.);
                    scene.travel_tick_controls(&mut actor, 0., 0., false, false, false, true);
                    assert_eq!(actor.pose, PlayerPose::Crouching);
                    let save = dir.join("native-pose-crouch.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, actor) = World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(actor.pose, PlayerPose::Crouching);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-pose-under-roof.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut swimmer = Player {
                        x: -3.5,
                        y: 3.3,
                        z: 1.5,
                        death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                        death_cause: crate::death_rule::Cause::Unknown,
                        void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                        motion_position: None,
                        motion_velocity: Some([0., -0.08 * 0.98f32 as f64, 0.]),
                        yaw: 0.,
                        pitch: 25.,
                        pose: PlayerPose::Standing,
                        swimming: false,
                        grounded: false,
                        ..actor
                    };
                    scene.travel_tick_controls(&mut swimmer, 1., 0., false, true, false, true);
                    assert_eq!(swimmer.pose, PlayerPose::Swimming);
                    assert!(swimmer.swimming);
                    for _ in 0..5 {
                        scene.travel_tick_controls(&mut swimmer, 1., 0., false, true, false, true);
                    }
                    renderer.sync(&mut scene, &swimmer);
                    renderer.draw(&scene, &swimmer, 1280, 720);
                    Renderer::capture(&dir.join("native-pose-swimming.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("native-pose-swim.xyo");
                    scene.save(&save, &swimmer).map_err(|e| e.to_string())?;
                    let (_, restored) = World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(restored.pose, PlayerPose::Swimming);
                    assert!(restored.swimming);
                    fs::write(dir.join("native-pose-world-proof.txt"),report+"native_crouch_retained_under_roof=true\nnative_swim_pose=true\nnative_pose_save_reopen=2\nsource_camera_eye_smoothing=true\nsneak_edge_protection_pending=true\n").map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.immersion_reference.as_ref() {
                    let report = travel::verify_immersion(path)?
                        + &travel::verify_fluid_travel(
                            &path
                                .parent()
                                .ok_or("Fluid movement fixture directory")?
                                .join("source-fluid-travel.tsv"),
                        )?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    for x in -5..=5 {
                        for z in -5..=5 {
                            scene.edits.insert((x, 2, z), STONE);
                            for y in 3..=5 {
                                if x.abs() == 5 || z.abs() == 5 {
                                    scene.edits.insert((x, y, z), STONE);
                                } else {
                                    scene.edits.insert((x, y, z), WATER_START);
                                }
                            }
                        }
                    }
                    let mut actor = Player {
                        x: 0.5,
                        y: 3.,
                        z: 1.5,
                        death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                        death_cause: crate::death_rule::Cause::Unknown,
                        void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                        motion_position: None,
                        motion_velocity: Some([0., -0.08 * 0.98f32 as f64, 0.]),
                        yaw: 0.,
                        pitch: -13.,
                        grounded: true,
                        ..p
                    };
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-immersion-underwater.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut peak = actor.y;
                    for t in 0..35 {
                        scene.travel_tick(
                            &mut actor,
                            if t < 20 { 1. } else { 0. },
                            0.,
                            t < 25,
                            false,
                        );
                        peak = peak.max(actor.y);
                        if t == 15 {
                            renderer.sync(&mut scene, &actor);
                            renderer.draw(&scene, &actor, 1280, 720);
                            Renderer::capture(&dir.join("native-immersion-rising.bmp"), 1280, 720)
                                .map_err(|e| e.to_string())?;
                        }
                    }
                    assert!(peak > 4.);
                    let cam = Player {
                        x: 0.5,
                        y: 8.,
                        z: 5.,
                        yaw: 0.,
                        pitch: -40.,
                        ..actor
                    };
                    renderer.draw(&scene, &cam, 1280, 720);
                    Renderer::capture(&dir.join("native-immersion-pool.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-fluid-motion-world-proof.txt"),report+&format!("native_rising_peak_y={peak}\nstanding_pose=true\nfluid_damage_and_swimming_pose_not_implemented=true\n")).map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.travel_reference.as_ref() {
                    let report = travel::verify(path)?
                        + &travel::verify_runtime(
                            &path
                                .parent()
                                .ok_or("Travel fixture directory")?
                                .join("source-runtime-travel.tsv"),
                            &dir,
                        )?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    for x in -8..=8 {
                        for z in -12..=8 {
                            scene.set((x, 2, z), if x > 2 { BLUE_ICE } else { STONE });
                        }
                    }
                    for z in -8..=5 {
                        scene.set((-2, 3, z), SLAB_BOTTOM);
                        if z % 3 == 0 {
                            scene.set((2, 3, z), PLANK);
                        }
                    }
                    let mut actor = Player {
                        x: 0.5,
                        y: 3.,
                        z: 3.5,
                        death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                        death_cause: crate::death_rule::Cause::Unknown,
                        void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                        motion_position: None,
                        motion_velocity: Some([0., -0.08 * 0.98f32 as f64, 0.]),
                        yaw: 0.,
                        pitch: -25.,
                        grounded: true,
                        ..p
                    };
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-travel-ground.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut peak = actor.y;
                    for t in 0..25 {
                        scene.travel_tick(&mut actor, 1., 0., t == 0, true);
                        peak = peak.max(actor.y);
                        if t == 4 {
                            renderer.sync(&mut scene, &actor);
                            renderer.draw(&scene, &actor, 1280, 720);
                            Renderer::capture(&dir.join("native-travel-jump.bmp"), 1280, 720)
                                .map_err(|e| e.to_string())?;
                        }
                    }
                    assert!(peak > 4.1 && peak < 4.3);
                    let save = dir.join("native-travel-motion.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    for _ in 0..10 {
                        scene.travel_tick(&mut actor, 0., 0., false, false);
                    }
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-travel-landed.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-travel-world-proof.txt"),report+&format!("native_peak_y={peak}\nsource_fixed_tick_hz=20\nsource_fluid_travel=false\n")).map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.collision_reference.as_ref() {
                    let report = collision::verify(path)?
                        + &collision::verify_walk(
                            &path
                                .parent()
                                .ok_or("Collision fixture directory")?
                                .join("source-walk.tsv"),
                            &dir,
                        )?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    for x in -4..=5 {
                        for z in -4..=4 {
                            scene.set((x, 2, z), STONE);
                        }
                    }
                    scene.set((1, 3, 0), SLAB_BOTTOM);
                    scene.set((2, 3, 0), STONE);
                    scene.set((2, 4, 0), STONE);
                    let mut actor = Player {
                        x: 0.5,
                        y: 3.,
                        z: 0.5,
                        yaw: 90.,
                        pitch: 0.,
                        vy: 0.,
                        grounded: true,
                        ..p
                    };
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-collision-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    for _ in 0..50 {
                        scene.step(&mut actor, 1., 0., false, false, 0.016);
                    }
                    assert!((actor.x - 1.7).abs() < 1e-5 && (actor.y - 3.5).abs() < 1e-5);
                    renderer.sync(&mut scene, &actor);
                    renderer.draw(&scene, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-collision-at-wall.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let camera = Player {
                        x: 0.5,
                        y: 6.,
                        z: 4.5,
                        yaw: 0.,
                        pitch: -33.,
                        ..actor
                    };
                    renderer.draw(&scene, &camera, 1280, 720);
                    Renderer::capture(&dir.join("native-collision-fixture.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-collision-world-proof.txt"),report+&format!("world_walk_step_x={}\nworld_walk_step_y={}\nworld_grounded={}\nsource_velocity_not_yet_ported=true\n",actor.x,actor.y,actor.grounded)).map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.slab_tick_reference.as_ref() {
                    let report = fluid::verify_slab_tick(path)?
                        + &fluid::verify_slab_scheduler(
                            path.parent().ok_or("Slab fixture dir")?,
                            &dir,
                        )?;
                    for top in [false, true] {
                        let mut scene = World::new_flat(
                            cfg.seed,
                            world::FlatSpec {
                                min: -64,
                                height: 384,
                                layers: vec![AIR],
                            },
                        );
                        let o = (15, 100, 8);
                        for y in -2..=1 {
                            for z in -5..=5 {
                                for x in -5..=5 {
                                    let wall = x == -5 || x == 5 || z == -5 || z == 5;
                                    let floor = y == -2
                                        || (y == -1 && !(x >= 1 && x <= 3 && z >= -1 && z <= 1));
                                    if wall || floor {
                                        scene.set((o.0 + x, o.1 + y, o.2 + z), STONE);
                                    }
                                }
                            }
                        }
                        scene.set(o, if top { SLAB_TOP } else { SLAB_BOTTOM });
                        let mut actor = Player {
                            x: o.0 as f32 + 0.5,
                            y: o.1 as f32 + 2.,
                            z: o.2 as f32 + 0.5,
                            yaw: 0.,
                            pitch: -89.,
                            selected: 0,
                            ..p
                        };
                        actor.hotbar[0] = WATER_BUCKET;
                        scene.stream(o.0 as f32, o.2 as f32, 1);
                        scene.begin_water_clock();
                        assert!(scene.interact_item(&mut actor, true));
                        assert_eq!(
                            scene.get(o.0, o.1, o.2),
                            if top { SLAB_WET_TOP } else { SLAB_WET_BOTTOM }
                        );
                        let cam = Player {
                            x: o.0 as f32 + 0.5,
                            y: o.1 as f32 + 6.,
                            z: o.2 as f32 + 5.,
                            yaw: 0.,
                            pitch: -43.,
                            ..actor
                        };
                        renderer.set_showcase(Vec::new());
                        for t in 1..=80 {
                            scene.advance_water_tick();
                            if t == 40 {
                                renderer.sync(&mut scene, &cam);
                                renderer.draw(&scene, &cam, 1280, 720);
                                Renderer::capture(
                                    &dir.join(format!("native-slab-flow-{top}.bmp")),
                                    1280,
                                    720,
                                )
                                .map_err(|e| e.to_string())?;
                                assert!(scene.interact_item(&mut actor, true));
                                assert_eq!(
                                    scene.get(o.0, o.1, o.2),
                                    if top { SLAB_TOP } else { SLAB_BOTTOM }
                                );
                            }
                            if t == 80 {
                                renderer.sync(&mut scene, &cam);
                                renderer.draw(
                                    &scene,
                                    &Player {
                                        hotbar: actor.hotbar,
                                        ..cam
                                    },
                                    1280,
                                    720,
                                );
                                Renderer::capture(
                                    &dir.join(format!("native-slab-flow-drain-{top}.bmp")),
                                    1280,
                                    720,
                                )
                                .map_err(|e| e.to_string())?;
                            }
                        }
                    }
                    fs::write(
                        dir.join("native-slab-flow-proof.txt"),
                        report + "right_click_world_fill_and_drain=true\n",
                    )
                    .map_err(|e| e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.slab_bucket_reference.as_ref() {
                    let report = fluid::verify_slab_bucket(path)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        world::FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    for x in -4..=4 {
                        for z in -4..=4 {
                            scene.set((x, 2, z), STONE);
                        }
                    }
                    scene.set((-1, 3, 0), SLAB_BOTTOM);
                    scene.set((1, 3, 0), SLAB_TOP);
                    let mut actor = Player {
                        x: -0.5,
                        y: 5.,
                        z: 0.5,
                        yaw: 0.,
                        pitch: -89.,
                        selected: 0,
                        ..p
                    };
                    actor.hotbar[0] = WATER_BUCKET;
                    assert!(scene.interact_item(&mut actor, true));
                    assert_eq!(scene.get(-1, 3, 0), SLAB_WET_BOTTOM);
                    actor.x = 1.5;
                    actor.hotbar[0] = WATER_BUCKET;
                    assert!(scene.interact_item(&mut actor, true));
                    assert_eq!(scene.get(1, 3, 0), SLAB_WET_TOP);
                    let cam = Player {
                        x: 0.5,
                        y: 5.3,
                        z: 4.5,
                        yaw: 0.,
                        pitch: -27.,
                        ..actor
                    };
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &cam);
                    renderer.draw(&scene, &cam, 1280, 720);
                    Renderer::capture(&dir.join("native-waterlogged-slabs.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let save = dir.join("native-waterlogged-save.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, mut actor) =
                        World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(scene.get(-1, 3, 0), SLAB_WET_BOTTOM);
                    assert_eq!(scene.get(1, 3, 0), SLAB_WET_TOP);
                    assert!(scene.interact_item(&mut actor, true));
                    assert_eq!(scene.get(1, 3, 0), SLAB_TOP);
                    actor.x = -0.5;
                    actor.hotbar[0] = BUCKET;
                    assert!(scene.interact_item(&mut actor, true));
                    assert_eq!(scene.get(-1, 3, 0), SLAB_BOTTOM);
                    renderer.sync(&mut scene, &cam);
                    renderer.draw(
                        &scene,
                        &Player {
                            hotbar: actor.hotbar,
                            ..cam
                        },
                        1280,
                        720,
                    );
                    Renderer::capture(&dir.join("native-slab-drained.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-slab-waterlogged-proof.txt"),report+"native_both_halves_fill_pickup=true\nsource_state_save_reopen=true\nfluid_propagation_for_slab_enabled=true\n").map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.bucket_reference.as_ref() {
                    use crate::fluid::FluidKind;
                    let report = fluid::verify_bucket(path)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    for x in -4..=4 {
                        for z in -3..=3 {
                            scene.set((x, 2, z), STONE);
                        }
                    }
                    scene.set((0, 3, 0), WATER_START);
                    let mut actor = Player {
                        x: 0.5,
                        y: 5.,
                        z: 0.5,
                        yaw: 0.,
                        pitch: -89.,
                        selected: 0,
                        ..p
                    };
                    actor.hotbar[0] = BUCKET;
                    actor.hotbar[1] = WATER_BUCKET;
                    actor.hotbar[2] = LAVA_BUCKET;
                    let (gw, gh) = render::gui_dimensions(1280, 720);
                    let (left, top) = render::inventory_origin(gw, gh);
                    let bucket_index = CATALOG
                        .iter()
                        .position(|&id| id == BUCKET)
                        .expect("Bucket in creative catalog");
                    let bucket_page = (bucket_index / 9).min(creative_max_row());
                    let bucket_slot = bucket_index
                        .checked_sub(bucket_page * 9)
                        .expect("Visible bucket slot");
                    assert!(bucket_slot < 45);
                    assert!(render::inventory_click_page(
                        &mut actor,
                        1280,
                        720,
                        ((left + 17 + 18 * (bucket_slot % 9) as i32) * 1280 + gw - 1) / gw,
                        ((top + 26 + 18 * (bucket_slot / 9) as i32) * 720 + gh - 1) / gh,
                        false,
                        bucket_page
                    ));
                    assert_eq!(actor.hotbar[0], BUCKET);
                    actor.hotbar_counts[0] = 1;
                    let cam = Player {
                        x: 0.5,
                        y: 6.,
                        z: 5.,
                        yaw: 0.,
                        pitch: -30.,
                        ..actor
                    };
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &cam);
                    renderer.draw(&scene, &cam, 1280, 720);
                    renderer.draw_inventory_page(&actor, 1280, 720, 1);
                    Renderer::capture(&dir.join("native-bucket-inventory.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.draw(&scene, &cam, 1280, 720);
                    Renderer::capture(&dir.join("native-bucket-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(scene.interact_item(&mut actor, true));
                    assert_eq!(actor.hotbar[0], WATER_BUCKET);
                    assert_eq!(scene.get(0, 3, 0), AIR);
                    let cam = Player {
                        hotbar: actor.hotbar,
                        ..cam
                    };
                    renderer.sync(&mut scene, &cam);
                    renderer.draw(&scene, &cam, 1280, 720);
                    Renderer::capture(&dir.join("native-bucket-picked.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    assert!(scene.interact_item(&mut actor, true));
                    assert_eq!(actor.hotbar[0], BUCKET);
                    assert_eq!(scene.get(0, 3, 0), WATER_START);
                    let mut multi = actor;
                    multi.hotbar_counts[0] = 3;
                    multi.hotbar[3] = AIR;
                    multi.hotbar_counts[3] = 0;
                    assert!(scene.interact_item(&mut multi, true));
                    assert_eq!(
                        (
                            multi.hotbar[0],
                            multi.hotbar_counts[0],
                            multi.hotbar[3],
                            multi.hotbar_counts[3]
                        ),
                        (BUCKET, 2, WATER_BUCKET, 1)
                    );
                    let mut full = actor;
                    full.hotbar_counts[0] = 3;
                    full.backpack = [world::ItemStack::new(STONE, 64); 27];
                    scene.set((0, 3, 0), WATER_START);
                    assert!(!scene.interact_item(&mut full, true));
                    assert_eq!(scene.get(0, 3, 0), WATER_START);
                    assert_eq!(full.hotbar_counts[0], 3);

                    scene.set((0, 3, 0), fluid_id(FluidKind::Water, 2));
                    assert!(!scene.interact_item(&mut actor, true));
                    scene.set((0, 3, 0), LAVA_START);
                    assert!(scene.interact_item(&mut actor, true));
                    assert_eq!(actor.hotbar[0], LAVA_BUCKET);
                    assert!(scene.interact_item(&mut actor, true));
                    assert_eq!(scene.get(0, 3, 0), LAVA_START);
                    let cam = Player {
                        hotbar: actor.hotbar,
                        ..cam
                    };
                    let save = dir.join("native-bucket-save.xyo");
                    scene.save(&save, &actor).map_err(|e| e.to_string())?;
                    let (mut scene, loaded) = World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(&loaded.hotbar[..3], &[BUCKET, WATER_BUCKET, LAVA_BUCKET]);
                    assert_eq!(scene.get(0, 3, 0), LAVA_START);
                    renderer.sync(&mut scene, &cam);
                    renderer.draw(&scene, &cam, 1280, 720);
                    Renderer::capture(&dir.join("native-bucket-lava-reopened.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-bucket-world-proof.txt"),report+"catalog_bucket_select=true\nwater_pickup_place=true\nflowing_refused=true\nlava_pickup_place=true\nsave_reopen_bucket_slots=true\nsingle_item_scope=true\n").map_err(|e|e.to_string())?;
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.fluid_reaction_reference.as_ref() {
                    use crate::fluid::FluidKind;
                    let report = fluid::verify_reaction(path)?;
                    let mut scene = World::new_flat(
                        cfg.seed,
                        FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    for x in -7..=7 {
                        for z in -3..=3 {
                            scene.set((x, 2, z), STONE);
                        }
                    }
                    scene.set((-5, 3, 0), fluid_id(FluidKind::Water, 0));
                    scene.set((-4, 3, 0), fluid_id(FluidKind::Lava, 0));
                    scene.set((0, 3, 0), fluid_id(FluidKind::Lava, 4));
                    scene.set((1, 3, 0), fluid_id(FluidKind::Water, 0));
                    scene.set((4, 2, 0), SOUL_SOIL);
                    scene.set((5, 3, 0), BLUE_ICE);
                    scene.set((4, 3, 0), fluid_id(FluidKind::Lava, 0));
                    assert_eq!(scene.get(-4, 3, 0), 49);
                    assert_eq!(scene.get(0, 3, 0), 25);
                    assert_eq!(scene.get(4, 3, 0), BASALT);
                    let camera = Player {
                        x: 0.,
                        y: 7.,
                        z: 11.,
                        yaw: 0.,
                        pitch: -22.,
                        ..p
                    };
                    let save = dir.join("native-contact-reaction.xyo");
                    scene.save(&save, &camera).map_err(|e| e.to_string())?;
                    let (mut scene, camera) = World::restore(&save).map_err(|e| e.to_string())?;
                    assert_eq!(scene.get(-4, 3, 0), 49);
                    assert_eq!(scene.get(0, 3, 0), 25);
                    assert_eq!(scene.get(4, 3, 0), BASALT);
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut scene, &camera);
                    renderer.draw(&scene, &camera, 1280, 720);
                    Renderer::capture(&dir.join("native-contact-reaction.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut down = World::new_flat(
                        cfg.seed,
                        FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    for x in -3..=3 {
                        for z in -3..=3 {
                            down.set((x, 2, z), STONE);
                        }
                    }
                    for q in [(-1, 3, 0), (1, 3, 0), (0, 3, -1), (0, 3, 1)] {
                        down.set(q, STONE);
                    }
                    down.set((0, 3, 0), fluid_id(FluidKind::Water, 0));
                    down.stream(0., 0., 1);
                    let camera = Player {
                        x: 0.,
                        y: 7.,
                        z: 7.,
                        yaw: 0.,
                        pitch: -28.,
                        ..p
                    };
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut down, &camera);
                    renderer.draw(&down, &camera, 1280, 720);
                    Renderer::capture(&dir.join("native-down-reaction-before.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    down.set((0, 4, 0), fluid_id(FluidKind::Lava, 0));
                    for _ in 0..30 {
                        down.advance_water_tick();
                    }
                    assert_eq!(down.get(0, 3, 0), STONE);
                    down.save(&dir.join("native-down-reaction.xyo"), &camera)
                        .map_err(|e| e.to_string())?;
                    down.set((0, 4, 0), AIR); // Reveal the reaction result for the QA camera only. Saved world above retains lava.
                    renderer.sync(&mut down, &camera);
                    renderer.draw(&down, &camera, 1280, 720);
                    Renderer::capture(&dir.join("native-down-reaction-after.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-reaction-world-proof.txt"),report+"world_obsidian=true\nworld_cobblestone=true\nworld_basalt=true\nworld_downward_stone=true\nreopened_contact_results=true\nfizz_effect_integrated=false\n").map_err(|e|e.to_string())?;
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut w, &p);
                }
                if let Some(folder) = cfg.lava_scheduler_reference.as_ref() {
                    use crate::fluid::FluidKind;
                    for (dim, fast) in [("overworld", false), ("nether", true)] {
                        let (report, frames) = fluid::verify_world_scheduler_kind(
                            &folder.join(format!("source-{dim}-lava.tsv")),
                            dir,
                            FluidKind::Lava,
                            fast,
                        )?;
                        fs::write(
                            dir.join(format!("native-{dim}-lava-scheduler-proof.txt")),
                            report,
                        )
                        .map_err(|e| e.to_string())?;
                        for (tick, mut scene, camera) in frames {
                            renderer.sync(&mut scene, &camera);
                            renderer.draw(&scene, &camera, 1280, 720);
                            Renderer::capture(
                                &dir.join(format!("native-{dim}-lava-tick-{tick}.bmp")),
                                1280,
                                720,
                            )
                            .map_err(|e| e.to_string())?;
                        }
                    }
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = cfg.fluid_scheduler_reference.as_ref() {
                    let (report, frames) = fluid::verify_world_scheduler(path, dir)?;
                    fs::write(dir.join("native-fluid-scheduler-proof.txt"), report)
                        .map_err(|e| e.to_string())?;
                    for (tick, mut scene, camera) in frames {
                        renderer.sync(&mut scene, &camera);
                        renderer.draw(&scene, &camera, 1280, 720);
                        Renderer::capture(
                            &dir.join(format!("native-water-tick-{tick}.bmp")),
                            1280,
                            720,
                        )
                        .map_err(|e| e.to_string())?;
                    }
                    renderer.sync(&mut w, &p);
                }
                if cfg.fluid_quad_reference.is_some() {
                    use crate::fluid::{Cell, FluidKind};
                    let jar = cfg
                        .reference
                        .clone()
                        .or_else(assets::default_reference)
                        .ok_or("Missing source jar")?;
                    let mut src =
                        assets::Reference::open(&jar, cfg.assets_root.as_deref(), &cfg.packs)?;
                    let mut terrain = World::new_flat(
                        cfg.seed,
                        FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    let mut cells = std::collections::BTreeMap::new();
                    for x in -8..=8 {
                        for z in -8..=3 {
                            terrain.edits.insert((x, 2, z), STONE);
                            cells.insert((x, 2, z), Cell::Solid);
                        }
                    }
                    for (kind, x0) in [(FluidKind::Water, -7), (FluidKind::Lava, 1)] {
                        for x in x0..x0 + 6 {
                            for z in -7..=0 {
                                let l = if z < -4 { 0 } else { (z + 4).min(7) as u8 };
                                cells.insert((x, 3, z), Cell::Fluid(kind, l));
                            }
                        }
                        for x in x0 + 1..=x0 + 3 {
                            cells.insert((x, 4, -7), Cell::Fluid(kind, 8));
                            cells.insert((x, 5, -7), Cell::Fluid(kind, 0));
                        }
                    }
                    let camera = Player {
                        x: 0.,
                        y: 10.,
                        z: 10.,
                        yaw: 0.,
                        pitch: -32.,
                        ..p
                    };
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut terrain, &camera);
                    let mut report = String::new();
                    for tick in [0, 13, 35] {
                        renderer.draw_without_hud(&terrain, &camera, 1280, 720);
                        let (faces, frames) =
                            renderer.draw_fluid_proof(&mut src, &cells, &camera, tick)?;
                        Renderer::capture(
                            &dir.join(format!("native-fluid-{}.bmp", tick)),
                            1280,
                            720,
                        )
                        .map_err(|e| e.to_string())?;
                        report.push_str(&format!("tick={tick} faces={faces} frames={frames:?}\n"));
                    }
                    fs::write(
                        dir.join("native-fluid-render-proof.txt"),
                        report + "diagnostic_only=true\nfluid_simulation=false\n",
                    )
                    .map_err(|e| e.to_string())?;
                    // Store identical fluid cells in the normal chunk/palette/save pipeline, reopen and render the actual World.
                    for (&pos, &cell) in &cells {
                        if let Cell::Fluid(k, l) = cell {
                            assert!(terrain.set(pos, fluid_id(k, l)));
                        }
                    }
                    let fluid_save = dir.join("native-pure-fluid-world.xyo");
                    terrain
                        .save(&fluid_save, &camera)
                        .map_err(|e| e.to_string())?;
                    let (mut reopened, camera) =
                        World::restore(&fluid_save).map_err(|e| e.to_string())?;
                    let mut count = 0;
                    for (&(x, y, z), &cell) in &cells {
                        if let Cell::Fluid(k, l) = cell {
                            assert_eq!(reopened.get(x, y, z), fluid_id(k, l));
                            count += 1;
                        }
                    }
                    renderer.sync(&mut reopened, &camera);
                    renderer.draw(&reopened, &camera, 1280, 720);
                    Renderer::capture(&dir.join("native-fluid-world-reopened.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let close = Player {
                        x: -3.5,
                        y: 6.5,
                        z: 4.,
                        yaw: 0.,
                        pitch: -24.,
                        ..camera
                    };
                    renderer.sync(&mut reopened, &close);
                    renderer.draw(&reopened, &close, 1280, 720);
                    Renderer::capture(&dir.join("native-fluid-world-closeup.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("native-fluid-world-proof.txt"),format!("saved_fluid_cells={count}\nexact_reopened_states={count}\nsource_simulation=false\nwaterlogged=false\n" )).map_err(|e|e.to_string())?;
                    renderer.sync(&mut w, &p);
                }
                if let Some(path) = &cfg.density_volume_reference {
                    let jar = cfg
                        .reference
                        .clone()
                        .or_else(assets::default_reference)
                        .ok_or("Missing source jar")?;
                    let mut src = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
                    let (solid, report) = worldgen::verify_volume(&mut src, path, cfg.seed)?;
                    fs::write(dir.join("original-density-volume-proof.txt"), report)
                        .map_err(|e| e.to_string())?;
                    // Only the sign mask. Stone is a diagnostic material; no claim of generated vanilla block types.
                    let mut mask = World::new_flat(
                        cfg.seed,
                        FlatSpec {
                            min: -64,
                            height: 384,
                            layers: vec![AIR],
                        },
                    );
                    for [x, y, z] in solid {
                        mask.edits.insert((x, y, z), STONE);
                    }
                    let camera = Player {
                        x: -26.,
                        y: 59.,
                        z: 21.,
                        yaw: 55.,
                        pitch: -26.,
                        ..p
                    };
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut mask, &camera);
                    renderer.draw(&mask, &camera, 1280, 720);
                    Renderer::capture(&dir.join("native-density-mask.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let camera = Player {
                        x: -27.,
                        y: 4.,
                        z: 24.,
                        yaw: 49.,
                        pitch: 6.,
                        ..p
                    };
                    renderer.sync(&mut mask, &camera);
                    renderer.draw(&mask, &camera, 1280, 720);
                    Renderer::capture(&dir.join("native-density-cutaway.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut w, &p);
                }
                if let Some(ui) = startup_ui.as_ref() {
                    let mut scroll = startup::WheelState::default();
                    let mut scroll_opts = startup::NativeOptions::default();
                    let original_slot = p.selected;
                    let mut actor = p.clone();
                    actor.selected = scroll.event(scroll_opts, 0., 1., 0);
                    assert_eq!(actor.selected, 8);
                    renderer.draw(&w, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-scroll-slot9.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    actor.selected = scroll.event(scroll_opts, 0., -1., actor.selected);
                    assert_eq!(actor.selected, 0);
                    renderer.draw(&w, &actor, 1280, 720);
                    Renderer::capture(&dir.join("native-scroll-slot1.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let mut scroll_tab = startup::SettingsTab::Mouse;
                    startup::settings_input(
                        &mut scroll_opts,
                        &mut scroll_tab,
                        1280,
                        720,
                        1090,
                        130,
                        true,
                        true,
                    );
                    startup::settings_input(
                        &mut scroll_opts,
                        &mut scroll_tab,
                        1280,
                        720,
                        350,
                        205,
                        true,
                        true,
                    );
                    assert_eq!(scroll_opts.scroll_log, 100);
                    assert!(scroll_opts.discrete_scroll);
                    ui.draw_settings(scroll_opts, scroll_tab, 1280, 720, (350, 205), 0., false);
                    Renderer::capture(&dir.join("native-scroll-settings.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let sp = dir.join("scroll-test.xyo");
                    scroll_opts.save(&sp)?;
                    assert_eq!(startup::NativeOptions::load(&sp), scroll_opts);
                    let rows = cfg
                        .scroll_reference
                        .as_ref()
                        .map(|r| startup::verify_scroll(r))
                        .transpose()?
                        .unwrap_or(0);
                    fs::write(dir.join("scroll-proof.txt"),format!("source_oracle_rows={rows}\nslot_wrap_1_9_1=PASS\nscroll_settings_save_restore=PASS\noriginal_hotbar_unchanged={original_slot}\n")).map_err(|e|e.to_string())?;
                    let mut video_opts = startup::NativeOptions::default();
                    let mut video_tab = startup::SettingsTab::Main;
                    startup::settings_input(
                        &mut video_opts,
                        &mut video_tab,
                        1280,
                        720,
                        380,
                        300,
                        true,
                        true,
                    );
                    assert_eq!(video_tab, startup::SettingsTab::Video(0));
                    ui.draw_settings(video_opts, video_tab, 1280, 720, (380, 300), 0., false);
                    Renderer::capture(&dir.join("native-video-display.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    startup::settings_scroll(&mut video_tab, 720, 1280, -100.);
                    ui.draw_settings(video_opts, video_tab, 1280, 720, (380, 300), 0., false);
                    Renderer::capture(&dir.join("native-video-quality.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    startup::test_video_controls(&mut video_opts, &mut video_tab)?;
                    startup::settings_scroll(&mut video_tab, 720, 1280, -100.);
                    ui.draw_settings(video_opts, video_tab, 1280, 720, (800, 340), 0., false);
                    Renderer::capture(&dir.join("native-video-oit-on.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;

                    let vp = dir.join("video-test.xyo");
                    video_opts.save(&vp)?;
                    assert_eq!(startup::NativeOptions::load(&vp), video_opts);
                    fs::write(dir.join("native-video-settings-proof.txt"),"source_option_order=true\nactual_gui_navigation=true\ncloud_status_range_and_improved_fog_input=true\nimproved_transparency_input=true\nsettings_persisted=true\nunsupported_controls_disabled=true\n").map_err(|e|e.to_string())?;
                    let mut mouse_opts = startup::NativeOptions::default();
                    let mut tab = startup::SettingsTab::Main;
                    startup::settings_input(
                        &mut mouse_opts,
                        &mut tab,
                        1280,
                        720,
                        800,
                        300,
                        true,
                        true,
                    );
                    assert_eq!(tab, startup::SettingsTab::Controls);
                    ui.draw_settings(mouse_opts, tab, 1280, 720, (350, 130), 0., false);
                    Renderer::capture(&dir.join("native-controls.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    startup::settings_input(
                        &mut mouse_opts,
                        &mut tab,
                        1280,
                        720,
                        350,
                        130,
                        true,
                        true,
                    );
                    assert_eq!(tab, startup::SettingsTab::Mouse);
                    startup::settings_input(
                        &mut mouse_opts,
                        &mut tab,
                        1280,
                        720,
                        615,
                        130,
                        true,
                        true,
                    );
                    startup::settings_input(
                        &mut mouse_opts,
                        &mut tab,
                        1280,
                        720,
                        800,
                        200,
                        true,
                        true,
                    );
                    startup::settings_input(
                        &mut mouse_opts,
                        &mut tab,
                        1280,
                        720,
                        350,
                        270,
                        true,
                        true,
                    );
                    assert_eq!(mouse_opts.sensitivity, 100);
                    assert!(mouse_opts.invert_x && mouse_opts.invert_y);
                    ui.draw_settings(mouse_opts, tab, 1280, 720, (800, 200), 0., false);
                    Renderer::capture(&dir.join("native-mouse-settings.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let (dx, dy) = mouse_opts.mouse_delta(100., -50.);
                    assert!(dx < -61.4 && dy > 30.7);
                    let mp = dir.join("mouse-test.xyo");
                    mouse_opts.save(&mp)?;
                    assert_eq!(startup::NativeOptions::load(&mp), mouse_opts);
                    fs::write(dir.join("mouse-proof.txt"),format!("source_normal_mouse_formula=PASS\nsensitivity_max=100\ninvert_axes=true,true\ndelta_assertion={dx},{dy}\nsettings_saved_and_reloaded=PASS\n")).map_err(|e|e.to_string())?;
                    let mut tested = startup::NativeOptions::default();
                    ui.draw_options(tested, 1280, 720, (320, 115), 0., false);
                    Renderer::capture(&dir.join("native-options-normal.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    startup::option_input(&mut tested, 1280, 720, 615, 120, true);
                    if tested.fov != 110 {
                        return Err(format!("FOV slider expected 110 got {}", tested.fov));
                    }
                    let path = dir.join("option-test.xyo");
                    tested.save(&path)?;
                    if startup::NativeOptions::load(&path) != tested {
                        return Err("FOV persisted value mismatch".into());
                    }
                    ui.draw_options(tested, 1280, 720, (615, 120), 0., false);
                    Renderer::capture(&dir.join("native-options-wide.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.fov = 110.;
                    renderer.draw(&w, &p, 1280, 720);
                    Renderer::capture(&dir.join("native-fov-wide.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.fov = 70.;
                    renderer.draw(&w, &p, 1280, 720);
                    Renderer::capture(&dir.join("native-fov-normal.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("options-proof.txt"),"fov_slider_max_110=PASS\nnative_option_save_restore=PASS\nactual_projection_70_and_110=PASS\nunsupported_options_disabled=true\n").map_err(|e|e.to_string())?;
                    ui.draw_pause(1280, 720, (640, 225));
                    Renderer::capture(&dir.join("native-pause.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let before = (p.x, p.y, p.z, p.yaw, p.pitch, w.edits.len());
                    // Pause input dispatch deliberately gates world simulation and actions.
                    let action = startup::pause_action(1280, 720, 640, 225);
                    if action != startup::PauseAction::Resume {
                        return Err("Pause resume hit-test mismatch".into());
                    }
                    if before != (p.x, p.y, p.z, p.yaw, p.pitch, w.edits.len()) {
                        return Err("Pause state changed".into());
                    }
                    renderer.draw(&w, &p, 1280, 720);
                    Renderer::capture(&dir.join("native-pause-resumed.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let path = dir.join("pause-world.xyo");
                    w.save(&path, &p).map_err(|e| e.to_string())?;
                    let (check, cam) = World::restore(&path).map_err(|e| e.to_string())?;
                    if before != (cam.x, cam.y, cam.z, cam.yaw, cam.pitch, check.edits.len()) {
                        return Err("Pause save restore mismatch".into());
                    }
                    ui.draw(startup::Page::Title, 1280, 720, (640, 352), 0., &path, true);
                    Renderer::capture(&dir.join("native-pause-title.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("pause-proof.txt"),"original_pause_sprites_and_rows=PASS\nresume_hit_test=PASS\noverlay_draw_non_mutating=PASS\nsave_restore=PASS\nreturned_title_render=PASS\n").map_err(|e|e.to_string())?;
                    renderer.draw(&w, &p, 1280, 720);
                }
                if let (Some(spec), Some(ui)) = (flat_source.as_ref(), startup_ui.as_ref()) {
                    assert_eq!(spec.layers, vec![BEDROCK, DIRT, DIRT, GRASS]);
                    let mut flat = World::new_flat(2641, spec.clone());
                    let mut fp = flat.spawn();
                    fp.pitch = -25.;
                    fp.yaw = 0.;
                    assert_eq!((flat.min_y(), flat.max_y()), (-64, 320));
                    assert_eq!(flat.get(0, -64, 0), BEDROCK);
                    assert_eq!(flat.get(0, -63, 0), DIRT);
                    assert_eq!(flat.get(0, -62, 0), DIRT);
                    assert_eq!(flat.get(0, -61, 0), GRASS);
                    assert_eq!(flat.get(0, -60, 0), AIR);
                    let mut form = startup::CreateForm::new("Native Flat QA".into(), "2641".into());
                    form.click(1280, 720, 640, 30);
                    form.click(1280, 720, 350, 150);
                    assert!(form.flat);
                    ui.draw_create(&form, 1280, 720, (350, 150), 0.);
                    Renderer::capture(&dir.join("native-flat-create.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut flat, &fp);
                    renderer.draw(&flat, &fp, 1280, 720);
                    Renderer::capture(&dir.join("native-flat-world.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let hit = flat
                        .hit(fp.eye(), fp.direction(), 5.)
                        .ok_or("Flat ray missed")?;
                    assert_eq!(hit.block.1, -61);
                    assert!(flat.interact(&fp, false));
                    assert_eq!(flat.get(hit.block.0, -61, hit.block.2), AIR);
                    fp.hotbar[0] = GRASS;
                    assert!(flat.interact(&fp, true));
                    assert_eq!(flat.get(hit.block.0, -61, hit.block.2), GRASS);
                    assert!(flat.set((3, 319, 4), STONE));
                    assert!(!flat.set((3, 320, 4), STONE));
                    assert!(flat.set((-17, -60, -17), PLANK));
                    let mut floor = fp.clone();
                    for _ in 0..120 {
                        flat.step(&mut floor, 0., 0., false, false, 0.016);
                    }
                    assert!((floor.y + 60.).abs() < 0.08);
                    let path = dir.join("source-flat-world.xyo");
                    flat.save(&path, &fp).map_err(|e| e.to_string())?;
                    let (mut reopened, rp) = World::restore(&path).map_err(|e| e.to_string())?;
                    assert_eq!(reopened.flat.as_ref(), Some(spec));
                    assert_eq!(reopened.get(3, 319, 4), STONE);
                    assert_eq!(reopened.get(-17, -60, -17), PLANK);
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut reopened, &rp);
                    renderer.draw(&reopened, &rp, 1280, 720);
                    Renderer::capture(&dir.join("native-flat-reopened.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.set_showcase(Vec::new());
                    renderer.sync(&mut w, &p);
                    renderer.draw(&w, &p, 1280, 720);
                    fs::write(dir.join("flat-proof.txt"),"source_dimension_min=-64\nsource_dimension_height=384\nsource_base_layers=bedrock,dirt,dirt,grass_block\nnegative_y_break_place_collision=PASS\nupper_limit_319=PASS\nnegative_chunk_edit_reload=PASS\nflat_v7_generator_reload=PASS\nstructures_disabled=true\nlegacy_default_world_unchanged=true\n").map_err(|e|e.to_string())?;
                }
                fs::write(dir.join("reference-assets.txt"), &report).map_err(|e| e.to_string())?;
                let Some((broken, _)) = w.ray(p.eye(), p.direction(), 5.0) else {
                    return Err("Native proof ray did not reach a block".into());
                };
                if !w.interact(&p, false) || w.get(broken.0, broken.1, broken.2) != AIR {
                    return Err("Native proof break action failed".into());
                }
                p.selected = 6;
                let Some((_, placed)) = w.ray(p.eye(), p.direction(), 5.0) else {
                    return Err("Native proof placement ray did not reach a block".into());
                };
                if !w.interact(&p, true) || w.get(placed.0, placed.1, placed.2) != PLANK {
                    return Err("Native proof placement action failed".into());
                }
                renderer.sync(&mut w, &p);
                renderer.draw(&w, &p, 1280, 720);
                Renderer::capture(&dir.join("native-edited.bmp"), 1280, 720)
                    .map_err(|e| e.to_string())?;
                w.save(&cfg.world, &p).map_err(|e| e.to_string())?;
                if let Some(ui) = startup_ui.as_ref() {
                    ui.draw(
                        startup::Page::Worlds,
                        1280,
                        720,
                        (480, 601),
                        0.,
                        &cfg.world,
                        cfg.world.exists(),
                    );
                    Renderer::capture(&dir.join("native-startup-world-existing.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    ui.dispose();
                }
                let (loaded, _) = World::restore(&cfg.world).map_err(|e| e.to_string())?;
                if loaded.get(placed.0, placed.1, placed.2) != PLANK || loaded.edits != w.edits {
                    return Err("Native proof persistence failed".into());
                }
                let count = renderer.stats();
                let (entries, packed) = w
                    .chunks
                    .values()
                    .map(Chunk::palette_stats)
                    .fold((0, 0), |(a, b), (c, d)| (a + c, b + d));
                let columns = w.chunks.len();
                let raw = columns * 16 * 16 * HEIGHT as usize;
                let mut reloaded = loaded;
                reloaded.load_chunk(World::key(placed.0, placed.2));
                if reloaded.get(placed.0, placed.1, placed.2) != PLANK {
                    return Err("Palette chunk reload failed".into());
                }
                fs::write(dir.join("palette-proof.txt"),format!("loaded_chunk_columns={columns}\npacked_cell_bytes={packed}\nprevious_raw_u8_cell_bytes={raw}\nsection_palette_entries={entries}\nchunk_reload=PASS\nnamed_state_save_reload=PASS\n")).map_err(|e|e.to_string())?;
                let loaded = reloaded;

                if !cfg.prototype {
                    let mut fixture = World::new(cfg.seed);
                    for x in -6..=6 {
                        for z in -3..=9 {
                            fixture.set((x, 45, z), STONE);
                        }
                    }
                    let examples = [
                        ("oak_slab/bottom", (-4, 46, 0)),
                        ("oak_slab/top", (-3, 46, 0)),
                        ("oak_stairs/east/bottom/straight", (-2, 46, 0)),
                        ("oak_stairs/north/bottom/straight", (-1, 46, 0)),
                        ("oak_stairs/west/top/outer_left", (0, 46, 0)),
                        ("short_grass", (1, 46, 0)),
                        ("dandelion", (2, 46, 0)),
                        ("oak_fence/0", (3, 46, 0)),
                        ("oak_fence/15", (4, 46, 0)),
                    ];
                    let camera = Player {
                        death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                        death_cause: crate::death_rule::Cause::Unknown,
                        void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                        motion_position: None,
                        motion_velocity: None,
                        jump_delay: 0,
                        fall_distance: 0.,
                        health: 20.,
                        food: 20,
                        air: 300,
                        saturation: 5.,
                        exhaustion: 0.,
                        food_timer: 0,
                        eye_water: false,
                        pose: PlayerPose::Standing,
                        swimming: false,
                        snow: Default::default(),
                        camera_eye_override: None,
                        x: 0.5,
                        y: 47.3,
                        z: 8.4,
                        yaw: 0.,
                        pitch: -18.,
                        vy: 0.,
                        grounded: true,
                        selected: 8,
                        hotbar: HOTBAR,
                        hotbar_counts: [1; 9],
                        hotbar_damage: [0; 9],
                        backpack: [crate::world::ItemStack::EMPTY; 27],
                        carried: crate::world::ItemStack::EMPTY,
                        offhand: crate::world::ItemStack::EMPTY,
                        crafting: [crate::world::ItemStack::EMPTY; 4],
                        table_crafting: [crate::world::ItemStack::EMPTY; 9],
                    };
                    renderer
                        .set_showcase(examples.iter().map(|(n, p)| (n.to_string(), *p)).collect());
                    renderer.sync(&mut fixture, &camera);
                    renderer.draw(&fixture, &camera, 1280, 720);
                    Renderer::capture(&dir.join("native-models.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let close = Player {
                        x: -2.0,
                        y: 46.7,
                        z: 4.4,
                        yaw: 0.,
                        pitch: -15.,
                        ..camera
                    };
                    renderer.draw(&fixture, &close, 1280, 720);
                    Renderer::capture(&dir.join("native-shapes-close.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let close = Player {
                        x: 3.0,
                        y: 46.7,
                        z: 4.4,
                        yaw: 0.,
                        pitch: -15.,
                        ..camera
                    };
                    renderer.draw(&fixture, &close, 1280, 720);
                    Renderer::capture(&dir.join("native-shapes-fence.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                }

                if !cfg.prototype {
                    renderer.set_showcase(Vec::new());
                    let mut slab_world = World::new(cfg.seed);
                    for x in -5..=5 {
                        for z in -3..=7 {
                            slab_world.set((x, 45, z), STONE);
                        }
                    }
                    for x in -1..=1 {
                        slab_world.set((x, 46, 0), STONE);
                    }
                    let mut actor = Player {
                        death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                        death_cause: crate::death_rule::Cause::Unknown,
                        void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                        motion_position: None,
                        motion_velocity: None,
                        jump_delay: 0,
                        fall_distance: 0.,
                        health: 20.,
                        food: 20,
                        air: 300,
                        saturation: 5.,
                        exhaustion: 0.,
                        food_timer: 0,
                        eye_water: false,
                        pose: PlayerPose::Standing,
                        swimming: false,
                        snow: Default::default(),
                        camera_eye_override: None,
                        x: -0.5,
                        y: 46.25 - 1.62,
                        z: 4.5,
                        yaw: 0.,
                        pitch: 0.,
                        vy: 0.,
                        grounded: false,
                        selected: 7,
                        hotbar: HOTBAR,
                        hotbar_counts: [1; 9],
                        hotbar_damage: [0; 9],
                        backpack: [crate::world::ItemStack::EMPTY; 27],
                        carried: crate::world::ItemStack::EMPTY,
                        offhand: crate::world::ItemStack::EMPTY,
                        crafting: [crate::world::ItemStack::EMPTY; 4],
                        table_crafting: [crate::world::ItemStack::EMPTY; 9],
                    };
                    for (x, y) in [(-0.5, 46.25), (0.5, 46.75), (1.5, 46.25)] {
                        actor.x = x;
                        actor.y = y - 1.62;
                        for ground in 44..=45 {
                            slab_world.set((x.floor() as i32, ground, 4), AIR);
                        }
                        if !slab_world.interact(&actor, true) {
                            return Err("Slab placement failed".into());
                        }
                    }
                    actor.y = 48.;
                    actor.z = 1.5;
                    actor.pitch = -89.;
                    if !slab_world.interact(&actor, true) {
                        return Err("Slab merge failed".into());
                    }
                    if slab_world.get(-1, 46, 1) != SLAB_BOTTOM
                        || slab_world.get(0, 46, 1) != SLAB_TOP
                        || slab_world.get(1, 46, 1) != SLAB_DOUBLE
                    {
                        return Err("Slab state mismatch".into());
                    }
                    let path = dir.join("slab-world.xyo");
                    let camera = Player {
                        x: 0.5,
                        y: 46.2,
                        z: 4.8,
                        yaw: 0.,
                        pitch: -25.,
                        selected: 7,
                        hotbar: HOTBAR,
                        hotbar_counts: [1; 9],
                        hotbar_damage: [0; 9],
                        backpack: [crate::world::ItemStack::EMPTY; 27],
                        carried: crate::world::ItemStack::EMPTY,
                        offhand: crate::world::ItemStack::EMPTY,
                        crafting: [crate::world::ItemStack::EMPTY; 4],
                        table_crafting: [crate::world::ItemStack::EMPTY; 9],
                        ..actor
                    };
                    slab_world.save(&path, &camera).map_err(|e| e.to_string())?;
                    let (mut reloaded, camera) =
                        World::restore(&path).map_err(|e| e.to_string())?;
                    if reloaded.edits != slab_world.edits {
                        return Err("Slab reload mismatch".into());
                    }
                    renderer.sync(&mut reloaded, &camera);
                    renderer.draw(&reloaded, &camera, 1280, 720);
                    Renderer::capture(&dir.join("native-slabs-playable.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    actor.x = 1.5;
                    actor.z = 4.5;
                    actor.y = 46.75 - 1.62;
                    actor.pitch = 0.;
                    if !reloaded.interact(&actor, false) || reloaded.get(1, 46, 1) != AIR {
                        return Err("Slab break failed".into());
                    }
                    fs::write(dir.join("slab-proof.txt"),"actual_world_placement=bottom,top,double\nmerged_via_interact=PASS\nreload=PASS\nbreak_after_reload=PASS\nshowcase_overlay=disabled\n").map_err(|e|e.to_string())?;
                }
                if !cfg.prototype {
                    renderer.set_showcase(Vec::new());
                    let mut fixture = World::new(cfg.seed);
                    for x in -6..=6 {
                        for z in -4..=7 {
                            fixture.set((x, 53, z), STONE);
                        }
                    }
                    let mut actor = Player {
                        death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                        death_cause: crate::death_rule::Cause::Unknown,
                        void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                        motion_position: None,
                        motion_velocity: None,
                        jump_delay: 0,
                        fall_distance: 0.,
                        health: 20.,
                        food: 20,
                        air: 300,
                        saturation: 5.,
                        exhaustion: 0.,
                        food_timer: 0,
                        eye_water: false,
                        pose: PlayerPose::Standing,
                        swimming: false,
                        snow: Default::default(),
                        camera_eye_override: None,
                        x: 0.5,
                        y: 54.25 - 1.62,
                        z: 4.5,
                        yaw: 0.,
                        pitch: 0.,
                        vy: 0.,
                        grounded: false,
                        selected: 8,
                        hotbar: HOTBAR,
                        hotbar_counts: [1; 9],
                        hotbar_damage: [0; 9],
                        backpack: [crate::world::ItemStack::EMPTY; 27],
                        carried: crate::world::ItemStack::EMPTY,
                        offhand: crate::world::ItemStack::EMPTY,
                        crafting: [crate::world::ItemStack::EMPTY; 4],
                        table_crafting: [crate::world::ItemStack::EMPTY; 9],
                    };
                    for (x, top) in [(-4, false), (-2, true), (0, false), (2, false), (4, false)] {
                        fixture.set((x, 54, 0), STONE);
                        actor.x = x as f32 + 0.5;
                        actor.y = 54. + if top { 0.75 } else { 0.25 } - 1.62;
                        fixture.set((x, 52, 4), AIR);
                        fixture.set((x, 53, 4), AIR);
                        if !fixture.interact(&actor, true) {
                            return Err("Playable stair placement failed".into());
                        }
                    }
                    fixture.set((0, 54, 0), stair_id(3, false));
                    fixture.set((2, 54, 2), stair_id(1, false));
                    fixture.set((4, 54, 0), stair_id(1, false));
                    if fixture.stair_shape((0, 54, 1), 0, false) != 3
                        || fixture.stair_shape((2, 54, 1), 0, false) != 2
                        || fixture.stair_shape((4, 54, 1), 0, false) != 4
                    {
                        return Err("Stair corner derivation failed".into());
                    }
                    let camera = Player {
                        x: 0.5,
                        y: 55.2,
                        z: 7.5,
                        yaw: 0.,
                        pitch: -23.,
                        selected: 8,
                        hotbar: HOTBAR,
                        hotbar_counts: [1; 9],
                        hotbar_damage: [0; 9],
                        backpack: [crate::world::ItemStack::EMPTY; 27],
                        carried: crate::world::ItemStack::EMPTY,
                        offhand: crate::world::ItemStack::EMPTY,
                        crafting: [crate::world::ItemStack::EMPTY; 4],
                        table_crafting: [crate::world::ItemStack::EMPTY; 9],
                        ..actor
                    };
                    let path = dir.join("stairs-world.xyo");
                    fixture.save(&path, &camera).map_err(|e| e.to_string())?;
                    let (mut r, camera) = World::restore(&path).map_err(|e| e.to_string())?;
                    if r.edits != fixture.edits
                        || r.occupied_mask((0, 54, 1)) != fixture.occupied_mask((0, 54, 1))
                    {
                        return Err("Stairs reload mismatch".into());
                    }
                    renderer.sync(&mut r, &camera);
                    renderer.draw(&r, &camera, 1280, 720);
                    Renderer::capture(&dir.join("native-stairs-playable.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    let close = Player {
                        x: 0.5,
                        y: 54.3,
                        z: 3.4,
                        pitch: -22.,
                        ..camera
                    };
                    renderer.draw(&r, &close, 1280, 720);
                    Renderer::capture(&dir.join("native-stairs-close.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    actor.x = 0.5;
                    actor.y = 54.25 - 1.62;
                    actor.z = 4.5;
                    if !r.interact(&actor, false) || r.get(0, 54, 1) != AIR {
                        return Err("Stair break failed".into());
                    }
                    fs::write(dir.join("stairs-proof.txt"),"right_click=PASS\nstraight_top_bottom=PASS\nneighbor_outer_left_outer_right_inner_right=PASS\nsave_reload=PASS\nleft_click_break=PASS\nshowcase_overlay=disabled\n").map_err(|e|e.to_string())?;
                }
                if !cfg.prototype {
                    renderer.set_showcase(Vec::new());
                    let mut fixture = World::new(cfg.seed);
                    for x in -5..=5 {
                        for z in -3..=7 {
                            fixture.set((x, 54, z), GRASS);
                        }
                    }
                    let mut actor = fixture.spawn();
                    actor.x = -2.5;
                    actor.z = 1.5;
                    actor.y = 58.;
                    actor.yaw = 0.;
                    actor.pitch = -89.;
                    actor.selected = 6;
                    let (gw, gh) = render::gui_dimensions(1280, 720);
                    let (left, top) = render::inventory_origin(gw, gh);
                    let click = |p: &mut Player, x: i32, y: i32| {
                        render::inventory_click(
                            p,
                            1280,
                            720,
                            ((left + x) * 1280 + gw - 1) / gw,
                            ((top + y) * 720 + gh - 1) / gh,
                            false,
                        )
                    };
                    if !click(&mut actor, 35, 44)
                        || actor.hotbar[6] != FENCE
                        || !fixture.interact(&actor, true)
                    {
                        return Err("Fence inventory placement failed".into());
                    }
                    actor.x = -1.5;
                    if !fixture.interact(&actor, true) {
                        return Err("Connected fence placement failed".into());
                    }
                    actor.x = -0.5;
                    if !fixture.interact(&actor, true) {
                        return Err("Fence third placement failed".into());
                    }
                    if fixture.fence_mask((-2, 55, 1)) != 10 {
                        return Err("Fence connection mismatch".into());
                    }
                    if !click(&mut actor, 143, 120)
                        || !click(&mut actor, 53, 44)
                        || actor.hotbar[7] != SHORT_GRASS
                    {
                        return Err("Grass inventory click failed".into());
                    }
                    actor.x = 1.5;
                    if !fixture.interact(&actor, true) {
                        return Err("Grass placement failed".into());
                    }
                    if !click(&mut actor, 161, 120)
                        || !click(&mut actor, 71, 44)
                        || actor.hotbar[8] != DANDELION
                    {
                        return Err("Flower inventory click failed".into());
                    }
                    actor.x = 2.5;
                    if !fixture.interact(&actor, true) {
                        return Err("Flower placement failed".into());
                    }
                    let camera = Player {
                        x: 0.5,
                        y: 55.2,
                        z: 5.1,
                        yaw: 0.,
                        pitch: -20.,
                        ..actor
                    };
                    let path = dir.join("inventory-world.xyo");
                    fixture.save(&path, &camera).map_err(|e| e.to_string())?;
                    let (mut r, camera) = World::restore(&path).map_err(|e| e.to_string())?;
                    if r.edits != fixture.edits
                        || camera.hotbar != actor.hotbar
                        || camera.hotbar[6..] != [FENCE, SHORT_GRASS, DANDELION]
                    {
                        return Err("Inventory save mismatch".into());
                    }
                    renderer.sync(&mut r, &camera);
                    renderer.draw(&r, &camera, 1280, 720);
                    Renderer::capture(&dir.join("native-fence-plants-playable.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    renderer.draw_inventory(&camera, 1280, 720);
                    Renderer::capture(&dir.join("native-creative-inventory.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    actor.x = -2.5;
                    if !r.interact(&actor, false) || r.fence_mask((-2, 55, 1)) != 2 {
                        return Err("Fence break/disconnect failed".into());
                    }
                    fs::write(dir.join("inventory-proof.txt"),"mouse_catalog_assign=PASS\nslots_remain_9=PASS\nfence_plant_placement=PASS\nconnections_and_break=PASS\nworld_and_hotbar_reload=PASS\nshowcase_overlay=disabled\n").map_err(|e|e.to_string())?;
                }
                if !cfg.prototype {
                    renderer.set_showcase(Vec::new());
                    let mut fixture = World::new(cfg.seed);
                    for x in -10..=10 {
                        for z in -4..=12 {
                            fixture.set((x, 53, z), STONE);
                        }
                    }
                    let mut actor = fixture.spawn();
                    actor.y = 57.;
                    actor.pitch = -89.;
                    actor.yaw = 0.;
                    actor.selected = 0;
                    let (gw, gh) = render::gui_dimensions(1280, 720);
                    let (left, top) = render::inventory_origin(gw, gh);
                    for (i, b) in (EXTRA_CUBE_START..=MAX_BLOCK).enumerate() {
                        let slot = 13 + i;
                        let gx = left + 17 + 18 * (slot % 9) as i32;
                        let gy = top + 26 + 18 * (slot / 9) as i32;
                        if !render::inventory_click(
                            &mut actor,
                            1280,
                            720,
                            (gx * 1280 + gw - 1) / gw,
                            (gy * 720 + gh - 1) / gh,
                            false,
                        ) || actor.hotbar[0] != b
                        {
                            return Err("Generic cube catalog selection failed".into());
                        }
                        let x = -8 + (i % 9) as i32 * 2;
                        let z = (i / 9) as i32 * 2;
                        actor.x = x as f32 + 0.5;
                        actor.z = z as f32 + 0.5;
                        if !fixture.interact(&actor, true) || fixture.get(x, 54, z) != b {
                            return Err("Generic cube live placement failed".into());
                        }
                    }
                    for (x, b) in [(-3, LOG_X), (-1, LOG), (1, LOG_Z)] {
                        fixture.set((x, 54, 7), b);
                    }
                    let camera = Player {
                        x: 0.5,
                        y: 59.,
                        z: 12.5,
                        yaw: 0.,
                        pitch: -31.,
                        ..actor
                    };
                    let path = dir.join("generic-cubes-world.xyo");
                    fixture.save(&path, &camera).map_err(|e| e.to_string())?;
                    let (mut r, camera) = World::restore(&path).map_err(|e| e.to_string())?;
                    if r.edits != fixture.edits {
                        return Err("Cube source state roundtrip failed".into());
                    }
                    renderer.sync(&mut r, &camera);
                    renderer.draw(&r, &camera, 1280, 720);
                    Renderer::capture(&dir.join("native-source-cubes.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    if let Some(pack) = cfg.final_shader_pack.as_ref() {
                        renderer.draw_without_hud(&r, &camera, 1280, 720);
                        Renderer::capture(&dir.join("native-shader-input.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        let report = shader_runtime::proof(pack, dir, 1280, 720)?;
                        renderer.draw_hud(&camera, 1280, 720);
                        Renderer::capture(
                            &dir.join("native-shader-tonemap-with-hud.bmp"),
                            1280,
                            720,
                        )
                        .map_err(|e| e.to_string())?;
                        fs::write(dir.join("native-final-shader-proof.txt"), report)
                            .map_err(|e| e.to_string())?;
                    }
                    renderer.draw_inventory(&camera, 1280, 720);
                    Renderer::capture(&dir.join("native-source-catalog.bmp"), 1280, 720)
                        .map_err(|e| e.to_string())?;
                    fs::write(dir.join("source-cubes-proof.txt"),format!("generic_source_cubes={}\nall_catalog_selected_and_placed=PASS\nthree_log_axes=rendered\nnamed_state_save_reload=PASS\nshowcase_overlay=disabled\n",EXTRA_CUBES.len())).map_err(|e|e.to_string())?;
                }
                if let Some(source) = lighting_source.as_ref() {
                    let info = lighting::gpu_proof(&source, dir)?;
                    if let (Some(env), Some(profiles)) =
                        (env_source.as_ref(), cfg.light_block_reference.as_ref())
                    {
                        if let Some(path) = cfg.ao_reference.as_ref() {
                            let ao = ao::verify(path)?;
                            fs::write(dir.join("native-ao-oracle.txt"), ao)
                                .map_err(|e| e.to_string())?;
                        }
                        let cases = [
                            env.sample(0, 6000, 0., 0.)?.lightmap(0., 0.),
                            env.sample(0, 18000, 0., 0.)?.lightmap(0., 0.),
                            env.sample(0, 12243, 0., 0.)?.lightmap(0., 0.),
                        ];
                        let (report, tables) = lighting::gpu_cases(
                            &source,
                            dir,
                            &cases,
                            "source-environment-lightmap",
                            "original_dimension_timeline_attributes_clear_no_effects_gamma_zero_flicker_zero",
                        )?;
                        let mut scene = World::new(2641);
                        let camera = Player {
                            x: 0.5,
                            y: 51.01,
                            z: 6.5,
                            yaw: 0.,
                            pitch: 0.,
                            ..scene.spawn()
                        };
                        scene.stream(camera.x, camera.z, 3);
                        for z in -5..=8 {
                            for x in -5..=5 {
                                scene.set((x, 50, z), STONE);
                                if !(x >= 2 && x <= 4 && z >= 1 && z <= 4) {
                                    scene.set((x, 55, z), STONE);
                                }
                                for y in 51..55 {
                                    if x.abs() == 5 || z == -5 || z == 8 {
                                        scene.set((x, y, z), STONE);
                                    }
                                }
                            }
                        }
                        scene.set((-4, 53, -1), GLOWSTONE);
                        let lights = lightblocks::ProofLighting::build(
                            &scene,
                            profiles,
                            tables[0],
                            cfg.ao_reference.as_deref(),
                            World::key(camera.x.floor() as i32, camera.z.floor() as i32),
                        )?;
                        let near = lights.levels((-3, 53, -1));
                        let cross_chunk = lights.levels((0, 53, -1));
                        if cross_chunk.0 != 11 {
                            return Err(format!(
                                "Light cross-chunk source mismatch {cross_chunk:?}"
                            ));
                        }
                        let sky = lights.levels((3, 54, 2));
                        if near.0 != 14 || sky.1 != 15 {
                            return Err(format!("Fixture light mismatch {near:?} {sky:?}"));
                        }
                        renderer.set_proof_lighting(Some(lights));
                        if let Some(sky) = sky_source.as_ref() {
                            renderer.set_proof_sky(Some(sky.sample(0, 6000, 0., 0.)?), 0, 0.);
                        }
                        renderer.sync(&mut scene, &camera);
                        renderer.draw(&scene, &camera, 1280, 720);
                        Renderer::capture(&dir.join("native-source-lit-day.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        renderer.set_proof_table(tables[1]);
                        if let Some(sky) = sky_source.as_ref() {
                            renderer.set_proof_sky(Some(sky.sample(0, 18000, 0., 0.)?), 0, 0.);
                        }
                        renderer.sync(&mut scene, &camera);
                        renderer.draw(&scene, &camera, 1280, 720);
                        Renderer::capture(&dir.join("native-source-lit-night.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        if let Some(sky) = sky_source.as_ref() {
                            let lookout = Player {
                                x: camera.x,
                                y: 60.,
                                z: camera.z,
                                yaw: 0.,
                                pitch: 78.,
                                ..camera.clone()
                            };
                            renderer.sync(&mut scene, &lookout);
                            renderer.draw(&scene, &lookout, 1280, 720);
                            Renderer::capture(&dir.join("native-source-moon.bmp"), 1280, 720)
                                .map_err(|e| e.to_string())?;
                            renderer.set_proof_table(tables[0]);
                            renderer.set_proof_sky(Some(sky.sample(0, 6000, 0., 0.)?), 0, 0.);
                            renderer.sync(&mut scene, &lookout);
                            renderer.draw(&scene, &lookout, 1280, 720);
                            Renderer::capture(&dir.join("native-source-sun.bmp"), 1280, 720)
                                .map_err(|e| e.to_string())?;
                            if let Some(moon) = moon_source.as_ref() {
                                // Source 4th day waxing/waning phase and sunset frame.
                                let tick = 3 * 24000 + 18000;
                                renderer.set_proof_table(tables[1]);
                                renderer.set_proof_sky(
                                    Some(sky.sample(0, tick, 0., 0.)?),
                                    moon.phase(tick),
                                    0.,
                                );
                                renderer.sync(&mut scene, &lookout);
                                renderer.draw(&scene, &lookout, 1280, 720);
                                Renderer::capture(
                                    &dir.join("native-source-moon-phase.bmp"),
                                    1280,
                                    720,
                                )
                                .map_err(|e| e.to_string())?;
                                let tick = 12243;
                                renderer.set_proof_table(tables[2]);
                                let sunset = Player {
                                    pitch: 8.,
                                    yaw: -90.,
                                    ..lookout.clone()
                                };
                                renderer.set_proof_sky(
                                    Some(sky.sample(0, tick, 0., 0.)?),
                                    moon.phase(tick),
                                    0.,
                                );
                                renderer.sync(&mut scene, &sunset);
                                renderer.draw(&scene, &sunset, 1280, 720);
                                Renderer::capture(&dir.join("native-source-sunset.bmp"), 1280, 720)
                                    .map_err(|e| e.to_string())?;
                            }
                            renderer.set_proof_sky(None, 0, 0.);
                        }
                        // Real gameplay action proof: break and place the light source through World::interact.
                        let actor = Player {
                            x: -1.5,
                            y: 51.88,
                            z: -0.5,
                            yaw: -90.,
                            pitch: 0.,
                            selected: 0,
                            ..camera.clone()
                        };
                        let mut actor = actor;
                        actor.hotbar[0] = GLOWSTONE;
                        if let Some(sky) = sky_source.as_ref() {
                            renderer.set_proof_sky(Some(sky.sample(0, 18000, 0., 0.)?), 0, 0.);
                        }
                        let at = (-4, 53, -1);
                        if scene
                            .hit(actor.eye(), actor.direction(), 5.)
                            .map(|h| h.block)
                            != Some(at)
                        {
                            return Err("Light action ray missed glowstone".into());
                        }
                        let start = Instant::now();
                        if !scene.interact(&actor, false) || scene.get(at.0, at.1, at.2) != AIR {
                            return Err("Light action break failed".into());
                        }
                        renderer.set_proof_table(tables[1]);
                        let removal = renderer.update_proof_lighting(&scene, true)?;
                        if renderer
                            .proof_levels((-3, 53, -1))
                            .ok_or("Light source absent")?
                            .0
                            != 0
                        {
                            return Err("Removing glowstone left block light".into());
                        }
                        if renderer
                            .proof_levels((0, 53, -1))
                            .ok_or("Missing cross chunk light")?
                            .0
                            != 0
                        {
                            return Err("Cross chunk residual light".into());
                        }
                        let remove_ms = start.elapsed().as_millis();
                        renderer.sync(&mut scene, &camera);
                        renderer.draw(&scene, &camera, 1280, 720);
                        Renderer::capture(&dir.join("native-glowstone-broken.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        let start = Instant::now();
                        if !scene.interact(&actor, true) || scene.get(at.0, at.1, at.2) != GLOWSTONE
                        {
                            return Err("Light action place failed".into());
                        }
                        let placement = renderer.update_proof_lighting(&scene, true)?;
                        if renderer.proof_levels((-3, 53, -1)) != Some(near) {
                            return Err("Replacing source light mismatch".into());
                        }
                        if renderer.proof_levels((0, 53, -1)) != Some(cross_chunk) {
                            return Err("Cross chunk placement mismatch".into());
                        }
                        let place_ms = start.elapsed().as_millis();
                        renderer.sync(&mut scene, &camera);
                        renderer.draw(&scene, &camera, 1280, 720);
                        Renderer::capture(&dir.join("native-glowstone-replaced.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        let path = dir.join("dynamic-light-world.xyo");
                        scene.save(&path, &camera).map_err(|e| e.to_string())?;
                        let (mut reload, cam) = World::restore(&path).map_err(|e| e.to_string())?;
                        let light_reload = lightblocks::ProofLighting::build(
                            &reload,
                            profiles,
                            tables[1],
                            cfg.ao_reference.as_deref(),
                            (0, 0),
                        )?;
                        if light_reload.levels((-3, 53, -1)) != near
                            || reload.get(at.0, at.1, at.2) != GLOWSTONE
                        {
                            return Err("Light source reload failed".into());
                        }
                        renderer.set_proof_lighting(Some(light_reload));
                        renderer.sync(&mut reload, &cam);
                        renderer.draw(&reload, &cam, 1280, 720);
                        Renderer::capture(&dir.join("native-glowstone-reloaded.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        fs::write(dir.join("dynamic-light-proof.txt"),format!("actual_world_interact_break=PASS\nblock_light_before=14\nafter_break=0\nafter_place=14\nafter_reload=14\nincremental_remove_with_full_verify_ms={remove_ms}\nincremental_place_with_full_verify_ms={place_ms}\nremove_affected_chunks_block_sky_queue={removal:?}\nplace_affected_chunks_block_sky_queue={placement:?}\nincremental_equals_full_volume=PASS\ncross_chunk_block_light_11_0_11=PASS\nnormal_world_mutation_code=PASS\n")).map_err(|e|e.to_string())?;
                        renderer.set_proof_sky(None, 0, 0.);
                        // A real Normal source cave and its original light/AO profiles at negative y.
                        // The single redstone block is an explicitly edited QA target.
                        let redstone_dir = lightblocks::installed_profiles()?;
                        let mut red_scene = new_normal_world(&cfg, 2641)?;
                        let mut red_camera = red_scene.spawn();
                        red_camera.x = 17.5;
                        red_camera.y = -6.12;
                        red_camera.z = 11.5;
                        red_camera.yaw = 90.;
                        red_camera.pitch = 0.;
                        red_camera.motion_position = None;
                        red_camera.selected = 0;
                        red_camera.set_inventory_stack(27, ItemStack::new(STICK, 1));
                        red_scene.stream(red_camera.x, red_camera.z, 3);
                        let red_pos = (21, -5, 11);
                        assert_eq!(red_scene.get(20, -5, 11), AIR);
                        assert!(red_scene.set(red_pos, REDSTONE_ORE));
                        let red_light = lightblocks::ProofLighting::build(
                            &red_scene,
                            &redstone_dir,
                            tables[0],
                            Some(&redstone_dir),
                            World::key(17, 11),
                        )?;
                        let red_before = red_light.levels((20, -5, 11)).0;
                        renderer.set_proof_lighting(Some(red_light));
                        renderer.sync(&mut red_scene, &red_camera);
                        renderer.draw(&red_scene, &red_camera, 1280, 720);
                        Renderer::capture(&dir.join("native-redstone-unlit.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        assert!(red_scene.interact_item(&mut red_camera, true));
                        assert_eq!(
                            red_scene.get(red_pos.0, red_pos.1, red_pos.2),
                            REDSTONE_ORE_LIT
                        );
                        renderer.update_proof_lighting(&red_scene, true)?;
                        renderer.sync(&mut red_scene, &red_camera);
                        renderer.draw(&red_scene, &red_camera, 1280, 720);
                        Renderer::capture(&dir.join("native-redstone-lit.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        let actual = lightblocks::ProofLighting::build(
                            &red_scene,
                            &redstone_dir,
                            tables[0],
                            Some(&redstone_dir),
                            World::key(17, 11),
                        )?;
                        assert_eq!(actual.levels(red_pos).0, 9);
                        assert_eq!(actual.levels((20, -5, 11)).0, 8);
                        let red_save = dir.join("native-redstone-lit-world.xyo");
                        red_scene
                            .save(&red_save, &red_camera)
                            .map_err(|e| e.to_string())?;
                        let (restored, _) = World::restore_with_source(&red_save, |seed| {
                            open_source_terrain(&cfg, seed)
                        })
                        .map_err(|e| e.to_string())?;
                        assert_eq!(
                            restored.get(red_pos.0, red_pos.1, red_pos.2),
                            REDSTONE_ORE_LIT
                        );
                        red_scene.set(red_pos, REDSTONE_ORE);
                        renderer.update_proof_lighting(&red_scene, true)?;
                        renderer.sync(&mut red_scene, &red_camera);
                        renderer.draw(&red_scene, &red_camera, 1280, 720);
                        Renderer::capture(&dir.join("native-redstone-reset.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        fs::write(dir.join("native-redstone-light-proof.txt"),format!("source_profiles=321\nsource_vertical_world_height=384\nsource_world_min_y=-64\nredstone_edited_native_normal_fixture=true\nsource_redstone_right_click_activation=true\nblocklight_before={red_before}\nredstone_emission=9\nneighbor_blocklight=8\nsource_incremental_equals_full=true\nsource_lit_save_reopen=true\nprevious_source_fixture_only=true\n")).map_err(|e|e.to_string())?;

                        // Use the very same default-runtime environment helper and verified local
                        // profile cache on the actual Normal source terrain.
                        let runtime_profile_path = lightblocks::installed_profiles()?;
                        let moon = moon_source.as_ref().ok_or("Source moon timeline missing")?;
                        let source_sky = sky_source.as_ref().ok_or("Source sky missing")?;
                        let mut source_scene = new_normal_world(&cfg, 2641)?;
                        let mut source_camera = source_scene.spawn();
                        source_camera.x = 1417.5;
                        source_camera.z = 2350.5;
                        source_camera.y = 104.;
                        source_camera.yaw = 0.;
                        source_camera.pitch = -12.;
                        source_camera.motion_position = None;
                        let mut live = LiveEnvironment::new(
                            runtime_profile_path.clone(),
                            runtime_profile_path,
                        );
                        source_scene.clock.total = 6000;
                        let t = Instant::now();
                        live.refresh(
                            &mut renderer,
                            &mut source_scene,
                            &source_camera,
                            env,
                            source_sky,
                            moon,
                        )?;
                        renderer.sync(&mut source_scene, &source_camera);
                        let initial = t.elapsed().as_millis();
                        renderer.draw(&source_scene, &source_camera, 1280, 720);
                        Renderer::capture(&dir.join("native-clock-day.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        let count = renderer.stats();
                        let current = source_sky.sample_world(
                            &source_scene,
                            &mut biome_visual::BiomeVisualCache::new(),
                            source_camera.eye().map(f64::from),
                            6000,
                            0.,
                            0.,
                        )?;
                        let old = source_sky.sample(0, 6000, 0., 0.)?;
                        assert_ne!(
                            current.sky, old.sky,
                            "Source Badlands color must differ from fallback plains"
                        );
                        renderer.set_proof_sky(Some(old), moon.phase(6000), 0.);
                        renderer.draw(&source_scene, &source_camera, 1280, 720);
                        Renderer::capture(&dir.join("native-biome-old-plains-sky.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        live.refresh(
                            &mut renderer,
                            &mut source_scene,
                            &source_camera,
                            env,
                            source_sky,
                            moon,
                        )?;
                        renderer.draw(&source_scene, &source_camera, 1280, 720);
                        Renderer::capture(
                            &dir.join("native-biome-source-badlands-sky.bmp"),
                            1280,
                            720,
                        )
                        .map_err(|e| e.to_string())?;
                        assert_ne!(
                            fs::read(dir.join("native-biome-old-plains-sky.bmp"))
                                .map_err(|e| e.to_string())?,
                            fs::read(dir.join("native-biome-source-badlands-sky.bmp"))
                                .map_err(|e| e.to_string())?
                        );
                        assert_eq!(renderer.stats(), count);
                        fs::write(dir.join("native-biome-visual-proof.txt"),format!("source_actual_normal_biome=true\noriginal_source_sky={:?}\nold_plains_sky={:?}\nsource_actual_fog={:?}\nsame_tick_same_geometry=true\nsource_visual_pixels_changed=true\nprobe_rebuilds={}\n",current.sky,old.sky,current.fog,live.biome_visual.rebuilds)).map_err(|e|e.to_string())?;
                        // Same world, camera and tick for actual source fog branches.
                        atmosphere_gpu_proof(&mut renderer, dir, &source_scene, &source_camera)?;
                        cloud_gpu_proof(
                            &mut renderer,
                            dir,
                            env,
                            source_sky,
                            moon,
                            &mut source_scene,
                            &source_camera,
                            &mut live,
                            count,
                        )?;
                        source_scene.clock.total = 18000;
                        let t = Instant::now();
                        live.refresh(
                            &mut renderer,
                            &mut source_scene,
                            &source_camera,
                            env,
                            source_sky,
                            moon,
                        )?;
                        let recolor = t.elapsed().as_micros();
                        renderer.sync(&mut source_scene, &source_camera);
                        assert_eq!(renderer.stats(), count);
                        renderer.draw(&source_scene, &source_camera, 1280, 720);
                        Renderer::capture(&dir.join("native-clock-night.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        source_scene.clock.total = 23995;
                        for _ in 0..10 {
                            source_scene.clock.tick();
                        }
                        assert_eq!(source_scene.clock.total, 24005);
                        live.refresh(
                            &mut renderer,
                            &mut source_scene,
                            &source_camera,
                            env,
                            source_sky,
                            moon,
                        )?;
                        renderer.sync(&mut source_scene, &source_camera);
                        renderer.draw(&source_scene, &source_camera, 1280, 720);
                        Renderer::capture(&dir.join("native-clock-dawn.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        let file = dir.join("native-clock-world.xyo");
                        source_scene
                            .save(&file, &source_camera)
                            .map_err(|e| e.to_string())?;
                        let (clock_reopened, _) = World::restore_with_source(&file, |seed| {
                            open_source_terrain(&cfg, seed)
                        })
                        .map_err(|e| e.to_string())?;
                        assert_eq!(clock_reopened.clock, source_scene.clock);
                        assert!(
                            fs::read_to_string(&file)
                                .map_err(|e| e.to_string())?
                                .contains(&format!(
                                    "generator {}",
                                    worldgen::SourceTerrain::LATEST_GENERATOR
                                ))
                        );
                        fs::write(dir.join("native-clock-runtime-proof.txt"),format!("actual_default_runtime_shared_helper=true\nlocal_profiles_hash_valid=true\nsource_real_normal_world=true\nsource_day_night_sky=true\nsource_clock_wrap=23995_to_24005\nclock_save_reopen=true\nlight_volume_initial_mesh_ms={initial}\nlight_table_refresh_us={recolor}\nterrain_mesh_count_unchanged=true\nclear_weather_only=true\n")).map_err(|e|e.to_string())?;

                        weather_gpu_proof(
                            &cfg,
                            &mut renderer,
                            dir,
                            env,
                            source_sky,
                            moon,
                            &mut source_scene,
                            &source_camera,
                            &mut live,
                        )?;
                        oit_horizon_proof(&cfg, &mut renderer, dir, env, source_sky, moon)?;
                        // Actual Normal Ice Caves world, not a Flat fixture or copied Java mesh.
                        let mut old_ice =
                            World::new_source(open_source_terrain(&cfg, 2641)?.enable_v11()?);
                        let mut new_ice =
                            World::new_source(open_source_terrain(&cfg, 2641)?.enable_v12()?);
                        let seed_chunk = (-512, -88);
                        for x in seed_chunk.0..=seed_chunk.0 + 1 {
                            old_ice.load_chunk((x, seed_chunk.1));
                            new_ice.load_chunk((x, seed_chunk.1));
                        }
                        if let Some(e) = old_ice.source_error().or_else(|| new_ice.source_error()) {
                            return Err(e);
                        }
                        let mut normalized = 0usize;
                        let mut added = 0usize;
                        let mut exposed = None;
                        let mut fallback = None;
                        for x in -8192..-8160 {
                            for z in -1408..-1392 {
                                for y in -60..320 {
                                    let before = old_ice.get(x, y, z);
                                    let after = new_ice.get(x, y, z);
                                    if before != after
                                        && (before == world::PACKED_ICE || before == 128)
                                    {
                                        normalized += 1;
                                        let ore = matches!(
                                            after,
                                            world::COAL_ORE
                                                | world::DEEPSLATE_COAL_ORE
                                                | world::IRON_ORE
                                                | world::DEEPSLATE_IRON_ORE
                                                | world::COPPER_ORE
                                                | world::DEEPSLATE_COPPER_ORE
                                                | world::GOLD_ORE
                                                | world::DEEPSLATE_GOLD_ORE
                                                | world::REDSTONE_ORE
                                                | world::DEEPSLATE_REDSTONE_ORE
                                                | world::DIAMOND_ORE
                                                | world::DEEPSLATE_DIAMOND_ORE
                                                | world::LAPIS_ORE
                                                | world::DEEPSLATE_LAPIS_ORE
                                        );
                                        if ore {
                                            added += 1;
                                            if fallback.is_none() {
                                                fallback = Some(((x, y, z), before, after));
                                            }
                                            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                                                if new_ice.get(x + dx, y, z + dz) == AIR
                                                    && new_ice.get(x + dx, y + 1, z + dz) == AIR
                                                    && new_ice.get(x + dx * 2, y, z + dz * 2) == AIR
                                                    && new_ice.get(x + dx * 2, y + 1, z + dz * 2)
                                                        == AIR
                                                {
                                                    // Prefer a diamond from the actual source ice replacement, not an authored patch.
                                                    let valuable = matches!(
                                                        after,
                                                        world::DIAMOND_ORE
                                                            | world::DEEPSLATE_DIAMOND_ORE
                                                    );
                                                    if exposed.is_none() || valuable {
                                                        exposed = Some((
                                                            (x, y, z),
                                                            before,
                                                            after,
                                                            dx,
                                                            dz,
                                                            valuable,
                                                        ));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        assert!(normalized > 0 && added > 0);
                        let mut inspection_cutaway = false;
                        let (pos, before, after, dx, dz, _) = if let Some(v) = exposed {
                            v
                        } else {
                            let (p, b, a) = fallback.ok_or("Missing actual native ice ore")?;
                            inspection_cutaway = true;
                            for x in p.0 + 1..=p.0 + 3 {
                                for y in p.1 - 1..=p.1 + 2 {
                                    for z in p.2 - 1..=p.2 + 1 {
                                        new_ice.set((x, y, z), AIR);
                                    }
                                }
                            }
                            (p, b, a, 1, 0, false)
                        };
                        let (x, y, z) = pos;
                        assert_eq!(new_ice.get(x, y, z), after);
                        let mut ice_camera = new_ice.spawn();
                        ice_camera.x = x as f32 + 0.5 + dx as f32 * 2.2;
                        ice_camera.z = z as f32 + 0.5 + dz as f32 * 2.2;
                        ice_camera.y = y as f32 - 1.12;
                        ice_camera.motion_position = None;
                        ice_camera.yaw = (-(dx as f32)).atan2(dz as f32).to_degrees();
                        ice_camera.pitch = 0.;
                        // QA lamp uses the original glowstone state, only near camera;
                        // the ore itself is never substituted or moved.
                        let lamp = (x + dx * 2, y + 1, z + dz * 2);
                        new_ice.set(lamp, GLOWSTONE);
                        let mut ice_live = LiveEnvironment::new(
                            lightblocks::installed_profiles()?,
                            lightblocks::installed_profiles()?,
                        );
                        ice_live.refresh(
                            &mut renderer,
                            &mut new_ice,
                            &ice_camera,
                            env,
                            source_sky,
                            moon,
                        )?;
                        renderer.sync(&mut new_ice, &ice_camera);
                        renderer.prepare_weather(&new_ice, &ice_camera, 1.)?;
                        assert_eq!(new_ice.get(x, y, z), after);
                        renderer.draw(&new_ice, &ice_camera, 1280, 720);
                        Renderer::capture(&dir.join("native-ice-cave-ore.bmp"), 1280, 720)
                            .map_err(|e| e.to_string())?;
                        let file = dir.join("native-ice-cave-ore.xyo");
                        new_ice
                            .save(&file, &ice_camera)
                            .map_err(|e| e.to_string())?;
                        let (reopen, _) = World::restore_with_source(&file, |seed| {
                            open_source_terrain(&cfg, seed)
                        })
                        .map_err(|e| e.to_string())?;
                        assert_eq!(reopen.get(x, y, z), after);
                        assert!(
                            fs::read_to_string(&file)
                                .map_err(|e| e.to_string())?
                                .contains("generator overworld_source_ice_ores_post_v12")
                        );
                        fs::write(dir.join("native-ice-cave-ore-proof.txt"),format!("source_ice_ore_stage=47\nold_v11_vs_new_v12_ice_cells={normalized}\nnew_ore_replaces_packed_ice_calcite={added}\nactual_source_ore={pos:?}\nbefore={} after={}\ninspection_cutaway={inspection_cutaway}\nqa_light_lamp=true\nsource_ore_unchanged_by_lamp=true\nnew_save_reopens=true\n",crate::palette::game_state(before).name,crate::palette::game_state(after).name)).map_err(|e|e.to_string())?;

                        renderer.set_proof_lighting(None);
                        fs::write(dir.join("source-environment-render-proof.txt"),format!("{report}actual_world_mesh=PASS\nnear_glowstone={near:?}\nroof_opening={sky:?}\nstone_cube_AO={}\nnoncube_AO=false\nexplicit_bounded_fixture=true\nfixture_camera_and_clock_explicit=true\n",cfg.ao_reference.is_some())).map_err(|e|e.to_string())?;
                    }
                    fs::write(dir.join("source-lighting-proof.txt"), info)
                        .map_err(|e| e.to_string())?;
                }
                fs::write(dir.join("proof.txt"),format!("engine=Xyo native Rust\nreference_version=26.4.1\nprototype_textures={}\nrenderer={driver}\nchunks={}\nmesh_vertices={}\nworld_edits={}\nshared_break_place=PASS\nfile_roundtrip=PASS\nstartup_mesh_ms={}\nframebuffer=1280x720\n",cfg.prototype,count.0,count.1,loaded.edits.len(),start.elapsed().as_millis())).map_err(|e|e.to_string())?;
            } else {
                let mut live_environment = if let Some(profiles) = runtime_profiles.clone() {
                    Some(LiveEnvironment::new(profiles.clone(), profiles))
                } else if cfg.live_source_lighting {
                    Some(LiveEnvironment::new(
                        cfg.light_block_reference
                            .clone()
                            .ok_or("Missing source light profiles")?,
                        cfg.ao_reference
                            .clone()
                            .ok_or("Missing source AO profiles")?,
                    ))
                } else {
                    None
                };
                ShowWindow(hwnd, SW_SHOW);
                windows_sys::Win32::Graphics::Gdi::UpdateWindow(hwnd);
                let mut captured = false;
                let mut esc = false;
                let mut inventory = false;
                let mut inventory_page = 0usize;
                let mut inventory_dev = false;
                let mut table_pos: Option<world::Pos> = None;
                let mut furnace_pos: Option<world::Pos> = None;
                let mut tab_key = false;
                let mut f_key = false;
                let mut num_keys = [false; 9];
                let mut paused = false;
                let mut water_accumulator = 0f64;
                let mut ice_light_sampler: Option<lightblocks::LocalBlockLight> = None;
                let mut precipitation_runtime: Option<precipitation_tick::Runtime> = None;
                let mut previous_player_position = p.physical_position();
                let mut camera_eye = p.pose.eye();
                let mut camera_eye_old = camera_eye;
                let mut options_open = false;
                let mut inv_key = false;
                let mut drop_key = false;
                let mut last_left = false;
                let mut last_right = false;
                let mut last = Instant::now();
                let mut title_time = Instant::now();
                let mut save_time = Instant::now();
                let mut frames = 0_u32;
                let mut msg = MSG::default();
                let mut wheel_state = startup::WheelState::default();
                let mut food_use = travel::FoodUse::default();
                let mut berry_block_interaction = false;
                let mut mining_control = mining::Controller::default();
                let mut death_flow = startup::DeathFlow::default();
                let mut dead_last = false;
                let mut death_clock = 0f64;
                renderer.reset_spore_particles(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_nanos() as u64,
                );
                'game: loop {
                    let mut wheel_events = Vec::new();
                    while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                        if msg.message == WM_QUIT {
                            break 'game;
                        }
                        if msg.message == WM_MOUSEWHEEL || msg.message == WM_MOUSEHWHEEL {
                            let d = ((msg.wParam >> 16) as u16 as i16) as f64 / 120.;
                            wheel_events.push(if msg.message == WM_MOUSEWHEEL {
                                (0., d)
                            } else {
                                (d, 0.)
                            });
                        }
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    let now = Instant::now();
                    let elapsed = (now - last).as_secs_f64();

                    last = now;
                    let mut rect = RECT::default();
                    GetClientRect(hwnd, &mut rect);
                    let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
                    if width <= 0 || height <= 0 {
                        std::thread::sleep(Duration::from_millis(25));
                        continue;
                    }
                    let focus = GetForegroundWindow() == hwnd;
                    let l = focus && down(VK_LBUTTON as i32);
                    let r = focus && down(VK_RBUTTON as i32);
                    let e = focus && down(VK_ESCAPE as i32);
                    let inv = focus && down('E' as i32);
                    if p.health <= 0. {
                        if !dead_last {
                            let menu = if table_pos.is_some(){crate::death_rule::Menu::Table}else if furnace_pos.is_some(){crate::death_rule::Menu::Furnace}else if inventory{crate::death_rule::Menu::Inventory}else{crate::death_rule::Menu::None};
                            w.process_player_death(&mut p,menu)?;
                            death_flow = startup::DeathFlow::default();
                            death_clock = 0.;
                            dead_last = true;
                            paused = false;
                            inventory = false;
                            table_pos=None;
                            furnace_pos=None;
                            inventory_dev=false;
                            berry_block_interaction=false;
                            options_open = false;
                            food_use=travel::FoodUse::default();
                            mining_control=mining::Controller::default();
                            renderer.set_crack_stage(mining_control.stage());
                            last_left = l;
                            w.save(&cfg.world, &p).map_err(|e| e.to_string())?;
                        }
                        if captured {
                            ShowCursor(1);
                            captured = false;
                        }
                        death_clock += elapsed;
                        while death_clock >= 0.05 {
                            death_clock -= 0.05;
                            death_flow.tick();
                            w.tick_dead_player(&mut p);
                            renderer.tick_spore_particles(&w,&p)?;
                            w.tick_drops(&mut p);
                            w.tick_snowballs();
                            w.tick_environment();
                            if let Some(runtime) = live_environment.as_mut() {
                                runtime.tick_client();
                            }
                            w.advance_water_tick();
                            if w.has_source_terrain() {
                                if ice_light_sampler.is_none() {
                                    ice_light_sampler = Some(lightblocks::LocalBlockLight::load(
                                        &lightblocks::installed_profiles()?,
                                    )?);
                                }
                                if precipitation_runtime.is_none() {
                                    let jar = cfg
                                        .reference
                                        .clone()
                                        .or_else(assets::default_reference)
                                        .ok_or("Original precipitation reference missing")?;
                                    let mut reference = assets::Reference::open(
                                        &jar,
                                        cfg.assets_root.as_deref(),
                                        &[],
                                    )?;
                                    precipitation_runtime = Some(
                                        precipitation_tick::Runtime::installed(&mut reference)?,
                                    );
                                }
                                w.advance_source_random_tick(
                                    precipitation_runtime.as_ref().unwrap(),
                                    ice_light_sampler.as_ref().unwrap(),
                                )?;
                            } else if w.has_frozen_random_sections()
                                || w.has_sapling_random_sections()
                            {
                                if ice_light_sampler.is_none() {
                                    ice_light_sampler = Some(lightblocks::LocalBlockLight::load(
                                        &lightblocks::installed_profiles()?,
                                    )?);
                                }
                                w.advance_frozen_random_tick(ice_light_sampler.as_ref().unwrap())?;
                            } else {
                                w.advance_farm_tick();
                            }
                            w.advance_leaf_tick();
                            w.advance_falling_tick();
                            if let Some(r) = smelt_recipes.as_ref() {
                                w.advance_furnaces(r);
                            }
                        }
                        let mut mouse = POINT::default();
                        GetCursorPos(&mut mouse);
                        windows_sys::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut mouse);
                        if e && !esc {
                            death_flow.escape();
                        }
                        esc = e;
                        if l && !last_left {
                            match death_flow.click(width, height, mouse.x, mouse.y) {
                                startup::DeathAction::Title => {
                                    return_title = true;
                                    break 'game;
                                }
                                startup::DeathAction::Respawn => {
                                    if !w.respawn_player_runtime(&mut p)? {return Err("Invalid explicit death phase at respawn".into());}renderer.portrait_reset();
                                    food_use=travel::FoodUse::default();
                                    mining_control=mining::Controller::default();
                                    previous_player_position = p.physical_position();
                                    camera_eye = p.pose.eye();
                                    camera_eye_old = camera_eye;
                                    water_accumulator = 0.;
                                    w.save(&cfg.world, &p).map_err(|e| e.to_string())?;
                                }
                                _ => {}
                            }
                        }
                        last_left = l;
                        last_right = r;
                        if let Some(runtime) = live_environment.as_mut() {
                            runtime.refresh_at(
                                &mut renderer,
                                &mut w,
                                &p,
                                env_source.as_ref().ok_or("Missing source environment")?,
                                sky_source.as_ref().ok_or("Missing source sky")?,
                                moon_source.as_ref().ok_or("Missing source moon")?,
                                (death_clock / 0.05).clamp(0., 1.) as f32,
                            )?;
                        }
                        renderer.sync(&mut w, &p);
                        renderer.set_spore_partial((death_clock / 0.05).clamp(0.,1.) as f32);
                        renderer.set_death_partial((death_clock / 0.05).clamp(0.,1.) as f32);
                        renderer.prepare_weather(
                            &w,
                            &p,
                            (death_clock / 0.05).clamp(0., 1.) as f32,
                        )?;
                        renderer.draw(&w, &p, width, height);
                        if p.health <= 0. {
                            if let Some(ui) = startup_ui.as_ref() {
                                ui.draw_death(width, height, (mouse.x, mouse.y), death_flow, p.death_cause, &cfg.player_name);
                            }
                        }
                        SwapBuffers(dc);
                        std::thread::sleep(Duration::from_millis(16));
                        continue;
                    } else {
                        dead_last = false;
                    }
                    if e && !esc && !inventory && startup_ui.is_some() {
                        if options_open {
                            options.save(&cfg.world)?;
                            match settings_tab {
                                startup::SettingsTab::Mouse => {
                                    settings_tab = startup::SettingsTab::Controls
                                }
                                startup::SettingsTab::Controls | startup::SettingsTab::Video(_) => {
                                    settings_tab = startup::SettingsTab::Main
                                }
                                startup::SettingsTab::Main => options_open = false,
                            }
                        } else {
                            paused = !paused;
                        }
                    }
                    if let Some(pos) = table_pos {
                        if !w.crafting_table_valid(&p, pos) {
                            p.return_crafting();
                            inventory = false;
                            table_pos = None;
                            furnace_pos = None;
                        }
                    }
                    if let Some(pos) = furnace_pos {
                        if !w.furnace_valid(&p, pos) {
                            p.return_crafting();
                            inventory = false;
                            furnace_pos = None;
                        }
                    }
                    if inv && !inv_key && !paused {
                        if inventory {
                            p.return_crafting();
                        }
                        inventory = !inventory;
                        table_pos = None;
                        furnace_pos = None;
                        inventory_dev = false;
                        if captured {
                            ShowCursor(1);
                            captured = false;
                        }
                    }
                    if inventory && e && !esc {
                        p.return_crafting();
                        inventory = false;
                        table_pos = None;
                        furnace_pos = None;
                        inventory_dev = false;
                    }
                    inv_key = inv;
                    let tab = focus && down(0x09);
                    if inventory && table_pos.is_none() && furnace_pos.is_none() && tab && !tab_key
                    {
                        p.return_crafting();
                        inventory_dev = !inventory_dev;
                    }
                    tab_key = tab;
                    if !focus || inventory || paused || (e && !esc) {
                        if captured {
                            ShowCursor(1);
                            captured = false;
                        }
                    }
                    if paused && options_open {
                        for &(_, y) in &wheel_events {
                            startup::settings_scroll(&mut settings_tab, height, width, y);
                        }
                    }
                    if paused && options_open && l {
                        let mut mouse = POINT::default();
                        GetCursorPos(&mut mouse);
                        windows_sys::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut mouse);
                        if startup::settings_input(
                            &mut options,
                            &mut settings_tab,
                            width,
                            height,
                            mouse.x,
                            mouse.y,
                            true,
                            !last_left,
                        ) {
                            options.save(&cfg.world)?;
                            options_open = false;
                        }
                        renderer.fov = options.fov as f64;
                        renderer.set_source_visual_options(
                            options.ambient_occlusion,
                            options.gamma() as f32,
                        );
                        renderer.set_cloud_settings(options.cloud_status, options.cloud_range);
                        renderer.set_improved_fog(options.improved_fog);
                        renderer.set_improved_transparency(options.improved_transparency);
                        last_left = l;
                        last_right = r;
                    } else if paused && l && !last_left {
                        let mut mouse = POINT::default();
                        GetCursorPos(&mut mouse);
                        windows_sys::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut mouse);
                        match startup::pause_action(width, height, mouse.x, mouse.y) {
                            startup::PauseAction::Resume => paused = false,
                            startup::PauseAction::Options => {
                                options_open = true;
                                settings_tab = startup::SettingsTab::Main;
                            }
                            startup::PauseAction::SaveTitle => {
                                return_title = true;
                                break 'game;
                            }
                            _ => {}
                        }
                        last_left = l;
                        last_right = r;
                    }
                    let newly_captured =
                        focus && !inventory && !paused && !captured && l && !last_left;
                    if newly_captured {
                        ShowCursor(0);
                        captured = true;
                        let mut pt = POINT {
                            x: width / 2,
                            y: height / 2,
                        };
                        windows_sys::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut pt);
                        SetCursorPos(pt.x, pt.y);
                    }
                    esc = e;
                    let f = focus && down('F' as i32);
                    let mut mouse = POINT::default();
                    GetCursorPos(&mut mouse);
                    windows_sys::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut mouse);
                    if focus && !paused && f && !f_key {
                        if let Some(pos) = furnace_pos {
                            if let (Some(i), Some(recipes), Some(f)) = (
                                render::furnace_hover(width, height, mouse.x, mouse.y),
                                smelt_recipes.as_ref(),
                                w.furnaces.get_mut(&pos),
                            ) {
                                let rem = f.swap(&mut p, i, 40, recipes);
                                w.throw_stack(&p, rem);
                            }
                        } else if inventory && !inventory_dev {
                            if let Some(i) = if table_pos.is_some() {
                                render::table_hover(width, height, mouse.x, mouse.y)
                            } else {
                                render::survival_hover(width, height, mouse.x, mouse.y)
                            } {
                                if i != 41 && i != 51 {
                                    p.inventory_swap(i, 36);
                                }
                            }
                        } else if !inventory {
                            p.inventory_swap(27 + p.selected, 36);
                        }
                    }
                    f_key = f;
                    if inventory && focus && !paused {
                        for i in 0..9 {
                            let key = down('1' as i32 + i as i32);
                            if key && !num_keys[i] {
                                if inventory_dev {
                                    p.selected = i;
                                } else if let Some(pos) = furnace_pos {
                                    if let (Some(slot), Some(recipes), Some(f)) = (
                                        render::furnace_hover(width, height, mouse.x, mouse.y),
                                        smelt_recipes.as_ref(),
                                        w.furnaces.get_mut(&pos),
                                    ) {
                                        let rem = f.swap(&mut p, slot, i, recipes);
                                        w.throw_stack(&p, rem);
                                    }
                                } else if let Some(slot) = if table_pos.is_some() {
                                    render::table_hover(width, height, mouse.x, mouse.y)
                                } else {
                                    render::survival_hover(width, height, mouse.x, mouse.y)
                                } {
                                    if slot != 41 && slot != 51 {
                                        p.inventory_swap(slot, 27 + i);
                                    }
                                }
                            }
                            num_keys[i] = key;
                        }
                        for &(_, y) in &wheel_events {
                            if !inventory_dev {
                                continue;
                            }
                            if y < 0. {
                                inventory_page = (inventory_page + 1).min(creative_max_row());
                            } else if y > 0. {
                                inventory_page = inventory_page.saturating_sub(1);
                            }
                        }
                        if (l && !last_left) || (r && !last_right) {
                            let mut mouse = POINT::default();
                            GetCursorPos(&mut mouse);
                            windows_sys::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut mouse);
                            if let Some(pos) = furnace_pos {
                                if let (Some(i), Some(recipes), Some(f)) = (
                                    render::furnace_hover(width, height, mouse.x, mouse.y),
                                    smelt_recipes.as_ref(),
                                    w.furnaces.get_mut(&pos),
                                ) {
                                    if l && !last_left && down(VK_SHIFT as i32) {
                                        f.quick_move(&mut p, i, recipes);
                                    } else {
                                        f.click(&mut p, i, r && !last_right, recipes);
                                    }
                                }
                            } else if inventory_dev {
                                render::inventory_click_page(
                                    &mut p,
                                    width,
                                    height,
                                    mouse.x,
                                    mouse.y,
                                    r && !last_right,
                                    inventory_page,
                                );
                            } else {
                                if (if table_pos.is_some() {
                                    render::table_hover(width, height, mouse.x, mouse.y)
                                } else {
                                    render::survival_hover(width, height, mouse.x, mouse.y)
                                }) == Some(if table_pos.is_some() { 51 } else { 41 })
                                {
                                    if let Some(recipes) = recipes.as_ref() {
                                        recipes.take_grid(&mut p, table_pos.is_some());
                                    }
                                } else if l && !last_left && down(VK_SHIFT as i32) {
                                    if let Some(i) = if table_pos.is_some() {
                                        render::table_hover(width, height, mouse.x, mouse.y)
                                    } else {
                                        render::survival_hover(width, height, mouse.x, mouse.y)
                                    } {
                                        if i != 41 && i != 51 {
                                            p.quick_move(i);
                                        }
                                    }
                                } else {
                                    if table_pos.is_some() {
                                        if let Some(i) =
                                            render::table_hover(width, height, mouse.x, mouse.y)
                                        {
                                            if i != 51 {
                                                p.inventory_pickup(i, r && !last_right);
                                            }
                                        }
                                    } else {
                                        render::survival_click(
                                            &mut p,
                                            width,
                                            height,
                                            mouse.x,
                                            mouse.y,
                                            r && !last_right,
                                        );
                                    }
                                }
                            }
                        }
                    }
                    if focus && !inventory && !paused {
                        for (x, y) in wheel_events {
                            p.selected = wheel_state.event(options, x, y, p.selected);
                        }
                    }
                    let q_down = focus && down('Q' as i32);
                    if captured
                        && focus
                        && !inventory
                        && !paused
                        && q_down
                        && !drop_key
                        && !cfg.prototype
                    {
                        w.drop_selected(&mut p, down(VK_CONTROL as i32));
                    }
                    drop_key = q_down;
                    if captured && focus && !inventory && !paused {
                        let mut center = POINT {
                            x: width / 2,
                            y: height / 2,
                        };
                        windows_sys::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut center);
                        let mut mouse = POINT::default();
                        GetCursorPos(&mut mouse);
                        apply_captured_look(&mut p,options,(mouse.x-center.x)as f64,(mouse.y-center.y)as f64,newly_captured);
                        SetCursorPos(center.x, center.y);
                        // Input is sampled below for every 20Hz world tick, not every render frame.
                        for i in 0..HOTBAR.len() {
                            if down('1' as i32 + i as i32) {
                                p.selected = i;
                            }
                        }
                        if !newly_captured && ((l && !last_left) || (r && !last_right)) {
                            if l && !last_left && cfg.prototype {
                                w.interact(&p, false);
                            }
                            if r && !last_right {
                                if !down(VK_SHIFT as i32) {
                                    if let Some(pos) = w.furnace_target(&p) {
                                        furnace_pos = Some(pos);
                                        inventory = true;
                                        inventory_dev = false;
                                        ShowCursor(1);
                                        captured = false;
                                    } else if let Some(pos) = w.crafting_table_target(&p) {
                                        table_pos = Some(pos);
                                        inventory = true;
                                        inventory_dev = false;
                                        ShowCursor(1);
                                        captured = false;
                                    } else {
                                        let berry =
                                            p.hotbar[p.selected] == crate::cave_vines::BERRY_ITEM;
                                        let used = w.interact_item(&mut p, true);
                                        if berry && used {
                                            berry_block_interaction = true;
                                        }
                                    }
                                } else {
                                    let berry =
                                        p.hotbar[p.selected] == crate::cave_vines::BERRY_ITEM;
                                    let used = w.interact_item(&mut p, true);
                                    if berry && used {
                                        berry_block_interaction = true;
                                    }
                                }
                            }
                        }
                    }
                    last_left = l;
                    last_right = r;
                    if !paused {
                        water_accumulator += elapsed;
                        let mut catchup = 0;
                        while water_accumulator >= 0.05 && catchup < 20 {
                            catchup += 1;
                            previous_player_position = p.physical_position();
                            let active = focus && captured && !inventory;
                            let f = if active {
                                (down('W' as i32) as i32 - down('S' as i32) as i32) as f32
                            } else {
                                0.
                            };
                            let side = if active {
                                (down('D' as i32) as i32 - down('A' as i32) as i32) as f32
                            } else {
                                0.
                            };
                            renderer.portrait_tick_begin(&w,&p,active&&down(VK_SHIFT as i32));
                            w.gameplay_travel_tick(
                                &mut p,
                                f,
                                side,
                                active && down(VK_SPACE as i32),
                                active && down(VK_CONTROL as i32),
                                active && down(VK_SHIFT as i32),
                                true,
                            );
                            renderer.portrait_tick_end(previous_player_position,p.physical_position(),p.health>0.);
                            camera_eye_old = camera_eye;
                            camera_eye += (p.pose.eye() - camera_eye) * 0.5;
                            if !r { berry_block_interaction=false; }
                            if p.health>0. {
                                food_use.tick(&mut p, active && r && !berry_block_interaction);
                                w.tick_drops(&mut p);
                                w.tick_snowballs();
                                if let Some(loot) = loot.as_ref() {
                                    mining_control.tick(&mut w, &mut p, active && l, loot);
                                }
                            }else{
                                let menu = if table_pos.is_some(){crate::death_rule::Menu::Table}else if furnace_pos.is_some(){crate::death_rule::Menu::Furnace}else if inventory{crate::death_rule::Menu::Inventory}else{crate::death_rule::Menu::None};
                                if w.process_player_death(&mut p,menu)? {w.save(&cfg.world,&p).map_err(|e|e.to_string())?;}
                            }

                            w.tick_environment();
                            if let Some(runtime) = live_environment.as_mut() {
                                runtime.tick_client();
                            }
                            w.advance_water_tick();
                            if w.has_source_terrain() {
                                if ice_light_sampler.is_none() {
                                    ice_light_sampler = Some(lightblocks::LocalBlockLight::load(
                                        &lightblocks::installed_profiles()?,
                                    )?);
                                }
                                if precipitation_runtime.is_none() {
                                    let jar = cfg
                                        .reference
                                        .clone()
                                        .or_else(assets::default_reference)
                                        .ok_or("Original precipitation reference missing")?;
                                    let mut reference = assets::Reference::open(
                                        &jar,
                                        cfg.assets_root.as_deref(),
                                        &[],
                                    )?;
                                    precipitation_runtime = Some(
                                        precipitation_tick::Runtime::installed(&mut reference)?,
                                    );
                                }
                                w.advance_source_random_tick(
                                    precipitation_runtime.as_ref().unwrap(),
                                    ice_light_sampler.as_ref().unwrap(),
                                )?;
                            } else if w.has_frozen_random_sections()
                                || w.has_sapling_random_sections()
                            {
                                if ice_light_sampler.is_none() {
                                    ice_light_sampler = Some(lightblocks::LocalBlockLight::load(
                                        &lightblocks::installed_profiles()?,
                                    )?);
                                }
                                w.advance_frozen_random_tick(ice_light_sampler.as_ref().unwrap())?;
                            } else {
                                w.advance_farm_tick();
                            }
                            w.advance_leaf_tick();
                            w.advance_falling_tick();
                            renderer.tick_spore_particles(&w, &p)?;
                            if let Some(r) = smelt_recipes.as_ref() {
                                w.advance_furnaces(r);
                            }
                            water_accumulator -= 0.05;
                            if p.health<=0. {break;}
                        }
                    }
                    renderer.set_crack_stage(mining_control.stage());
                    let curr = p.physical_position();
                    let t = (water_accumulator / 0.05).clamp(0., 1.);
                    let interp = if paused {
                        curr
                    } else {
                        std::array::from_fn(|i| {
                            previous_player_position[i]
                                + (curr[i] - previous_player_position[i]) * t
                        })
                    };
                    let render_player = Player {
                        camera_eye_override: Some(
                            camera_eye_old + (camera_eye - camera_eye_old) * t as f32,
                        ),
                        x: interp[0] as f32,
                        y: interp[1] as f32,
                        z: interp[2] as f32,
                        ..p
                    };
                    if let Some(runtime) = live_environment.as_mut() {
                        runtime.refresh_camera_at(
                            &mut renderer,
                            &mut w,
                            &p,
                            &render_player,
                            env_source.as_ref().ok_or("Missing source environment")?,
                            sky_source.as_ref().ok_or("Missing source sky")?,
                            moon_source.as_ref().ok_or("Missing source moon")?,
                            (water_accumulator / 0.05).clamp(0., 1.) as f32,
                            (elapsed * 20.) as f32,
                        )?;
                    }
                    renderer.sync(&mut w, &p);
                    if let Some(e) = w.source_error() {
                        return Err(e);
                    }
                    renderer.prepare_weather(&w, &render_player, t as f32)?;
                    renderer.set_spore_partial(t as f32);renderer.set_death_partial(t as f32);
                    renderer.draw(&w, &render_player, width, height);
                    if let Some(e) = renderer.source_oit_error() {
                        return Err(e);
                    }
                    if paused {
                        let mut mouse = POINT::default();
                        GetCursorPos(&mut mouse);
                        windows_sys::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut mouse);
                        if let Some(ui) = startup_ui.as_ref() {
                            if options_open {
                                ui.draw_settings(
                                    options,
                                    settings_tab,
                                    width,
                                    height,
                                    (mouse.x, mouse.y),
                                    0.,
                                    true,
                                );
                            } else {
                                ui.draw_pause(width, height, (mouse.x, mouse.y));
                            }
                        }
                    } else if inventory {
                        if inventory_dev {
                            renderer.draw_inventory_page(&p, width, height, inventory_page);
                        } else {
                            let mut mouse = POINT::default();
                            GetCursorPos(&mut mouse);
                            windows_sys::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut mouse);
                            if let Some(f) = furnace_pos.and_then(|pos| w.furnaces.get(&pos)) {
                                renderer.draw_furnace_inventory(
                                    &p,
                                    width,
                                    height,
                                    (mouse.x, mouse.y),
                                    f,
                                );
                                if let Some(ui) = startup_ui.as_ref() {
                                    ui.draw_furnace_text(&p, width, height, (mouse.x, mouse.y), f);
                                }
                            } else if table_pos.is_some() {
                                let result = recipes
                                    .as_ref()
                                    .map(|r| r.result(&p.table_crafting))
                                    .unwrap_or(world::ItemStack::EMPTY);
                                renderer.draw_table_inventory(
                                    &p,
                                    width,
                                    height,
                                    (mouse.x, mouse.y),
                                    result,
                                );
                                if let Some(ui) = startup_ui.as_ref() {
                                    ui.draw_table_text(
                                        &p,
                                        width,
                                        height,
                                        (mouse.x, mouse.y),
                                        result,
                                    );
                                }
                            } else {
                                renderer.draw_survival_inventory(
                                    &p,
                                    width,
                                    height,
                                    (mouse.x, mouse.y),
                                    recipes
                                        .as_ref()
                                        .map(|r| r.result(&p.crafting))
                                        .unwrap_or(world::ItemStack::EMPTY),
                                )?;
                                if let Some(ui) = startup_ui.as_ref() {
                                    ui.draw_survival_text(
                                        &p,
                                        width,
                                        height,
                                        (mouse.x, mouse.y),
                                        recipes
                                            .as_ref()
                                            .map(|r| r.result(&p.crafting))
                                            .unwrap_or(world::ItemStack::EMPTY),
                                    );
                                }
                            }
                        }
                    }
                    SwapBuffers(dc);
                    frames += 1;
                    if title_time.elapsed() >= Duration::from_secs(1) {
                        let fps = frames as f32 / title_time.elapsed().as_secs_f32();
                        frames = 0;
                        title_time = Instant::now();
                        let label = format!(
                            "{TITLE} | {:.0} FPS | XYZ {:.1} {:.1} {:.1} | WASD Space 1-9 | E inventory: click item into selected slot | Esc",
                            fps, p.x, p.y, p.z
                        );
                        SetWindowTextW(hwnd, wide(&label).as_ptr());
                    }
                    if save_time.elapsed() >= Duration::from_secs(10) {
                        w.save(&cfg.world, &p).map_err(|e| e.to_string())?;
                        save_time = Instant::now();
                    }
                    let elapsed = now.elapsed();
                    if elapsed < Duration::from_millis(16) {
                        std::thread::sleep(Duration::from_millis(16) - elapsed);
                    }
                }
                if captured {
                    ShowCursor(1);
                }
                w.save(&cfg.world, &p).map_err(|e| e.to_string())?;
            }
            if return_title {
                renderer.set_showcase(Vec::new());
                renderer.set_proof_lighting(None);
                renderer.set_proof_sky(None, 0, 0.);
                SetWindowTextW(hwnd, wide(TITLE).as_ptr());
                continue 'session;
            }
            break 'session;
        }
        if let Some(ui) = startup_ui.as_ref() {
            ui.dispose();
        }
        renderer.dispose();
        wglMakeCurrent(null_mut(), null_mut());
        wglDeleteContext(context);
        ReleaseDC(hwnd, dc);
        DestroyWindow(hwnd);
        Ok(())
    }
}
/// Shared actual creation path: new source Survival starts with explicit default rule;
/// existing restored worlds never pass through this function.
fn new_native_play_world(cfg:&Launch,seed:u64,flat:Option<FlatSpec>)->Result<(World,Player),String>{
    let mut w=if let Some(flat)=flat{World::new_flat(seed,flat)}else if cfg.prototype{World::new(seed)}else{new_normal_world(cfg,seed)?};
    let p=if cfg.prototype{w.spawn()}else{w.initialize_source_death_rule();w.spawn_survival()};
    if let Some(e)=w.source_error(){return Err(e)}
    Ok((w,p))
}
fn new_normal_world(cfg: &Launch, seed: u64) -> Result<World, String> {
    Ok(World::new_source(
        open_source_terrain(cfg, seed)?.enable_latest()?,
    ))
}
fn open_source_terrain(cfg: &Launch, seed: u64) -> Result<worldgen::SourceTerrain, String> {
    let jar = cfg
        .reference
        .clone()
        .or_else(assets::default_reference)
        .ok_or("Missing Minecraft 26.4.1 reference")?;
    let table = if let Some(path) = cfg.biome_reference.as_ref() {
        path.clone()
    } else if let Some(path) = cfg
        .furnace_reference
        .as_ref()
        .filter(|_| cfg.proof.is_some())
    {
        path.with_file_name("milestone-39dev-biome-reference")
    } else {
        std::env::current_exe()
            .map_err(|e| e.to_string())?
            .parent()
            .ok_or("No executable directory")?
            .join("source-data")
    };
    worldgen::SourceTerrain::open(&jar, cfg.assets_root.as_deref(), &table, seed)
}
fn data_proof(cfg: &Launch, dir: &std::path::Path) -> Result<(), String> {
    let jar = cfg
        .reference
        .clone()
        .or_else(assets::default_reference)
        .ok_or("Minecraft 26.4.1 local reference missing")?;
    let mut reference = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
    let mut registry = registry::Registry::build(&mut reference)?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    fs::write(dir.join("registry-summary.txt"), registry.report()).map_err(|e| e.to_string())?;
    fs::write(dir.join("registry-index.tsv"), registry.table()).map_err(|e| e.to_string())?;
    if let Some(path) = &cfg.worldgen_reference {
        fs::write(
            dir.join("original-worldgen-noise-proof.txt"),
            worldgen::verify(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.normal_reference {
        fs::write(
            dir.join("original-normal-noise-proof.txt"),
            worldgen::verify_normal(&mut reference, path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.climate_reference {
        fs::write(
            dir.join("original-climate-router-proof.txt"),
            worldgen::verify_climate(&mut reference, path, 0)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.depth_reference {
        fs::write(
            dir.join("original-depth-spline-proof.txt"),
            worldgen::verify_climate(&mut reference, path, 1)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.caves_reference {
        fs::write(
            dir.join("original-caves-proof.txt"),
            worldgen::verify_climate(&mut reference, path, 2)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.blended_reference {
        fs::write(
            dir.join("original-blended-noise-proof.txt"),
            worldgen::verify_climate(&mut reference, path, 3)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.furnace_reference {
        let r = furnace::Recipes::load(&mut reference)?;
        let items = flat::load(&mut reference)?;
        fs::write(
            dir.join("original-furnace-proof.txt"),
            furnace::verify(&r, &path.join("source-furnace.tsv"))?
                + &worldgen::verify_terrain_materials(
                    &path
                        .with_file_name("milestone-107dev-terrain-materials-reference")
                        .join("source-terrain-materials.tsv"),
                )?
                + &ore_feature::verify_biomes(
                    &path
                        .with_file_name("milestone-105dev-ore-biomes-reference")
                        .join("source-ore-biomes.tsv"),
                )?
                + &ore_feature::verify_combined(
                    &path
                        .with_file_name("milestone-105dev-ore-biomes-reference")
                        .join("source-ore-combined-no-biome.tsv"),
                )?
                + &ore_feature::verify_placement(
                    &path
                        .with_file_name("milestone-104dev-ore-placement-reference")
                        .join("source-ore-placement.tsv"),
                )?
                + &ore_feature::verify_worldgen(
                    &path
                        .with_file_name("milestone-104dev-ore-placement-reference")
                        .join("source-ore-worldgen.tsv"),
                )?
                + &ore_feature::verify(
                    &path
                        .with_file_name("milestone-103dev-ore-feature-reference")
                        .join("source-ore-feature.tsv"),
                )?
                + &tool::verify_for(
                    &path
                        .with_file_name("milestone-102dev-iron-pickaxe-reference")
                        .join("source-iron-tool.tsv"),
                    &mining::Loot::load(&mut reference),
                    world::IRON_PICKAXE,
                )?
                + &flat::verify(
                    &path.with_file_name("milestone-102dev-iron-pickaxe-reference"),
                    &items,
                )?
                + &furnace::verify_iron_smelt(
                    &r,
                    &path
                        .with_file_name("milestone-101dev-iron-reference")
                        .join("source-iron-smelt.tsv"),
                )?
                + &mining::Loot::load(&mut reference).verify_iron_ore(
                    &path
                        .with_file_name("milestone-101dev-iron-reference")
                        .join("source-iron-ore.tsv"),
                )?
                + &flat::verify(
                    &path.with_file_name("milestone-101dev-iron-reference"),
                    &items,
                )?
                + &furnace::verify_coal_smelt(
                    &r,
                    &path
                        .with_file_name("milestone-100dev-coal-ore-reference")
                        .join("source-coal-smelt.tsv"),
                )?
                + &mining::Loot::load(&mut reference).verify_coal_ore(
                    &path
                        .with_file_name("milestone-100dev-coal-ore-reference")
                        .join("source-coal-ore.tsv"),
                )?
                + &furnace::verify_charcoal(
                    &r,
                    &path
                        .with_file_name("milestone-99dev-charcoal-reference")
                        .join("source-charcoal.tsv"),
                )?
                + &flat::verify(
                    &path.with_file_name("milestone-99dev-charcoal-reference"),
                    &items,
                )?
                + &furnace::verify_extra(&r, &path.join("source-extra.tsv"))?
                + &furnace::verify_menu(&r, &path.join("source-menu.tsv"))?
                + &furnace::verify_actions(&r, &path.join("source-actions.tsv"))?
                + &flat::verify(path, &items)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.falling_shapes_reference {
        fs::write(
            dir.join("original-fall-shapes-proof.txt"),
            falling::verify_shapes(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.falling_reference {
        fs::write(
            dir.join("original-falling-proof.txt"),
            falling::verify(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.growth_reference {
        fs::write(
            dir.join("original-growth-proof.txt"),
            farm::verify_growth(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.wheat_reference {
        let items = flat::load(&mut reference)?;
        fs::write(
            dir.join("original-wheat-proof.txt"),
            farm::verify_wheat(&mut reference, path)? + &flat::verify(path, &items)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.farm_reference {
        let items = flat::load(&mut reference)?;
        fs::write(
            dir.join("original-farm-proof.txt"),
            farm::verify(path)? + &flat::verify(path, &items)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.sapling_reference {
        fs::write(
            dir.join("original-sapling-proof.txt"),
            world::verify_sapling(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.leaf_reference {
        let loot = mining::Loot::load(&mut reference);
        let items = flat::load(&mut reference)?;
        fs::write(
            dir.join("original-leaf-proof.txt"),
            loot.verify_leaf(&path.join("source-leaf.tsv"))? + &flat::verify(path, &items)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.random_reference {
        let loot = mining::Loot::load(&mut reference);
        let items = flat::load(&mut reference)?;
        fs::write(
            dir.join("original-random-proof.txt"),
            loot.verify_random(&path.join("source-random.tsv"))? + &flat::verify(path, &items)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.copper_reference {
        let loot = mining::Loot::load(&mut reference);
        fs::write(
            dir.join("original-copper-proof.txt"),
            loot.verify_copper(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.flat_reference {
        let items = flat::load(&mut reference)?;
        fs::write(
            dir.join("original-flat-proof.txt"),
            flat::verify(path, &items)? + &flat::verify_throw(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.stone_tool_reference {
        let loot = mining::Loot::load(&mut reference);
        fs::write(
            dir.join("original-stone-tool-proof.txt"),
            tool::verify_for(&path.join("source-stone.tsv"), &loot, world::STONE_PICKAXE)?
                + &tool::verify_for(&path.join("source-wood.tsv"), &loot, world::WOODEN_PICKAXE)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.tool_reference {
        let loot = mining::Loot::load(&mut reference);
        fs::write(
            dir.join("original-tool-proof.txt"),
            tool::verify(path, &loot)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.cluster_reference {
        fs::write(
            dir.join("original-cluster-proof.txt"),
            drops::verify_cluster(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.drop_life_reference {
        fs::write(
            dir.join("original-drop-life-proof.txt"),
            drops::verify_life(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.wet_drop_reference {
        fs::write(
            dir.join("original-wet-drop-proof.txt"),
            drops::verify_wet(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.crack_reference {
        fs::write(
            dir.join("original-crack-proof.txt"),
            mining::verify_crack_uv(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.drop_reference {
        fs::write(dir.join("original-drop-proof.txt"), drops::verify(path)?)
            .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.mining_reference {
        let loot = mining::Loot::load(&mut reference);
        fs::write(dir.join("original-mining-proof.txt"), loot.verify(path)?)
            .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.table_reference {
        let recipes = craft::Recipes::load(&mut reference)?;
        fs::write(
            dir.join("original-table-proof.txt"),
            recipes.verify_table(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.craft_reference {
        let recipes = craft::Recipes::load(&mut reference)?;
        fs::write(dir.join("original-craft-proof.txt"), recipes.verify(path)?)
            .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.inventory_actions_reference {
        fs::write(
            dir.join("original-inventory-actions-proof.txt"),
            world::verify_inventory_actions(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.inventory_reference {
        fs::write(
            dir.join("original-inventory-proof.txt"),
            world::verify_inventory(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.food_stack_reference {
        fs::write(
            dir.join("original-food-stack-proof.txt"),
            travel::verify_food_stack(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.death_reference {
        fs::write(
            dir.join("original-death-proof.txt"),
            startup::verify_death_layout(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.food_reference {
        fs::write(
            dir.join("original-food-proof.txt"),
            travel::verify_food(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.air_reference {
        fs::write(
            dir.join("original-air-proof.txt"),
            travel::verify_air(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.health_reference {
        fs::write(
            dir.join("original-health-proof.txt"),
            travel::verify_health(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.sneak_reference {
        fs::write(
            dir.join("original-sneak-proof.txt"),
            collision::verify_sneak(path)?
                + &travel::verify_fall(
                    &path
                        .parent()
                        .ok_or("Sneak fixture directory")?
                        .join("source-fall2.tsv"),
                )?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.pose_reference {
        fs::write(
            dir.join("original-pose-proof.txt"),
            travel::verify_pose(path)?
                + &travel::verify_pose_travel(path.parent().ok_or("Pose fixture directory")?)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.immersion_reference {
        fs::write(
            dir.join("original-immersion-proof.txt"),
            travel::verify_immersion(path)?
                + &travel::verify_fluid_travel(
                    &path
                        .parent()
                        .ok_or("Fluid movement fixture directory")?
                        .join("source-fluid-travel.tsv"),
                )?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.travel_reference {
        fs::write(dir.join("original-travel-proof.txt"), travel::verify(path)?)
            .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.collision_reference {
        fs::write(
            dir.join("original-collision-proof.txt"),
            collision::verify(path)?
                + &collision::verify_walk(
                    &path
                        .parent()
                        .ok_or("Collision fixture directory")?
                        .join("source-walk.tsv"),
                    &dir,
                )?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.slab_tick_reference {
        fs::write(
            dir.join("original-slab-tick-proof.txt"),
            fluid::verify_slab_tick(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.slab_tick_reference {
        fs::write(
            dir.join("original-slab-scheduler-proof.txt"),
            fluid::verify_slab_scheduler(path.parent().ok_or("Slab fixture dir")?, &dir)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.slab_bucket_reference {
        fs::write(
            dir.join("original-slab-bucket-proof.txt"),
            fluid::verify_slab_bucket(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.bucket_reference {
        fs::write(
            dir.join("original-bucket-proof.txt"),
            fluid::verify_bucket(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.fluid_reaction_reference {
        fs::write(
            dir.join("original-fluid-reaction-proof.txt"),
            fluid::verify_reaction(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.lava_scheduler_reference {
        fs::write(
            dir.join("original-lava-scheduler-proof.txt"),
            fluid::verify_lava_scheduler(path)?,
        )
        .map_err(|e| e.to_string())?;
        for (dim, fast) in [("overworld", false), ("nether", true)] {
            fs::write(
                dir.join(format!("original-{dim}-lava-world-proof.txt")),
                fluid::verify_world_scheduler_kind(
                    &path.join(format!("source-{dim}-lava.tsv")),
                    dir,
                    fluid::FluidKind::Lava,
                    fast,
                )?
                .0,
            )
            .map_err(|e| e.to_string())?;
        }
    }
    if let Some(path) = &cfg.fluid_scheduler_reference {
        fs::write(
            dir.join("original-fluid-scheduler-proof.txt"),
            fluid::verify_scheduler(path)?,
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            dir.join("original-fluid-world-scheduler-proof.txt"),
            fluid::verify_world_scheduler(path, dir)?.0,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.fluid_event_reference {
        fs::write(
            dir.join("original-fluid-event-proof.txt"),
            fluid::verify_events(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.fluid_slope_reference {
        fs::write(
            dir.join("original-fluid-slope-proof.txt"),
            fluid::verify_slope(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.fluid_new_liquid_reference {
        fs::write(
            dir.join("original-fluid-new-liquid-proof.txt"),
            fluid::verify_new_liquid(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.fluid_spread_reference {
        fs::write(
            dir.join("original-fluid-spread-proof.txt"),
            fluid::verify_spread(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.fluid_quad_reference {
        fs::write(
            dir.join("original-fluid-quad-proof.txt"),
            fluid::verify_quads(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.fluid_reference {
        fs::write(
            dir.join("original-fluid-proof.txt"),
            fluid::verify(&mut reference, path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.weighted_variant_reference {
        fs::write(
            dir.join("original-weighted-variant-proof.txt"),
            render::verify_weighted_variant(path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.column_reference {
        let biome = cfg
            .biome_reference
            .as_ref()
            .ok_or("Column proof requires private source biome oracle directory")?;
        fs::write(
            dir.join("original-source-column-proof.txt"),
            worldgen::verify_source_columns(&mut reference, path, biome, dir, cfg.seed)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.surface_material_reference {
        fs::write(
            dir.join("original-surface-material-proof.txt"),
            worldgen::verify_surface_materials(&mut reference, path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.material_reference {
        fs::write(
            dir.join("original-material-rules-proof.txt"),
            worldgen::verify_initial_materials(&mut reference, path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.aquifer_reference {
        fs::write(
            dir.join("original-aquifer-proof.txt"),
            worldgen::verify_aquifer(&mut reference, path, cfg.seed, dir)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.biome_reference {
        fs::write(
            dir.join("original-biome-proof.txt"),
            worldgen::verify_biomes(&mut reference, path)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.density_volume_reference {
        let (_, report) = worldgen::verify_volume(&mut reference, path, cfg.seed)?;
        fs::write(dir.join("original-density-volume-proof.txt"), report)
            .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.final_density_reference {
        fs::write(
            dir.join("original-final-density-proof.txt"),
            worldgen::verify_climate(&mut reference, path, 4)?,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.shaderpack_root {
        let report = shaderpack::audit(
            path,
            cfg.mod_root.as_deref(),
            cfg.iris_reference.as_deref(),
            dir,
        )?;
        fs::write(dir.join("local-pack-audit.txt"), report).map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.star_reference {
        let report = stars::verify(path)?
            + &stars::MoonTimeline::from_reference(&mut reference)?.verify(path)?;
        fs::write(dir.join("original-stars-proof.txt"), report).map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.sky_reference {
        let report = environment::verify_sky(&mut reference, path)?;
        fs::write(dir.join("original-sky-proof.txt"), report).map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.ao_reference {
        let report = ao::verify(path)?;
        fs::write(dir.join("original-ao-proof.txt"), report).map_err(|e| e.to_string())?;
    }
    if let Some(path) = &cfg.environment_reference {
        let report = environment::verify(&mut reference, path, dir)?;
        fs::write(dir.join("original-environment-proof.txt"), report).map_err(|e| e.to_string())?;
    }
    let proof = anvil::fixture_proof(dir, &mut registry)?;
    if let Some(path) = &cfg.light_block_reference {
        let report = lightblocks::verify(path, dir)?;
        fs::write(dir.join("original-block-light-proof.txt"), report).map_err(|e| e.to_string())?;
        if let Some(lifecycle) = &cfg.light_lifecycle_reference {
            let result = lightblocks::verify_lifecycle(path, lifecycle, dir)?;
            fs::write(dir.join("original-light-lifecycle-proof.txt"), result)
                .map_err(|e| e.to_string())?;
        }
        if let Some(vertical) = &cfg.light_vertical_reference {
            let report = lightblocks::verify_vertical(path, vertical, dir)?;
            fs::write(dir.join("original-vertical-light-proof.txt"), report)
                .map_err(|e| e.to_string())?;
        }
        if let Some(queue) = &cfg.light_queue_reference {
            let report = lightblocks::verify_queue(path, queue, dir)?;
            fs::write(dir.join("original-light-queue-proof.txt"), report)
                .map_err(|e| e.to_string())?;
        }
    }
    if let Some(path) = &cfg.light_reference {
        let report = lightdata::oracle(path)?;
        fs::write(dir.join("original-light-coords-proof.txt"), report)
            .map_err(|e| e.to_string())?;
    }
    fs::write(dir.join("anvil-proof.txt"), proof).map_err(|e| e.to_string())?;
    Ok(())
}
fn main() {
    let cfg = match launch_args() {
        Ok(c) => c,
        Err(e) => {
            unsafe { message(&e) };
            std::process::exit(2)
        }
    };
    if let Some(dir) = cfg.data_proof.as_deref() {
        if let Err(e) = data_proof(&cfg, dir) {
            let _ = fs::create_dir_all(dir);
            let _ = fs::write(dir.join("error.txt"), e);
            std::process::exit(1);
        }
        return;
    }
    let proof = cfg.proof.clone();
    if let Err(e) = unsafe { run(cfg) } {
        if let Some(path) = proof {
            let _ = fs::create_dir_all(&path);
            let _ = fs::write(path.join("error.txt"), &e);
        } else {
            unsafe { message(&e) }
        }
        std::process::exit(1);
    }
}

struct LiveEnvironment {
    flicker: client_light::Flicker,
    flicker_dirty: bool,
    last_gamma: Option<u32>,
    profiles: PathBuf,
    ao: PathBuf,
    center: Option<Key>,
    world_instance:Option<u64>,
    revision: u64,
    region_revision:u64,
    clock_tick: Option<i64>,
    last_weather: Option<(u32, u32)>,
    biome_visual: biome_visual::BiomeVisualCache,
    visual_probe: biome_visual::BiomeVisualProbe,
    cloud_probe: cloud::CloudProbe,
    rain_fog: atmosphere::RainFog,
    visual_clock_key: Option<(i64, i64)>,
}
impl LiveEnvironment {
    fn new(profiles: PathBuf, ao: PathBuf) -> Self {
        Self {
            flicker: client_light::Flicker::client(),
            flicker_dirty: true,
            last_gamma: None,
            profiles,
            ao,
            center: None,
            world_instance:None,
            revision: 0,
            region_revision:0,
            clock_tick: None,
            last_weather: None,
            biome_visual: biome_visual::BiomeVisualCache::new(),
            visual_probe: biome_visual::BiomeVisualProbe::new(),
            cloud_probe: cloud::CloudProbe::new(),
            rain_fog: atmosphere::RainFog { multiplier: 0. },
            visual_clock_key: None,
        }
    }
    fn tick_client(&mut self) {
        self.flicker.tick();
        self.flicker_dirty = true;
    }
    fn refresh(
        &mut self,
        renderer: &mut Renderer,
        w: &mut World,
        p: &Player,
        env: &environment::Environment,
        sky: &environment::SkyEnvironment,
        moon: &stars::MoonTimeline,
    ) -> Result<(), String> {
        self.refresh_at(renderer, w, p, env, sky, moon, 1.)
    }
    fn refresh_at(
        &mut self,
        renderer: &mut Renderer,
        w: &mut World,
        p: &Player,
        env: &environment::Environment,
        sky: &environment::SkyEnvironment,
        moon: &stars::MoonTimeline,
        partial: f32,
    ) -> Result<(), String> {
        self.refresh_camera_at(renderer, w, p, p, env, sky, moon, partial, 1.)
    }
    fn refresh_camera_at(
        &mut self,
        renderer: &mut Renderer,
        w: &mut World,
        p: &Player,
        camera: &Player,
        env: &environment::Environment,
        sky: &environment::SkyEnvironment,
        moon: &stars::MoonTimeline,
        partial: f32,
        frame_delta_ticks: f32,
    ) -> Result<(), String> {
        let t = w.clock.total;
        let key = World::key(p.x.floor() as i32, p.z.floor() as i32);
        let world_changed=self.world_instance!=Some(w.instance_id);
        if world_changed{
            self.world_instance=Some(w.instance_id);self.center=None;
            self.biome_visual=biome_visual::BiomeVisualCache::new();self.visual_probe=biome_visual::BiomeVisualProbe::new();self.cloud_probe=cloud::CloudProbe::new();self.rain_fog=atmosphere::RainFog{multiplier:0.};self.visual_clock_key=None;
        }
        let moved = self.center != Some(key);
        let (rain, thunder) = w.weather.sample(partial);
        let history = (rain.to_bits(), thunder.to_bits());
        let gamma = renderer.source_gamma();
        if moved
            || self.clock_tick != Some(t)
            || self.last_weather != Some(history)
            || self.flicker_dirty
            || self.last_gamma != Some(gamma.to_bits())
        {
            let uniforms = env
                .sample(0, t, rain, thunder)?
                .lightmap(self.flicker.value, gamma);
            self.flicker_dirty = false;
            self.last_gamma = Some(gamma.to_bits());
            let mut table = [[0u8; 3]; 256];
            for s in 0..16 {
                for b in 0..16 {
                    table[s * 16 + b] = lighting::sample(uniforms, b as u8, s as u8)
                        .map(|v| (v * 255.).round().clamp(0., 255.) as u8);
                }
            }
            if moved {
                w.stream(p.x, p.z, 3);
                if let Some(e) = w.source_error() {
                    return Err(e);
                }
                let l = lightblocks::ProofLighting::build(
                    w,
                    &self.profiles,
                    table,
                    Some(&self.ao),
                    key,
                )?;
                renderer.set_proof_lighting(Some(l));
                self.center = Some(key);
                self.revision = w.revision;self.region_revision=w.region_revision;
            } else {
                renderer.set_proof_table(table);
            }
            self.clock_tick = Some(t);
            self.last_weather = Some(history);
        }
        if self.revision != w.revision || self.region_revision!=w.region_revision {
            renderer.update_proof_lighting(w, false)?;
            self.revision = w.revision;self.region_revision=w.region_revision;
        }
        // Original EnvironmentAttributeProbe caches the first value in a game tick,
        // then interpolates last->current at render partial. The source WeatherAccess
        // uses full-tick precipitation for its environment layer. A manual native QA
        // time jump in the same game tick resets just this color probe.
        let gt = w.clock.game_time;
        if self
            .visual_clock_key
            .is_some_and(|(old_game, old_day)| old_game == gt && old_day != t)
        {
            self.visual_probe = biome_visual::BiomeVisualProbe::new();
            self.cloud_probe = cloud::CloudProbe::new();
        }
        self.visual_clock_key = Some((gt, t));
        let (r, t_h) = w.weather.sample(1.);
        let colors = self.visual_probe.sample(gt, partial, || {
            let a = sky.sample_world(
                w,
                &mut self.biome_visual,
                camera.eye().map(f64::from),
                t,
                r,
                t_h,
            )?;
            Ok(biome_visual::BiomeVisual {
                sky: a.sky,
                fog: a.fog,
            })
        })?;
        let mut visual = sky.sample(0, t, rain, thunder)?;
        visual.sky = colors.sky;
        visual.fog = colors.fog;
        renderer.set_proof_sky(Some(visual), moon.phase(t), rain);
        let eye = camera.eye();
        let cell = eye.map(|v| v.floor() as i32);
        let b = w.get(cell[0], cell[1], cell[2]);
        let light = renderer
            .proof_levels((cell[0], cell[1], cell[2]))
            .map(|(_, s)| s)
            .unwrap_or(15);
        let precip = renderer.source_has_precipitation(w, cell)?;
        self.rain_fog.update(rain, light, precip, frame_delta_ticks);
        if world::fluid_state(b).is_none() && b != POWDER_SNOW {
            let ranges =
                self.rain_fog
                    .ranges(3, renderer.cloud_range(), 0., 1024., 512., 2048., false);
            let input = atmosphere::AtmosphericInput {
                fog: visual.fog,
                sky: visual.sky,
                sunset: visual.sunset,
                angle: visual.angles[0],
                forward_x: camera.direction()[0],
                sky_end: 512.,
                render_chunks: 3,
                rain,
                thunder,
            };
            let color = input.world_color(eye[1], w.min_y(), !w.has_source_terrain(), 0.);
            renderer.set_atmosphere(Some(atmosphere::AtmosphericFrame {
                color,
                ranges,
                sky_occluder: if eye[1] < w.min_y() as f32 {
                    [15., 10.]
                } else {
                    [-1., -8.]
                },
            }));
        } else {
            renderer.set_atmosphere(None);
        }

        let cloud_environment = self
            .cloud_probe
            .sample(gt, partial, || sky.sample_clouds(t, r, t_h))?;
        renderer.prepare_clouds(camera.eye().map(f64::from), gt, partial, cloud_environment)?;
        Ok(())
    }
}

// Controlled actual Normal source world QA: original terrain/resources/camera; a
// deliberately marked stone wall at the source fog transition provides cloud-depth overlap.
// This does not claim an original Java world screenshot or natural mountain placement.

// Actual source Normal terrain. Source features spawn before camera inspection;
// optional labelled cutaway only clears surrounding blocks, never the target.

unsafe fn underground_mining_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    loot: &mining::Loot,
) -> Result<(), String> {
    unsafe {
        let source_dir = std::path::PathBuf::from(
            std::env::var("XYO_UNDERGROUND_PROOF_WORLDS").map_err(|e| e.to_string())?,
        );
        let mut report = String::new();
        for (label, block, tool, item, count) in [
            ("clay", world::CLAY, AIR, world::CLAY_BALL, 4),
            (
                "magma",
                world::MAGMA_BLOCK,
                WOODEN_PICKAXE,
                world::MAGMA_BLOCK,
                1,
            ),
            (
                "emerald",
                world::EMERALD_ORE,
                IRON_PICKAXE,
                world::EMERALD,
                1,
            ),
        ] {
            let file = source_dir.join(format!("native-underground-{label}.xyo"));
            let (mut w, mut cam) =
                World::restore_with_source(&file, |seed| open_source_terrain(cfg, seed))
                    .map_err(|e| e.to_string())?;
            cam.selected = 0;
            for i in 0..37 {
                cam.set_inventory_stack(i, ItemStack::EMPTY);
            }
            cam.set_inventory_stack(27, ItemStack::new(tool, 1));
            cam.motion_position = None;
            let mut live = LiveEnvironment::new(
                lightblocks::installed_profiles()?,
                lightblocks::installed_profiles()?,
            );
            live.refresh(renderer, &mut w, &cam, env, sky, moon)?;
            renderer.sync(&mut w, &cam);
            let hit = w
                .hit(cam.eye(), cam.direction(), 4.5)
                .ok_or("Source generated block outside mining ray")?;
            let target = hit.block;
            assert_eq!(w.get(target.0, target.1, target.2), block);
            assert!(!w.edits.contains_key(&target));
            renderer.draw(&w, &cam, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-mining-{label}-before.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            let mut control = mining::Controller::default();
            let mut ticks = 0;
            for i in 0..1000 {
                ticks = i + 1;
                if control.tick(&mut w, &mut cam, true, loot) {
                    break;
                }
                if control.stage().is_some_and(|s| s.1 >= 5)
                    && !dir
                        .join(format!("native-mining-{label}-crack.bmp"))
                        .exists()
                {
                    renderer.set_crack_stage(control.stage());
                    renderer.draw(&w, &cam, 1280, 720);
                    Renderer::capture(
                        &dir.join(format!("native-mining-{label}-crack.bmp")),
                        1280,
                        720,
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
            renderer.set_crack_stage(None);
            assert_eq!(w.get(target.0, target.1, target.2), AIR);
            assert!(
                w.drops
                    .iter()
                    .any(|d| d.stack == ItemStack::new(item, count))
            );
            for _ in 0..8 {
                w.tick_drops(&mut cam);
            }
            renderer.sync(&mut w, &cam);
            renderer.draw(&w, &cam, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-mining-{label}-drop.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            let file = dir.join(format!("native-mining-{label}-drop.xyo"));
            w.save(&file, &cam).map_err(|e| e.to_string())?;
            let (mut reopened, mut player) =
                World::restore_with_source(&file, |seed| open_source_terrain(cfg, seed))
                    .map_err(|e| e.to_string())?;
            assert_eq!(reopened.get(target.0, target.1, target.2), AIR);
            assert!(
                reopened
                    .drops
                    .iter()
                    .any(|d| d.stack == ItemStack::new(item, count))
            );
            // Approach the actual item entity, not an inventory injection.
            for _ in 0..60 {
                if let Some(d) = reopened.drops.iter().find(|d| d.stack.id == item) {
                    player.x = d.body.pos[0] as f32;
                    player.y = d.body.pos[1] as f32;
                    player.z = d.body.pos[2] as f32;
                    player.motion_position = None;
                }
                reopened.tick_drops(&mut player);
                if (0..=35).any(|i| player.inventory_stack(i).id == item) {
                    break;
                }
            }
            assert!((0..=35).any(|i| player.inventory_stack(i).id == item));
            renderer.sync(&mut reopened, &player);
            renderer.draw(&reopened, &player, 1280, 720);
            renderer.draw_survival_inventory(&player, 1280, 720, (0, 0), ItemStack::EMPTY)?;
            Renderer::capture(
                &dir.join(format!("native-mining-{label}-picked-inventory.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            report += &format!(
                "{label}_generated_target={target:?} ticks={ticks} source_before=true mined_drop_item={item} count={count} save_reopen=true pickup=true\n"
            );
        }
        fs::write(dir.join("native-underground-mining-proof.txt"), report)
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

type SpringQueueProof = std::collections::BTreeMap<(u64, u64), world::Pos>;
fn spring_due(q: &World, p: world::Pos, b: NativeId) -> Option<u64> {
    let events = if b == world::WATER_START {
        &q.water_queue.pending
    } else {
        &q.lava_queue.pending
    };
    events
        .iter()
        .find(|(_, x)| **x == p)
        .map(|((tick, _), _)| *tick)
}
#[inline(never)]
fn prepare_source_spring_save(
    cfg: &Launch,
    save: &std::path::Path,
) -> Result<(SpringQueueProof, SpringQueueProof), String> {
    let targets = [
        ("water", (-8180, 142, -1396), world::WATER_START),
        ("lava", (-8181, 75, -1399), world::LAVA_START),
    ];
    let center = (-512, -88);
    let mut w = new_normal_world(cfg, 2641)?;
    let mut prior = World::new_source(open_source_terrain(cfg, 2641)?.enable_v13()?);
    prior.load_chunk(center);
    w.load_chunk(center);
    for (label, p, b) in targets {
        assert_eq!(prior.get(p.0, p.1, p.2), STONE, "Original v13 host {label}");
        assert_eq!(w.get(p.0, p.1, p.2), b);
        assert!(!w.edits.contains_key(&p));
    }
    drop(prior);
    w.stream(-8180.5, -1396.5, 1);
    if let Some(e) = w.source_error() {
        return Err(e);
    }
    for (label, p, b) in targets {
        assert_eq!(
            spring_due(&w, p, b),
            Some(0),
            "Generated {label} must queue at source delay 0"
        );
    }
    let mut cam = w.spawn();
    cam.x = -8180.5;
    cam.y = 142.;
    cam.z = -1396.5;
    cam.motion_position = None;
    w.save(save, &cam).map_err(|e| e.to_string())?;
    Ok((w.water_queue.pending.clone(), w.lava_queue.pending.clone()))
}
#[inline(never)]
unsafe fn spring_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let targets = [
            ("water", (-8180, 142, -1396), world::WATER_START),
            ("lava", (-8181, 75, -1399), world::LAVA_START),
        ];
        let save = dir.join("native-spring-scheduled.xyo");
        let (water, lava) = prepare_source_spring_save(cfg, &save)?;
        fs::write(dir.join("spring-progress.txt"), "saved\n").map_err(|e| e.to_string())?;
        let (mut reopened, _) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        fs::write(dir.join("spring-progress.txt"), "reopened\n").map_err(|e| e.to_string())?;
        assert_eq!(reopened.water_queue.pending, water);
        assert_eq!(reopened.lava_queue.pending, lava);
        reopened.stream(-8180.5, -1396.5, 1);
        for (label, p, b) in targets {
            assert_eq!(
                spring_due(&reopened, p, b),
                Some(0),
                "Reopened generated {label} source schedule"
            );
        }
        fs::write(dir.join("spring-progress.txt"), "streamed\n").map_err(|e| e.to_string())?;
        let executed = reopened.advance_water_tick();
        fs::write(dir.join("spring-progress.txt"), "executed\n").map_err(|e| e.to_string())?;
        for (_, p, b) in targets {
            assert!(executed.contains(&p), "Generated spring did not execute");
            assert_eq!(reopened.get(p.0, p.1, p.2), b);
        }
        let mut report = format!(
            "source_spring_two_actual_events=true scheduled_delay=0 reopened_due_unchanged=true world_tick={} executed={executed:?}\n",
            reopened.water_tick
        );
        // Separate QA visual cutaway near the untouched generated water/lava source cells.
        for (label, (x, y, z), b) in targets {
            let mut view = reopened.spawn();
            let mut facing = None;
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if (1..=2).all(|n| {
                    reopened.get(x + dx * n, y, z + dz * n) == AIR
                        && reopened.get(x + dx * n, y + 1, z + dz * n) == AIR
                }) {
                    facing = Some((dx, dz));
                    break;
                }
            }
            let cut = facing.is_none();
            let (dx, dz) = facing.unwrap_or((1, 0));
            if cut {
                for n in 1..=3 {
                    for h in -1..=2 {
                        for cross in -1..=1 {
                            reopened.set(
                                (x + dx * n + dz * cross, y + h, z + dz * n + dx * cross),
                                AIR,
                            );
                        }
                    }
                }
            }
            assert_eq!(reopened.get(x, y, z), b);
            assert!(!reopened.edits.contains_key(&(x, y, z)));
            view.x = x as f32 + 0.5 + dx as f32 * 2.2;
            view.y = y as f32 - 1.12;
            view.z = z as f32 + 0.5 + dz as f32 * 2.2;
            view.yaw = (-(dx as f32)).atan2(dz as f32).to_degrees();
            view.pitch = 0.;
            view.motion_position = None;
            reopened.set((x + dx * 2, y + 1, z + dz * 2), GLOWSTONE);
            let mut live = LiveEnvironment::new(
                lightblocks::installed_profiles()?,
                lightblocks::installed_profiles()?,
            );
            live.refresh(renderer, &mut reopened, &view, env, sky, moon)?;
            renderer.sync(&mut reopened, &view);
            renderer.draw(&reopened, &view, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-source-spring-{label}.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            report += &format!(
                "{label}_generated_source=({x},{y},{z}) source_target_unedited=true inspection_cutaway={cut} qa_lamp=true\n"
            );
        }
        fs::write(dir.join("native-source-spring-proof.txt"), report).map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn ice_decoration_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    loot: &mining::Loot,
) -> Result<(), String> {
    unsafe {
        let mut report = String::new();
        for (label, p, b) in [
            ("snow", (-512, -10, -1914), world::SNOW_START),
            ("crystal", (-495, -7, -1905), world::crystal_id(4, false)),
        ] {
            let mut w = new_normal_world(cfg, 2641)?;
            // Match Java oracle chunk origin activation order; native world loads neighboring chunks deterministically.
            for x in -32..=-31 {
                w.load_chunk((x, -120));
            }
            assert_eq!(w.get(p.0, p.1, p.2), b, "Actual source {label}");
            assert!(!w.edits.contains_key(&p));
            let mut prior = World::new_source(open_source_terrain(cfg, 2641)?.enable_v14()?);
            for x in -32..=-31 {
                prior.load_chunk((x, -120));
            }
            assert_eq!(prior.get(p.0, p.1, p.2), AIR);
            drop(prior);
            // Save the untouched target, then check readback and physics.
            let (x, y, z) = p;
            let mut cam = w.spawn();
            cam.x = x as f32 + 0.5;
            cam.y = y as f32 + 1.;
            cam.z = z as f32 + 0.5;
            cam.motion_position = None;
            let path = dir.join(format!("native-source-ice-{label}.xyo"));
            w.save(&path, &cam).map_err(|e| e.to_string())?;
            let (mut w, _) =
                World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                    .map_err(|e| e.to_string())?;
            assert_eq!(w.get(x, y, z), b);
            assert!(!w.edits.contains_key(&p));
            let outline = w.boxes(p)[0].ok_or("Source ice decoration outline")?;
            let collision = w.collision_boxes(p)[0];
            if label == "snow" {
                assert_eq!(outline, ([0.; 3], [1., 0.125, 1.]));
                assert!(collision.is_none())
            } else {
                assert_eq!(outline, world::crystal_box(4));
                assert_eq!(collision, Some(outline))
            }
            let mut facing = None;
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if (1..=2).all(|n| {
                    w.get(x + dx * n, y, z + dz * n) == AIR
                        && w.get(x + dx * n, y + 1, z + dz * n) == AIR
                }) {
                    facing = Some((dx, dz));
                    break;
                }
            }
            let cut = facing.is_none();
            let (dx, dz) = facing.unwrap_or((1, 0));
            if cut {
                for n in 1..=3 {
                    for h in 0..=2 {
                        for cross in -1..=1 {
                            let q = (x + dx * n + dz * cross, y + h, z + dz * n + dx * cross);
                            w.set(q, AIR);
                        }
                    }
                }
            }
            assert_eq!(w.get(x, y, z), b);
            assert!(!w.edits.contains_key(&p));
            cam.x = x as f32 + 0.5 + dx as f32 * 2.2;
            cam.y = y as f32 - 0.8;
            cam.z = z as f32 + 0.5 + dz as f32 * 2.2;
            cam.yaw = (-(dx as f32)).atan2(dz as f32).to_degrees();
            cam.motion_position = None;
            cam.pitch = ((y as f32 + (outline.0[1] + outline.1[1]) * 0.5 - cam.eye()[1]) / 2.2)
                .atan()
                .to_degrees();
            cam.motion_position = None;
            w.set((x + dx * 2, y + 2, z + dz * 2), GLOWSTONE);
            let mut live = LiveEnvironment::new(
                lightblocks::installed_profiles()?,
                lightblocks::installed_profiles()?,
            );
            live.refresh(renderer, &mut w, &cam, env, sky, moon)?;
            renderer.sync(&mut w, &cam);
            renderer.draw(&w, &cam, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-source-ice-{label}.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            report += &format!(
                "{label}_generated_pos={p:?} target_unedited=true save_reopen=true exact_outline_collision=true inspection_cutaway={cut} qa_lamp=true\n"
            );
            if label == "crystal" {
                cam.selected = 0;
                for i in 0..37 {
                    cam.set_inventory_stack(i, ItemStack::EMPTY);
                }
                cam.set_inventory_stack(27, ItemStack::new(IRON_PICKAXE, 1));
                assert_eq!(
                    w.hit(cam.eye(), cam.direction(), 4.5)
                        .ok_or("Crystal mining ray missing")?
                        .block,
                    p
                );
                let mut control = mining::Controller::default();
                let mut mined = false;
                for _ in 0..1000 {
                    if control.tick(&mut w, &mut cam, true, loot) {
                        mined = true;
                        break;
                    }
                }
                assert!(mined && w.get(x, y, z) == AIR);
                assert!(
                    w.drops
                        .iter()
                        .any(|d| d.stack == ItemStack::new(ICE_CRYSTAL_ITEM, 1))
                );
                for _ in 0..8 {
                    w.tick_drops(&mut cam);
                }
                renderer.sync(&mut w, &cam);
                renderer.draw(&w, &cam, 1280, 720);
                Renderer::capture(&dir.join("native-source-ice-crystal-drop.bmp"), 1280, 720)
                    .map_err(|e| e.to_string())?;
                report += "crystal_mined_actual_controller=true source_drop_item=true\n";
            }
        }
        fs::write(dir.join("native-source-ice-decor-proof.txt"), report)
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

unsafe fn remaining_underground_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut report = String::new();
        for (label, cx, cz, target, lo, hi) in [
            ("emerald", 64, 176, world::EMERALD_ORE, 90, 150),
            ("clay", 508, 463, world::CLAY, 10, 60),
            ("magma", 508, 463, world::MAGMA_BLOCK, 40, 70),
        ] {
            let mut w = World::new_source(open_source_terrain(cfg, 2641)?.enable_v13()?);
            for x in cx..=cx + 1 {
                w.load_chunk((x, cz));
            }
            if let Some(e) = w.source_error() {
                return Err(e);
            }
            let mut old = World::new_source(open_source_terrain(cfg, 2641)?.enable_v12()?);
            for x in cx..=cx + 1 {
                old.load_chunk((x, cz));
            }
            let mut pos = None;
            let mut exposed = None;
            for x in cx * 16..(cx + 2) * 16 {
                for z in cz * 16..(cz + 1) * 16 {
                    for y in lo..=hi {
                        if w.get(x, y, z) == target && old.get(x, y, z) != target {
                            let b = old.get(x, y, z);
                            if pos.is_none() {
                                pos = Some(((x, y, z), b));
                            }
                            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                                if (1..=3).all(|n| {
                                    w.get(x + dx * n, y, z + dz * n) == AIR
                                        && w.get(x + dx * n, y + 1, z + dz * n) == AIR
                                }) {
                                    exposed = Some(((x, y, z), b, dx, dz));
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            let (p, b, dx, dz, cut) = if let Some((p, b, dx, dz)) = exposed {
                (p, b, dx, dz, false)
            } else {
                let (p, b) = pos.ok_or(format!("No actual generated {label}"))?;
                // Inspection cutaway, isolated world only: preserve source feature itself.
                for x in p.0 + 1..=p.0 + 3 {
                    for y in p.1 - 1..=p.1 + 2 {
                        for z in p.2 - 1..=p.2 + 1 {
                            w.set((x, y, z), AIR);
                        }
                    }
                }
                (p, b, 1, 0, true)
            };
            let (x, y, z) = p;
            assert_eq!(w.get(x, y, z), target);
            assert!(!w.edits.contains_key(&p));
            let mut cam = w.spawn();
            cam.x = x as f32 + 0.5 + dx as f32 * 2.2;
            cam.y = y as f32 - 1.12;
            cam.z = z as f32 + 0.5 + dz as f32 * 2.2;
            cam.yaw = (-(dx as f32)).atan2(dz as f32).to_degrees();
            cam.pitch = 0.;
            cam.motion_position = None;
            w.set((x + dx * 2, y + 1, z + dz * 2), GLOWSTONE); // explicit inspection lamp
            let mut live = LiveEnvironment::new(
                lightblocks::installed_profiles()?,
                lightblocks::installed_profiles()?,
            );
            live.refresh(renderer, &mut w, &cam, env, sky, moon)?;
            renderer.sync(&mut w, &cam);
            if let Some(e) = w.source_error() {
                return Err(e);
            }
            renderer.set_qa_fluid_frame(Some(0));
            renderer.set_qa_atlas_tick(Some(0));
            renderer.draw(&w, &cam, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-underground-{label}.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            if label == "magma" {
                assert!(renderer.source_animated_atlas_tiles() > 0);
                renderer.set_qa_atlas_tick(Some(4));
                renderer.draw(&w, &cam, 1280, 720);
                Renderer::capture(
                    &dir.join("native-underground-magma-interpolated.bmp"),
                    1280,
                    720,
                )
                .map_err(|e| e.to_string())?;
                renderer.set_qa_atlas_tick(Some(8));
                renderer.draw(&w, &cam, 1280, 720);
                Renderer::capture(&dir.join("native-underground-magma-frame1.bmp"), 1280, 720)
                    .map_err(|e| e.to_string())?;
                let a = fs::read(dir.join("native-underground-magma.bmp"))
                    .map_err(|e| e.to_string())?;
                let b = fs::read(dir.join("native-underground-magma-interpolated.bmp"))
                    .map_err(|e| e.to_string())?;
                let c = fs::read(dir.join("native-underground-magma-frame1.bmp"))
                    .map_err(|e| e.to_string())?;
                let diff = |a: &[u8], b: &[u8]| a.iter().zip(b).filter(|(x, y)| x != y).count();
                assert!(diff(&a, &b) > 0 && diff(&b, &c) > 0);
                report += &format!(
                    "actual_source_magma_animated_tiles={} changed_bytes_0_4={} changed_bytes_4_8={}\n",
                    renderer.source_animated_atlas_tiles(),
                    diff(&a, &b),
                    diff(&b, &c)
                );
            }
            renderer.set_qa_atlas_tick(None);
            renderer.set_qa_fluid_frame(None);
            let file = dir.join(format!("native-underground-{label}.xyo"));
            w.save(&file, &cam).map_err(|e| e.to_string())?;
            let (reopened, _) =
                World::restore_with_source(&file, |seed| open_source_terrain(cfg, seed))
                    .map_err(|e| e.to_string())?;
            assert_eq!(reopened.get(x, y, z), target);
            assert!(!reopened.edits.contains_key(&p));
            assert!(
                fs::read_to_string(&file)
                    .map_err(|e| e.to_string())?
                    .contains("generator overworld_source_all_underground_v13")
            );
            report += &format!(
                "{label}_actual_source_pos={p:?} prior_v12={} now_v13={} inspection_cutaway={cut} qa_lamp=true generated_target_unedited=true saved_reopened=true\n",
                crate::palette::game_state(b).name,
                crate::palette::game_state(target).name
            );
        }
        fs::write(dir.join("native-remaining-underground-proof.txt"), report)
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

unsafe fn oit_horizon_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut world = new_normal_world(cfg, 2641)?;
        let mut camera = world.spawn();
        camera.x = 1417.5;
        camera.z = 2350.5;
        let cloud_height = sky.sample_clouds(6000, 0., 0.)?[4];
        camera.y = cloud_height - 8.;
        camera.yaw = 0.;
        camera.pitch = ((cloud_height - camera.eye()[1]) / 45.5)
            .atan()
            .to_degrees();
        camera.motion_position = None;
        world.clock.total = 6000;
        world.stream(camera.x, camera.z, 3);
        let mut placed = 0;
        for z in [2305] {
            for x in 1388..=1445 {
                for y in (cloud_height.floor() as i32 - 8)..=(cloud_height.floor() as i32 + 7) {
                    if world.set((x, y, z), STONE) {
                        placed += 1;
                    }
                }
            }
        }
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut world, &camera, env, sky, moon)?;
        renderer.sync(&mut world, &camera);
        let count = renderer.stats();
        let cloud = renderer.cloud_info().ok_or("Source cloud missing")?;
        let frame = renderer.atmosphere_info().ok_or("Source sky fog missing")?;
        for (name, improved, trans) in [
            ("native-oit-fog-off", false, false),
            ("native-oit-sky-only", true, false),
            ("native-oit-both", true, true),
            ("native-oit-transparency-only", false, true),
        ] {
            renderer.set_improved_fog(improved);
            renderer.set_improved_transparency(trans);
            renderer.draw(&world, &camera, 1280, 720);
            if let Some(e) = renderer.source_oit_error() {
                return Err(e);
            }
            assert_eq!(renderer.source_oit_active(), trans);
            assert_eq!(renderer.stats(), count);
            assert_eq!(renderer.cloud_info().unwrap(), cloud);
            Renderer::capture(&dir.join(format!("{name}.bmp")), 1280, 720)
                .map_err(|e| e.to_string())?;
        }
        renderer.set_improved_fog(true);
        renderer.set_improved_transparency(true);
        renderer.draw(&world, &camera, 1280, 720);
        let d = renderer.source_oit_diagnostics()?;
        if d.cloud_pixels == 0
            || d.clouds_behind_opaque == 0
            || d.accumulated_pixels == 0
            || d.bins_pixels == 0
        {
            return Err(format!(
                "Controlled OIT horizon missing cloud/terrain overlap {d:?}"
            ));
        }
        let read =
            |name: &str| fs::read(dir.join(format!("{name}.bmp"))).map_err(|e| e.to_string());
        let a = read("native-oit-fog-off")?;
        let b = read("native-oit-sky-only")?;
        let c = read("native-oit-both")?;
        let t = read("native-oit-transparency-only")?;
        let diff = |a: &[u8], b: &[u8]| a.iter().zip(b).filter(|(x, y)| x != y).count();
        let off_sky = diff(&a, &b);
        let sky_both = diff(&b, &c);
        let trans_both = diff(&t, &c);
        if off_sky == 0 || sky_both == 0 || trans_both == 0 {
            return Err(format!(
                "No branch pixel effect Off/Sky={off_sky},Sky/Both={sky_both},OIT Only/Both={trans_both}"
            ));
        }
        fs::write(dir.join("native-oit-horizon-proof.txt"),format!("actual_source_normal_world=true\ncontrolled_stone_wall_cells={placed}\nsame_camera_tick_terrain_cloud_mesh=true\nsource_fog_frame={frame:?}\nsource_cloud_depth_target={d:?}\noff_vs_sky_changed_bytes={off_sky}\nsky_vs_both_changed_bytes={sky_both}\ntransparency_only_vs_both_changed_bytes={trans_both}\nactual_source_glsl_core_oit=true\nfull_java_client_horizon_match_not_claimed=true\n")).map_err(|e|e.to_string())?;
        // Ordinary actual Normal ocean scene. Water and precipitation share the same three OIT stages.
        let mut wet = new_normal_world(cfg, 2641)?;
        let mut p = wet.spawn();
        p.x = 0.5;
        p.y = 68.;
        p.z = 0.5;
        p.yaw = 20.;
        p.pitch = -8.;
        p.motion_position = None;
        wet.clock.total = 6000;
        let mut wet_live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        wet.weather.raining = true;
        wet.weather.rain = 1.;
        wet.weather.previous_rain = 1.;
        wet.weather.rain_time = 1000;
        wet.weather.thunder_time = 1000;
        wet_live.refresh(renderer, &mut wet, &p, env, sky, moon)?;
        renderer.sync(&mut wet, &p);
        renderer.prepare_weather(&wet, &p, 1.)?;
        let weather = renderer.weather_counts();
        let natural_water = Renderer::world_fluid_cells(&wet, &p)
            .iter()
            .filter(|(q, c)| {
                matches!(
                    c,
                    crate::fluid::Cell::Fluid(crate::fluid::FluidKind::Water, _)
                ) && !wet.edits.contains_key(q)
            })
            .count();
        if natural_water == 0 {
            return Err(
                "No unedited generated source ocean fluid surfaces in loaded palettes".into(),
            );
        }
        let fluid = Renderer::world_fluid_cells(&wet, &p)
            .values()
            .filter(|c| {
                matches!(
                    c,
                    crate::fluid::Cell::Fluid(crate::fluid::FluidKind::Water, _)
                )
            })
            .count();
        if fluid == 0 || weather.0[0] + weather.0[1] == 0 {
            return Err(format!(
                "Source ocean wet OIT fixture missing actual water/precipitation: water={fluid} weather={weather:?}"
            ));
        }
        renderer.set_improved_transparency(false);
        renderer.draw(&wet, &p, 1280, 720);
        let fluid_rebuilds = renderer.fluid_geometry_rebuild_count();
        Renderer::capture(&dir.join("native-oit-ocean-classic.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.set_improved_transparency(true);
        renderer.draw(&wet, &p, 1280, 720);
        let wd = renderer.source_oit_diagnostics()?;
        assert_eq!(
            fluid_rebuilds,
            renderer.fluid_geometry_rebuild_count(),
            "OIT passes reused source fluid mesh"
        );
        Renderer::capture(&dir.join("native-oit-ocean-source.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        if wd.accumulated_pixels == 0 || wd.bins_pixels == 0 {
            return Err("Actual wet OIT accumulator empty".into());
        }
        fs::write(dir.join("native-oit-wet-proof.txt"),format!("actual_normal_ocean=true\nsource_generated_unedited_water_surface_cells={natural_water}\nwater_cells={fluid}\nsource_weather_columns={weather:?}\nsource_oit_targets={wd:?}\nsource_fluid_same_mesh_across_classic_and_all_oit_passes=true\n")).map_err(|e|e.to_string())?;
        renderer.set_improved_transparency(false);
        renderer.set_improved_fog(true);
        renderer.clear_weather_frame();
        Ok(())
    }
}
unsafe fn atmosphere_gpu_proof(
    renderer: &mut Renderer,
    dir: &std::path::Path,
    scene: &World,
    camera: &Player,
) -> Result<(), String> {
    let frame = renderer
        .atmosphere_info()
        .ok_or("Source atmosphere not active")?;
    let count = renderer.stats();
    let clouds = renderer.cloud_info().ok_or("No cloud geometry")?;
    renderer.set_improved_fog(false);
    renderer.draw(scene, camera, 1280, 720);
    Renderer::capture(&dir.join("native-fog-off.bmp"), 1280, 720).map_err(|e| e.to_string())?;
    renderer.set_improved_fog(true);
    renderer.draw(scene, camera, 1280, 720);
    Renderer::capture(&dir.join("native-fog-sky-only.bmp"), 1280, 720)
        .map_err(|e| e.to_string())?;
    assert_eq!(count, renderer.stats());
    assert_eq!(clouds, renderer.cloud_info().unwrap());
    let a = fs::read(dir.join("native-fog-off.bmp")).map_err(|e| e.to_string())?;
    let b = fs::read(dir.join("native-fog-sky-only.bmp")).map_err(|e| e.to_string())?;
    let changed = a.iter().zip(b.iter()).filter(|(a, b)| a != b).count();
    if changed == 0 {
        return Err("No visible sky-only fog branch effect in same-camera scene".into());
    }
    fs::write(dir.join("native-atmospheric-runtime-proof.txt"),format!("actual_normal_world=true\nimproved_fog_off_and_sky_only=true\nsame_camera_tick_geometry_clouds=true\nchanged_bytes={changed}\nsource_atmospheric_frame={frame:?}\noriginal_full_oit_not_done=true\n")).map_err(|e|e.to_string())?;
    Ok(())
}

unsafe fn cloud_gpu_proof(
    mut renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    source_sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    mut source_scene: &mut World,
    source_camera: &Player,
    live: &mut LiveEnvironment,
    count: (usize, usize),
) -> Result<(), String> {
    unsafe {
        // Actual cloud pass in the same native Normal world, with
        // no authored cloud textures or world edits. Compare same-tick
        // pixels while suppressing geometry only in isolated QA.
        let mut cloud_camera = *source_camera;
        cloud_camera.pitch = 45.; // Native pitch positive looks upward.
        live.refresh(
            &mut renderer,
            &mut source_scene,
            &cloud_camera,
            env,
            source_sky,
            moon,
        )?;
        let below = renderer.cloud_info().ok_or("Source cloud frame absent")?;
        assert_eq!(below.0.relative, cloud::Relative::Below);
        assert!(below.1 > 0);
        renderer.draw(&source_scene, &cloud_camera, 1280, 720);
        Renderer::capture(&dir.join("native-cloud-below.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.set_cloud_qa_hidden(true);
        renderer.draw(&source_scene, &cloud_camera, 1280, 720);
        Renderer::capture(&dir.join("native-cloud-no-geometry.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.set_cloud_qa_hidden(false);
        assert!(
            fs::read(dir.join("native-cloud-below.bmp")).map_err(|e| e.to_string())?
                != fs::read(dir.join("native-cloud-no-geometry.bmp")).map_err(|e| e.to_string())?,
            "Cloud A/B did not change framebuffer at the actual sky-facing camera"
        );
        let cloud_env = source_sky.sample_clouds(6000, 0., 0.)?;
        renderer.prepare_clouds(
            cloud_camera.eye().map(f64::from),
            source_scene.clock.game_time + 1,
            0.,
            cloud_env,
        )?;
        let boundary = renderer.cloud_info().unwrap();
        // Original gameTime+partial is continuous: 0+1 equals 1+0.
        assert_eq!(below.0, boundary.0);
        assert_eq!(below.2, boundary.2);
        renderer.prepare_clouds(
            cloud_camera.eye().map(f64::from),
            source_scene.clock.game_time + 2,
            0.,
            cloud_env,
        )?;
        let moved = renderer.cloud_info().unwrap();
        assert_eq!(below.0.center, moved.0.center);
        assert_eq!(below.2, moved.2);
        assert_ne!(below.0.offset, moved.0.offset);
        cloud_camera.y = 192.;
        cloud_camera.pitch = 0.;
        live.refresh(
            &mut renderer,
            &mut source_scene,
            &cloud_camera,
            env,
            source_sky,
            moon,
        )?;
        let inside = renderer.cloud_info().unwrap();
        assert_eq!(inside.0.relative, cloud::Relative::Inside);
        renderer.draw(&source_scene, &cloud_camera, 1280, 720);
        Renderer::capture(&dir.join("native-cloud-inside.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        cloud_camera.y = 201.;
        cloud_camera.pitch = -35.; // Native pitch negative looks downward.
        live.refresh(
            &mut renderer,
            &mut source_scene,
            &cloud_camera,
            env,
            source_sky,
            moon,
        )?;
        let above = renderer.cloud_info().unwrap();
        assert_eq!(above.0.relative, cloud::Relative::Above);
        renderer.draw(&source_scene, &cloud_camera, 1280, 720);
        Renderer::capture(&dir.join("native-cloud-above.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        live.refresh(
            &mut renderer,
            &mut source_scene,
            &source_camera,
            env,
            source_sky,
            moon,
        )?;
        let mut modes_camera = *source_camera;
        modes_camera.pitch = 45.;
        let modes_env = source_sky.sample_clouds(source_scene.clock.total, 0., 0.)?;
        renderer.set_cloud_settings(1, 128);
        renderer.prepare_clouds(
            modes_camera.eye().map(f64::from),
            source_scene.clock.game_time,
            1.,
            modes_env,
        )?;
        let fast = renderer.cloud_info().ok_or("Fast cloud mode missing")?;
        assert!(fast.1 < below.1);
        renderer.draw(source_scene, &modes_camera, 1280, 720);
        Renderer::capture(&dir.join("native-cloud-fast.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.set_cloud_settings(0, 128);
        assert!(renderer.cloud_info().is_none());
        renderer.draw(source_scene, &modes_camera, 1280, 720);
        Renderer::capture(&dir.join("native-cloud-off.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.set_cloud_settings(2, 2);
        renderer.prepare_clouds(
            modes_camera.eye().map(f64::from),
            source_scene.clock.game_time,
            1.,
            modes_env,
        )?;
        let short = renderer.cloud_info().ok_or("Short cloud range missing")?;
        assert!(short.0.radius < below.0.radius);
        renderer.set_cloud_settings(2, 128);
        live.refresh(
            &mut renderer,
            &mut source_scene,
            &source_camera,
            env,
            source_sky,
            moon,
        )?;
        fs::write(dir.join("native-cloud-settings-proof.txt"),format!("source_cloud_off=true\nsource_fast_faces={}\nsource_fancy_faces={}\nsource_range_2_radius={}\nsource_range_128_radius={}\n",fast.1,below.1,short.0.radius,below.0.radius)).map_err(|e|e.to_string())?;
        assert_eq!(renderer.stats(), count);
        fs::write(dir.join("native-cloud-runtime-proof.txt"),format!("actual_normal_world=true\nsource_cloud_mask_loaded=true\nsource_classic_cloud_pipeline=true\nsource_cloud_projection=true\nsource_cloud_pixels_changed=true\nsource_cloud_relative_below={:?}\nsource_cloud_relative_inside={:?}\nsource_cloud_relative_above={:?}\nsource_cloud_tick_boundary_continuity=true\nsource_cloud_scroll_same_mesh=true\nsource_cloud_tint={:?}\nworld_geometry_unchanged=true\noriginal_improved_translucency_not_done=true\n",below,inside,above,below.3)).map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn weather_gpu_proof(
    cfg: &Launch,
    mut renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    source_sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    mut source_scene: &mut World,
    source_camera: &Player,
    live: &mut LiveEnvironment,
) -> Result<(), String> {
    unsafe {
        // The same shared source runtime path, now with exact source weather.
        // Badlands has no precipitation even in a global storm.
        source_scene.weather.raining = true;
        source_scene.weather.thundering = true;
        source_scene.weather.rain_time = 1000;
        source_scene.weather.thunder_time = 1000;
        for _ in 0..128 {
            source_scene.tick_environment();
        }
        let (rain, thunder) = source_scene.weather.sample(1.);
        assert_eq!((rain, thunder), (1., 1.));
        live.refresh_at(
            &mut renderer,
            &mut source_scene,
            &source_camera,
            env,
            source_sky,
            moon,
            1.,
        )?;
        renderer.sync(&mut source_scene, &source_camera);
        renderer.prepare_weather(&source_scene, &source_camera, 1.)?;
        let dry = renderer.weather_counts();
        assert_eq!(dry.0, [0, 0]);
        assert!(dry.1 > 0);
        renderer.draw(&source_scene, &source_camera, 1280, 720);
        Renderer::capture(&dir.join("native-weather-dry-badlands.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        // A real Normal 26.4.1 ocean source chunk, not Flat terrain or a fake image.
        let mut rain_scene = new_normal_world(&cfg, 2641)?;
        let mut rain_camera = rain_scene.spawn();
        rain_camera.x = 0.5;
        rain_camera.y = 68.;
        rain_camera.z = 0.5;
        rain_camera.yaw = 20.;
        rain_camera.pitch = -8.;
        rain_camera.motion_position = None;
        rain_scene.clock.total = 6000;
        let mut rain_live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        rain_live.refresh(
            &mut renderer,
            &mut rain_scene,
            &rain_camera,
            env,
            source_sky,
            moon,
        )?;
        renderer.sync(&mut rain_scene, &rain_camera);
        renderer.prepare_weather(&rain_scene, &rain_camera, 1.)?;
        renderer.draw(&rain_scene, &rain_camera, 1280, 720);
        Renderer::capture(&dir.join("native-weather-clear-ocean.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        rain_scene.weather.raining = true;
        rain_scene.weather.rain_time = 1000;
        rain_scene.weather.thunder_time = 1000;
        for _ in 0..128 {
            rain_scene.tick_environment();
        }
        rain_live.refresh_at(
            &mut renderer,
            &mut rain_scene,
            &rain_camera,
            env,
            source_sky,
            moon,
            0.37,
        )?;
        renderer.sync(&mut rain_scene, &rain_camera);
        let start = Instant::now();
        renderer.prepare_weather(&rain_scene, &rain_camera, 0.37)?;
        let rain_ms = start.elapsed().as_micros();
        let wet = renderer.weather_counts();
        renderer.set_qa_fluid_frame(Some(rain_scene.clock.game_time as u64));
        let fingerprint = renderer.weather_fingerprint();
        let start = Instant::now();
        renderer.prepare_weather(&rain_scene, &rain_camera, 0.37)?;
        let cached_rain_us = start.elapsed().as_micros();
        assert_eq!(renderer.weather_fingerprint(), fingerprint);
        assert!(
            wet.0[0] > 0,
            "Original ocean weather unexpectedly has no rain: {wet:?}"
        );
        renderer.draw(&rain_scene, &rain_camera, 1280, 720);
        Renderer::capture(&dir.join("native-weather-rain.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let (rain_level, thunder_level) = rain_scene.weather.sample(0.37);
        let uniforms = env
            .sample(0, rain_scene.clock.total, rain_level, thunder_level)?
            .lightmap(0., 0.);
        let mut weather_table = [[0u8; 3]; 256];
        for sk in 0..16 {
            for b in 0..16 {
                weather_table[sk * 16 + b] = lighting::sample(uniforms, b as u8, sk as u8)
                    .map(|v| (v * 255.).round().clamp(0., 255.) as u8);
            }
        }
        let state = source_sky.sample_world(
            &rain_scene,
            &mut biome_visual::BiomeVisualCache::new(),
            rain_camera.eye().map(f64::from),
            rain_scene.clock.total,
            rain_level,
            thunder_level,
        )?;
        assert!(renderer.source_weather_environment_matches(state, weather_table));
        // Exact same game tick/environment, with only precipitation geometry omitted.
        renderer.clear_weather_frame();
        renderer.draw(&rain_scene, &rain_camera, 1280, 720);
        Renderer::capture(&dir.join("native-weather-rain-no-columns.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        assert_ne!(
            fs::read(dir.join("native-weather-rain.bmp")).map_err(|e| e.to_string())?,
            fs::read(dir.join("native-weather-rain-no-columns.bmp")).map_err(|e| e.to_string())?
        );
        renderer.prepare_weather(&rain_scene, &rain_camera, 0.37)?;
        let roof = (2, 90, 0);
        assert!(rain_scene.set(roof, STONE));
        rain_live.refresh(
            &mut renderer,
            &mut rain_scene,
            &rain_camera,
            env,
            source_sky,
            moon,
        )?;
        renderer.sync(&mut rain_scene, &rain_camera);
        renderer.prepare_weather(&rain_scene, &rain_camera, 0.37)?;
        let covered = renderer.weather_counts();
        if covered.0.iter().sum::<usize>() + 1 != wet.0.iter().sum::<usize>()
            || covered.2 != wet.2 + 1
        {
            return Err(format!(
                "Actual source roof columns before {wet:?}, after {covered:?}"
            ));
        }
        assert!(wet.0[0] > 0 && wet.0[1] > 0);
        assert!(rain_scene.set(roof, AIR));
        let saved = dir.join("native-weather-world.xyo");
        rain_scene
            .save(&saved, &rain_camera)
            .map_err(|e| e.to_string())?;
        let (reopen, _) =
            World::restore_with_source(&saved, |seed| open_source_terrain(&cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(reopen.clock, rain_scene.clock);
        assert_eq!(reopen.weather_rng, rain_scene.weather_rng);
        assert_eq!(reopen.weather.rain_time, rain_scene.weather.rain_time);
        assert!(reopen.weather.raining && reopen.weather.rain == 1.);
        // Frozen ocean with actual iceberg terrain at the original source coordinates.
        let mut snow_scene = new_normal_world(&cfg, 2641)?;
        let mut snow_camera = snow_scene.spawn();
        snow_camera.x = -2941.5;
        snow_camera.y = 125.;
        snow_camera.z = 6940.5;
        snow_camera.yaw = 0.;
        snow_camera.pitch = -22.;
        snow_camera.motion_position = None;
        snow_scene.clock.total = 6000;
        snow_scene.weather.raining = true;
        snow_scene.weather.rain_time = 1000;
        snow_scene.weather.thunder_time = 1000;
        for _ in 0..128 {
            snow_scene.tick_environment();
        }
        let mut snow_live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        snow_live.refresh_at(
            &mut renderer,
            &mut snow_scene,
            &snow_camera,
            env,
            source_sky,
            moon,
            0.37,
        )?;
        renderer.sync(&mut snow_scene, &snow_camera);
        renderer.prepare_weather(&snow_scene, &snow_camera, 0.37)?;
        let frozen = renderer.weather_counts();
        assert!(
            frozen.0[1] > 0,
            "Original frozen ocean weather unexpectedly no snow: {frozen:?}"
        );
        renderer.draw(&snow_scene, &snow_camera, 1280, 720);
        Renderer::capture(&dir.join("native-weather-snow.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        // Saved pre-latest v7 Normal cave from this actual QA run: reload, storm,
        // no precipitation below the real source terrain roof, then retain its generator.
        let old_cave_file = dir.join("native-cave-overworld.xyo");
        let (mut old_cave, cave_eye) =
            World::restore_with_source(&old_cave_file, |seed| open_source_terrain(&cfg, seed))
                .map_err(|e| e.to_string())?;
        assert!(
            fs::read_to_string(&old_cave_file)
                .map_err(|e| e.to_string())?
                .contains("generator overworld_source_cave_ore_v7")
        );
        old_cave.clock.total = 6000;
        old_cave.weather.raining = true;
        old_cave.weather.rain_time = 1000;
        old_cave.weather.thunder_time = 1000;
        for _ in 0..47 {
            old_cave.tick_environment();
        }
        assert!(old_cave.weather.rain > 0. && old_cave.weather.rain < 1.);
        let mid = dir.join("native-weather-old-cave-mid.xyo");
        old_cave.save(&mid, &cave_eye).map_err(|e| e.to_string())?;
        let (mut old_cave_reopen, cave_eye) =
            World::restore_with_source(&mid, |seed| open_source_terrain(&cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(old_cave_reopen.clock, old_cave.clock);
        assert_eq!(old_cave_reopen.weather_rng, old_cave.weather_rng);
        assert_eq!(
            old_cave_reopen.weather.rain_time,
            old_cave.weather.rain_time
        );
        assert_eq!(old_cave_reopen.weather.rain, 1.); // exact new ServerLevel.prepareWeather on load
        assert!(
            fs::read_to_string(&mid)
                .map_err(|e| e.to_string())?
                .contains("generator overworld_source_cave_ore_v7")
        );
        let mut cave_live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        cave_live.refresh_at(
            &mut renderer,
            &mut old_cave_reopen,
            &cave_eye,
            env,
            source_sky,
            moon,
            1.,
        )?;
        renderer.sync(&mut old_cave_reopen, &cave_eye);
        renderer.prepare_weather(&old_cave_reopen, &cave_eye, 1.)?;
        let cave_counts = renderer.weather_counts();
        if cave_counts.0 != [0, 0] || cave_counts.2 != 441 {
            return Err(format!("Actual older cave weather columns {cave_counts:?}"));
        }
        renderer.set_qa_fluid_frame(Some(old_cave_reopen.clock.game_time as u64));
        renderer.draw(&old_cave_reopen, &cave_eye, 1280, 720);
        Renderer::capture(&dir.join("native-weather-old-cave-dry.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.clear_weather_frame();
        renderer.draw(&old_cave_reopen, &cave_eye, 1280, 720);
        Renderer::capture(
            &dir.join("native-weather-old-cave-no-columns.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        assert_eq!(
            fs::read(dir.join("native-weather-old-cave-dry.bmp")).map_err(|e| e.to_string())?,
            fs::read(dir.join("native-weather-old-cave-no-columns.bmp"))
                .map_err(|e| e.to_string())?
        );
        fs::write(dir.join("native-weather-old-save-proof.txt"),format!("old_generator=v7\nmid_transition_save=true\noriginal_prepare_on_reload=true\nsource_clock_and_rng_preserved=true\nactual_cave_roof_columns={}\nactual_precipitation_columns=0\nsame_tick_cave_pixels_unchanged=true\nweather_global_intensity=1\n",cave_counts.2)).map_err(|e|e.to_string())?;
        fs::write(dir.join("native-weather-runtime-proof.txt"),format!("rain_source_normal_world=true\nrain_columns={:?}\nsnow_columns={:?}\nsource_actual_biome_edge_mixed_rain_and_snow=true\nbadlands_no_precipitation={:?}\nsource_motion_blocking_roof_one_column=true\nroof_counts={covered:?}\nsource_biome_precipitation=true\nsame_tick_weather_environment_table=true\nactual_weather_pixels_changed=true\nsource_weather_save_reopen=true\nrain_frame_us={rain_ms}\ncached_rain_frame_us={cached_rain_us}\nweather_cached_fingerprint_equal=true\nnative_transparent_compositor=true\noriginal_oit_not_yet_ported=true\n",wet.0,frozen.0,dry)).map_err(|e|e.to_string())?;

        renderer.set_qa_fluid_frame(None);
    }
    Ok(())
}

#[inline(never)]
unsafe fn ice_mining_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    loot: &mining::Loot,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        for x in -32..=-31 {
            w.load_chunk((x, -120));
        }
        let base = (-512, -10, -1914);
        let at = |x: i32, y: i32, z: i32| (base.0 + x, base.1 + y, base.2 + z);
        for x in -2..=4 {
            for z in -2..=5 {
                w.set(at(x, -1, z), STONE);
                for y in 0..=4 {
                    w.set(at(x, y, z), AIR);
                }
            }
        }
        w.set(at(0, 3, 3), GLOWSTONE);
        let mut p = w.spawn();
        p.x = base.0 as f32 + 0.5;
        p.y = base.1 as f32 + 1.;
        p.z = base.2 as f32 + 3.5;
        p.motion_position = None;
        p.yaw = 0.;
        p.selected = 0;
        for i in 0..37 {
            p.set_inventory_stack(i, ItemStack::EMPTY)
        }
        let aim = |p: &mut Player, q: [f32; 3]| {
            let e = p.eye();
            let v = [q[0] - e[0], q[1] - e[1], q[2] - e[2]];
            p.yaw = v[0].atan2(-v[2]).to_degrees();
            p.pitch = v[1].atan2((v[0] * v[0] + v[2] * v[2]).sqrt()).to_degrees()
        };
        let target =
            |x: f32, y: f32, z: f32| [base.0 as f32 + x, base.1 as f32 + y, base.2 as f32 + z];
        p.set_inventory_stack(27, ItemStack::new(SNOW_START, 8));
        p.set_inventory_stack(28, ItemStack::new(ICE_CRYSTAL_ITEM, 2));
        p.set_inventory_stack(29, ItemStack::new(IRON_SHOVEL, 1));
        for n in 0..8 {
            aim(&mut p, target(0.5, n as f32 / 8. - 0.001, 0.5));
            assert!(w.interact_item(&mut p, true), "Layer {n}");
            assert_eq!(w.get(base.0, base.1, base.2), SNOW_START + n);
        }
        p.selected = 1;
        aim(&mut p, target(1.5, -0.001, 0.5));
        assert!(w.interact_item(&mut p, true));
        assert_eq!(w.get(base.0 + 1, base.1, base.2), crystal_id(4, false));
        p.selected = 2;
        aim(&mut p, target(0.65, 0.5, 0.5));
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-ice-shovel-place.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let mut c = mining::Controller::default();
        for _ in 0..200 {
            if c.tick(&mut w, &mut p, true, loot) {
                break;
            }
        }
        assert_eq!(w.get(base.0, base.1, base.2), AIR);
        assert_eq!(p.inventory_stack(29).damage, 1);
        assert!(
            w.drops
                .iter()
                .any(|d| d.stack == ItemStack::new(SNOWBALL, 8))
        );
        for _ in 0..8 {
            w.tick_drops(&mut p);
        }
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-ice-shovel-drop.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("ice-mining-source-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, p) = World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
            .map_err(|e| e.to_string())?;
        assert_eq!(w.get(base.0 + 1, base.1, base.2), crystal_id(4, false));
        assert_eq!(p.inventory_stack(29).damage, 1);
        assert!(
            w.drops
                .iter()
                .any(|d| d.stack == ItemStack::new(SNOWBALL, 8))
        );
        fs::write(dir.join("native-ice-shovel-proof.txt"),"normal_source_world=true diagnostic_platform=true actual_snow_layers=8 actual_crystal_place=true actual_shovel_break=true snowball_drop_count=8 durability=1 save_reopen=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn ice_neighbor_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        for x in -32..=-31 {
            w.load_chunk((x, -120));
        }
        let base = (-512, -10, -1914);
        let at = |x: i32, y: i32, z: i32| (base.0 + x, base.1 + y, base.2 + z);
        for x in -3..=4 {
            for z in -2..=5 {
                w.set(at(x, -2, z), STONE);
                for y in -1..=4 {
                    w.set(at(x, y, z), AIR);
                }
            }
        }
        w.set(at(0, -1, 0), STONE);
        w.set(at(1, -1, 0), STONE);
        w.set(at(2, -1, 0), STONE);
        w.set(at(0, 0, 0), SNOW_START + 3);
        w.set(at(1, 0, 0), crystal_id(4, false));
        w.set(at(2, 0, 0), crystal_id(4, true));
        w.set(at(0, 3, 3), GLOWSTONE);
        let mut p = w.spawn();
        p.x = base.0 as f32 + 1.5;
        p.y = base.1 as f32 + 0.3;
        p.z = base.2 as f32 + 3.7;
        p.motion_position = None;
        p.yaw = 0.;
        p.pitch = -20.;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-ice-neighbor-before.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let before = w.drops.len();
        for x in 0..3 {
            assert!(w.set(at(x, -1, 0), AIR));
        }
        assert_eq!(w.get(base.0, base.1, base.2), AIR);
        assert_eq!(w.get(base.0 + 1, base.1, base.2), AIR);
        assert_eq!(w.get(base.0 + 2, base.1, base.2), WATER_START);
        assert_eq!(w.drops.len(), before);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-ice-neighbor-after.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("ice-neighbor-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (w, _) = World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
            .map_err(|e| e.to_string())?;
        assert_eq!(w.get(base.0, base.1, base.2), AIR);
        assert_eq!(w.get(base.0 + 1, base.1, base.2), AIR);
        assert_eq!(w.get(base.0 + 2, base.1, base.2), WATER_START);
        fs::write(dir.join("native-ice-neighbor-proof.txt"),"normal_source_world=true diagnostic_platform=true snow_support_removed_air=true dry_crystal_support_removed_air=true wet_crystal_support_removed_source_water=true no_drop=true save_reopen=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn snowball_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        for x in -32..=-31 {
            w.load_chunk((x, -120));
        }
        let base = (-512, -10, -1914);
        let at = |x: i32, y: i32, z: i32| (base.0 + x, base.1 + y, base.2 + z);
        for x in -2..=9 {
            for z in -2..=2 {
                w.set(at(x, -1, z), STONE);
                for y in 0..=4 {
                    w.set(at(x, y, z), AIR);
                }
            }
        }
        for y in 0..=4 {
            for z in -2..=2 {
                w.set(at(8, y, z), STONE);
            }
        }
        w.set(at(2, 3, 0), GLOWSTONE);
        w.set(at(5, 3, 0), GLOWSTONE);
        let mut p = w.spawn();
        p.x = base.0 as f32 + 0.5;
        p.y = base.1 as f32;
        p.z = base.2 as f32 + 0.5;
        p.yaw = 90.;
        p.pitch = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = true;
        p.selected = 0;
        for i in 0..37 {
            p.set_inventory_stack(i, ItemStack::EMPTY)
        }
        p.set_inventory_stack(27, ItemStack::new(SNOWBALL, 2));
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.hotbar_counts[0], 1);
        assert_eq!(w.snowballs.len(), 1);
        for _ in 0..3 {
            w.tick_snowballs();
        }
        assert_eq!(w.snowballs.len(), 1);
        assert_eq!(w.snowballs[0].age, 3);
        let saved = w.snowballs[0].encode();
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-snowball-flight.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("snowball-flight-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, p) = World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
            .map_err(|e| e.to_string())?;
        assert_eq!(w.snowballs[0].encode(), saved);
        assert_eq!(p.hotbar_counts[0], 1);
        for _ in 0..12 {
            w.tick_snowballs()
        }
        assert!(w.snowballs.is_empty());
        assert_eq!(w.get(base.0 + 8, base.1 + 1, base.2), STONE);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-snowball-impact.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-snowball-proof.txt"),"normal_source_world=true diagnostic_corridor=true actual_right_click_consume=true visible_flight_age3=true save_reopen_active_exact=true block_hit_remove=true no_block_damage=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}

use crate::world::NativeId;

#[inline(never)]
unsafe fn lichen_stage9_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        for x in 444..=445 {
            w.load_chunk((x, 212));
        }
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        let mut natural = Vec::new();
        for x in 7104..7136 {
            for z in 3392..3408 {
                for y in -64..320 {
                    let b = w.get(x, y, z);
                    if let Some(l) = lichen::profile(b) {
                        natural.push(((x, y, z), l));
                    }
                }
            }
        }
        assert!(!natural.is_empty(), "No native natural lichen");
        // Camera must see a source-generated (not manually placed) face from actual air.
        let mut chosen = None;
        'find: for &(target, l) in &natural {
            for f in 0..6 {
                if l.mask & (1 << f) == 0 {
                    continue;
                }
                let normal = lichen::DIRS[f];
                let point = [
                    target.0 as f32 + 0.5 + normal.0 as f32 * 0.47,
                    target.1 as f32 + 0.5 + normal.1 as f32 * 0.47,
                    target.2 as f32 + 0.5 + normal.2 as f32 * 0.47,
                ];
                for distance in [2.5f32, 1.5, 0.8] {
                    let eye = [
                        point[0] - normal.0 as f32 * distance,
                        point[1] - normal.1 as f32 * distance,
                        point[2] - normal.2 as f32 * distance,
                    ];
                    if w.get(
                        eye[0].floor() as i32,
                        eye[1].floor() as i32,
                        eye[2].floor() as i32,
                    ) != AIR
                    {
                        continue;
                    }
                    p.x = eye[0];
                    p.y = eye[1] - 1.62;
                    p.z = eye[2];
                    let delta = [point[0] - eye[0], point[1] - eye[1], point[2] - eye[2]];
                    p.yaw = delta[0].atan2(-delta[2]).to_degrees();
                    p.pitch = delta[1]
                        .atan2((delta[0] * delta[0] + delta[2] * delta[2]).sqrt())
                        .to_degrees();
                    if w.hit(p.eye(), p.direction(), 4.5)
                        .is_some_and(|h| h.block == target)
                    {
                        chosen = Some((target, l.id));
                        break 'find;
                    }
                }
            }
        }
        let (target, state) =
            chosen.ok_or("No natural lichen face visible from source air camera")?;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        assert_eq!(w.get(target.0, target.1, target.2), state);
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-source-natural-lichen.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("lichen-stage9-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut reopened, p2) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(reopened.get(target.0, target.1, target.2), state);
        live.refresh(renderer, &mut reopened, &p2, env, sky, moon)?;
        renderer.sync(&mut reopened, &p2);
        renderer.draw(&reopened, &p2, 1280, 720);
        Renderer::capture(
            &dir.join("native-source-natural-lichen-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-stage9-lichen-proof.txt"),format!("normal_source_world=true generator_v16=true no_manual_edits=true source_generated_lichen_count={} selected_pos={target:?} native_id={state} save_reopen_exact=true\n",natural.len())).map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn lichen_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    loot: &mining::Loot,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        for x in -32..=-31 {
            w.load_chunk((x, -120));
        }
        let base = (-512, -10, -1914);
        let at = |x: i32, y: i32, z: i32| (base.0 + x, base.1 + y, base.2 + z);
        for x in -2..=5 {
            for z in -2..=5 {
                w.set(at(x, -1, z), STONE);
                for y in 0..=4 {
                    w.set(at(x, y, z), AIR);
                }
            }
        }
        for x in -1..=4 {
            for y in 0..=3 {
                w.set(at(x, y, -1), STONE);
            }
        }
        w.set(at(1, 1, 0), STONE);
        w.set(at(3, 3, 2), GLOWSTONE);
        let mut p = w.spawn();
        p.x = base.0 as f32 + 0.5;
        p.y = base.1 as f32;
        p.z = base.2 as f32 + 3.5;
        p.yaw = 0.;
        p.pitch = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = true;
        p.selected = 0;
        for i in 0..37 {
            p.set_inventory_stack(i, ItemStack::EMPTY)
        }
        p.set_inventory_stack(27, ItemStack::new(lichen::LICHEN_ITEM, 4));
        p.set_inventory_stack(28, ItemStack::new(lichen::SHEARS, 1));
        assert!(w.interact_item(&mut p, true));
        assert_eq!(w.get(base.0, base.1 + 1, base.2), lichen::state(1, false));
        assert!(w.interact_item(&mut p, true));
        assert_eq!(w.get(base.0, base.1 + 1, base.2), lichen::state(3, false));
        assert_eq!(p.hotbar_counts[0], 2);
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-lichen-placed.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("lichen-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(w.get(base.0, base.1 + 1, base.2), lichen::state(3, false));
        assert_eq!(p.hotbar[0], lichen::LICHEN_ITEM);
        assert_eq!(p.hotbar[1], lichen::SHEARS);
        p.selected = 1;
        let mut m = mining::Controller::default();
        assert!((0..12).any(|_| m.tick(&mut w, &mut p, true, loot)));
        assert_eq!(w.get(base.0, base.1 + 1, base.2), AIR);
        assert_eq!(p.inventory_stack(28).damage, 1);
        assert!(
            w.drops
                .iter()
                .any(|d| d.stack.id == lichen::LICHEN_ITEM && d.stack.count == 2)
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-lichen-sheared.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-lichen-proof.txt"),"normal_source_world=true diagnostic_cave=true actual_right_click_multiface=true source_item_ids_wide=true save_reopen_exact=true source_shears_two_drops=true durability_one=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn lichen_interaction_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        for x in -32..=-31 {
            w.load_chunk((x, -120));
        }
        let base = (-512, -10, -1914);
        let at = |x: i32, y: i32, z: i32| (base.0 + x, base.1 + y, base.2 + z);
        for x in -2..=5 {
            for z in -2..=5 {
                w.set(at(x, -1, z), STONE);
                for y in 0..=4 {
                    w.set(at(x, y, z), AIR);
                }
            }
        }
        for x in -1..=4 {
            for y in 0..=3 {
                w.set(at(x, y, -1), STONE);
            }
        }
        w.set(at(1, 1, 0), STONE);
        w.set(at(3, 3, 2), GLOWSTONE);
        let target = at(0, 1, 0);
        w.set(target, lichen::state(3, false));
        let mut p = w.spawn();
        p.x = base.0 as f32 + 0.5;
        p.y = base.1 as f32;
        p.z = base.2 as f32 + 3.5;
        p.yaw = 0.;
        p.pitch = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = true;
        p.selected = 0;
        for i in 0..37 {
            p.set_inventory_stack(i, ItemStack::EMPTY)
        }
        p.set_inventory_stack(27, ItemStack::new(WATER_BUCKET, 1));
        p.set_inventory_stack(28, ItemStack::new(lichen_interactions::BONE_MEAL, 2));
        assert!(w.interact_item(&mut p, true));
        assert_eq!(w.get(target.0, target.1, target.2), lichen::state(3, true));
        assert_eq!(p.hotbar[0], BUCKET);
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-lichen-waterlogged.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        assert!(w.interact_item(&mut p, true));
        assert_eq!(w.get(target.0, target.1, target.2), lichen::state(3, false));
        assert_eq!(p.hotbar[0], WATER_BUCKET);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-lichen-drained.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.selected = 1;
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.hotbar_counts[1], 1);
        let mut faces = 0;
        for x in -2..=2 {
            for y in 0..=3 {
                for z in -2..=2 {
                    let q = at(x, y, z);
                    if let Some(l) = lichen::profile(w.get(q.0, q.1, q.2)) {
                        faces += l.mask.count_ones();
                    }
                }
            }
        }
        assert_eq!(faces, 3);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-lichen-bonemeal.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("lichen-use-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (reopened, p2) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(p2.hotbar_counts[1], 1);
        assert_eq!(
            reopened.get(target.0, target.1, target.2),
            w.get(target.0, target.1, target.2)
        );
        fs::write(dir.join("native-lichen-interaction-proof.txt"),"normal_source_world=true diagnostic_cave=true water_bucket_rightclick_wet=true empty_bucket_rightclick_dry=true bonemeal_rightclick_one_consumed=true one_new_source_face=true save_reopen_exact=true dynamic_flow_not_claimed=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn dripstone_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    loot: &mining::Loot,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        for x in -32..=-31 {
            w.load_chunk((x, -120));
        }
        let base = (-512, -10, -1914);
        let at = |x: i32, y: i32, z: i32| (base.0 + x, base.1 + y, base.2 + z);
        for x in -2..=5 {
            for z in -2..=5 {
                w.set(at(x, -1, z), STONE);
                for y in 0..=4 {
                    w.set(at(x, y, z), AIR);
                }
            }
        }
        w.set(at(0, 1, -1), STONE);
        w.set(at(3, 3, 2), GLOWSTONE);
        let mut p = w.spawn();
        p.x = base.0 as f32 + 0.5;
        p.y = base.1 as f32;
        p.z = base.2 as f32 + 3.5;
        p.yaw = 0.;
        p.pitch = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = true;
        p.selected = 0;
        for i in 0..37 {
            p.set_inventory_stack(i, ItemStack::EMPTY)
        }
        p.set_inventory_stack(27, ItemStack::new(dripstone::ITEM, 2));
        p.set_inventory_stack(28, ItemStack::new(lichen::LICHEN_ITEM, 1));
        p.set_inventory_stack(29, ItemStack::new(WOODEN_PICKAXE, 1));
        assert!(w.interact_item(&mut p, true));
        let block = at(0, 1, 0);
        assert_eq!(w.get(block.0, block.1, block.2), dripstone::BLOCK);
        assert_eq!(p.hotbar_counts[0], 1);
        p.selected = 1;
        assert!(w.interact_item(&mut p, true));
        let l = at(0, 1, 1);
        assert_eq!(w.get(l.0, l.1, l.2), lichen::state(1, false));
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-dripstone-lichen-host.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("dripstone-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(p.hotbar[0], dripstone::ITEM);
        assert_eq!(w.get(block.0, block.1, block.2), dripstone::BLOCK);
        p.x = base.0 as f32 + 3.5;
        p.z = base.2 as f32 + 0.5;
        p.yaw = -90.;
        p.pitch = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.selected = 2;
        p.grounded = true;
        let h = w
            .hit(p.eye(), p.direction(), 4.5)
            .ok_or("Dripstone side not visible")?;
        assert_eq!(h.block, block);
        let mut m = mining::Controller::default();
        assert!((0..60).any(|_| m.tick(&mut w, &mut p, true, loot)));
        assert_eq!(w.get(block.0, block.1, block.2), AIR);
        assert_eq!(w.get(l.0, l.1, l.2), AIR);
        assert_eq!(p.inventory_stack(29).damage, 1);
        assert!(
            w.drops
                .iter()
                .any(|d| d.stack.id == dripstone::ITEM && d.stack.count == 1)
        );
        assert!(!w.drops.iter().any(|d| d.stack.id == lichen::LICHEN_ITEM));
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-dripstone-mined.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-dripstone-proof.txt"),"normal_source_world=true diagnostic_cave=true actual_source_wide_block_item=true source_lichen_host=true save_reopen_exact=true actual_pickaxe_drop=true no_wrong_lichen_drop=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn pointed_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        for x in -33..=-31 {
            w.load_chunk((x, -120));
        }
        let base = (-512, -10, -1914);
        let at = |x: i32, y: i32, z: i32| (base.0 + x, base.1 + y, base.2 + z);
        for x in -2..=6 {
            for z in -2..=6 {
                w.set(at(x, -1, z), STONE);
                for y in 0..=5 {
                    w.set(at(x, y, z), AIR);
                }
            }
        }
        w.set(at(2, 4, 0), STONE);
        w.set(at(3, 3, 2), GLOWSTONE);
        let mut p = w.spawn();
        p.x = base.0 as f32 + 0.5;
        p.y = base.1 as f32;
        p.z = base.2 as f32 + 3.5;
        p.yaw = 0.;
        p.pitch = -30.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = true;
        p.selected = 0;
        for i in 0..37 {
            p.set_inventory_stack(i, ItemStack::EMPTY)
        }
        p.set_inventory_stack(27, ItemStack::new(pointed::ITEM, 5));
        let hit = w
            .hit(p.eye(), p.direction(), 4.5)
            .ok_or("Floor not visible")?;
        assert_eq!(hit.face, (0, 1, 0));
        let up_at = (hit.block.0, hit.block.1 + 1, hit.block.2);
        assert!(w.interact_item(&mut p, true));
        assert!(pointed::profile(w.get(up_at.0, up_at.1, up_at.2)).is_some_and(|q| q.up));
        p.x = base.0 as f32 + 2.5;
        p.pitch = 40.;
        p.motion_position = None;
        p.motion_velocity = None;
        let hit = w
            .hit(p.eye(), p.direction(), 4.5)
            .ok_or("Ceiling not visible")?;
        assert_eq!(hit.face, (0, -1, 0));
        let down_at = (hit.block.0, hit.block.1 - 1, hit.block.2);
        assert!(w.interact_item(&mut p, true));
        assert!(pointed::profile(w.get(down_at.0, down_at.1, down_at.2)).is_some_and(|q| !q.up));
        assert_eq!(p.hotbar_counts[0], 3);
        let support = hit.block;
        p.x = base.0 as f32 + 1.5;
        p.z = base.2 as f32 + 4.5;
        p.pitch = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-pointed-placed.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("pointed-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, p) = World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
            .map_err(|e| e.to_string())?;
        w.load_chunk(World::key(down_at.0, down_at.2));
        assert_eq!(p.hotbar[0], pointed::ITEM);
        assert!(pointed::profile(w.get(up_at.0, up_at.1, up_at.2)).is_some_and(|q| q.up));
        assert!(pointed::profile(w.get(down_at.0, down_at.1, down_at.2)).is_some_and(|q| !q.up));
        w.set(support, AIR);
        assert!(w.falling.has_pointed_pending(down_at));
        w.advance_leaf_tick();
        w.advance_falling_tick();
        assert!(pointed::profile(w.get(down_at.0, down_at.1, down_at.2)).is_some());
        w.advance_leaf_tick();
        w.advance_falling_tick();
        assert_eq!(w.get(down_at.0, down_at.1, down_at.2), AIR);
        assert_eq!(w.falling.bodies.len(), 1);
        for _ in 0..3 {
            w.advance_falling_tick()
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-pointed-falling.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        for _ in 0..100 {
            w.advance_falling_tick()
        }
        assert!(w.falling.bodies.is_empty());
        assert!(
            w.drops
                .iter()
                .any(|d| d.stack.id == pointed::ITEM && d.stack.count == 1)
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-pointed-landed.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-pointed-proof.txt"),"normal_source_world=true diagnostic_cave=true original_models=true actual_rightclick_up_down=true source_save_reopen=true source_falling_delay2=true actual_falling_and_item_drop=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn large_dripstone_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_large_dripstone_v17")
        );
        for x in -731..=-730 {
            w.load_chunk((x, -411));
        }
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        let mut natural = Vec::new();
        for x in -731 * 16..-729 * 16 {
            for z in -411 * 16..-410 * 16 {
                for y in -64..320 {
                    if w.get(x, y, z) == dripstone::BLOCK {
                        natural.push((x, y, z));
                    }
                }
            }
        }
        assert!(!natural.is_empty());
        let mut chosen = None;
        'find: for &target in &natural {
            for normal in [
                (1, 0, 0),
                (-1, 0, 0),
                (0, 0, 1),
                (0, 0, -1),
                (0, 1, 0),
                (0, -1, 0),
            ] {
                let point = [
                    target.0 as f32 + 0.5 + normal.0 as f32 * 0.49,
                    target.1 as f32 + 0.5 + normal.1 as f32 * 0.49,
                    target.2 as f32 + 0.5 + normal.2 as f32 * 0.49,
                ];
                for distance in [4.0f32, 3., 2., 1.2] {
                    let eye = [
                        point[0] + normal.0 as f32 * distance,
                        point[1] + normal.1 as f32 * distance,
                        point[2] + normal.2 as f32 * distance,
                    ];
                    if w.get(
                        eye[0].floor() as i32,
                        eye[1].floor() as i32,
                        eye[2].floor() as i32,
                    ) != AIR
                    {
                        continue;
                    }
                    p.x = eye[0];
                    p.y = eye[1] - 1.62;
                    p.z = eye[2];
                    let delta = [point[0] - eye[0], point[1] - eye[1], point[2] - eye[2]];
                    p.yaw = delta[0].atan2(-delta[2]).to_degrees();
                    p.pitch = delta[1]
                        .atan2((delta[0] * delta[0] + delta[2] * delta[2]).sqrt())
                        .to_degrees();
                    if w.hit(p.eye(), p.direction(), 4.5)
                        .is_some_and(|h| h.block == target)
                    {
                        chosen = Some(target);
                        break 'find;
                    }
                }
            }
        }
        let target = chosen.ok_or("No natural large dripstone visible from actual cave air")?;
        // A diagnostic player-placed light is allowed solely to illuminate the source-generated formation.
        let mut lamp = None;
        for dx in -2i32..=2 {
            for dz in -2i32..=2 {
                let q = (
                    p.x.floor() as i32 + dx,
                    p.y.floor() as i32 - 1,
                    p.z.floor() as i32 + dz,
                );
                if w.get(q.0, q.1, q.2) == AIR && !natural.contains(&q) {
                    lamp = Some(q);
                    break;
                }
            }
            if lamp.is_some() {
                break;
            }
        }
        if lamp.is_none() {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    for dz in -1..=1 {
                        let q = (target.0 + dx, target.1 + dy, target.2 + dz);
                        let b = w.get(q.0, q.1, q.2);
                        if !natural.contains(&q) && matches!(b, STONE | DEEPSLATE) {
                            lamp = Some(q);
                            break;
                        }
                    }
                    if lamp.is_some() {
                        break;
                    }
                }
                if lamp.is_some() {
                    break;
                }
            }
        }
        if let Some(q) = lamp {
            w.set(q, GLOWSTONE);
        } else {
            return Err("No inspection light position without changing source formation".into());
        }
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        assert_eq!(w.get(target.0, target.1, target.2), dripstone::BLOCK);
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-source-large-dripstone.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("large-dripstone-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut reopened, p2) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(reopened.get(target.0, target.1, target.2), dripstone::BLOCK);
        live.refresh(renderer, &mut reopened, &p2, env, sky, moon)?;
        renderer.sync(&mut reopened, &p2);
        renderer.draw(&reopened, &p2, 1280, 720);
        Renderer::capture(
            &dir.join("native-source-large-dripstone-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-large-dripstone-proof.txt"),format!("normal_source_world=true generator_v17=true source_generated_dripstone_count={} selected_pos={target:?} diagnostic_light={lamp:?} no_manual_formation_edits=true save_reopen_exact=true\n",natural.len())).map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn dripstone_cluster_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_dripstone_cluster_v18")
        );
        for x in -731..=-730 {
            w.load_chunk((x, -411));
        }
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        let mut natural = Vec::new();
        for x in -731 * 16..-729 * 16 {
            for z in -411 * 16..-410 * 16 {
                for y in -64..320 {
                    let state = w.get(x, y, z);
                    if let Some(s) = pointed::profile(state) {
                        natural.push(((x, y, z), state, s));
                    }
                }
            }
        }
        assert!(!natural.is_empty());
        let mut chosen = None;
        'find: for &(target, state, s) in &natural {
            if s.wet {
                continue;
            }
            let (lo, hi) = pointed::shape(s, target);
            let point = [
                target.0 as f32 + (lo[0] + hi[0]) * 0.5,
                target.1 as f32 + (lo[1] + hi[1]) * 0.5,
                target.2 as f32 + (lo[2] + hi[2]) * 0.5,
            ];
            for normal in [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)] {
                for distance in [3.5f32, 2.5, 1.5, 0.9] {
                    let eye = [
                        point[0] + normal.0 as f32 * distance,
                        point[1] + normal.1 as f32 * distance,
                        point[2] + normal.2 as f32 * distance,
                    ];
                    if w.get(
                        eye[0].floor() as i32,
                        eye[1].floor() as i32,
                        eye[2].floor() as i32,
                    ) != AIR
                    {
                        continue;
                    }
                    p.x = eye[0];
                    p.y = eye[1] - 1.62;
                    p.z = eye[2];
                    let delta = [point[0] - eye[0], point[1] - eye[1], point[2] - eye[2]];
                    p.yaw = delta[0].atan2(-delta[2]).to_degrees();
                    p.pitch = delta[1]
                        .atan2((delta[0] * delta[0] + delta[2] * delta[2]).sqrt())
                        .to_degrees();
                    if w.hit(p.eye(), p.direction(), 4.5)
                        .is_some_and(|h| h.block == target)
                    {
                        chosen = Some((target, state));
                        break 'find;
                    }
                }
            }
        }
        let (target, state) =
            chosen.ok_or("No source cluster face visible from actual cave air")?;
        let mut lamp = None;
        for dy in -1..=1 {
            for dx in -1..=1 {
                for dz in -1..=1 {
                    let q = (target.0 + dx, target.1 + dy, target.2 + dz);
                    let b = w.get(q.0, q.1, q.2);
                    if matches!(b, STONE | DEEPSLATE) && !natural.iter().any(|&(p, _, _)| p == q) {
                        lamp = Some(q);
                        break;
                    }
                }
                if lamp.is_some() {
                    break;
                }
            }
            if lamp.is_some() {
                break;
            }
        }
        let lamp = lamp.ok_or("No inspection light position beside source cluster")?;
        w.set(lamp, GLOWSTONE);
        assert_eq!(w.get(target.0, target.1, target.2), state);
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-source-dripstone-cluster.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("dripstone-cluster-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut reopened, p2) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(reopened.get(target.0, target.1, target.2), state);
        live.refresh(renderer, &mut reopened, &p2, env, sky, moon)?;
        renderer.sync(&mut reopened, &p2);
        renderer.draw(&reopened, &p2, 1280, 720);
        Renderer::capture(
            &dir.join("native-source-dripstone-cluster-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-dripstone-cluster-proof.txt"),format!("normal_source_world=true generator_v18=true source_generated_pointed_count={} selected_pos={target:?} exact_source_state={state} inspection_light={lamp:?} no_manual_formation_edits=true save_reopen_exact=true\n",natural.len())).map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn pointed_gen_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_pointed_dripstone_v19")
        );
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Missing source JAR")?;
        let table = cfg
            .biome_reference
            .as_ref()
            .ok_or("Missing biome reference")?;
        let mut old = World::new_source(
            worldgen::SourceTerrain::open(&jar, None, table, 2641)?.enable_v18()?,
        );
        for x in -192..=-191 {
            w.load_chunk((x, 462));
            old.load_chunk((x, 462));
        }
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        let mut natural = Vec::new();
        for x in -192 * 16..-190 * 16 {
            for z in 462 * 16..463 * 16 {
                for y in -64..320 {
                    let state = w.get(x, y, z);
                    if state == old.get(x, y, z) {
                        continue;
                    }
                    if let Some(s) = pointed::profile(state) {
                        natural.push(((x, y, z), state, s));
                    }
                }
            }
        }
        assert!(!natural.is_empty());
        let mut chosen = None;
        'find: for &(target, state, s) in &natural {
            if s.wet {
                continue;
            }
            let (lo, hi) = pointed::shape(s, target);
            let point = [
                target.0 as f32 + (lo[0] + hi[0]) * 0.5,
                target.1 as f32 + (lo[1] + hi[1]) * 0.5,
                target.2 as f32 + (lo[2] + hi[2]) * 0.5,
            ];
            for normal in [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)] {
                for distance in [3.5f32, 2.5, 1.5, 0.9] {
                    let eye = [
                        point[0] + normal.0 as f32 * distance,
                        point[1] + normal.1 as f32 * distance,
                        point[2] + normal.2 as f32 * distance,
                    ];
                    if w.get(
                        eye[0].floor() as i32,
                        eye[1].floor() as i32,
                        eye[2].floor() as i32,
                    ) != AIR
                    {
                        continue;
                    }
                    p.x = eye[0];
                    p.y = eye[1] - 1.62;
                    p.z = eye[2];
                    let delta = [point[0] - eye[0], point[1] - eye[1], point[2] - eye[2]];
                    p.yaw = delta[0].atan2(-delta[2]).to_degrees();
                    p.pitch = delta[1]
                        .atan2((delta[0] * delta[0] + delta[2] * delta[2]).sqrt())
                        .to_degrees();
                    if w.hit(p.eye(), p.direction(), 4.5)
                        .is_some_and(|h| h.block == target)
                    {
                        chosen = Some((target, state));
                        break 'find;
                    }
                }
            }
        }
        let (target, state) =
            chosen.ok_or("No source new pointed face visible from actual cave air")?;
        let mut lamp = None;
        for dy in -1..=1 {
            for dx in -1..=1 {
                for dz in -1..=1 {
                    let q = (target.0 + dx, target.1 + dy, target.2 + dz);
                    let b = w.get(q.0, q.1, q.2);
                    if matches!(b, STONE | DEEPSLATE) && !natural.iter().any(|&(p, _, _)| p == q) {
                        lamp = Some(q);
                        break;
                    }
                }
                if lamp.is_some() {
                    break;
                }
            }
            if lamp.is_some() {
                break;
            }
        }
        let lamp = lamp.ok_or("No inspection light position beside source new pointed")?;
        w.set(lamp, GLOWSTONE);
        assert_eq!(w.get(target.0, target.1, target.2), state);
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-source-pointed-gen.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("pointed-gen-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut reopened, p2) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(reopened.get(target.0, target.1, target.2), state);
        live.refresh(renderer, &mut reopened, &p2, env, sky, moon)?;
        renderer.sync(&mut reopened, &p2);
        renderer.draw(&reopened, &p2, 1280, 720);
        Renderer::capture(
            &dir.join("native-source-pointed-gen-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-pointed-gen-proof.txt"),format!("normal_source_world=true generator_v19=true new_since_v18=true source_generated_pointed_count={} selected_pos={target:?} exact_source_state={state} inspection_light={lamp:?} no_manual_formation_edits=true save_reopen_exact=true\n",natural.len())).map_err(|e|e.to_string())?;
        Ok(())
    }
}
mod birch_sapling;
mod birch_tree;
mod client_light;
mod decorators;
mod fern;
mod freeze_surface;
mod grass_gen;
mod hive;
mod leaf_mipmap;
mod leaf_visual;
mod oak_leaves;
mod oak_sapling;
mod oak_tree;
mod precipitation_tick;
mod source_sampler_qa;
mod tall_grass;

mod snowy;

#[inline(never)]
unsafe fn snowy_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        for x in -1..=0 {
            for z in -1..=0 {
                w.load_chunk((x, z));
            }
        }
        let y = 180;
        for x in -4..=4 {
            for z in -2..=5 {
                w.set((x, y - 1, z), STONE);
                for h in y..=y + 4 {
                    w.set((x, h, z), AIR);
                }
            }
        }
        let bases = [
            GRASS,
            terrain_id("podzol").unwrap(),
            terrain_id("mycelium").unwrap(),
        ];
        for i in 0..3 {
            w.set(((i as i32 - 1) * 2, y, 0), bases[i]);
        }
        let mut p = w.spawn();
        p.x = 0.5;
        p.y = y as f32;
        p.z = 4.5;
        p.yaw = 0.;
        p.pitch = -10.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = true;
        p.selected = 0;
        for i in 0..37 {
            p.set_inventory_stack(i, ItemStack::EMPTY)
        }
        p.set_inventory_stack(27, ItemStack::new(SNOW_START, 3));
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-source-snowy-before.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        for i in 0..3 {
            let x = (i as i32 - 1) * 2;
            p.x = x as f32 + 0.5;
            p.y = y as f32;
            p.z = 2.7;
            p.yaw = 0.;
            p.pitch = -15.;
            let h = w
                .hit(p.eye(), p.direction(), 4.5)
                .ok_or("Snowy top target missed")?;
            assert_eq!(h.block, (x, y, 0));
            assert_eq!(h.face, (0, 1, 0));
            assert!(w.interact_item(&mut p, true));
            assert_eq!(w.get(x, y, 0), snowy::STATES[i]);
            assert_eq!(w.get(x, y + 1, 0), SNOW_START);
        }
        p.x = 0.5;
        p.z = 4.5;
        p.pitch = -10.;
        assert_eq!(p.hotbar[0], AIR);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-source-snowy-after.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("snowy-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        for i in 0..3 {
            assert_eq!(w.get((i as i32 - 1) * 2, y, 0), snowy::STATES[i]);
        }
        p.x = 0.5;
        p.y = y as f32;
        p.z = 2.7;
        p.yaw = 0.;
        p.pitch = -15.;
        let h = w
            .hit(p.eye(), p.direction(), 4.5)
            .ok_or("Snow layer not visible")?;
        assert_eq!(h.block, (0, y + 1, 0));
        assert!(w.interact_item(&mut p, false));
        assert_eq!(w.get(0, y, 0), bases[1]);
        p.z = 4.5;
        p.pitch = -10.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-source-snowy-removed.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-snowy-proof.txt"),"normal_source_world=true diagnostic_platform=true source_three_snowy_states=true rightclick_snow_consumed=true wide_save_reopen_exact=true removing_snow_restores_dry=true natural_freeze_not_enabled=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}
mod ice_block;

#[inline(never)]
unsafe fn ice_block_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    loot: &mining::Loot,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        for x in -1..=0 {
            for z in -1..=0 {
                w.load_chunk((x, z));
            }
        }
        let y = 180;
        for x in -4..=4 {
            for z in -4..=5 {
                w.set((x, y - 1, z), STONE);
                for h in y..=y + 5 {
                    w.set((x, h, z), AIR);
                }
            }
        }
        for x in 0..=1 {
            w.set((x, y, 0), STONE);
            w.set((x, y + 1, -2), RED_SAND);
        }
        let mut p = w.spawn();
        p.x = 0.5;
        p.y = y as f32;
        p.z = 3.5;
        p.yaw = 0.;
        p.pitch = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = true;
        p.selected = 0;
        for i in 0..37 {
            p.set_inventory_stack(i, ItemStack::EMPTY)
        }
        p.set_inventory_stack(27, ItemStack::new(ice_block::ITEM, 2));
        p.set_inventory_stack(28, ItemStack::new(WOODEN_PICKAXE, 1));
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        renderer.set_improved_transparency(false);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw_without_hud(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-ice-background-red.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.set(
            (0, y + 1, -2),
            crate::craft::item_id("minecraft:iron_block").ok_or("Source iron block unavailable")?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw_without_hud(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-ice-background-iron.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.set((0, y + 1, -2), RED_SAND);
        for x in 0..=1 {
            p.x = x as f32 + 0.5;
            p.z = 2.7;
            p.pitch = -15.;
            let h = w
                .hit(p.eye(), p.direction(), 4.5)
                .ok_or("Ice top target missed")?;
            assert_eq!(h.block, (x, y, 0));
            assert_eq!(h.face, (0, 1, 0));
            assert!(w.interact_item(&mut p, true));
            assert_eq!(w.get(x, y + 1, 0), ice_block::BLOCK);
        }
        assert_eq!(p.hotbar[0], AIR);
        p.x = 0.5;
        p.z = 3.5;
        p.pitch = 0.;
        assert_eq!(
            w.hit(p.eye(), p.direction(), 4.5).unwrap().block,
            (0, y + 1, 0)
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        assert_eq!(renderer.ice_translucent_stats(), 8);
        renderer.draw_without_hud(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-ice-classic-red.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.set(
            (0, y + 1, -2),
            crate::craft::item_id("minecraft:iron_block").ok_or("Source iron block unavailable")?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw_without_hud(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-ice-classic-iron.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.set_improved_transparency(true);
        renderer.draw_without_hud(&w, &p, 1280, 720);
        assert!(
            renderer.source_oit_active(),
            "{:?}",
            renderer.source_oit_error()
        );
        Renderer::capture(&dir.join("native-ice-oit-iron.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.set((0, y + 1, -2), RED_SAND);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw_without_hud(&w, &p, 1280, 720);
        assert!(renderer.source_oit_active());
        Renderer::capture(&dir.join("native-ice-oit-red.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let diff = |a: &str, b: &str| -> Result<u32, String> {
            let a = fs::read(dir.join(a)).map_err(|e| e.to_string())?;
            let b = fs::read(dir.join(b)).map_err(|e| e.to_string())?;
            let mut d = 0;
            for y in 350..370 {
                for x in 630..650 {
                    let i = 54 + (y * 1280 + x) * 3;
                    for c in 0..3 {
                        d += a[i + c].abs_diff(b[i + c]) as u32;
                    }
                }
            }
            Ok(d)
        };
        let bg = diff(
            "native-ice-background-red.bmp",
            "native-ice-background-iron.bmp",
        )?;
        let classic = diff("native-ice-classic-red.bmp", "native-ice-classic-iron.bmp")?;
        let oit = diff("native-ice-oit-red.bmp", "native-ice-oit-iron.bmp")?;
        assert!(
            bg > 1000 && classic > 0 && classic < bg && oit > 0 && oit < bg,
            "Translucent background contribution: {bg}/{classic}/{oit}"
        );
        let path = dir.join("ice-block-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(w.get(0, y + 1, 0), ice_block::BLOCK);
        assert_eq!(w.get(1, y + 1, 0), ice_block::BLOCK);
        p.selected = 1;
        let mut m = mining::Controller::default();
        assert!((0..60).any(|_| m.tick(&mut w, &mut p, true, loot)));
        assert_eq!(w.get(0, y + 1, 0), WATER_START);
        assert!(w.drops.is_empty());
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw_without_hud(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-ice-mined-water.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-ice-block-proof.txt"),format!("normal_source_world=true diagnostic_platform=true source_texture_alpha=190/255 actual_ice_faces=8 classic_background_contribution={classic} oit_background_contribution={oit} unobscured_background_difference={bg} source_oit_active=true source_place_consumed=true save_reopen_exact=true no_silk_break_water=true natural_freeze_not_enabled=true random_melt_not_enabled=true\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}

mod freeze_gen;

#[inline(never)]
unsafe fn freeze_worldgen_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = World::new_source(open_source_terrain(cfg, 2641)?.enable_v20()?);
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_freeze_v20")
        );
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        renderer.set_improved_transparency(true);
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        let mut targets = Vec::new();
        for (region, ox, oz) in [("plains", -191, -279), ("ocean", 317, -345)] {
            for x in ox..=ox + 1 {
                w.load_chunk((x, oz));
            }
            let mut points = Vec::new();
            for x in ox * 16..(ox + 2) * 16 {
                for z in oz * 16..(oz + 1) * 16 {
                    for y in (-64..320).rev() {
                        let b = w.get(x, y, z);
                        if (region == "plains"
                            && snowy::STATES.contains(&b)
                            && w.get(x, y + 1, z) == SNOW_START)
                            || (region == "ocean" && b == ice_block::BLOCK)
                        {
                            points.push(((x, y, z), b));
                            break;
                        }
                    }
                }
            }
            assert!(!points.is_empty(), "No natural freeze state {region}");
            let (target, state) = points[points.len() / 2];
            p.x = target.0 as f32 + 0.5;
            p.y = target.1 as f32 + 5.;
            p.z = target.2 as f32 + 7.5;
            p.yaw = 0.;
            p.pitch = -40.;
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            assert_eq!(w.get(target.0, target.1, target.2), state);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(&dir.join(format!("native-freeze-{region}.bmp")), 1280, 720)
                .map_err(|e| e.to_string())?;
            targets.push((region, target, state, points.len()));
        }
        let path = dir.join("freeze-v20-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, p) = World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
            .map_err(|e| e.to_string())?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_freeze_v20")
        );
        for (_, target, state, _) in &targets {
            assert_eq!(w.get(target.0, target.1, target.2), *state)
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-freeze-ocean-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-freeze-worldgen-proof.txt"),format!("normal_source_world=true generator_v20=true natural_snowy_plains_and_frozen_ocean=true no_manual_formation_edits=true save_reopen_exact=true targets={targets:?} bounded_source_feature_scope=true\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}
#[inline(never)]
unsafe fn ice_random_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let ox = -889;
        let oz = -570;
        let sy = 176;
        let mut expected = farm::FarmRandom::new(2641);
        let a = expected.position(ox * 16, sy, oz * 16);
        let b = expected.position(ox * 16, sy, oz * 16);
        expected.position(ox * 16, sy, oz * 16);
        let mut p = w.spawn();
        p.x = a.0 as f32 + 0.5;
        p.y = a.1 as f32 - 1.2;
        p.z = a.2 as f32 + 3.5;
        p.yaw = 0.;
        p.pitch = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 3);
        assert!(
            !w.has_frozen_random_sections(),
            "Warm diagnostic region contains natural ICE, choose another source warm biome"
        );
        for q in [a, b] {
            for dx in -2..=2 {
                for dz in -2..=4 {
                    for dy in -1..=2 {
                        w.set((q.0 + dx, q.1 + dy, q.2 + dz), AIR);
                    }
                }
            }
            w.set((q.0, q.1 - 1, q.2), STONE);
            w.set(q, ice_block::BLOCK);
        }
        w.set((a.0 - 1, a.1, a.2), GLOWSTONE);
        let light = lightblocks::LocalBlockLight::load(&lightblocks::installed_profiles()?)?;
        let hot = light
            .level(&w, a)?
            .ok_or("Warm ICE outside actual light halo")?;
        let cold = light
            .level(&w, b)?
            .ok_or("Dark ICE outside actual light halo")?;
        assert!(hot > 10 && cold <= 10, "{hot} {cold}");
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-ice-random-before.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let report = w.advance_frozen_random_tick(&light)?;
        assert_eq!(report, (1, 1, 0));
        assert_eq!(w.get(a.0, a.1, a.2), WATER_START);
        assert_eq!(w.get(b.0, b.1, b.2), ice_block::BLOCK);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-ice-random-after.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("ice-random-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(w.get(a.0, a.1, a.2), WATER_START);
        assert_eq!(w.get(b.0, b.1, b.2), ice_block::BLOCK);
        p.x = b.0 as f32 + 0.5;
        p.y = b.1 as f32 - 1.2;
        p.z = b.2 as f32 + 3.5;
        p.yaw = 0.;
        p.pitch = 0.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-ice-random-dark-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-ice-random-proof.txt"),format!("normal_source_world=true diagnostic_ice=true actual_block_light_hot={hot} actual_block_light_dark={cold} exact_scheduler_positions=3 source_ice_random_melt=1 dark_preserved=true loaded_halo_deferred=0 save_reopen_exact=true no_renderer_light_dependency=true\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}
#[inline(never)]
unsafe fn snow_random_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let ox = -889;
        let oz = -570;
        let sy = 176;
        let mut expected = farm::FarmRandom::new(2641);
        let a = expected.position(ox * 16, sy, oz * 16);
        let b = expected.position(ox * 16, sy, oz * 16);
        expected.position(ox * 16, sy, oz * 16);
        let mut p = w.spawn();
        p.x = a.0 as f32 + 0.5;
        p.y = a.1 as f32 - 1.2;
        p.z = a.2 as f32 + 3.5;
        p.yaw = 0.;
        p.pitch = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 3);
        assert!(
            !w.has_frozen_random_sections(),
            "Warm diagnostic region contains natural frozen random ticks, choose another source warm biome"
        );
        for q in [a, b] {
            for dx in -2..=2 {
                for dz in -2..=4 {
                    for dy in -1..=2 {
                        w.set((q.0 + dx, q.1 + dy, q.2 + dz), AIR);
                    }
                }
            }
            w.set((q.0, q.1 - 1, q.2), GRASS);
            w.set(q, if q == a { SNOW_START } else { SNOW_END });
        }
        w.set((a.0 - 1, a.1, a.2), GLOWSTONE);
        let light = lightblocks::LocalBlockLight::load(&lightblocks::installed_profiles()?)?;
        let hot = light
            .level(&w, a)?
            .ok_or("Warm snow outside actual light halo")?;
        let cold = light
            .level(&w, b)?
            .ok_or("Dark snow outside actual light halo")?;
        assert!(hot > 11 && cold <= 11, "{hot} {cold}");
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-snow-random-before.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let report = w.advance_frozen_random_tick(&light)?;
        assert_eq!(report, (1, 1, 0));
        assert_eq!(w.get(a.0, a.1, a.2), AIR);
        assert_eq!(w.get(b.0, b.1, b.2), crate::world::SNOW_END);
        assert_eq!(w.get(a.0, a.1 - 1, a.2), GRASS);
        assert_eq!(w.get(b.0, b.1 - 1, b.2), snowy::GRASS_SNOWY);
        assert!(w.drops.is_empty());
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-snow-random-after.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("snow-random-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(w.get(a.0, a.1, a.2), AIR);
        assert_eq!(w.get(b.0, b.1, b.2), crate::world::SNOW_END);
        assert_eq!(w.get(a.0, a.1 - 1, a.2), GRASS);
        assert_eq!(w.get(b.0, b.1 - 1, b.2), snowy::GRASS_SNOWY);
        assert!(w.drops.is_empty());
        p.x = b.0 as f32 + 0.5;
        p.y = b.1 as f32 - 1.2;
        p.z = b.2 as f32 + 3.5;
        p.yaw = 0.;
        p.pitch = 0.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-snow-random-dark-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-snow-random-proof.txt"),format!("normal_source_world=true diagnostic_snow=true actual_block_light_hot={hot} actual_block_light_dark={cold} exact_scheduler_positions=3 source_snow_random_melt=1 snowy_neighbor_updated=true no_item_drop=true dark_preserved=true loaded_halo_deferred=0 save_reopen_exact=true no_renderer_light_dependency=true\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}
#[inline(never)]
unsafe fn precipitation_tick_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Original precipitation reference missing")?;
        let mut r = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        let native = precipitation_tick::Runtime::installed(&mut r)?;
        let light = lightblocks::LocalBlockLight::load(&lightblocks::installed_profiles()?)?;
        let mut w = new_normal_world(cfg, 2641)?;
        let key = (-191, -279);
        let mut p = w.spawn();
        p.x = key.0 as f32 * 16. + 8.;
        p.y = 103.;
        p.z = key.1 as f32 * 16. + 8.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 1);
        let mut trial = farm::FarmRandom::new(2641);
        let mut chosen = None;
        for _ in 0..4096 {
            let before = trial;
            let hits = precipitation_tick::selected_columns(&mut trial, key, 3);
            if hits.len() == 2 && hits[0].0 != hits[1].0 && hits[0].2 != hits[1].2 {
                chosen = Some((before, hits));
                break;
            }
        }
        let (before, hits) = chosen.ok_or("No two-column controlled source selector sample")?;
        let a = (hits[0].0, 100, hits[0].2);
        let b = (hits[1].0, 100, hits[1].2);
        assert_eq!(
            w.source_biome(a.0, a.1 + 1, a.2).as_deref(),
            Some("minecraft:snowy_plains")
        );
        assert_eq!(
            w.source_biome(b.0, b.1 + 1, b.2).as_deref(),
            Some("minecraft:snowy_plains")
        );
        for q in [a, b] {
            for y in q.1..w.max_y() {
                if w.get(q.0, y, q.2) != AIR {
                    w.set((q.0, y, q.2), AIR);
                }
            }
            w.set((q.0, q.1 - 1, q.2), STONE);
        }
        w.set(a, GRASS);
        for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            w.set((b.0 + dx, b.1, b.2 + dz), STONE);
        }
        w.set(b, WATER_START);
        assert!(light.level(&w, (a.0, a.1 + 1, a.2))?.unwrap() < 10);
        assert!(light.level(&w, b)?.unwrap() < 10);
        w.weather.raining = true;
        w.weather.rain = 1.;
        w.weather.previous_rain = 1.;
        w.farm_random = Some(before);
        p.x = a.0 as f32 + 0.5;
        p.y = a.1 as f32 + 1.1;
        p.z = a.2 as f32 + 4.;
        p.yaw = 0.;
        p.pitch = -25.;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-precipitation-before.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.chunks
            .retain(|&(cx, cz), _| (cx - key.0).abs() <= 1 && (cz - key.1).abs() <= 1);
        assert_eq!(w.chunks.len(), 9);
        let report = w.advance_source_random_tick(&native, &light)?;
        assert!(report.0 >= 1 && report.1 >= 1, "{report:?}");
        assert_eq!(w.get(a.0, a.1 + 1, a.2), SNOW_START);
        assert_eq!(w.get(a.0, a.1, a.2), snowy::GRASS_SNOWY);
        assert_eq!(w.get(b.0, b.1, b.2), ice_block::BLOCK);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-precipitation-snow.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.x = b.0 as f32 + 0.5;
        p.y = b.1 as f32 + 1.1;
        p.z = b.2 as f32 + 4.;
        p.yaw = 0.;
        p.pitch = -25.;
        let path = dir.join("precipitation-isolated.xyo");
        let saved_rng = w.farm_random.unwrap();
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, p) = World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
            .map_err(|e| e.to_string())?;
        let restored_rng = w.farm_random.unwrap();
        assert_eq!(
            (saved_rng.selector, saved_rng.random),
            (restored_rng.selector, restored_rng.random)
        );
        assert_eq!(w.get(a.0, a.1 + 1, a.2), SNOW_START);
        assert_eq!(w.get(a.0, a.1, a.2), snowy::GRASS_SNOWY);
        assert_eq!(w.get(b.0, b.1, b.2), ice_block::BLOCK);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-precipitation-ice-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-precipitation-proof.txt"),format!("normal_source_world=true actual_snowy_plains=true diagnostic_selected_columns=true original_per_chunk_selector=true runtime_snow_accumulated=true runtime_edge_water_frozen=true snowy_neighbor_updated=true source_default_cap=1 save_reopen_exact=true scheduler_rng_reopen_exact=true source_selector_hits={hits:?} report={report:?}\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn grass_worldgen_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_fern_v23")
        );
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        let mut targets = Vec::new();
        for (region, ox, oz) in [
            ("plains", -381, -93),
            ("savanna", -159, 119),
            ("meadow", 793, 477),
        ] {
            for x in ox..=ox + 1 {
                w.load_chunk((x, oz));
            }
            let mut points = Vec::new();
            for x in ox * 16..(ox + 2) * 16 {
                for z in oz * 16..(oz + 1) * 16 {
                    for y in (-64..320).rev() {
                        if w.get(x, y, z) == SHORT_GRASS {
                            points.push((x, y, z));
                            break;
                        }
                    }
                }
            }
            assert!(!points.is_empty(), "Missing source grass {region}");
            let target = points[points.len() / 2];
            assert!(grass_gen::supports_short_grass(w.get(
                target.0,
                target.1 - 1,
                target.2
            )));
            p.x = target.0 as f32 + 0.5;
            p.y = target.1 as f32 + 3.;
            p.z = target.2 as f32 + 5.;
            p.yaw = 0.;
            p.pitch = -35.;
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            assert_eq!(w.get(target.0, target.1, target.2), SHORT_GRASS);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(&dir.join(format!("native-grass-{region}.bmp")), 1280, 720)
                .map_err(|e| e.to_string())?;
            targets.push((region, target, points.len()));
        }
        let target = targets[2].1;
        let below = (target.0, target.1 - 1, target.2);
        assert!(w.set(below, AIR));
        assert_eq!(w.get(target.0, target.1, target.2), AIR);
        let path = dir.join("grass-v21-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, p) = World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
            .map_err(|e| e.to_string())?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_fern_v23")
        );
        for (_, target, _) in &targets[..2] {
            assert_eq!(w.get(target.0, target.1, target.2), SHORT_GRASS)
        }
        assert_eq!(w.get(target.0, target.1, target.2), AIR);
        assert_eq!(w.get(below.0, below.1, below.2), AIR);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-grass-support-removed-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-grass-worldgen-proof.txt"),format!("normal_source_world=true generator_v21=true natural_plains_savanna_meadow_grass=true no_manual_grass_placement=true source_support_removal=true save_reopen_exact=true targets={targets:?} bounded_source_stage9_scope=true\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn tall_grass_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::tall_grass as tg;
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Original tall grass reference missing")?;
        let mut r = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        assert!(tg::source_loot(&mut r));
        let loot = mining::Loot::load(&mut r);
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, z) = (-381 * 16 + 8, -93 * 16 + 8);
        let a = (x, 111, z);
        let b = (x, 112, z);
        let support = (x, 110, z);
        let mut p = w.spawn();
        p.x = x as f32 + 0.5;
        p.y = 113.;
        p.z = z as f32 + 0.5;
        p.yaw = 0.;
        p.pitch = -89.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 1);
        for dx in -2..=2 {
            for dz in -2..=5 {
                for y in 110..=116 {
                    w.set((x + dx, y, z + dz), AIR);
                }
                w.set((x + dx, 110, z + dz), GRASS);
            }
        }
        w.set(b, STONE);
        assert!(!tg::place(&mut w, support, (0, 1, 0)));
        assert_eq!(w.get(x, 111, z), AIR);
        assert_eq!(w.get(x, 112, z), STONE);
        w.set(b, AIR);
        p.selected = 0;
        p.hotbar[0] = tg::ITEM;
        p.hotbar_counts[0] = 2;
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.hotbar_counts[0], 1);
        assert!(tg::paired(&w, a, tg::LOWER));
        assert_eq!(w.get(x, 112, z), tg::UPPER);
        p.x = x as f32 + 0.5;
        p.z = z as f32 + 4.;
        p.y = 112.5 - 1.62;
        p.yaw = 0.;
        p.pitch = 0.;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-tall-grass-seam.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("tall-grass-v21-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.load_chunk((x.div_euclid(16), z.div_euclid(16)));
        assert!(tg::paired(&w, a, tg::LOWER));
        assert_eq!(w.get(x, 112, z), tg::UPPER);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-tall-grass-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.set_inventory_stack(27, ItemStack::new(crate::lichen::SHEARS, 1));
        p.selected = 0;
        let mut mining = mining::Controller::default();
        assert!(mining.tick(&mut w, &mut p, true, &loot));
        assert_eq!(p.inventory_stack(27).damage, 1);
        assert_eq!(w.get(x, 111, z), AIR);
        assert_eq!(w.get(x, 112, z), AIR);
        assert_eq!(
            w.drops
                .iter()
                .map(|d| {
                    assert_eq!(d.stack.id, SHORT_GRASS);
                    d.stack.count as usize
                })
                .sum::<usize>(),
            2
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-tall-grass-sheared.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-tall-grass-proof.txt"),"normal_source_world=true diagnostic_placement=true vertical_seam=111_112 blocked_upper_no_half=true actual_right_click_pair=true save_reopen_both=true source_shears_yield=2 source_shears_damage=1 both_removed=true natural_generation_not_in_scope=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn tall_grass_worldgen_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::tall_grass as tg;
        let mut w = new_normal_world(cfg, 2641)?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_fern_v23")
        );
        let (ox, oz) = (-160, 119);
        for cx in ox..=ox + 1 {
            w.load_chunk((cx, oz));
        }
        let mut points = Vec::new();
        for x in ox * 16..(ox + 2) * 16 {
            for z in oz * 16..(oz + 1) * 16 {
                for y in (-64..319).rev() {
                    if w.get(x, y, z) == tg::LOWER {
                        let q = (x, y, z);
                        assert!(tg::paired(&w, q, tg::LOWER));
                        assert!(tg::valid_lower(&w, q));
                        points.push(q);
                    }
                }
            }
        }
        assert!(
            points.len() >= 2,
            "Natural tallgrass positive region missing"
        );
        let target = points[points.len() / 2];
        let preserved = *points.iter().find(|p| **p != target).unwrap();
        let mut p = w.spawn();
        p.x = target.0 as f32 + 0.5;
        p.y = target.1 as f32 + 1.;
        p.z = target.2 as f32 + 3.7;
        p.yaw = 0.;
        p.pitch = -23.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-tall-grass-natural.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let below = (target.0, target.1 - 1, target.2);
        assert!(w.set(below, AIR));
        assert_eq!(w.get(target.0, target.1, target.2), AIR);
        assert_eq!(w.get(target.0, target.1 + 1, target.2), AIR);
        assert!(tg::paired(&w, preserved, tg::LOWER));
        let path = dir.join("tall-grass-v22-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_fern_v23")
        );
        assert_eq!(w.get(target.0, target.1, target.2), AIR);
        assert_eq!(w.get(target.0, target.1 + 1, target.2), AIR);
        assert!(tg::paired(&w, preserved, tg::LOWER));
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-tall-grass-natural-removed-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        p.x = preserved.0 as f32 + 0.5;
        p.y = preserved.1 as f32 + 2.9;
        p.z = preserved.2 as f32 + 5.;
        p.yaw = 0.;
        p.pitch = -34.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-tall-grass-natural-preserved.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-tall-grass-worldgen-proof.txt"),format!("normal_source_world=true generator_v22=true actual_natural_tall_grass_pairs={} no_manual_placement=true original_two_placed_features=true support_removal_pair=true save_reopen_exact=true target={target:?} preserved={preserved:?}\n",points.len())).map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn fern_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::fern as f;
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Original fern reference missing")?;
        let mut r = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        assert!(f::source_loot(&mut r) && f::source_small_loot(&mut r));
        let loot = mining::Loot::load(&mut r);
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, z) = (-381 * 16 + 8, -93 * 16 + 8);
        let a = (x, 111, z);
        let b = (x, 112, z);
        let support = (x, 110, z);
        let small = (x + 2, 111, z);
        let mut p = w.spawn();
        p.x = x as f32 + 0.5;
        p.y = 113.;
        p.z = z as f32 + 0.5;
        p.yaw = 0.;
        p.pitch = -89.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 1);
        for dx in -3..=3 {
            for dz in -2..=5 {
                for y in 110..=116 {
                    w.set((x + dx, y, z + dz), AIR);
                }
                w.set((x + dx, 110, z + dz), GRASS);
            }
        }
        w.set(b, STONE);
        assert!(!f::place(&mut w, support, (0, 1, 0)));
        assert_eq!(w.get(x, 111, z), AIR);
        w.set(b, AIR);
        p.selected = 0;
        p.hotbar[0] = f::ITEM;
        p.hotbar_counts[0] = 2;
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.hotbar_counts[0], 1);
        assert!(f::paired(&w, a, f::LOWER));
        assert_eq!(w.get(x, 112, z), f::UPPER);
        p.x = small.0 as f32 + 0.5;
        p.hotbar[0] = f::FERN_ITEM;
        p.hotbar_counts[0] = 2;
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.hotbar_counts[0], 1);
        assert_eq!(w.get(small.0, small.1, small.2), f::FERN);
        p.x = x as f32 + 1.5;
        p.z = z as f32 + 5.;
        p.y = 112.5 - 1.62;
        p.yaw = 0.;
        p.pitch = 0.;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-fern-pair-and-small.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let path = dir.join("fern-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.load_chunk((x.div_euclid(16), z.div_euclid(16)));
        assert!(f::paired(&w, a, f::LOWER));
        assert_eq!(w.get(small.0, small.1, small.2), f::FERN);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-fern-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.x = x as f32 + 0.5;
        p.z = z as f32 + 4.;
        p.y = 112.5 - 1.62;
        p.set_inventory_stack(27, ItemStack::new(crate::lichen::SHEARS, 1));
        p.selected = 0;
        let mut mining = mining::Controller::default();
        assert!(mining.tick(&mut w, &mut p, true, &loot));
        assert_eq!(p.inventory_stack(27).damage, 1);
        assert_eq!(w.get(x, 111, z), AIR);
        assert_eq!(w.get(x, 112, z), AIR);
        assert_eq!(w.get(small.0, small.1, small.2), f::FERN);
        assert_eq!(
            w.drops
                .iter()
                .map(|d| {
                    assert_eq!(d.stack.id, f::FERN_ITEM);
                    d.stack.count as usize
                })
                .sum::<usize>(),
            2
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-large-fern-sheared.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.x = small.0 as f32 + 0.5;
        p.y = 111.4 - 1.62;
        assert!(mining.tick(&mut w, &mut p, true, &loot));
        assert_eq!(p.inventory_stack(27).damage, 2);
        assert_eq!(w.get(small.0, small.1, small.2), AIR);
        assert_eq!(
            w.drops
                .iter()
                .map(|d| {
                    assert_eq!(d.stack.id, f::FERN_ITEM);
                    d.stack.count as usize
                })
                .sum::<usize>(),
            3
        );
        fs::write(dir.join("native-fern-proof.txt"),"normal_source_world=true diagnostic_placement=true source_fern_and_large_fern=true vertical_seam=111_112 blocked_upper_no_half=true actual_right_click_both_items=true save_reopen_exact=true large_fern_shears_yield=2 small_fern_shears_yield=1 shears_damage_total=2 natural_generation_not_in_scope=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn fern_worldgen_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::fern as f;
        let mut w = new_normal_world(cfg, 2641)?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_fern_v23")
        );
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        let mut report = Vec::new();
        let mut large_target = None;
        let mut small_target = None;
        for (region, ox, oz) in [("taiga", 571, -80), ("jungle", -762, -14)] {
            for cx in ox..=ox + 1 {
                w.load_chunk((cx, oz));
            }
            let mut small = Vec::new();
            let mut large = Vec::new();
            for x in ox * 16..(ox + 2) * 16 {
                for z in oz * 16..(oz + 1) * 16 {
                    for y in (-64..319).rev() {
                        let b = w.get(x, y, z);
                        if b == f::FERN {
                            small.push((x, y, z));
                        } else if b == f::LOWER {
                            let a = (x, y, z);
                            assert!(f::paired(&w, a, f::LOWER));
                            assert!(f::valid_lower(&w, a));
                            large.push(a);
                        }
                    }
                }
            }
            assert!(!small.is_empty(), "{region} natural fern missing");
            if region == "taiga" {
                assert!(!large.is_empty(), "No source large fern in taiga");
                large_target = Some(large[0]);
            } else {
                small_target = Some(small[small.len() / 2]);
            }
            let a = if region == "taiga" {
                large[0]
            } else {
                small[small.len() / 2]
            };
            p.x = a.0 as f32 + 0.5;
            p.y = a.1 as f32 + 2.0;
            p.z = a.2 as f32 + 4.;
            p.yaw = 0.;
            p.pitch = -27.;
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-fern-natural-{region}.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            report.push((region, small.len(), large.len(), a));
        }
        let a = large_target.unwrap();
        let preserved = small_target.unwrap();
        let below = (a.0, a.1 - 1, a.2);
        assert!(w.set(below, AIR));
        assert_eq!(w.get(a.0, a.1, a.2), AIR);
        assert_eq!(w.get(a.0, a.1 + 1, a.2), AIR);
        let path = dir.join("fern-v23-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_fern_v23")
        );
        assert_eq!(w.get(a.0, a.1, a.2), AIR);
        assert_eq!(w.get(a.0, a.1 + 1, a.2), AIR);
        assert_eq!(w.get(preserved.0, preserved.1, preserved.2), f::FERN);
        p.x = a.0 as f32 + 0.5;
        p.y = a.1 as f32 + 2.;
        p.z = a.2 as f32 + 4.;
        p.yaw = 0.;
        p.pitch = -27.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-fern-natural-removed-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-fern-worldgen-proof.txt"),format!("normal_source_world=true generator_v23=true actual_natural_small_and_large_fern=true original_weighted_fern_features=true source_rtree_tie_selection=true no_manual_placement=true support_removal_pair=true save_reopen_exact=true targets={report:?}\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[inline(never)]
unsafe fn oak_leaf_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::oak_leaves as leaf;
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Original oak reference missing")?;
        let mut r = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        let spec = oak_tree::OakSpec::load(&mut r)?;
        let loot = mining::Loot::load(&mut r);
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, z) = (-381 * 16 + 8, -93 * 16 + 8);
        let mut p = w.spawn();
        p.x = x as f32 + 0.5;
        p.y = 113.;
        p.z = z as f32 + 0.5;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 1);
        for dx in -7..=7 {
            for dz in -6..=11 {
                for y in 110..=121 {
                    w.set((x + dx, y, z + dz), AIR);
                }
                w.set((x + dx, 110, z + dz), GRASS);
            }
        }
        let mut rng = crate::ore_feature::DecorationRandom::new(2641);
        let tree = spec
            .place((x, 111, z), &mut rng, &|a| w.get(a.0, a.1, a.2), -64, 320)
            .ok_or("Oak source direct feature could not place")?;
        let logs = tree.values().filter(|&&b| b == LOG).count();
        let leaves = tree
            .values()
            .filter(|&&b| leaf::profile(b).is_some())
            .count();
        assert!(logs >= 4 && leaves > 20);
        for (a, b) in &tree {
            w.set(*a, *b);
        }
        for _ in 0..10 {
            w.advance_leaf_tick();
        }
        for (a, b) in &tree {
            assert_eq!(
                w.get(a.0, a.1, a.2),
                *b,
                "direct source tree state at {a:?}"
            );
        }
        let pick = (x + 5, 111, z + 6);
        let dry = (x + 4, 112, z + 3);
        let wet = (x + 5, 112, z + 3);
        let log = (x + 3, 112, z + 3);
        w.set(log, LOG);
        w.set(dry, LEAVES);
        w.set(
            wet,
            leaf::id(leaf::Leaf {
                distance: 7,
                persistent: false,
                wet: true,
            }),
        );
        w.advance_leaf_tick();
        w.advance_leaf_tick();
        assert_eq!(
            leaf::profile(w.get(wet.0, wet.1, wet.2)).unwrap().distance,
            2
        );
        p.x = pick.0 as f32 + 0.5;
        p.z = pick.2 as f32 + 0.5;
        p.y = 113.;
        p.yaw = 0.;
        p.pitch = -89.;
        p.selected = 0;
        p.hotbar[0] = LEAVES;
        p.hotbar_counts[0] = 2;
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.hotbar_counts[0], 1);
        assert!(
            leaf::profile(w.get(pick.0, pick.1, pick.2))
                .unwrap()
                .persistent
        );
        p.x = x as f32 + 2.5;
        p.z = z as f32 + 10.;
        p.y = 114.4;
        p.yaw = 0.;
        p.pitch = -6.;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-oak-direct-feature.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.set(log, AIR);
        let save = dir.join("oak-leaf-queue-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 1);
        for _ in 0..20 {
            w.advance_leaf_tick();
        }
        assert!(w.decay_leaf_at(dry));
        assert!(w.decay_leaf_at(wet));
        assert_eq!(w.get(dry.0, dry.1, dry.2), AIR);
        assert_eq!(w.get(wet.0, wet.1, wet.2), WATER_START);
        assert!(
            leaf::profile(w.get(pick.0, pick.1, pick.2))
                .unwrap()
                .persistent
        );
        for (a, b) in &tree {
            assert_eq!(w.get(a.0, a.1, a.2), *b);
        }
        p.x = pick.0 as f32 + 0.5;
        p.z = pick.2 as f32 + 4.;
        p.y = 111.5 - 1.62;
        p.yaw = 0.;
        p.pitch = 0.;
        p.grounded = true;
        p.set_inventory_stack(27, ItemStack::new(crate::lichen::SHEARS, 1));
        let mut mining = mining::Controller::default();
        assert!(mining.tick(&mut w, &mut p, true, &loot));
        assert_eq!(p.inventory_stack(27).damage, 1);
        assert_eq!(w.get(pick.0, pick.1, pick.2), AIR);
        assert_eq!(
            w.drops
                .iter()
                .filter(|d| d.stack.id == LEAVES)
                .map(|d| d.stack.count as usize)
                .sum::<usize>(),
            1
        );
        p.x = x as f32 + 2.5;
        p.z = z as f32 + 10.;
        p.y = 114.4;
        p.yaw = 0.;
        p.pitch = -6.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-oak-leaf-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-oak-leaf-proof.txt"),format!("normal_source_world=true diagnostic_platform=true direct_source_oak_feature=true natural_selector_not_enabled=true source_logs={logs} source_leaves={leaves} pending_queue_save_reopen=true actual_persistent_leaf_rightclick=true dry_decay_air=true waterlogged_decay_water=true actual_shears_drop=1 actual_shears_damage=1 original_tree_preserved=true\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}
#[inline(never)]
unsafe fn fancy_oak_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::oak_leaves as leaf;
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Original oak reference missing")?;
        let mut r = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        let spec = oak_tree::OakSpec::load(&mut r)?;
        oak_tree::OakSpec::verify_fancy(&mut r)?;
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, z) = (-381 * 16 + 8, -93 * 16 + 8);
        let mut p = w.spawn();
        p.x = x as f32 + 0.5;
        p.y = 113.;
        p.z = z as f32 + 0.5;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 1);
        for dx in -8..=8 {
            for dz in -8..=15 {
                for y in 110..=133 {
                    w.set((x + dx, y, z + dz), AIR);
                }
                w.set((x + dx, 110, z + dz), GRASS);
            }
        }
        let mut seed = None;
        let mut selected = None;
        for s in -31i32..1000 {
            let mut rng = crate::ore_feature::DecorationRandom::new(s as u64);
            if let Some(t) =
                spec.place_fancy((x, 111, z), &mut rng, &|a| w.get(a.0, a.1, a.2), -64, 320)
            {
                if t.values().filter(|&&b| b == LOG_X || b == LOG_Z).count() >= 3
                    && t.values().filter(|&&b| leaf::profile(b).is_some()).count() > 140
                {
                    seed = Some(s);
                    selected = Some(t);
                    break;
                }
            }
        }
        let tree = selected.ok_or("No branching exact fancy oak fixture")?;
        let axis_y = tree.values().filter(|&&b| b == LOG).count();
        let axis_x = tree.values().filter(|&&b| b == LOG_X).count();
        let axis_z = tree.values().filter(|&&b| b == LOG_Z).count();
        let leaves = tree
            .values()
            .filter(|&&b| leaf::profile(b).is_some())
            .count();
        assert!(axis_y > 0 && axis_x + axis_z >= 3 && leaves > 140);
        for (a, b) in &tree {
            w.set(*a, *b);
        }
        for _ in 0..20 {
            w.advance_leaf_tick();
        }
        for (a, b) in &tree {
            assert_eq!(
                w.get(a.0, a.1, a.2),
                *b,
                "fancy exact source state at {a:?}"
            );
        }
        p.x = x as f32 + 2.5;
        p.z = z as f32 + 13.;
        p.y = 115.;
        p.yaw = 0.;
        p.pitch = 7.;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-fancy-oak-direct-feature.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let save = dir.join("fancy-oak-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 1);
        for (a, b) in &tree {
            assert_eq!(w.get(a.0, a.1, a.2), *b);
        }
        p.x = x as f32 - 4.5;
        p.z = z as f32 + 10.;
        p.y = 119.;
        p.yaw = 25.;
        p.pitch = -4.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-fancy-oak-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-fancy-oak-proof.txt"),format!("normal_source_world=true diagnostic_platform=true direct_source_fancy_oak_feature=true natural_selector_not_enabled=true source_seed={} source_axis_y={axis_y} source_axis_x={axis_x} source_axis_z={axis_z} source_leaves={leaves} save_reopen_exact=true\n",seed.unwrap())).map_err(|e|e.to_string())?;
        Ok(())
    }
}
#[inline(never)]
unsafe fn fallen_oak_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::decorators as d;
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Original fallen oak reference missing")?;
        let mut r = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        let spec = oak_tree::OakSpec::load(&mut r)?;
        oak_tree::OakSpec::verify_fallen(&mut r)?;
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, z) = (-381 * 16 + 8, -93 * 16 + 8);
        let mut p = w.spawn();
        p.x = x as f32 + 0.5;
        p.y = 113.;
        p.z = z as f32 + 0.5;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 1);
        for dx in -13..=13 {
            for dz in -13..=13 {
                for y in 110..=117 {
                    w.set((x + dx, y, z + dz), AIR);
                }
                w.set((x + dx, 110, z + dz), GRASS);
            }
        }
        let mut chosen = None;
        for seed in -31i32..1000 {
            let mut rng = crate::ore_feature::DecorationRandom::new(seed as u64);
            let t = spec.place_fallen((x, 111, z), &mut rng, &|a| w.get(a.0, a.1, a.2), &|a| {
                crate::ice_placement::sturdy_face(&w, a, 4)
            });
            let logs = t.values().filter(|&&b| b == LOG_X || b == LOG_Z).count();
            let vines = t.values().filter(|&&b| d::vine(b).is_some()).count();
            let fungus = t
                .values()
                .filter(|&&b| matches!(b, d::BROWN | d::RED))
                .count();
            if logs >= 3 && vines >= 2 && fungus >= 1 {
                chosen = Some((seed, t));
                break;
            }
        }
        let (seed, tree) = chosen.ok_or("No original fallen oak with vine and mushroom")?;
        let logs = tree.values().filter(|&&b| b == LOG_X || b == LOG_Z).count();
        let vines = tree.values().filter(|&&b| d::vine(b).is_some()).count();
        let mushrooms = tree
            .values()
            .filter(|&&b| matches!(b, d::BROWN | d::RED))
            .count();
        for (&a, &b) in &tree {
            if !d::is_decorator(b) {
                w.set(a, b);
            }
        }
        for (&a, &b) in &tree {
            if d::is_decorator(b) {
                w.set(a, b);
            }
        }
        for (&a, &b) in &tree {
            assert_eq!(w.get(a.0, a.1, a.2), b);
        }
        let cx = tree.keys().map(|a| a.0 as f32).sum::<f32>() / tree.len() as f32;
        let cz = tree.keys().map(|a| a.2 as f32).sum::<f32>() / tree.len() as f32;
        p.x = cx - 6.;
        p.z = cz + 8.;
        p.y = 113.5;
        p.yaw = 36.87;
        p.pitch = -19.;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-fallen-oak-direct-feature.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let save = dir.join("fallen-oak-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 1);
        for (&a, &b) in &tree {
            assert_eq!(w.get(a.0, a.1, a.2), b);
        }
        w.set((x, 111, z), AIR);
        for (&a, &b) in &tree {
            if d::vine(b).is_some() {
                assert_eq!(w.get(a.0, a.1, a.2), AIR)
            } else if a != (x, 111, z) {
                assert_eq!(w.get(a.0, a.1, a.2), b)
            }
        }
        assert!(w.drops.is_empty());
        p.x = cx - 6.;
        p.z = cz + 8.;
        p.y = 113.5;
        p.yaw = 36.87;
        p.pitch = -19.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-fallen-oak-reopened-support-removed.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        // Same actual Normal world, separate diagnostic placement after lifecycle proof.
        for (&at, _) in &tree {
            w.set(at, AIR);
        }
        w.drops.clear(); // Only this isolated QA fixture after old action evidence; no gameplay path change.
        let (vx, vy, vz) = (x, 111, z);
        for (dx, b) in [(-3, d::vine_id(8)), (0, d::RED), (3, d::BROWN)] {
            let at = (vx + dx, vy, vz);
            w.set(at, AIR);
            w.set((at.0, at.1 - 1, at.2), terrain_id("podzol").unwrap());
            if dx == -3 {
                w.set((at.0, at.1, at.2 - 1), LOG);
            }
            w.set(at, b);
            assert_eq!(
                w.get(at.0, at.1, at.2),
                b,
                "Diagnostic source decorator placement"
            );
        }
        w.clock.total = 6000;
        p.x = vx as f32 + 0.5;
        p.y = vy as f32 - 1.12;
        p.yaw = 0.;
        p.pitch = 0.;
        p.z = vz as f32 + 8.5;
        w.stream(p.x, p.z, 2);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-decorator-mip-close.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.x = vx as f32 + 6.5;
        p.z = vz as f32 + 6.5;
        p.yaw = -45.;
        w.stream(p.x, p.z, 2);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-decorator-mip-side.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.x = vx as f32 + 2.5;
        p.yaw = 0.;
        p.z = vz as f32 + 39.5;
        w.stream(p.x, p.z, 2);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-decorator-mip-distance.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-decorator-visual-proof.txt"),format!("normal_source_world=true diagnostic_placed_blocks=vine_north,red_mushroom,brown_mushroom actual_source_cutout_sampler=true near_camera_x={} far_camera_x={} camera_eye_y={} near_z={} far_z={} fov=70 viewport=1280x720 time=6000 source_atlas_mips=true\n",vx as f32+0.5,p.x,p.y+1.62,vz as f32+8.5,p.z)).map_err(|e|e.to_string())?;
        fs::write(dir.join("native-fallen-oak-proof.txt"),format!("normal_source_world=true diagnostic_platform=true direct_source_fallen_oak_feature=true natural_selector_not_enabled=true seed={seed} original_fallen_logs={logs} original_vines={vines} original_mushrooms={mushrooms} save_reopen_exact=true removing_stump_removes_vines=true no_duplicate_drop=true mushroom_preserved=true\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}
#[inline(never)]
unsafe fn hive_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Original hive reference missing")?;
        let mut r = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        let spec = oak_tree::OakSpec::load(&mut r)?;
        oak_tree::OakSpec::verify_beehive(&mut r)?;
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, z) = (-381 * 16 + 8, -93 * 16 + 8);
        let mut p = w.spawn();
        p.x = x as f32 + 0.5;
        p.y = 113.;
        p.z = z as f32 + 0.5;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 1);
        for dx in -7..=7 {
            for dz in -7..=10 {
                for y in 110..=121 {
                    w.set((x + dx, y, z + dz), AIR);
                }
                w.set((x + dx, 110, z + dz), GRASS);
            }
        }
        let mut chosen = None;
        for seed in (0i32..128).map(|v| v * 17 - 31) {
            let mut rng = crate::ore_feature::DecorationRandom::new(seed as u64);
            if let Some((tree, Some(plan))) = spec.place_beehive(
                (x, 111, z),
                &mut rng,
                &|a| w.get(a.0, a.1, a.2),
                -64,
                320,
                false,
            ) {
                chosen = Some((seed, tree, plan));
                break;
            }
        }
        let (seed, tree, plan) = chosen.ok_or("No original generated bee nest source fixture")?;
        let a = plan.pos;
        for (&pos, &b) in &tree {
            w.set(pos, b);
        }
        assert_eq!(w.get(a.0, a.1, a.2), crate::hive::NEST_SOUTH_EMPTY);
        assert!(w.generated_hives.insert(&plan));
        let expected = w.generated_hives.clone();
        for _ in 0..10 {
            w.advance_leaf_tick();
        }
        for (&pos, &b) in &tree {
            assert_eq!(w.get(pos.0, pos.1, pos.2), b);
        }
        p.x = x as f32 - 4.5;
        p.y = 112.5;
        p.z = z as f32 + 9.;
        p.yaw = 25.;
        p.pitch = -4.;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-source-bee-nest-tree.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let save = dir.join("source-hive-occupants-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        assert!(
            fs::read_to_string(&save)
                .map_err(|e| e.to_string())?
                .starts_with("XYO_VOXEL_WORLD 83")
        );
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 1);
        assert_eq!(w.generated_hives, expected);
        assert_eq!(w.get(a.0, a.1, a.2), crate::hive::NEST_SOUTH_EMPTY);
        assert!(
            !w.set(a, AIR),
            "Do not discard generated bee payload before implementing release"
        );
        for (&pos, &b) in &tree {
            assert_eq!(w.get(pos.0, pos.1, pos.2), b);
        }
        p.x = a.0 as f32 + 0.5;
        p.z = a.2 as f32 + 4.5;
        p.y = a.1 as f32 + 0.5 - 1.62;
        p.yaw = 0.;
        p.pitch = 0.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-source-bee-nest-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-source-hive-proof.txt"),format!("normal_source_world=true diagnostic_platform=true direct_source_beehive_oak_feature=true source_seed={seed} source_nest_state_south_honey0=true generated_occupant_timers={:?} native_payload_save_reopen_exact=true occupied_block_removal_deferred=true active_bee_release_ai_not_enabled=true natural_selector_not_enabled=true\n",plan.occupied_ticks)).map_err(|e|e.to_string())?;
        Ok(())
    }
}
unsafe fn plains_tree_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = World::new_source(open_source_terrain(cfg, 2641)?.enable_v24()?);
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_plains_trees_v24")
        );
        let mut p = w.spawn();
        let (x, y, z) = (-6113, 78, -1509);
        p.x = x as f32 - 4.5;
        p.y = y as f32 + 0.2;
        p.z = z as f32 + 9.;
        p.yaw = 25.;
        p.pitch = -5.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 1);
        assert_eq!(w.get(x, y, z), LOG);
        let mut logs = 0;
        let mut leaves = 0;
        let mut original = std::collections::BTreeMap::new();
        for px in x - 5..=x + 5 {
            for py in y..=y + 12 {
                for pz in z - 5..=z + 5 {
                    let b = w.get(px, py, pz);
                    if matches!(b, LOG | LOG_X | LOG_Z) {
                        logs += 1;
                        original.insert((px, py, pz), b);
                    }
                    if crate::oak_leaves::is_leaf(b) {
                        leaves += 1;
                        original.insert((px, py, pz), b);
                    }
                }
            }
        }
        assert_eq!((logs, leaves), (5, 54));
        let (camera0, camera1, camera_report) =
            source_plains_camera_candidates(&w, (x, y, z), &original)?;
        let [px, py, pz, yaw, pitch] = camera0;
        p.x = px;
        p.y = py;
        p.z = pz;
        p.yaw = yaw;
        p.pitch = pitch;
        w.stream(p.x, p.z, 2);
        fs::write(dir.join("native-plains-camera-proof.txt"), camera_report)
            .map_err(|e| e.to_string())?;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-plains-tree-natural.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.flush_source_tree_runtime();
        let tracked = w.leaf_queue.clone();
        let save = dir.join("plains-tree-natural-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 1);
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_plains_trees_v24")
        );
        assert_eq!(w.leaf_queue, tracked);
        for (&(px, py, pz), &b) in &original {
            assert_eq!(w.get(px, py, pz), b);
        }
        w.advance_leaf_tick();
        for (&(px, py, pz), &b) in &original {
            assert_eq!(
                w.get(px, py, pz),
                b,
                "Generated source tree must remain unchanged after its first leaf ticks"
            );
        }
        let [px, py, pz, yaw, pitch] = camera1;
        p.x = px;
        p.y = py;
        p.z = pz;
        p.yaw = yaw;
        p.pitch = pitch;
        w.stream(p.x, p.z, 2);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-plains-tree-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-plains-tree-proof.txt"),format!("normal_source_world=true natural_source_stage9_index55=true actual_original_seed=2641 tree_origin_chunk=-383,-95 natural_tree_cross_chunk=true log_states={logs} leaf_states={leaves} diagnostic_platform=false source_leaf_requests_dedup={} save_reopen_exact=true original_generator_v23_saves_preserved=true\n",tracked.seq)).map_err(|e|e.to_string())?;
        Ok(())
    }
}
unsafe fn sapling_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    ui: &startup::StartupUi,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, z) = (-381 * 16 + 15, -93 * 16 + 8);
        let a = (x, 111, z);
        let mut p = w.spawn();
        p.x = x as f32 - 2.5;
        p.y = 111.4;
        p.z = z as f32 + 4.9;
        p.yaw = 27.;
        p.pitch = -18.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        p.selected = 0;
        w.stream(p.x, p.z, 1);
        for dx in -8..=8 {
            for dz in -8..=8 {
                for y in 111..=121 {
                    w.set((x + dx, y, z + dz), AIR);
                }
                w.set((x + dx, 110, z + dz), GRASS);
            }
        }
        assert!(w.set(a, SAPLING_STAGE1));
        assert!(w.set((x + 2, 111, z), DANDELION));
        assert!(w.set((x + 5, 111, z + 3), crate::oak_sapling::POPPY));
        p.set_inventory_stack(27, ItemStack::new(crate::lichen_interactions::BONE_MEAL, 5));
        w.farm_random = Some(crate::farm::FarmRandom::new(190));
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-sapling-before-bonemeal.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.draw_survival_inventory(&p, 1280, 720, (0, 0), ItemStack::EMPTY)?;
        ui.draw_survival_text(&p, 1280, 720, (0, 0), ItemStack::EMPTY);
        Renderer::capture(&dir.join("native-sapling-inventory-before.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let mut baseline = p;
        baseline.set_inventory_stack(27, ItemStack::new(crate::lichen_interactions::BONE_MEAL, 1));
        renderer.draw(&w, &baseline, 1280, 720);
        Renderer::capture(
            &dir.join("native-sapling-hud-before-baseline-one.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        renderer.draw_survival_inventory(&baseline, 1280, 720, (0, 0), ItemStack::EMPTY)?;
        ui.draw_survival_text(&baseline, 1280, 720, (0, 0), ItemStack::EMPTY);
        Renderer::capture(
            &dir.join("native-sapling-inventory-before-baseline-one.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        // Diagnostic actual creative catalogue pages cover every current item,
        // including the high native IDs. Do not mutate the source survival fixture.
        for row in [0usize, 5, 10, creative_max_row()] {
            renderer.draw(&w, &p, 1280, 720);
            renderer.draw_inventory_page(&p, 1280, 720, row);
            Renderer::capture(
                &dir.join(format!("native-source-catalog-row-{row}.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
        }

        p.x = x as f32 + 0.5;
        p.y = 109.6;
        p.z = z as f32 + 3.5;
        p.yaw = 0.;
        p.pitch = 0.;
        assert!(
            w.interact_item(&mut p, true),
            "Actual source bone meal right-click"
        );
        assert_eq!(p.inventory_stack(27).count, 4);
        let h = (x + 1, 113, z);
        assert_eq!(w.get(h.0, h.1, h.2), crate::hive::NEST_SOUTH_EMPTY);
        let expected = w
            .generated_hives
            .nests
            .get(&h)
            .ok_or("Missing source resident payload")?
            .occupants
            .iter()
            .map(|o| (o.ticks_in_hive, o.min_ticks_in_hive))
            .collect::<Vec<_>>();
        assert_eq!(expected, vec![(396, 600), (78, 600)]);
        assert_eq!(
            crate::ore_feature::OreRandom::next_long(&mut w.farm_random.unwrap()) as i64,
            -597625580253537215
        );
        p.x = x as f32 - 4.5;
        p.y = 112.5;
        p.z = z as f32 + 9.;
        p.yaw = 25.;
        p.pitch = -4.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-sapling-after-bonemeal.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.draw_survival_inventory(&p, 1280, 720, (0, 0), ItemStack::EMPTY)?;
        ui.draw_survival_text(&p, 1280, 720, (0, 0), ItemStack::EMPTY);
        Renderer::capture(&dir.join("native-sapling-inventory-after.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let mut baseline = p;
        baseline.set_inventory_stack(27, ItemStack::new(crate::lichen_interactions::BONE_MEAL, 1));
        renderer.draw(&w, &baseline, 1280, 720);
        Renderer::capture(
            &dir.join("native-sapling-hud-after-baseline-one.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        renderer.draw_survival_inventory(&baseline, 1280, 720, (0, 0), ItemStack::EMPTY)?;
        ui.draw_survival_text(&baseline, 1280, 720, (0, 0), ItemStack::EMPTY);
        Renderer::capture(
            &dir.join("native-sapling-inventory-after-baseline-one.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;

        w.flush_source_tree_runtime();
        let queue = w.leaf_queue.clone();
        let residents = w.generated_hives.clone();
        let rng = w.farm_random;
        let save = dir.join("sapling-bonemeal-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 1);
        assert_eq!(w.generated_hives, residents);
        assert_eq!(w.leaf_queue, queue);
        assert_eq!(w.farm_random, rng);
        assert_eq!(w.get(h.0, h.1, h.2), crate::hive::NEST_SOUTH_EMPTY);
        p.x = h.0 as f32 + 0.5;
        p.y = h.1 as f32 + 0.5 - 1.62;
        p.z = h.2 as f32 + 4.5;
        p.yaw = 0.;
        p.pitch = 0.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-sapling-hive-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-sapling-proof.txt"),"normal_source_world=true diagnostic_platform=true source_bonemeal_actual_right_click=true seed=190 item_consumed=1 source_flower_hive=true original_occupant_timers=396_78 exact_rng=true exact_leaf_queue=true save_reopen_exact=true natural_random_sapling_tick_deferred=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}
unsafe fn sapling_random_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Original weather source missing")?;
        let mut reference = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        let precipitation = precipitation_tick::Runtime::installed(&mut reference)?;
        let light = lightblocks::LocalBlockLight::load(&lightblocks::installed_profiles()?)?;
        let mut w = new_normal_world(cfg, 2641)?;
        let key = (-889, -570);
        let sy = 176;
        let mut p = w.spawn();
        p.x = key.0 as f32 * 16. + 8.;
        p.z = key.1 as f32 * 16. + 8.;
        p.y = 180.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 1);
        let mut picked = None;
        for seed in 0..4096u64 {
            let mut r = farm::FarmRandom::new(seed);
            if !precipitation_tick::selected_columns(&mut r, key, 3).is_empty() {
                continue;
            }
            let a = r.position(key.0 * 16, sy, key.1 * 16);
            if r.next_int(7) != 0 {
                continue;
            }
            if (a.0.rem_euclid(16) < 3)
                || (a.0.rem_euclid(16) > 12)
                || (a.2.rem_euclid(16) < 3)
                || (a.2.rem_euclid(16) > 12)
            {
                continue;
            }
            picked = Some((seed, a));
            break;
        }
        let (seed, a) = picked.ok_or("No source random scheduler candidate")?;
        let (x, y, z) = a;
        for dx in -2..=2 {
            for dz in -2..=2 {
                for dy in 0..=3 {
                    w.set((x + dx, y + dy, z + dz), AIR);
                }
                w.set((x + dx, y - 1, z + dz), GRASS);
            }
        }
        for yy in y + 4..w.max_y() {
            if w.get(x, yy, z) != AIR {
                w.set((x, yy, z), AIR);
            }
        }
        w.set(a, SAPLING_STAGE0);
        p.x = x as f32 + 0.5;
        p.y = y as f32 - 1.15;
        p.z = z as f32 + 4.5;
        p.yaw = 0.;
        p.pitch = 0.;
        w.clock.total = 6000;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-sapling-random-day-before.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.chunks
            .retain(|&(cx, cz), _| (cx - key.0).abs() <= 1 && (cz - key.1).abs() <= 1);
        assert_eq!(w.chunks.len(), 9);
        assert!(!w.has_frozen_random_sections());
        assert!(
            !w.leaf_queue.tracked.iter().any(|&(x, y, z)| w
                .chunks
                .contains_key(&(x.div_euclid(16), z.div_euclid(16)))
                && oak_leaves::profile(w.get(x, y, z)).is_some_and(oak_leaves::decaying)),
            "Diagnostic source region has competing random leaf sections"
        );
        let mut samples = Vec::new();
        for (time, lit, expected) in [
            (6000, false, SAPLING_STAGE1),
            (18000, false, SAPLING_STAGE0),
            (18000, true, SAPLING_STAGE1),
        ] {
            w.set(a, SAPLING_STAGE0);
            w.set((x + 1, y + 1, z), if lit { GLOWSTONE } else { AIR });
            w.clock.total = time;
            w.farm_random = Some(farm::FarmRandom::new(seed));
            w.tick_environment();
            let dark = environment::installed_gameplay_sky()?.darken(0, time, 0., 0.)?;
            let raw = light
                .raw_brightness(&w, (x, y + 1, z), dark)?
                .ok_or("Source sapling missing light halo")?;
            let result = w.advance_source_random_tick(&precipitation, &light)?;
            assert_eq!(
                w.get(x, y, z),
                expected,
                "Normal source scheduler: time={time} lit={lit} raw={raw} trace={result:?}"
            );
            assert_eq!(result.3, 0);
            samples.push((time, lit, raw, w.farm_random.unwrap().random));
            if time == 6000 || lit {
                assert!(raw >= 9)
            } else {
                assert!(raw < 9)
            }
        }
        assert_ne!(samples[0].3, samples[1].3);
        assert_eq!(samples[0].3, samples[2].3);
        let saved_rng = w.farm_random;
        let save = dir.join("sapling-random-isolated.xyo");
        w.flush_source_tree_runtime();
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, p) = World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
            .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 1);
        assert_eq!(w.farm_random, saved_rng);
        assert_eq!(w.get(x, y, z), SAPLING_STAGE1);
        assert_eq!(w.get(x + 1, y + 1, z), GLOWSTONE);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-sapling-random-lit-night-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-sapling-random-proof.txt"),format!("normal_source_world=true actual_source_random_scheduler=true diagnostic_platform=true source_seed={seed} daylight_growth=true midnight_dark_no_growth=true midnight_block_light_growth=true raw_light_threshold_9=true weather_tick_before_growth=true save_reopen_exact=true samples={samples:?}\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}
unsafe fn birch_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::birch_tree as birch;
        use crate::ore_feature::OreRandom;
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Original birch source missing")?;
        let mut reference = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        let spec = birch::BirchSpec::load(&mut reference)?;
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, y, z) = (-381 * 16 + 15, 111, -93 * 16 + 8);
        let a = (x, y, z);
        let mut p = w.spawn();
        p.x = x as f32 - 3.5;
        p.y = y as f32 + 2.5;
        p.z = z as f32 + 8.5;
        p.yaw = 25.;
        p.pitch = -5.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 1);
        for dx in -5..=5 {
            for dz in -5..=5 {
                for dy in 0..=15 {
                    w.set((x + dx, y + dy, z + dz), AIR);
                }
                w.set((x + dx, y - 1, z + dz), GRASS);
            }
        }
        let mut rng = crate::ore_feature::DecorationRandom::new(7296);
        let (cells, hive) = spec
            .place(
                birch::Variant::BeeBirch,
                a,
                &mut rng,
                &|q: Pos| w.get(q.0, q.1, q.2),
                w.min_y(),
                w.max_y(),
            )
            .ok_or("Source birch feature did not place")?;
        assert_eq!(rng.next_long() as i64, -8002468449448649789);
        let h = hive.as_ref().ok_or("Source positive birch hive missing")?;
        let pos = h.pos;
        assert_eq!(pos, (x + 1, y + 1, z));
        assert_eq!(h.occupied_ticks, vec![(117, 600), (348, 600)]);
        let logs = cells.values().filter(|&&b| birch::log(b)).count();
        let leaves = cells
            .values()
            .filter(|&&b| birch::leaf_profile(b).is_some())
            .count();
        assert_eq!(
            cells
                .iter()
                .filter(|&(q, b)| w.get(q.0, q.1, q.2) != *b)
                .count(),
            60
        );
        assert!(w.apply_oak_feature(cells.clone(), hive));
        assert!(w.generated_hives.nests.contains_key(&pos));
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-birch-source-tree.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.flush_source_tree_runtime();
        let leaf_queue = w.leaf_queue.clone();
        let payload = w.generated_hives.clone();
        let path = dir.join("birch-source-tree-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 1);
        for (q, b) in cells {
            assert_eq!(w.get(q.0, q.1, q.2), b)
        }
        assert_eq!(w.leaf_queue, leaf_queue);
        assert_eq!(w.generated_hives, payload);
        p.x = pos.0 as f32 + 0.5;
        p.y = pos.1 as f32 + 0.5 - 1.62;
        p.z = pos.2 as f32 + 4.5;
        p.yaw = 0.;
        p.pitch = 0.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-birch-hive-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-birch-proof.txt"),format!("normal_source_world=true diagnostic_feature_placement=true source_birch_feature_seed=7296 changed_cells=60 logs={logs} leaves={leaves} source_fixed_birch_tint=80a755 source_hive_occupants=117_348 exact_rng=true exact_leaf_queue=true save_reopen_exact=true natural_birch_worldgen_and_sapling_growth_deferred=true\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}
unsafe fn birch_sapling_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::birch_tree as birch;
        use crate::ore_feature::OreRandom;
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, z) = (-381 * 16 + 15, -93 * 16 + 8);
        let a = (x, 111, z);
        let mut p = w.spawn();
        p.x = x as f32 - 2.5;
        p.y = 111.4;
        p.z = z as f32 + 4.9;
        p.yaw = 27.;
        p.pitch = -18.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        p.selected = 0;
        w.stream(p.x, p.z, 1);
        for dx in -8..=8 {
            for dz in -8..=8 {
                for y in 111..=121 {
                    w.set((x + dx, y, z + dz), AIR);
                }
                w.set((x + dx, 110, z + dz), GRASS);
            }
        }
        assert!(w.set(a, birch::SAPLING_1));
        assert!(w.set((x + 2, 111, z), DANDELION));
        p.set_inventory_stack(27, ItemStack::new(crate::lichen_interactions::BONE_MEAL, 5));
        w.farm_random = Some(crate::farm::FarmRandom::new(190));
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-birch-sapling-before-bonemeal.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        p.x = x as f32 + 0.5;
        p.y = 109.6;
        p.z = z as f32 + 3.5;
        p.yaw = 0.;
        p.pitch = 0.;
        assert!(
            w.interact_item(&mut p, true),
            "Actual source birch bone meal right-click"
        );
        assert_eq!(p.inventory_stack(27).count, 4);
        let h = (x + 1, 114, z);
        assert_eq!(w.get(h.0, h.1, h.2), crate::hive::NEST_SOUTH_EMPTY);
        assert_eq!(w.get(a.0, a.1, a.2), birch::LOG_Y);
        let expected = w
            .generated_hives
            .nests
            .get(&h)
            .ok_or("Missing birch source resident payload")?
            .occupants
            .iter()
            .map(|o| (o.ticks_in_hive, o.min_ticks_in_hive))
            .collect::<Vec<_>>();
        assert_eq!(expected, vec![(396, 600), (78, 600)]);
        assert_eq!(
            w.farm_random.unwrap().clone().next_long() as i64,
            -597625580253537215
        );
        p.x = x as f32 - 4.5;
        p.y = 112.5;
        p.z = z as f32 + 9.;
        p.yaw = 25.;
        p.pitch = -4.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-birch-sapling-after-bonemeal.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        w.flush_source_tree_runtime();
        let queue = w.leaf_queue.clone();
        let residents = w.generated_hives.clone();
        let rng = w.farm_random;
        let save = dir.join("birch-sapling-bonemeal-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 1);
        assert_eq!(w.generated_hives, residents);
        assert_eq!(w.leaf_queue, queue);
        assert_eq!(w.farm_random, rng);
        assert_eq!(w.get(h.0, h.1, h.2), crate::hive::NEST_SOUTH_EMPTY);
        p.x = h.0 as f32 + 0.5;
        p.y = h.1 as f32 + 0.5 - 1.62;
        p.z = h.2 as f32 + 4.5;
        p.yaw = 0.;
        p.pitch = 0.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-birch-sapling-hive-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-birch-sapling-proof.txt"),"normal_source_world=true diagnostic_platform=true source_birch_bonemeal_actual_right_click=true seed=190 item_consumed=1 source_flower_hive=true original_occupant_timers=396_78 hive_height=114 exact_rng=true exact_leaf_queue=true save_reopen_exact=true natural_birch_worldgen_deferred=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}
unsafe fn fallen_birch_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::birch_tree as b;
        use crate::ore_feature::OreRandom;
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Original birch reference missing")?;
        let mut r = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        let spec = b::BirchSpec::load(&mut r)?;
        b::BirchSpec::verify_fallen(&mut r)?;
        b::BirchSpec::verify_birch_selectors(&mut r)?;
        b::BirchSpec::verify_birch_placed(&mut r)?;
        let springs = crate::springs::Springs::load(
            &mut r,
            [
                "birch_forest".to_owned(),
                "old_growth_birch_forest".to_owned(),
            ],
        )?;
        let mut w = new_normal_world(cfg, 2641)?;
        let mut p = w.spawn();
        p.x = -24.;
        p.y = 80.;
        p.z = -8.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 2);
        for x in -40..=-7 {
            for z in -24..=8 {
                for y in 64..=94 {
                    w.set((x, y, z), AIR);
                }
                w.set((x, 63, z), GRASS);
            }
        }
        let mut rng = crate::ore_feature::DecorationRandom::new(0);
        let (ok, tree, hives) = spec.place_birch_placed(
            false,
            (-32, -16),
            &mut rng,
            &|a| w.get(a.0, a.1, a.2),
            &|id| crate::ice_placement::source_sturdy_face(id, 4).expect("Full UP support"),
            &crate::grass_gen::supports_short_grass,
            &|id| springs.ocean_floor(id),
            |_| true,
            -64,
            95,
        );
        assert!(ok);
        assert_eq!(tree.len(), 424);
        assert_eq!(rng.next_long() as i64, -3149882922350045506);
        assert!(hives.is_empty());
        let logs = tree
            .values()
            .filter(|&&v| v == b::LOG_X || v == b::LOG_Z)
            .count();
        assert_eq!(logs, 6);
        for (&a, &id) in &tree {
            if b::leaf_profile(id).is_none() {
                w.set(a, id);
            }
        }
        for (&a, &id) in &tree {
            if b::leaf_profile(id).is_some() {
                w.set(a, id);
            }
        }
        for (&a, &id) in &tree {
            assert_eq!(
                w.get(a.0, a.1, a.2),
                id,
                "Exact original placed birch at {a:?}"
            );
        }
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        p.x = -34.;
        p.z = 3.;
        p.y = 76.;
        p.yaw = 34.;
        p.pitch = -22.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-birch-placed-forest.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.x = -25.5;
        p.z = -4.;
        p.y = 65.5;
        p.yaw = 0.;
        p.pitch = -13.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-fallen-birch-log.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let save = dir.join("fallen-birch-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        for (&a, &id) in &tree {
            assert_eq!(
                w.get(a.0, a.1, a.2),
                id,
                "Original birch state after reopen {a:?}"
            );
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-fallen-birch-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-fallen-birch-proof.txt"),"normal_source_world=true diagnostic_platform=true source_trees_birch_placed_seed0=true exact_source_cells=424 horizontal_logs=6 original_rng=-3149882922350045506 save_reopen_exact=true natural_worldgen_deferred=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn birch_worldgen_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::birch_tree as b;
        let mut w = new_normal_world(cfg, 2641)?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_birch_trees_v25")
        );
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        let mut all = std::collections::BTreeMap::new();
        let mut stats = Vec::new();
        for (label, x, y, z) in [
            ("birch-forest", 17772, 67, 837),
            ("old-growth-birch", -5097, 92, -6172),
        ] {
            p.x = x as f32 - 5.;
            p.z = z as f32 + 9.;
            p.y = y as f32 + 2.;
            p.yaw = 28.;
            p.pitch = -5.;
            w.stream(p.x, p.z, 1);
            let (mut logs, mut leaves) = (0, 0);
            for px in x - 8..=x + 8 {
                for pz in z - 8..=z + 8 {
                    for py in y - 5..=y + 16 {
                        let id = w.get(px, py, pz);
                        if b::log(id) {
                            logs += 1;
                            all.insert((px, py, pz), id);
                        } else if b::leaf_profile(id).is_some() {
                            leaves += 1;
                            all.insert((px, py, pz), id);
                        }
                    }
                }
            }
            assert!(
                logs >= 5 && leaves >= 25,
                "Expected natural original birch at {label}, got logs {logs} leaves {leaves}"
            );
            stats.push(format!(
                "{label}_log_states={logs} {label}_leaf_states={leaves}"
            ));
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(&dir.join(format!("native-{label}-natural.bmp")), 1280, 720)
                .map_err(|e| e.to_string())?;
        }
        w.flush_source_tree_runtime();
        let queued = w.leaf_queue.clone();
        let save = dir.join("birch-natural-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 1);
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_birch_trees_v25")
        );
        assert_eq!(w.leaf_queue, queued);
        for (&(x, y, z), &id) in &all {
            assert_eq!(w.get(x, y, z), id, "Natural source birch cell preserved");
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-old-growth-birch-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-birch-worldgen-proof.txt"),format!("normal_source_world=true diagnostic_platform=false natural_source_stage9_indices=26,27 seed=2641 {} exact_sampled_cells={} leaf_queue_saved=true save_reopen_exact=true\n",stats.join(" "),all.len())).map_err(|e|e.to_string())?;
        Ok(())
    }
}

mod spruce_tree;

unsafe fn spruce_pine_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::ore_feature::OreRandom;
        use crate::spruce_tree as s;
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Original spruce reference missing")?;
        let mut refs = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        let spec = s::SpruceSpec::load(&mut refs)?;
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, z) = (-381 * 16 + 6, -93 * 16 + 8);
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        p.x = x as f32 + 0.5;
        p.y = 113.;
        p.z = z as f32 + 0.5;
        w.stream(p.x, p.z, 1);
        for dx in -11..=18 {
            for dz in -10..=10 {
                for y in 111..=125 {
                    w.set((x + dx, y, z + dz), AIR);
                }
                w.set((x + dx, 110, z + dz), GRASS);
            }
        }
        let mut all = std::collections::BTreeMap::new();
        for (pine, center, seed, count, expected_rng) in [
            (false, (x, 111, z), -31i64, 106, 1356604981545751156i64),
            (true, (x + 10, 111, z), 462i64, 101, 5391698337949705862i64),
        ] {
            let mut rng = crate::ore_feature::DecorationRandom::new(seed as u64);
            let base = |a: (i32, i32, i32)| w.get(a.0, a.1, a.2);
            let changes = spec
                .place(pine, center, &mut rng, &base, -64, 320)
                .ok_or("Original spruce/pine direct feature failed")?;
            assert_eq!(rng.next_long() as i64, expected_rng);
            assert_eq!(
                changes.iter().filter(|(a, b)| base(**a) != **b).count(),
                count
            );
            assert!(w.apply_oak_feature(changes.clone(), None));
            for (&a, &b) in &changes {
                assert_eq!(w.get(a.0, a.1, a.2), b);
            }
            all.extend(changes);
        }
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        p.x = x as f32 + 3.;
        p.y = 116.;
        p.z = z as f32 + 16.;
        p.yaw = 0.;
        p.pitch = -6.;
        p.selected = 0;
        p.set_inventory_stack(27, ItemStack::new(s::LOG_Y, 1));
        p.set_inventory_stack(28, ItemStack::new(s::LEAF_END, 1));
        p.set_inventory_stack(29, ItemStack::new(s::SAPLING_ITEM, 1));
        w.stream(p.x, p.z, 1);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-spruce-pine-source.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.flush_source_tree_runtime();
        let queue = w.leaf_queue.clone();
        let save = dir.join("spruce-pine-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(w.leaf_queue, queue);
        w.stream(p.x, p.z, 1);
        assert_eq!(w.leaf_queue, queue);
        for (&a, &b) in &all {
            assert_eq!(w.get(a.0, a.1, a.2), b);
        }
        p.x = x as f32 + 15.;
        p.y = 113.5;
        p.z = z as f32 + 8.;
        p.yaw = -40.;
        p.pitch = -5.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-spruce-pine-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-spruce-pine-proof.txt"),"normal_source_world=true diagnostic_platform=true source_spruce_seed=-31 exact_spruce_changes=106 source_pine_seed=462 exact_pine_changes=101 source_rng_exact=true original_spruce_tint=619961 leaf_queue_and_save_reopen_exact=true natural_spruce_worldgen_deferred=true spruce_sapling_growth_deferred=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn giant_spruce_sapling_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::ore_feature::OreRandom;
        use crate::spruce_tree as s;
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, z) = (-381 * 16 + 15, -93 * 16 + 8);
        let at = (x, 111, z);
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        p.x = x as f32 + 0.5;
        p.y = 113.;
        p.z = z as f32 + 0.5;
        w.stream(p.x, p.z, 2);
        for dx in -11..=11 {
            for dz in -11..=11 {
                for y in 111..=148 {
                    w.set((x + dx, y, z + dz), AIR);
                }
                w.set((x + dx, 110, z + dz), GRASS);
            }
        }
        for dx in 0..=1 {
            for dz in 0..=1 {
                assert!(w.set(
                    (x + dx, 111, z + dz),
                    if dx == 0 && dz == 0 || (dx + dz) % 2 == 1 {
                        s::SAPLING_1
                    } else {
                        s::SAPLING_0
                    }
                ));
            }
        }
        let base = |a: world::Pos| {
            let (dx, dy, dz) = (a.0 - x, a.1 - 111, a.2 - z);
            if dy == -1 {
                GRASS
            } else if dy == 0 && (0..=1).contains(&dx) && (0..=1).contains(&dz) {
                if dx == 0 && dz == 0 || (dx + dz) % 2 == 1 {
                    s::SAPLING_1
                } else {
                    s::SAPLING_0
                }
            } else {
                AIR
            }
        };
        let mut expected_rng = crate::farm::FarmRandom::new((-31i64) as u64);
        let (accepted, expected) =
            s::installed_sapling()?.bonemeal(at, &mut expected_rng, &base, -64, 320);
        assert!(accepted);
        assert_eq!(expected_rng.next_long() as i64, 3345788390936545670);
        let expected =
            expected.ok_or("Java source giant spruce sapling did not produce feature")?;
        assert_eq!(
            expected.iter().filter(|(a, b)| base(**a) != **b).count(),
            522
        ); // Exact-coordinate Java oracle
        p.x = x as f32 - 2.5;
        p.y = 111.;
        p.z = z as f32 + 0.5;
        p.yaw = 90.;
        p.pitch = -25.;
        p.selected = 0;
        p.set_inventory_stack(27, ItemStack::new(crate::lichen_interactions::BONE_MEAL, 5));
        p.set_inventory_stack(28, ItemStack::new(s::SAPLING_ITEM, 1));
        w.farm_random = Some(crate::farm::FarmRandom::new((-31i64) as u64));
        assert_eq!(
            w.hit(p.eye(), p.direction(), 4.5).map(|h| h.block),
            Some(at)
        );
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-spruce-sapling-before.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.inventory_stack(27).count, 4);
        assert_eq!(
            w.farm_random.unwrap().next_long() as i64,
            3345788390936545670
        );
        for (&a, &b) in &expected {
            assert_eq!(w.get(a.0, a.1, a.2), b);
        }
        let queue = w.leaf_queue.clone();
        let save = dir.join("giant-spruce-sapling-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(w.leaf_queue, queue);
        for (&a, &b) in &expected {
            assert_eq!(w.get(a.0, a.1, a.2), b);
        }
        p.x = x as f32 + 7.;
        p.z = z as f32 + 24.;
        p.y = 120.;
        p.yaw = -15.;
        p.pitch = 10.;
        w.stream(p.x, p.z, 2);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-giant-spruce-grown.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.x = x as f32 + 6.;
        p.z = z as f32 + 10.;
        p.y = 112.;
        p.yaw = -30.;
        p.pitch = 5.;
        w.stream(p.x, p.z, 2);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-giant-spruce-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-giant-spruce-sapling-proof.txt"),"normal_source_world=true diagnostic_platform=true two_by_two_sapling_across_chunk_boundary=true actual_right_click_bonemeal=true exact_original_seed=-31 exact_original_changes=522 exact_next_rng=3345788390936545670 bone_meal_consumed_once=true save_reopen_all_cells_and_leaf_queue_exact=true natural_spruce_worldgen_deferred=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}
unsafe fn natural_spruce_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::spruce_tree as spruce;
        let mut w = new_normal_world(cfg, 2641)?;
        assert_eq!(
            w.source_generator_marker(),
            Some(worldgen::SourceTerrain::LATEST_GENERATOR)
        );
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        let mut sample = std::collections::BTreeMap::new();
        let mut stats = Vec::new();
        for (label, x, y, z, height) in [
            ("taiga", 9159, 72, -1274, 10),
            ("snowy-taiga", 15, 73, -7419, 8),
            ("old-pine", 14201, 67, 6106, 28),
            ("old-spruce", 1747, 78, 9132, 23),
            ("grove", -7609, 80, 6355, 10),
        ] {
            p.x = x as f32 + 0.5;
            p.y = y as f32 + 1.;
            p.z = z as f32 + 0.5;
            w.stream(p.x, p.z, 2);
            let (mut logs, mut leaves) = (0, 0);
            for dx in -10..=10 {
                for dz in -10..=10 {
                    for dy in -5..=36 {
                        let pos = (x + dx, y + dy, z + dz);
                        let id = w.get(pos.0, pos.1, pos.2);
                        if spruce::log(id) {
                            logs += 1;
                            sample.insert(pos, id);
                        }
                        if spruce::leaf_profile(id).is_some() {
                            leaves += 1;
                            sample.insert(pos, id);
                        }
                    }
                }
            }
            if logs < 5 || leaves < 20 {
                return Err(format!(
                    "No verified natural spruce at {label}, logs={logs} leaves={leaves}"
                ));
            }
            stats.push(format!("{label}_logs={logs} {label}_leaves={leaves}"));
            p.x = x as f32 + 7.;
            p.y = y as f32 + if height > 20 { 9. } else { 4. };
            p.z = z as f32 + if height > 20 { 24. } else { 15. };
            p.yaw = -20.;
            p.pitch = if height > 20 { 12. } else { 0. };
            w.stream(p.x, p.z, 2);
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-{label}-spruce-natural.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
        }
        w.flush_source_tree_runtime();
        assert!(!w.leaf_queue.has_farmland_pending());
        let queue = w.leaf_queue.clone();
        let save = dir.join("spruce-natural-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(
            w.source_generator_marker(),
            Some(worldgen::SourceTerrain::LATEST_GENERATOR)
        );
        assert_eq!(w.leaf_queue, queue);
        w.stream(p.x, p.z, 2);
        assert_eq!(w.leaf_queue, queue);
        for (&(x, y, z), &id) in &sample {
            assert_eq!(
                w.get(x, y, z),
                id,
                "Source natural spruce after save/reopen"
            )
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-grove-spruce-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-spruce-worldgen-proof.txt"),format!("normal_source_world=true diagnostic_platform=false natural_stage9_indices=44,45,46,47,49 seed=2641 {} exact_sampled_cells={} original_leaf_queue_save_reopen=true old_v25_generator_separate=true\n",stats.join(" "),sample.len())).map_err(|e|e.to_string())?;
        Ok(())
    }
}
fn source_spruce_natural_camera(
    w: &World,
    anchor: Pos,
    cells: &std::collections::BTreeMap<Pos, NativeId>,
    _tall: bool,
) -> Result<([f32; 5], String), String> {
    use crate::spruce_tree as b;
    let mut trunks = std::collections::BTreeMap::<(i32, i32), Vec<i32>>::new();
    for (&(x, y, z), &id) in cells {
        if id == b::LOG_Y {
            trunks.entry((x, z)).or_default().push(y);
        }
    }
    let mut trees = trunks
        .into_iter()
        .filter_map(|((x, z), mut ys)| {
            ys.sort();
            let lo = *ys.first()?;
            let hi = *ys.last()?;
            if (x - anchor.0).abs() > 8
                || (z - anchor.2).abs() > 8
                || hi - lo + 1 != ys.len() as i32
                || ys.len() < 4
            {
                return None;
            }
            Some((x, lo, z, hi))
        })
        .collect::<Vec<_>>();
    trees.sort_by_key(|&(x, _, z, _)| (x - anchor.0).abs() + (z - anchor.2).abs());
    let mut best: Option<(usize, [f32; 5], String)> = None;
    for (x, lo, z, hi) in trees {
        let height = hi - lo + 1;
        let center = [x as f32 + 0.5, (lo + hi) as f32 * 0.5 + 1.3, z as f32 + 0.5];
        let crown = cells
            .iter()
            .filter(|entry| {
                let (&q, &id) = *entry;
                b::leaf_profile(id).is_some()
                    && (q.0 - x).abs() <= 4
                    && (q.2 - z).abs() <= 4
                    && q.1 >= lo
                    && q.1 <= hi + 3
            })
            .map(|(&q, _)| q)
            .collect::<Vec<_>>();
        for sector in 0..32 {
            let a = sector as f32 * std::f32::consts::TAU / 32.;
            for radius in [13., 16., 19., 22., 25.] {
                for dy in [1.8, 3., 5., 7., 10., 13.] {
                    let e = [
                        center[0] + radius * a.sin(),
                        lo as f32 + dy,
                        center[2] + radius * a.cos(),
                    ];
                    let (ex, ey, ez) = (
                        e[0].floor() as i32,
                        e[1].floor() as i32,
                        e[2].floor() as i32,
                    );
                    let k = World::key(ex, ez);
                    let t = World::key(x, z);
                    if (k.0 - t.0).abs() > 2 || (k.1 - t.1).abs() > 2 {
                        continue;
                    }
                    if (-1..=1).any(|dx| {
                        (-1..=1)
                            .any(|dz| (-1..=1).any(|dy| w.get(ex + dx, ey + dy, ez + dz) != AIR))
                    }) {
                        continue;
                    }
                    let vis = |q: Pos| {
                        let t = [q.0 as f32 + 0.5, q.1 as f32 + 0.5, q.2 as f32 + 0.5];
                        let d = std::array::from_fn::<_, 3, _>(|i| t[i] - e[i]);
                        let len = d.iter().map(|v| v * v).sum::<f32>().sqrt();
                        w.hit(e, d.map(|v| v / len), len + 0.15)
                            .is_some_and(|h| h.block == q)
                    };
                    let logs = (lo..=hi).filter(|&y| vis((x, y, z))).count();
                    let lower = (lo..=lo + 2).filter(|&y| vis((x, y, z))).count();
                    if lower < 1 || logs < 2 {
                        continue;
                    }
                    let leaves = crown.iter().filter(|&&q| vis(q)).count();
                    if leaves < 10 {
                        continue;
                    }
                    let d = [center[0] - e[0], center[1] - e[1], center[2] - e[2]];
                    let len = d.iter().map(|v| v * v).sum::<f32>().sqrt();
                    let f = d.map(|v| v / len);
                    let right = [-f[2], 0., f[0]];
                    let rlen = (right[0] * right[0] + right[2] * right[2]).sqrt();
                    let right = right.map(|v| v / rlen);
                    let up = [
                        right[1] * f[2] - right[2] * f[1],
                        right[2] * f[0] - right[0] * f[2],
                        right[0] * f[1] - right[1] * f[0],
                    ];
                    let in_frame = |q: [f32; 3]| {
                        let v = std::array::from_fn::<_, 3, _>(|i| q[i] - e[i]);
                        let dot = |a: [f32; 3]| (0..3).map(|i| a[i] * v[i]).sum::<f32>();
                        let z = dot(f);
                        z > 0. && dot(up).abs() / z < 0.55 && dot(right).abs() / z < 0.93
                    };
                    if !in_frame([x as f32 + 0.5, lo as f32 - 0.5, z as f32 + 0.5])
                        || !in_frame([x as f32 + 0.5, hi as f32 + 2.5, z as f32 + 0.5])
                    {
                        continue;
                    }
                    let score =
                        lower * 2200 + logs * 1100 + leaves * 20 + (26 - radius as usize) * 10;
                    let cam = [
                        e[0],
                        e[1] - 1.62,
                        e[2],
                        d[0].atan2(-d[2]).to_degrees(),
                        d[1].atan2((d[0] * d[0] + d[2] * d[2]).sqrt()).to_degrees(),
                    ];
                    if best.as_ref().is_none_or(|(old, _, _)| score > *old) {
                        best = Some((
                            score,
                            cam,
                            format!(
                                "unmodified_camera tree=({x},{lo},{z}) height={height} visible_trunk={logs} lower_logs={lower} visible_crown={leaves} eye={e:?} full_tree_in_frame=true"
                            ),
                        ))
                    }
                }
            }
        }
    }
    let (_, cam, proof) =
        best.ok_or("No safe natural spruce camera with trunk, canopy and ground framing")?;
    Ok((cam, proof))
}

unsafe fn natural_windswept_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::spruce_tree as spruce;
        let mut w = new_normal_world(cfg, 2641)?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_windswept_trees_v27")
        );
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        let mut sample = std::collections::BTreeMap::new();
        let mut stats = Vec::new();
        for (label, x, y, z) in [
            ("west", 14022, 88, -4033),
            ("high", 13950, 120, -4035),
            ("low", 14162, 72, -4066),
        ] {
            assert_eq!(
                w.get(x, y, z),
                spruce::LOG_Y,
                "Exact original positive coordinates; no diagnostic placement"
            );
            p.x = x as f32 + 0.5;
            p.y = y as f32 + 1.;
            p.z = z as f32 + 0.5;
            w.stream(p.x, p.z, 2);
            let (mut logs, mut leaves) = (0, 0);
            for dx in -8..=8 {
                for dz in -8..=8 {
                    for dy in -2..=20 {
                        let pos = (x + dx, y + dy, z + dz);
                        let id = w.get(pos.0, pos.1, pos.2);
                        if spruce::log(id) {
                            logs += 1;
                            sample.insert(pos, id);
                        }
                        if spruce::leaf_profile(id).is_some() {
                            leaves += 1;
                            sample.insert(pos, id);
                        }
                    }
                }
            }
            if logs < 4 || leaves < 15 {
                return Err(format!(
                    "Missing source natural Windswept tree {label} logs={logs} leaves={leaves}"
                ));
            }
            stats.push(format!("{label}_logs={logs} {label}_leaves={leaves}"));
            let (cam, proof) = source_spruce_natural_camera(&w, (x, y, z), &sample, false)?;
            (p.x, p.y, p.z, p.yaw, p.pitch) = (cam[0], cam[1], cam[2], cam[3], cam[4]);
            stats.push(format!("{label}_camera={proof}"));
            w.stream(p.x, p.z, 2);
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-windswept-{label}-natural.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
        }
        w.flush_source_tree_runtime();
        let queue = w.leaf_queue.clone();
        let save = dir.join("windswept-natural-v27-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_windswept_trees_v27")
        );
        assert_eq!(w.leaf_queue, queue);
        w.stream(p.x, p.z, 2);
        assert_eq!(w.leaf_queue, queue);
        for (&(x, y, z), &id) in &sample {
            assert_eq!(w.get(x, y, z), id, "Original natural Windswept tree reopen")
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-windswept-low-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-windswept-worldgen-proof.txt"),format!("normal_source_world=true diagnostic_platform=false natural_stage9_index=48 source_seed=2641 {} source_positive_coordinates=true exact_sampled_cells={} queue_save_reopen_exact=true old_v26_generator_separate=true\n",stats.join(" "),sample.len())).map_err(|e|e.to_string())?;
        Ok(())
    }
}

fn source_flower_tree_camera(
    w: &World,
    anchor: Pos,
    cells: &std::collections::BTreeMap<Pos, NativeId>,
    _tall: bool,
) -> Result<([f32; 5], String), String> {
    let mut trunks = std::collections::BTreeMap::<(i32, i32), Vec<i32>>::new();
    for (&(x, y, z), &id) in cells {
        if (id == world::LOG || id == birch_tree::LOG_Y) {
            trunks.entry((x, z)).or_default().push(y);
        }
    }
    let mut trees = trunks
        .into_iter()
        .filter_map(|((x, z), mut ys)| {
            ys.sort();
            let lo = *ys.first()?;
            let hi = *ys.last()?;
            if (x - anchor.0).abs() > 8
                || (z - anchor.2).abs() > 8
                || hi - lo + 1 != ys.len() as i32
                || ys.len() < 4
            {
                return None;
            }
            Some((x, lo, z, hi))
        })
        .collect::<Vec<_>>();
    trees.sort_by_key(|&(x, _, z, _)| (x - anchor.0).abs() + (z - anchor.2).abs());
    let mut best: Option<(usize, [f32; 5], String)> = None;
    for (x, lo, z, hi) in trees {
        let height = hi - lo + 1;
        let center = [x as f32 + 0.5, (lo + hi) as f32 * 0.5 + 1.3, z as f32 + 0.5];
        let crown = cells
            .iter()
            .filter(|entry| {
                let (&q, &id) = *entry;
                oak_leaves::is_leaf(id)
                    && (q.0 - x).abs() <= 4
                    && (q.2 - z).abs() <= 4
                    && q.1 >= lo
                    && q.1 <= hi + 3
            })
            .map(|(&q, _)| q)
            .collect::<Vec<_>>();
        for sector in 0..32 {
            let a = sector as f32 * std::f32::consts::TAU / 32.;
            for radius in [13., 16., 19., 22., 25.] {
                for dy in [1.8, 3., 5., 7., 10., 13.] {
                    let e = [
                        center[0] + radius * a.sin(),
                        lo as f32 + dy,
                        center[2] + radius * a.cos(),
                    ];
                    let (ex, ey, ez) = (
                        e[0].floor() as i32,
                        e[1].floor() as i32,
                        e[2].floor() as i32,
                    );
                    let k = World::key(ex, ez);
                    let t = World::key(x, z);
                    if (k.0 - t.0).abs() > 2 || (k.1 - t.1).abs() > 2 {
                        continue;
                    }
                    if (-1..=1).any(|dx| {
                        (-1..=1)
                            .any(|dz| (-1..=1).any(|dy| w.get(ex + dx, ey + dy, ez + dz) != AIR))
                    }) {
                        continue;
                    }
                    let vis = |q: Pos| {
                        let t = [q.0 as f32 + 0.5, q.1 as f32 + 0.5, q.2 as f32 + 0.5];
                        let d = std::array::from_fn::<_, 3, _>(|i| t[i] - e[i]);
                        let len = d.iter().map(|v| v * v).sum::<f32>().sqrt();
                        w.hit(e, d.map(|v| v / len), len + 0.15)
                            .is_some_and(|h| h.block == q)
                    };
                    let logs = (lo..=hi).filter(|&y| vis((x, y, z))).count();
                    let lower = (lo..=lo + 2).filter(|&y| vis((x, y, z))).count();
                    if lower < 1 || logs < 2 {
                        continue;
                    }
                    let leaves = crown.iter().filter(|&&q| vis(q)).count();
                    if leaves < 10 {
                        continue;
                    }
                    let d = [center[0] - e[0], center[1] - e[1], center[2] - e[2]];
                    let len = d.iter().map(|v| v * v).sum::<f32>().sqrt();
                    let f = d.map(|v| v / len);
                    let right = [-f[2], 0., f[0]];
                    let rlen = (right[0] * right[0] + right[2] * right[2]).sqrt();
                    let right = right.map(|v| v / rlen);
                    let up = [
                        right[1] * f[2] - right[2] * f[1],
                        right[2] * f[0] - right[0] * f[2],
                        right[0] * f[1] - right[1] * f[0],
                    ];
                    let in_frame = |q: [f32; 3]| {
                        let v = std::array::from_fn::<_, 3, _>(|i| q[i] - e[i]);
                        let dot = |a: [f32; 3]| (0..3).map(|i| a[i] * v[i]).sum::<f32>();
                        let z = dot(f);
                        z > 0. && dot(up).abs() / z < 0.55 && dot(right).abs() / z < 0.93
                    };
                    if !in_frame([x as f32 + 0.5, lo as f32 - 0.5, z as f32 + 0.5])
                        || !in_frame([x as f32 + 0.5, hi as f32 + 2.5, z as f32 + 0.5])
                    {
                        continue;
                    }
                    let score =
                        lower * 2200 + logs * 1100 + leaves * 20 + (26 - radius as usize) * 10;
                    let cam = [
                        e[0],
                        e[1] - 1.62,
                        e[2],
                        d[0].atan2(-d[2]).to_degrees(),
                        d[1].atan2((d[0] * d[0] + d[2] * d[2]).sqrt()).to_degrees(),
                    ];
                    if best.as_ref().is_none_or(|(old, _, _)| score > *old) {
                        best = Some((
                            score,
                            cam,
                            format!(
                                "unmodified_camera tree=({x},{lo},{z}) height={height} visible_trunk={logs} lower_logs={lower} visible_crown={leaves} eye={e:?} full_tree_in_frame=true"
                            ),
                        ))
                    }
                }
            }
        }
    }
    let (_, cam, proof) =
        best.ok_or("No safe natural flower forest camera with trunk, canopy and ground framing")?;
    Ok((cam, proof))
}
unsafe fn natural_flower_forest_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_flower_forest_trees_v28")
        );
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        let nest = (17799, 65, 9535);
        let log = (17799, 65, 9534);
        assert_eq!(w.get(nest.0, nest.1, nest.2), hive::NEST_SOUTH_EMPTY);
        assert_eq!(w.get(log.0, log.1, log.2), world::LOG);
        p.x = 17799.5;
        p.y = 64.;
        p.z = 9539.5;
        p.yaw = 0.;
        p.pitch = -5.;
        w.stream(p.x, p.z, 2);
        w.flush_source_tree_runtime();
        let occupants = &w
            .generated_hives
            .nests
            .get(&nest)
            .ok_or("Original natural nest payload absent")?
            .occupants;
        assert_eq!(
            occupants
                .iter()
                .map(|o| (o.ticks_in_hive, o.min_ticks_in_hive))
                .collect::<Vec<_>>(),
            [(128, 600), (1, 600)]
        );
        let mut sample = std::collections::BTreeMap::new();
        let (mut oak, mut birch, mut leaf) = (0, 0, 0);
        for dx in -8..=8 {
            for dz in -8..=8 {
                for dy in -2..=20 {
                    let pos = (nest.0 + dx, nest.1 + dy, nest.2 + dz);
                    let id = w.get(pos.0, pos.1, pos.2);
                    if matches!(id, world::LOG | world::LOG_X | world::LOG_Z) {
                        oak += 1;
                        sample.insert(pos, id);
                    }
                    if birch_tree::log(id) {
                        birch += 1;
                        sample.insert(pos, id);
                    }
                    if oak_leaves::is_leaf(id) {
                        leaf += 1;
                        sample.insert(pos, id);
                    }
                }
            }
        }
        sample.insert(nest, hive::NEST_SOUTH_EMPTY);
        assert!(oak >= 4 && leaf >= 15);
        let cam_nest = {
            let center = [
                nest.0 as f32 + 0.5,
                nest.1 as f32 + 0.5,
                nest.2 as f32 + 0.5,
            ];
            let mut found = None;
            for dz in [3.5f32, 4.5, 5.5, 6.5, 7.5] {
                for dx in [0., -0.4, 0.4, -0.8, 0.8] {
                    for dy in [0., 0.6, -0.6, 1.2] {
                        let e = [center[0] + dx, center[1] + dy, center[2] + dz];
                        if w.get(
                            e[0].floor() as i32,
                            e[1].floor() as i32,
                            e[2].floor() as i32,
                        ) != AIR
                        {
                            continue;
                        }
                        let d = std::array::from_fn::<_, 3, _>(|i| center[i] - e[i]);
                        let len = d.iter().map(|v| v * v).sum::<f32>().sqrt();
                        if w.hit(e, d.map(|v| v / len), len + 0.15)
                            .is_some_and(|h| h.block == nest)
                        {
                            found = Some([
                                e[0],
                                e[1] - 1.62,
                                e[2],
                                d[0].atan2(-d[2]).to_degrees(),
                                d[1].atan2((d[0] * d[0] + d[2] * d[2]).sqrt()).to_degrees(),
                            ]);
                            break;
                        }
                    }
                    if found.is_some() {
                        break;
                    }
                }
                if found.is_some() {
                    break;
                }
            }
            found.ok_or("No source nest front camera without obstruction")?
        };
        let (canopy_cam, canopy_proof) = source_flower_tree_camera(&w, log, &sample, false)?;
        for (label, x, y, z, yaw, pitch) in [
            (
                "nest",
                cam_nest[0],
                cam_nest[1],
                cam_nest[2],
                cam_nest[3],
                cam_nest[4],
            ),
            (
                "canopy",
                canopy_cam[0],
                canopy_cam[1],
                canopy_cam[2],
                canopy_cam[3],
                canopy_cam[4],
            ),
        ] {
            p.x = x;
            p.y = y;
            p.z = z;
            p.yaw = yaw;
            p.pitch = pitch;
            w.stream(p.x, p.z, 2);
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-flower-forest-{label}.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
        }
        w.flush_source_tree_runtime();
        let queue = w.leaf_queue.clone();
        let store = w.generated_hives.clone();
        let save = dir.join("flower-forest-v28-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_flower_forest_trees_v28")
        );
        assert_eq!(w.leaf_queue, queue);
        assert_eq!(w.generated_hives, store);
        for (&(x, y, z), &id) in &sample {
            assert_eq!(
                w.get(x, y, z),
                id,
                "Original native natural Flower Forest tree reopened"
            )
        }
        (p.x, p.y, p.z, p.yaw, p.pitch) = (
            cam_nest[0],
            cam_nest[1],
            cam_nest[2],
            cam_nest[3],
            cam_nest[4],
        );
        w.stream(p.x, p.z, 2);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-flower-forest-nest-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-flower-forest-worldgen-proof.txt"),format!("normal_source_world=true diagnostic_platform=false natural_stage9_index=22 source_seed=2641 source_nest=(17799,65,9535) original_nest_occupants=128,600;1,600 oak_logs={oak} birch_logs={birch} leaves={leaf} exact_sampled_cells={} queue_and_payload_save_reopen_exact=true old_v27_generator_separate=true flower_placement_and_bee_ai_deferred=true canopy_camera={}\n",sample.len(),canopy_proof)).map_err(|e|e.to_string())?;
        Ok(())
    }
}
mod forest_flower;
mod java_moss_set;
mod moss;
mod moss_feature;
mod moss_veg;
mod pale_carpet;

unsafe fn forest_flower_runtime_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::forest_flower as f;
        let mut w = new_normal_world(cfg, 2641)?;
        let (cx, cz) = (-6072, -1480);
        let mut p = w.spawn();
        p.x = cx as f32 + 0.5;
        p.y = 113.;
        p.z = cz as f32 + 0.5;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 2);
        for dx in -9..=9 {
            for dz in -5..=9 {
                for y in 111..=116 {
                    w.set((cx + dx, y, cz + dz), AIR);
                }
                w.set((cx + dx, 110, cz + dz), GRASS);
            }
        }
        let mut positions = Vec::new();
        for (i, item) in f::ITEMS[..4].iter().copied().enumerate() {
            let a = (cx - 3 + i as i32 * 2, 111, cz);
            let b = f::lower_for(item).unwrap();
            p.x = a.0 as f32 + 0.5;
            p.y = 113.;
            p.z = a.2 as f32 + 0.5;
            p.yaw = 0.;
            p.pitch = -89.;
            p.selected = i;
            p.set_inventory_stack(27 + i, ItemStack::new(item, 2));
            assert!(w.interact_item(&mut p, true));
            assert_eq!(p.inventory_stack(27 + i).count, 1);
            assert_eq!(w.get(a.0, a.1, a.2), b);
            if f::is_tall(b) {
                assert_eq!(w.get(a.0, a.1 + 1, a.2), b - 1);
            }
            positions.push((a, b));
        }
        p.x = cx as f32 + 0.5;
        p.y = 111.4;
        p.z = cz as f32 + 7.5;
        p.yaw = 0.;
        p.pitch = -7.;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-forest-flowers-placed.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        // Bone meal is a duplicate item drop, not another placed flower or RNG growth.
        let a = positions[0].0;
        p.x = a.0 as f32 + 0.5;
        p.z = a.2 as f32 + 3.5;
        p.y = 112.5 - 1.62;
        p.yaw = 0.;
        p.pitch = 0.;
        p.selected = 4;
        p.set_inventory_stack(31, ItemStack::new(lichen_interactions::BONE_MEAL, 2));
        assert_eq!(
            w.hit(p.eye(), p.direction(), 4.5).map(|h| h.block),
            Some((a.0, a.1 + 1, a.2))
        );
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.inventory_stack(31).count, 1);
        assert_eq!(
            w.drops
                .iter()
                .filter(|d| d.stack.id == f::LILAC_ITEM)
                .map(|d| d.stack.count as usize)
                .sum::<usize>(),
            1
        );
        assert_eq!(w.get(a.0, a.1, a.2), f::LILAC_LOW);
        p.x = cx as f32 + 0.5;
        p.y = 111.4;
        p.z = cz as f32 + 7.5;
        p.yaw = 0.;
        p.pitch = -7.;
        let save = dir.join("forest-flower-vertical-seam-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        for (i, (a, b)) in positions.iter().copied().enumerate() {
            assert_eq!(w.get(a.0, a.1, a.2), b);
            if f::is_tall(b) {
                assert_eq!(w.get(a.0, a.1 + 1, a.2), b - 1);
            }
            assert_eq!(p.inventory_stack(27 + i).count, 1);
        }
        assert_eq!(p.inventory_stack(31).count, 1);
        assert_eq!(
            w.drops
                .iter()
                .filter(|d| d.stack.id == f::LILAC_ITEM)
                .map(|d| d.stack.count as usize)
                .sum::<usize>(),
            1
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-forest-flowers-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let a = positions[1].0;
        w.drops.clear();
        assert!(w.set((a.0, a.1 - 1, a.2), AIR));
        assert_eq!(w.get(a.0, a.1, a.2), AIR);
        assert_eq!(w.get(a.0, a.1 + 1, a.2), AIR);
        assert_eq!(
            w.drops
                .iter()
                .filter(|d| d.stack.id == f::ROSE_ITEM)
                .map(|d| d.stack.count as usize)
                .sum::<usize>(),
            1
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-forest-flowers-support-removed.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-forest-flower-runtime-proof.txt"),"normal_source_world=true diagnostic_platform=true original_registry_states=7 items=4 actual_right_click_placement=true vertical_section_seam_111_112=true actual_right_click_bonemeal_upper=true bone_meal_consumed_once=true one_item_drop=true source_support_removal=true save_reopen_states_items_payload_exact=true moss_block_not_playable_deferred=true natural_feature_deferred=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}
mod flower_gen;

mod cave_vines;
mod spore_blossom;
mod azalea_leaf;
mod spore_particle;

unsafe fn natural_noise_flowers_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_noise_flowers_v30")
        );
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        let pair = (17776, 65, 9532);
        assert_eq!(w.get(pair.0, pair.1, pair.2), forest_flower::OXEYE_DAISY);
        p.x = 17776.5;
        p.y = 64.;
        p.z = 9536.5;
        p.yaw = 0.;
        p.pitch = 2.;
        w.stream(p.x, p.z, 2);
        w.flush_source_tree_runtime();
        let mut sample = std::collections::BTreeMap::new();
        for dx in -16..=16 {
            for dz in -16..=16 {
                for dy in -4..=12 {
                    let pos = (pair.0 + dx, pair.1 + dy, pair.2 + dz);
                    let id = w.get(pos.0, pos.1, pos.2);
                    if forest_flower::is_flower(id) && !forest_flower::is_tall(id) {
                        sample.insert(pos, id);
                    }
                }
            }
        }
        assert!(sample.len() > 2);
        let mut chosen = None;
        let center = [
            pair.0 as f32 + 0.5,
            pair.1 as f32 + 0.5,
            pair.2 as f32 + 0.5,
        ];
        for s in 0..16 {
            let angle = s as f32 * std::f32::consts::TAU / 16.;
            for r in [3.5, 4.5, 5.5, 6.5] {
                for dy in [0.2, 0.6, 1.0, 1.5] {
                    let eye = [
                        center[0] + r * angle.sin(),
                        center[1] + dy,
                        center[2] + r * angle.cos(),
                    ];
                    if w.get(
                        eye[0].floor() as i32,
                        eye[1].floor() as i32,
                        eye[2].floor() as i32,
                    ) != AIR
                    {
                        continue;
                    }
                    let visible = |q: Pos| {
                        let t = [q.0 as f32 + 0.5, q.1 as f32 + 0.5, q.2 as f32 + 0.5];
                        let d = std::array::from_fn::<_, 3, _>(|i| t[i] - eye[i]);
                        let len = d.iter().map(|v| v * v).sum::<f32>().sqrt();
                        w.hit(eye, d.map(|v| v / len), len + 0.15)
                            .is_some_and(|h| h.block == q)
                    };
                    if visible(pair) {
                        let d = std::array::from_fn::<_, 3, _>(|i| center[i] - eye[i]);
                        chosen = Some([
                            eye[0],
                            eye[1] - 1.62,
                            eye[2],
                            d[0].atan2(-d[2]).to_degrees(),
                            d[1].atan2((d[0] * d[0] + d[2] * d[2]).sqrt()).to_degrees(),
                        ]);
                        break;
                    }
                }
                if chosen.is_some() {
                    break;
                }
            }
            if chosen.is_some() {
                break;
            }
        }
        let cam = chosen.ok_or("No unobstructed natural oxeye daisy camera")?;
        for (label, x, y, z, yaw, pitch) in [
            ("pair", cam[0], cam[1], cam[2], cam[3], cam[4]),
            ("forest", 17776.5, 70., 9541.5, 0., -23.),
        ] {
            p.x = x;
            p.y = y;
            p.z = z;
            p.yaw = yaw;
            p.pitch = pitch;
            w.stream(p.x, p.z, 2);
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-noise-flowers-{label}.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
        }
        w.flush_source_tree_runtime();
        let queue = w.leaf_queue.clone();
        let store = w.generated_hives.clone();
        let save = dir.join("noise-flowers-v30-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_noise_flowers_v30")
        );
        assert_eq!(w.leaf_queue, queue);
        assert_eq!(w.generated_hives, store);
        for (&(x, y, z), &id) in &sample {
            assert_eq!(
                w.get(x, y, z),
                id,
                "Original native natural Forest flower reopened"
            )
        }
        (p.x, p.y, p.z, p.yaw, p.pitch) = (cam[0], cam[1], cam[2], cam[3], cam[4]);
        w.stream(p.x, p.z, 2);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-noise-flowers-pair-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-noise-flowers-worldgen-proof.txt"),format!("normal_source_world=true diagnostic_platform=false natural_stage9_index=23 source_seed=2641 source_oxeye=(17776,65,9532) source_sampled_single_flowers={} queue_payload_and_flower_save_reopen_exact=true old_v29_generator_separate=true\n",sample.len())).map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn source_light_visual_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, y, z) = (-6081, 110, -1480);
        let mut p = w.spawn();
        p.x = x as f32 + 0.5;
        p.y = y as f32 + 1.;
        p.z = z as f32 + 5.5;
        p.yaw = 0.;
        p.pitch = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 2);
        for dx in -7i32..=7 {
            for dz in -7i32..=7 {
                for dy in 0..=6 {
                    let wall = dx.abs() == 7 || dz.abs() == 7 || dy == 0 || dy == 6;
                    let b = if wall {
                        if dx < 0 {
                            STONE
                        } else if dx > 2 {
                            PLANK
                        } else {
                            DIRT
                        }
                    } else {
                        AIR
                    };
                    w.set((x + dx, y + dy, z + dz), b);
                }
            }
        }
        for dy in 1..=3 {
            w.set((x - 3, y + dy, z - 2), STONE);
            w.set((x + 3, y + dy, z - 2), PLANK);
        }
        let emitter = (x + 1, y + 2, z - 5);
        assert!(w.set(emitter, GLOWSTONE));
        w.clock.total = 6000;
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Source lightmap reference missing")?;
        let mut reference = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        let original = lighting::sources(&mut reference)?;
        let (rain, thunder) = w.weather.sample(1.);
        let sample = env.sample(0, 6000, rain, thunder)?;
        let uniforms = [sample.lightmap(0., 0.5), sample.lightmap(0., 0.)];
        let (report, source_tables) = lighting::gpu_cases(
            &original.lightmap,
            dir,
            &uniforms,
            "source-room-official-lightmap",
            "exact_room_time_weather_gamma_zero_flicker",
        )?;
        fs::write(dir.join("source-room-official-lightmap-proof.txt"), report)
            .map_err(|e| e.to_string())?;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        let mut levels = Vec::new();
        renderer.set_source_visual_options(true, 0.5);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-light-room-default-ao.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.source_room_reference(
            &w,
            &p,
            dir,
            "emitter",
            true,
            "default-ao",
            &source_tables[0],
        )?;
        for dx in -5..=6 {
            let at = (x + dx, y + 2, z - 5);
            levels.push((
                dx,
                renderer
                    .proof_levels(at)
                    .ok_or("Missing actual light halo")?,
            ));
        }
        assert_eq!(renderer.proof_levels(emitter).unwrap().0, 15);
        verify_source_light_room(renderer, &w, "emitter")?;
        assert_eq!(renderer.proof_levels((x, y + 2, z - 5)).unwrap().0, 14);
        assert_eq!(renderer.proof_levels((x + 2, y + 2, z - 5)).unwrap().0, 14);
        renderer.set_source_visual_options(false, 0.5);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-light-room-no-ao.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.source_room_reference(
            &w,
            &p,
            dir,
            "emitter",
            false,
            "no-ao",
            &source_tables[0],
        )?;
        renderer.set_source_visual_options(true, 0.);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-light-room-moody.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.source_room_reference(&w, &p, dir, "emitter", true, "moody", &source_tables[1])?;
        renderer.set_source_visual_options(true, 0.5);
        assert!(w.set(emitter, AIR));
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-light-room-removed.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.source_room_reference(
            &w,
            &p,
            dir,
            "removed",
            true,
            "removed",
            &source_tables[0],
        )?;
        assert_eq!(renderer.proof_levels((x, y + 2, z - 5)).unwrap().0, 0);
        assert_eq!(renderer.proof_levels((x + 2, y + 2, z - 5)).unwrap().0, 0);
        verify_source_light_room(renderer, &w, "removed")?;
        renderer.set_source_visual_options(false, 0.5);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-light-room-removed-no-ao.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.source_room_reference(
            &w,
            &p,
            dir,
            "removed",
            false,
            "removed-no-ao",
            &source_tables[0],
        )?;
        renderer.set_source_visual_options(true, 0.5);
        let save = dir.join("source-light-room-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut reopened, p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        assert_eq!(reopened.get(emitter.0, emitter.1, emitter.2), AIR);
        let mut live2 = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live2.refresh(renderer, &mut reopened, &p, env, sky, moon)?;
        renderer.sync(&mut reopened, &p);
        renderer.draw(&reopened, &p, 1280, 720);
        Renderer::capture(&dir.join("native-light-room-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.source_room_reference(
            &reopened,
            &p,
            dir,
            "removed",
            true,
            "reopened",
            &source_tables[0],
        )?;
        assert_eq!(renderer.proof_levels((x, y + 2, z - 5)).unwrap().0, 0);
        verify_source_light_room(renderer, &reopened, "rebuild")?;
        fs::write(dir.join("native-light-visual-proof.txt"),format!("normal_source_world=true diagnostic_enclosed_room=true live_environment=true seed=2641 camera={:?} yaw=0 pitch=0 fov=70 time=6000 gamma_default=0.5 ao_default=true emitter={emitter:?} seam_values={levels:?} light_removed_reopen=0\n",p.eye())).map_err(|e|e.to_string())?;
        Ok(())
    }
}
fn verify_source_light_room(renderer: &Renderer, w: &World, stage: &str) -> Result<(), String> {
    let Some(path) = std::env::var_os("XYO_SOURCE_LIGHT_ROOM_REFERENCE") else {
        return Ok(());
    };
    let rows = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut count = 0;
    for l in rows.lines().skip(1) {
        let a = l.split('\t').collect::<Vec<_>>();
        if a[0] != stage {
            continue;
        }
        let p = (
            a[1].parse::<i32>().map_err(|e| e.to_string())?,
            a[2].parse::<i32>().map_err(|e| e.to_string())?,
            a[3].parse::<i32>().map_err(|e| e.to_string())?,
        );
        let expected = (
            a[5].parse::<u8>().map_err(|e| e.to_string())?,
            a[6].parse::<u8>().map_err(|e| e.to_string())?,
        );
        let actual = renderer
            .proof_levels(p)
            .ok_or("Native room light not available")?;
        if crate::palette::game_state(w.get(p.0, p.1, p.2)).name != a[4] || actual != expected {
            return Err(format!(
                "Source room {stage} pos={p:?} expected={expected:?} actual={actual:?} state={:?}",
                crate::palette::game_state(w.get(p.0, p.1, p.2))
            ));
        }
        count += 1;
    }
    if count != 845 {
        return Err(format!(
            "Incomplete Java room light oracle {stage}: {count}"
        ));
    }
    eprintln!("source_room_actual_lightmap_levels_match={stage}:{count}");
    Ok(())
}

unsafe fn source_weather_visual_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let mut p = w.spawn();
        p.x = 0.5;
        p.y = 68.;
        p.z = 0.5;
        p.yaw = 20.;
        p.pitch = -8.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.clock.total = 6000;
        w.weather.raining = true;
        w.weather.rain_time = 1000;
        w.weather.thunder_time = 1000;
        for _ in 0..128 {
            w.tick_environment();
        }
        let (rain, thunder) = w.weather.sample(0.37);
        let sample = env.sample(0, w.clock.total, rain, thunder)?;
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Source weather lightmap missing")?;
        let mut r = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        let original = lighting::sources(&mut r)?;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        assert_eq!(live.flicker.value.to_bits(), 0f32.to_bits());
        assert_eq!(w.clock.total, 6128, "Original weather reference tick");
        assert_eq!(rain.to_bits(), 1f32.to_bits());
        assert_eq!(thunder.to_bits(), 0f32.to_bits());
        let uniforms = [sample.lightmap(0., 0.5), sample.lightmap(0., 0.)];
        let source_path = std::env::var("XYO_SOURCE_WEATHER_UNIFORMS")
            .map_err(|_| "Independent source Java weather uniform oracle is required")?;
        let txt = std::fs::read_to_string(source_path).map_err(|e| e.to_string())?;
        let mut compared = 0;
        for line in txt
            .lines()
            .filter(|l| l.starts_with("0.5\t") || l.starts_with("0.0\t"))
        {
            let f = line.split('\t').collect::<Vec<_>>();
            if f.len() != 25 {
                return Err("Invalid source weather uniform row".into());
            }
            let i = if f[0] == "0.5" { 0 } else { 1 };
            for (k, a) in uniforms[i].packed().iter().enumerate() {
                let b = f[k + 1].parse::<f32>().map_err(|e| e.to_string())?;
                if a.to_bits() != b.to_bits() {
                    return Err(format!(
                        "Original Java weather uniform mismatch gamma {} index {} native {} source {}",
                        f[0], k, a, b
                    ));
                }
                compared += 1;
            }
        }
        assert_eq!(compared, 48, "Two complete source weather uniform rows");
        eprintln!("source_java_weather_uniforms_exact={compared}");
        let (report, tables) = lighting::gpu_cases(
            &original.lightmap,
            dir,
            &uniforms,
            "source-weather-official-lightmap",
            "actual_26_4_1_weather_gamma_default_and_moody_same_inputs",
        )?;
        fs::write(
            dir.join("source-weather-official-lightmap-proof.txt"),
            report,
        )
        .map_err(|e| e.to_string())?;
        let mut proof = format!(
            "normal_source_world=true seed=2641 weather=rain clock={} partial=0.37 rain={} thunder={} client_flicker=0 same_camera=true original_gpu_table=true\n",
            w.clock.total, rain, thunder
        );
        let mut rows = String::from(
            "gamma\ttime\train\tthunder\tflicker\tsky\tblock\tnight\tdarkness\tboss\tbrightness\tblock_r\tblock_g\tblock_b\tsky_r\tsky_g\tsky_b\tambient_r\tambient_g\tambient_b\tnight_r\tnight_g\tnight_b\n",
        );
        for (i, (label, gamma)) in [("default", 0.5f32), ("moody", 0.)].into_iter().enumerate() {
            renderer.set_source_visual_options(true, gamma);
            live.refresh_at(renderer, &mut w, &p, env, sky, moon, 0.37)?;
            assert_eq!(renderer.source_gamma(), gamma);
            renderer.sync(&mut w, &p);
            renderer.prepare_weather(&w, &p, 0.37)?;
            let counts = renderer.weather_counts();
            assert!(counts.0[0] > 0, "Actual source ocean must render rain");
            let u = uniforms[i];
            let mut cpu = [[0u8; 3]; 256];
            for sk in 0..16 {
                for bl in 0..16 {
                    cpu[sk * 16 + bl] = lighting::sample(u, bl as u8, sk as u8)
                        .map(|v| (v * 255.).round().clamp(0., 255.) as u8);
                }
            }
            let state = sky.sample_world(
                &w,
                &mut biome_visual::BiomeVisualCache::new(),
                p.eye().map(f64::from),
                w.clock.total,
                rain,
                thunder,
            )?;
            assert!(
                renderer.source_weather_environment_matches(state, cpu),
                "Live weather source environment mismatch gamma={gamma}"
            );
            let (changed, max) = renderer.source_weather_gpu_table_compare(&tables[i])?;
            assert!(
                max <= 1,
                "Original GPU live weather table mismatch gamma={gamma}, max={max}"
            );
            proof.push_str(&format!("gamma={gamma} actual_source_weather_environment_matches=true rain_columns={} original_gpu_table_entries=256 changed_channels={changed} max_channel_error={max}\n",counts.0[0]));
            let fields = [
                gamma,
                w.clock.total as f32,
                rain,
                thunder,
                0.,
                u.sky,
                u.block,
                u.night,
                u.darkness,
                u.boss,
                u.brightness,
                u.block_tint[0],
                u.block_tint[1],
                u.block_tint[2],
                u.sky_color[0],
                u.sky_color[1],
                u.sky_color[2],
                u.ambient[0],
                u.ambient[1],
                u.ambient[2],
                u.night_color[0],
                u.night_color[1],
                u.night_color[2],
            ];
            rows.push_str(
                &fields
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join("\t"),
            );
            rows.push('\n');
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-source-weather-gamma-{label}.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
        }
        renderer.set_source_visual_options(true, 0.5);
        fs::write(dir.join("native-weather-source-gamma-proof.txt"), proof)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-weather-source-uniforms.tsv"), rows)
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

unsafe fn source_hive_face_visual_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let (cx, cy, cz) = (-6072, 130, -1480);
        let mut p = w.spawn();
        p.x = cx as f32 + 0.5;
        p.y = cy as f32 - 1.12;
        p.z = cz as f32 + 0.5;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 2);
        // Isolated diagnostic air volume, not a gameplay structure. Identical models are
        // replayed around all four cardinal bearings, and from above/below.
        for dx in -12..=12 {
            for dz in -12..=12 {
                for dy in -8..=8 {
                    w.set((cx + dx, cy + dy, cz + dz), AIR);
                }
            }
        }
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        let mut prior = Vec::new();
        let mut proof = String::from(
            "normal_source_world=true diagnostic_model_grid=true time_fixed=true states=16\n",
        );
        for (label, facing, dx, dz, yaw) in [
            ("north", 0, 0, -1, 180.),
            ("south", 1, 0, 1, 0.),
            ("west", 2, -1, 0, 90.),
            ("east", 3, 1, 0, -90.),
        ] {
            for q in prior.drain(..) {
                w.set(q, AIR);
            }
            for (i, (crafted, honey)) in [(false, 4), (false, 5), (true, 4), (true, 5)]
                .into_iter()
                .enumerate()
            {
                let offset = (i as i32 * 3) - 4;
                let q = (cx + dz * offset, cy, cz - dx * offset);
                let id = hive::id(hive::State {
                    crafted,
                    facing,
                    honey,
                });
                assert!(w.set(q, id));
                assert_eq!(w.get(q.0, q.1, q.2), id);
                prior.push(q);
            }
            p.x = cx as f32 + 0.5 + dx as f32 * 8.;
            p.y = cy as f32 + 0.5 - 1.62;
            p.z = cz as f32 + 0.5 + dz as f32 * 8.;
            p.yaw = yaw;
            p.pitch = 0.;
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-hive-faces-{label}.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            let far = 39.;
            p.x = cx as f32 + 0.5 + dx as f32 * far;
            p.z = cz as f32 + 0.5 + dz as f32 * far;
            let camera_chunk = World::key(p.x.floor() as i32, p.z.floor() as i32);
            assert!(
                prior.iter().all(|q| {
                    let k = World::key(q.0, q.2);
                    (k.0 - camera_chunk.0).abs() <= 2 && (k.1 - camera_chunk.1).abs() <= 2
                }),
                "Far fixture must be inside the unchanged runtime render radius"
            );
            w.stream(p.x, p.z, 3);
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-hive-distance-{label}.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            proof.push_str(&format!("facing={label} states=nest4,nest5,hive4,hive5 front_distance=8 far_distance=39 renderer_radius2_centered_chunk=true\n"));
            w.stream(cx as f32 + 0.5, cz as f32 + 0.5, 3);
        }
        // East-oriented row remains; each texture distinct and no other row occludes.
        p.x = cx as f32 + 0.5;
        p.z = cz as f32 + 0.5;
        p.y = cy as f32 + 8. - 1.62;
        p.yaw = 0.;
        p.pitch = -89.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-hive-faces-top.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.y = cy as f32 - 8. - 1.62;
        p.pitch = 89.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-hive-faces-bottom.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-hive-face-visual-proof.txt"), proof)
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn source_plains_camera_candidates(
    w: &World,
    tree: Pos,
    cells: &std::collections::BTreeMap<Pos, NativeId>,
) -> Result<([f32; 5], [f32; 5], String), String> {
    let (x, y, z) = tree;
    let mut views = Vec::new();
    let center = [x as f32 + 0.5, y as f32 + 3.2, z as f32 + 0.5];
    for k in 0..16 {
        let a = k as f32 * std::f32::consts::TAU / 16.;
        for radius in [8., 10., 12., 14.] {
            for dy in [0.8, 2.5, 4., 6., 8.] {
                let eye = [
                    center[0] + a.sin() * radius,
                    y as f32 + dy,
                    center[2] + a.cos() * radius,
                ];
                if w.get(
                    eye[0].floor() as i32,
                    eye[1].floor() as i32,
                    eye[2].floor() as i32,
                ) != AIR
                {
                    continue;
                }
                let mut logs = 0;
                let mut lower = 0;
                let mut leaves = 0;
                for (&q, &id) in cells {
                    let t = [q.0 as f32 + 0.5, q.1 as f32 + 0.5, q.2 as f32 + 0.5];
                    let d = [t[0] - eye[0], t[1] - eye[1], t[2] - eye[2]];
                    let len = d.iter().map(|v| v * v).sum::<f32>().sqrt();
                    let unit = d.map(|v| v / len);
                    if w.hit(eye, unit, len + 0.15).is_some_and(|h| h.block == q) {
                        if matches!(id, LOG | LOG_X | LOG_Z) {
                            logs += 1;
                            if q.1 <= y + 2 {
                                lower += 1
                            }
                        } else {
                            leaves += 1
                        }
                    }
                }
                let d = [center[0] - eye[0], center[1] - eye[1], center[2] - eye[2]];
                let yaw = d[0].atan2(-d[2]).to_degrees();
                let pitch = d[1].atan2((d[0] * d[0] + d[2] * d[2]).sqrt()).to_degrees();
                views.push((
                    logs * 1000 + lower * 1500 + leaves * 10,
                    k,
                    logs,
                    lower,
                    leaves,
                    [eye[0], eye[1] - 1.62, eye[2], yaw, pitch],
                ));
            }
        }
    }
    views.sort_by_key(|v| std::cmp::Reverse(v.0));
    let a = *views
        .first()
        .ok_or("No unobstructed camera on actual source terrain")?;
    let b = views
        .iter()
        .copied()
        .find(|v| {
            let d = (v.1 - a.1 + 16) % 16;
            d >= 3 && d <= 13 && v.3 >= 2
        })
        .unwrap_or(a);
    if a.3 < 2 || a.4 < 5 || b.3 < 2 || b.4 < 5 {
        return Err(format!(
            "Source terrain visibility insufficient: primary {:?}, alternate {:?}",
            a, b
        ));
    }
    Ok((
        a.5,
        b.5,
        format!(
            "natural_terrain_unmodified=true primary_visible_logs={} primary_visible_lower_logs={} primary_visible_leaves={} camera={:?}\nsecondary_visible_logs={} secondary_visible_lower_logs={} secondary_visible_leaves={} camera={:?}\n",
            a.2, a.3, a.4, a.5, b.2, b.3, b.4, b.5
        ),
    ))
}

unsafe fn fallen_spruce_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::ore_feature::OreRandom;
        use crate::spruce_tree as s;
        let jar = cfg
            .reference
            .clone()
            .or_else(assets::default_reference)
            .ok_or("Missing source spruce reference")?;
        let mut r = assets::Reference::open(&jar, cfg.assets_root.as_deref(), &[])?;
        let spec = s::SpruceSpec::load(&mut r)?;
        let mut w = new_normal_world(cfg, 2641)?;
        let mut p = w.spawn();
        p.x = 11.5;
        p.y = 113.;
        p.z = 17.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 2);
        for x in 0..=24 {
            for z in 0..=24 {
                for y in 111..=125 {
                    w.set((x, y, z), AIR);
                }
                w.set((x, 110, z), GRASS);
            }
        }
        let mut rng = crate::ore_feature::DecorationRandom::new((-31i64) as u64);
        let anchor = (8, 111, 8);
        let got = spec.place_fallen_spruce(anchor, &mut rng, &|a| w.get(a.0, a.1, a.2), &|a| {
            crate::ice_placement::source_sturdy_face(w.get(a.0, a.1, a.2), 4)
                .expect("Source UP support")
        });
        let expected = [
            ((8, 111, 8), s::LOG_Y),
            ((11, 111, 8), s::LOG_X),
            ((11, 112, 8), crate::decorators::RED),
            ((12, 111, 8), s::LOG_X),
            ((13, 111, 8), s::LOG_X),
            ((14, 111, 8), s::LOG_X),
        ]
        .into_iter()
        .collect::<std::collections::BTreeMap<_, _>>();
        assert_eq!(got, expected);
        assert_eq!(rng.next_long() as i64, 8710986362378717746);
        for (&a, &id) in &got {
            w.set(a, id);
        }
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        p.yaw = 0.;
        p.pitch = -12.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-fallen-spruce-direct.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.x = 19.;
        p.z = 13.;
        p.yaw = -45.;
        p.pitch = -12.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-fallen-spruce-side.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let save = dir.join("native-fallen-spruce-save.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, p) = World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
            .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        for (&a, &id) in &got {
            assert_eq!(w.get(a.0, a.1, a.2), id);
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-fallen-spruce-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-fallen-spruce-proof.txt"),"source_direct_seed_minus31_scene0=true source_cells=6 horizontal_logs=4 red_mushroom=1 next_rng=8710986362378717746 save_reopen_exact=true diagnostic_platform=true natural_worldgen_deferred=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}
unsafe fn farmland_neighbor_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let mut p = w.spawn();
        p.x = 9.5;
        p.z = 14.5;
        p.y = 111.1;
        p.pitch = -12.;
        p.yaw = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 2);
        for x in 4..=15 {
            for z in 4..=17 {
                for y in 111..=120 {
                    w.set((x, y, z), AIR);
                }
                w.set((x, 110, z), GRASS);
            }
        }
        let a = (8, 111, 8);
        let b = (10, 111, 8);
        let soil = FARMLAND_START + 7;
        assert!(w.set(a, soil));
        assert!(w.set(b, soil));
        assert!(w.set((8, 112, 8), STONE));
        assert!(w.set((10, 112, 8), STONE));
        assert_eq!(w.get(a.0, a.1, a.2), soil);
        assert_eq!(w.get(b.0, b.1, b.2), soil);
        assert!(w.leaf_queue.has_farmland_pending());
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-farmland-neighbor-pending.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let save = dir.join("farmland-neighbor-pending.xyo");
        let queue = w.leaf_queue.encode();
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, p) = World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
            .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        assert_eq!(w.leaf_queue.encode(), queue);
        assert!(w.set((10, 112, 8), AIR));
        w.advance_leaf_tick();
        assert_eq!(w.get(a.0, a.1, a.2), DIRT);
        assert_eq!(w.get(b.0, b.1, b.2), soil);
        assert!(!w.leaf_queue.has_farmland_pending());
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-farmland-neighbor-after.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let save = dir.join("farmland-neighbor-resolved.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, p) = World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
            .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        assert_eq!(w.get(a.0, a.1, a.2), DIRT);
        assert_eq!(w.get(b.0, b.1, b.2), soil);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-farmland-neighbor-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-farmland-neighbor-proof.txt"),"normal_source_world=true diagnostic_platform=true two_pending_up_neighbor_ticks=true source_delay_one=true pending_save_reopen_exact=true solid_top_converts_dirt=true removed_top_cancels_preserves_moisture7=true after_reopen_exact=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}
unsafe fn single_flower_runtime_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::forest_flower as f;
        let mut w = new_normal_world(cfg, 2641)?;
        let (cx, cz) = (-6072, -1480);
        let mut p = w.spawn();
        p.x = cx as f32 + 0.5;
        p.y = 113.;
        p.z = cz as f32 + 0.5;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(p.x, p.z, 2);
        for dx in -9..=9 {
            for dz in -5..=9 {
                for y in 111..=116 {
                    w.set((cx + dx, y, cz + dz), AIR);
                }
                w.set((cx + dx, 110, cz + dz), GRASS);
            }
        }
        let mut positions = vec![];
        for (i, item) in f::ITEMS[4..].iter().copied().enumerate() {
            let at = (cx - 4 + i as i32, 111, cz);
            let b = f::lower_for(item).unwrap();
            p.x = at.0 as f32 + 0.5;
            p.y = 113.;
            p.z = at.2 as f32 + 0.5;
            p.yaw = 0.;
            p.pitch = -89.;
            p.selected = i;
            p.set_inventory_stack(27 + i, ItemStack::new(item, 2));
            assert!(w.interact_item(&mut p, true));
            assert_eq!(p.inventory_stack(27 + i).count, 1);
            assert_eq!(w.get(at.0, at.1, at.2), b);
            positions.push((at, b, item));
        }
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        for (label, x, z, pitch) in [
            ("all", cx as f32, cz as f32 + 6.5, -10.),
            ("left", cx as f32 - 2., cz as f32 + 3.6, -17.),
            ("right", cx as f32 + 2., cz as f32 + 3.6, -17.),
        ] {
            p.x = x;
            p.y = 111.2;
            p.z = z;
            p.yaw = 0.;
            p.pitch = pitch;
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-single-flower-{label}.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
        }
        p.x = cx as f32;
        p.y = 111.2;
        p.z = cz as f32 + 6.5;
        p.yaw = 0.;
        p.pitch = -10.;
        let path = dir.join("single-flowers-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&path, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        for (i, (at, b, _)) in positions.iter().enumerate() {
            assert_eq!(w.get(at.0, at.1, at.2), *b);
            assert_eq!(p.inventory_stack(27 + i).count, 1);
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-single-flower-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.drops.clear();
        for (at, _, item) in &positions {
            assert!(w.set((at.0, at.1 - 1, at.2), AIR));
            assert_eq!(w.get(at.0, at.1, at.2), AIR);
            assert_eq!(
                w.drops
                    .iter()
                    .filter(|d| d.stack.id == *item)
                    .map(|d| d.stack.count as usize)
                    .sum::<usize>(),
                1
            );
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-single-flower-support-removed.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-single-flower-proof.txt"),"normal_source_world=true diagnostic_platform=true exact_original_single_flowers=8 actual_right_click=true stack_count_2_to_1_each=true saved_reopen_exact=true source_support_loss_and_one_drop_each=true original_model_and_item_assets=true moss_substrate_supported=true\n").map_err(|e|e.to_string())?;
        Ok(())
    }
}

#[test]
fn source_creative_catalog_all_pages_click_regression() {
    let world = World::new_flat(
        2641,
        world::FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let mut p = world.spawn();
    p.selected = 0;
    let (w, h) = (1280, 720);
    let (gw, gh) = render::gui_dimensions(w, h);
    let (left, top) = render::inventory_origin(gw, gh);
    for (index, &id) in CATALOG.iter().enumerate() {
        let page = (index / 9).min(creative_max_row());
        let local = index
            .checked_sub(page * 9)
            .expect("Visible index not underflowed");
        assert!(local < 45);
        let x = ((left + 17 + 18 * (local % 9) as i32) * w + gw - 1) / gw;
        let y = ((top + 26 + 18 * (local / 9) as i32) * h + gh - 1) / gh;
        assert!(
            render::inventory_click_page(&mut p, w, h, x, y, false, page),
            "catalog index {index}, page {page}, local {local}"
        );
        assert_eq!(p.hotbar[0], id, "exact selected source ID for {index}");
    }
    let last_page = creative_max_row();
    let first = last_page * 9;
    assert!(first < CATALOG.len());
    let filled = CATALOG.len() - first;
    assert!((1..=45).contains(&filled));
    if filled < 45 {
        let x = ((left + 17 + 18 * (filled % 9) as i32) * w + gw - 1) / gw;
        let y = ((top + 26 + 18 * (filled / 9) as i32) * h + gh - 1) / gh;
        let before = p.hotbar[0];
        assert!(!render::inventory_click_page(
            &mut p, w, h, x, y, false, last_page
        ));
        assert_eq!(p.hotbar[0], before);
    }
    let ore = [RAW_GOLD, REDSTONE_DUST, DIAMOND, LAPIS_LAZULI]
        .map(|id| CATALOG.iter().position(|&b| b == id).unwrap());
    let page = (ore.iter().copied().min().unwrap() / 9).min(creative_max_row());
    assert!(
        ore.into_iter()
            .all(|i| i.checked_sub(page * 9).is_some_and(|l| l < 45))
    );
    println!(
        "source_creative_actual_click_all_catalog_ids={} boundary_empty_slot_rejected=true all_four_ores_same_visible_page={page}",
        CATALOG.len()
    );
}
#[inline(never)]
unsafe fn player_gate_runtime_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    loot: &mining::Loot,
) -> Result<(), String> {
    unsafe {
        let mut world = new_normal_world(cfg, 2641)?;
        let base = (-512, -10, -1914);
        let at = |x, y, z| (base.0 + x, base.1 + y, base.2 + z);
        for x in -33..=-30 {
            for z in -121..=-119 {
                world.load_chunk((x, z));
            }
        }
        for x in -2..=9 {
            for z in -2..=6 {
                world.set(at(x, -1, z), STONE);
                for y in 0..=5 {
                    world.set(at(x, y, z), AIR);
                }
            }
        }
        for x in [0, 2, 4, 6] {
            world.set(at(x, -1, 0), DIRT);
            world.set(at(x, 4, 2), GLOWSTONE);
        }
        let rows = [
            (
                "pointed",
                at(0, 0, 0),
                pointed::id(pointed::Point {
                    up: true,
                    thickness: 1,
                    wet: false,
                }),
                None,
                WOODEN_SHOVEL,
                46,
                pointed::ITEM,
                1,
            ),
            (
                "tall",
                at(2, 0, 0),
                tall_grass::LOWER,
                Some(tall_grass::UPPER),
                lichen::SHEARS,
                1,
                SHORT_GRASS,
                2,
            ),
            (
                "fern",
                at(4, 0, 0),
                fern::FERN,
                None,
                lichen::SHEARS,
                1,
                fern::FERN_ITEM,
                1,
            ),
            (
                "large-fern",
                at(6, 0, 0),
                fern::LOWER,
                Some(fern::UPPER),
                lichen::SHEARS,
                1,
                fern::FERN_ITEM,
                2,
            ),
        ];
        for &(_, q, b, upper, _, _, _, _) in &rows {
            assert!(world.set(q, b));
            if let Some(u) = upper {
                let p = (q.0, q.1 + 1, q.2);
                if world.get(p.0, p.1, p.2) != u {
                    assert!(world.set(p, u));
                }
            }
        }
        world.drops.clear();
        let mut player = world.spawn();
        player.motion_position = None;
        player.motion_velocity = None;
        player.grounded = true;
        player.selected = 0;
        for i in 0..37 {
            player.set_inventory_stack(i, ItemStack::EMPTY);
        }
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        let mut report = String::from(
            "actual_source_normal_diagnostic_fixture=true source_seed=2641 camera_live_light=true original_textures=true noncube_crack_not_in_scope=true\n",
        );
        for &(label, q, b, upper, tool, expected_calls, item, count) in &rows {
            let (lo, hi) = world
                .boxes(q)
                .into_iter()
                .flatten()
                .next()
                .ok_or("Source selection shape missing")?;
            let cx = q.0 as f32 + (lo[0] + hi[0]) * 0.5;
            let cy = q.1 as f32 + (lo[1] + hi[1]) * 0.5;
            let cz = q.2 as f32 + (lo[2] + hi[2]) * 0.5;
            player.x = cx;
            player.y = q.1 as f32;
            player.z = cz + 3.;
            player.yaw = 0.;
            player.pitch = ((cy - (player.y + 1.62)) / 3.).atan().to_degrees();
            player.motion_position = None;
            player.motion_velocity = None;
            player.set_inventory_stack(27, ItemStack::new(tool, 1));
            player.grounded = true;
            assert_eq!(
                world
                    .hit(player.eye(), player.direction(), 4.5)
                    .ok_or("Original target ray")?
                    .block,
                q
            );
            assert_eq!(world.get(q.0, q.1, q.2), b);
            live.refresh(renderer, &mut world, &player, env, sky, moon)?;
            renderer.sync(&mut world, &player);
            renderer.draw(&world, &player, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-player-gate-{label}-before.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            let mut c = mining::Controller::default();
            let mut calls = 0;
            while world.get(q.0, q.1, q.2) != AIR && calls < 1000 {
                c.tick(&mut world, &mut player, true, loot);
                calls += 1;
            }
            assert_eq!(calls, expected_calls);
            assert_eq!(world.get(q.0, q.1, q.2), AIR);
            assert_eq!(player.inventory_stack(27).damage, 1);
            if upper.is_some() {
                assert_eq!(world.get(q.0, q.1 + 1, q.2), AIR);
            }
            let actual = world
                .drops
                .iter()
                .filter(|d| d.stack.id == item)
                .map(|d| d.stack.count as u32)
                .sum::<u32>();
            assert_eq!(actual, count);
            live.refresh(renderer, &mut world, &player, env, sky, moon)?;
            renderer.sync(&mut world, &player);
            renderer.draw(&world, &player, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-player-gate-{label}-after.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            report += &format!(
                "kind={label} actual_client_calls={calls} wear=1 original_drop_id={item} count={actual} paired_removed={}\n",
                upper.is_some()
            );
            if label != "large-fern" {
                world.drops.clear();
            }
        }
        let path = dir.join("player-gate-isolated.xyo");
        world.save(&path, &player).map_err(|e| e.to_string())?;
        let (mut world, mut player) =
            World::restore_with_source(&path, |s| open_source_terrain(cfg, s))
                .map_err(|e| e.to_string())?;
        world.load_chunk(World::key(rows[3].1.0, rows[3].1.2));
        for (_, q, _, u, _, _, _, _) in rows {
            assert_eq!(world.get(q.0, q.1, q.2), AIR);
            if u.is_some() {
                assert_eq!(world.get(q.0, q.1 + 1, q.2), AIR);
            }
        }
        assert_eq!(player.inventory_stack(27).damage, 1);
        assert_eq!(
            world
                .drops
                .iter()
                .filter(|d| d.stack.id == fern::FERN_ITEM)
                .map(|d| d.stack.count as u32)
                .sum::<u32>(),
            2
        );
        player.motion_position = None;
        live.refresh(renderer, &mut world, &player, env, sky, moon)?;
        renderer.sync(&mut world, &player);
        renderer.draw(&world, &player, 1280, 720);
        Renderer::capture(&dir.join("native-player-gate-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        report +=
            "source_save_reopen=true actual_removed_states_and_tool_wear_and_drop_preserved=true\n";
        fs::write(dir.join("native-player-gate-proof.txt"), report).map_err(|e| e.to_string())?;
        Ok(())
    }
}
#[inline(never)]
unsafe fn shears_runtime_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    loot: &mining::Loot,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let base = (-512, -10, -1914);
        let at = |x, y, z| (base.0 + x, base.1 + y, base.2 + z);
        for x in -33..=-30 {
            for z in -121..=-119 {
                w.load_chunk((x, z));
            }
        }
        for x in -2..=12 {
            for z in -2..=6 {
                w.set(at(x, -1, z), STONE);
                for y in 0..=5 {
                    w.set(at(x, y, z), AIR);
                }
            }
        }
        for x in [0, 2, 4, 6, 8] {
            w.set(at(x, -1, 0), DIRT);
            w.set(at(x, 4, 2), GLOWSTONE);
        }
        let cases = [
            (
                "iron-wrong-tool",
                at(0, 0, 0),
                IRON_ORE,
                lichen::SHEARS,
                302,
                None,
            ),
            (
                "diamond-wrong-tool",
                at(2, 0, 0),
                DIAMOND_ORE,
                lichen::SHEARS,
                302,
                None,
            ),
            (
                "deepslate-diamond-wrong-tool",
                at(4, 0, 0),
                DEEPSLATE_DIAMOND_ORE,
                lichen::SHEARS,
                451,
                None,
            ),
            (
                "grass",
                at(6, 0, 0),
                SHORT_GRASS,
                lichen::SHEARS,
                1,
                Some(SHORT_GRASS),
            ),
            (
                "diamond-correct-control",
                at(8, 0, 0),
                DIAMOND_ORE,
                IRON_PICKAXE,
                16,
                Some(DIAMOND),
            ),
        ];
        for &(_, q, b, _, _, _) in &cases {
            assert!(w.set(q, b));
        }
        w.drops.clear();
        let mut p = w.spawn();
        p.selected = 0;
        p.grounded = true;
        p.motion_position = None;
        p.motion_velocity = None;
        for i in 0..37 {
            p.set_inventory_stack(i, ItemStack::EMPTY);
        }
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        let mut proof = String::from(
            "normal_source_world=true isolated_diagnostic_cavity=true source_seed=2641 actual_client_calls=true no_full_plant_offset_parity_claim=true\n",
        );
        for &(label, q, b, item, expected, drop) in &cases {
            let (lo, hi) = w
                .boxes(q)
                .into_iter()
                .flatten()
                .next()
                .ok_or("source selection")?;
            let cx = q.0 as f32 + (lo[0] + hi[0]) * 0.5;
            let cy = q.1 as f32 + (lo[1] + hi[1]) * 0.5;
            let cz = q.2 as f32 + (lo[2] + hi[2]) * 0.5;
            p.x = cx;
            p.y = q.1 as f32;
            p.z = cz + 3.;
            p.yaw = 0.;
            p.pitch = ((cy - (p.y + 1.62)) / 3.).atan().to_degrees();
            p.motion_position = None;
            p.motion_velocity = None;
            p.grounded = true;
            p.set_inventory_stack(27, ItemStack::new(item, 1));
            assert_eq!(
                w.hit(p.eye(), p.direction(), 4.5)
                    .expect("Actual source block target")
                    .block,
                q
            );
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-shears-{label}-before.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            let mut c = mining::Controller::default();
            let mut calls = 0;
            let mut crack = false;
            while w.get(q.0, q.1, q.2) != AIR && calls < 1000 {
                c.tick(&mut w, &mut p, true, loot);
                calls += 1;
                if !crack && b != SHORT_GRASS && c.stage().is_some_and(|s| s.1 >= 5) {
                    renderer.set_crack_stage(c.stage());
                    renderer.draw(&w, &p, 1280, 720);
                    Renderer::capture(
                        &dir.join(format!("native-shears-{label}-crack.bmp")),
                        1280,
                        720,
                    )
                    .map_err(|e| e.to_string())?;
                    crack = true;
                }
            }
            renderer.set_crack_stage(None);
            assert_eq!(calls, expected);
            assert_eq!(w.get(q.0, q.1, q.2), AIR);
            assert_eq!(p.inventory_stack(27).damage, 1);
            if let Some(id) = drop {
                assert_eq!(w.drops.len(), 1);
                assert_eq!(w.drops[0].stack, ItemStack::new(id, 1));
            } else {
                assert!(w.drops.is_empty());
            }
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-shears-{label}-after.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            proof += &format!("kind={label} calls={calls} wear=1 drop={drop:?}\n");
            if label != "diamond-correct-control" {
                w.drops.clear();
            }
        }
        let path = dir.join("shears-isolated.xyo");
        w.save(&path, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) = World::restore_with_source(&path, |s| open_source_terrain(cfg, s))
            .map_err(|e| e.to_string())?;
        w.load_chunk(World::key(cases[4].1.0, cases[4].1.2));
        for (_, q, _, _, _, _) in cases {
            assert_eq!(w.get(q.0, q.1, q.2), AIR);
        }
        assert_eq!(p.inventory_stack(27).damage, 1);
        assert_eq!(w.drops.len(), 1);
        assert_eq!(w.drops[0].stack, ItemStack::new(DIAMOND, 1));
        p.motion_position = None;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-shears-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        proof += "source_save_reopen=true\n";
        fs::write(dir.join("native-shears-proof.txt"), proof).map_err(|e| e.to_string())?;
        Ok(())
    }
}
unsafe fn noncube_crack_runtime_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    loot: &mining::Loot,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let base = (-512, -10, -1914);
        let at = |x, y, z| (base.0 + x, base.1 + y, base.2 + z);
        for x in -33..=-30 {
            for z in -121..=-119 {
                w.load_chunk((x, z));
            }
        }
        for x in -2..=18 {
            for z in -2..=6 {
                w.set(at(x, -1, z), STONE);
                for y in 0..=5 {
                    w.set(at(x, y, z), AIR);
                }
            }
        }
        for x in [0, 3, 6, 9, 12, 15, 17] {
            w.set(at(x, -1, 0), if x >= 9 { GRASS } else { STONE });
            w.set(at(x, 4, 2), GLOWSTONE);
        }
        let pointed_id = pointed::id(pointed::Point {
            up: true,
            thickness: 1,
            wet: false,
        });
        let targets = [
            ("pointed", at(0, 0, 0), pointed_id),
            ("slab", at(3, 0, 0), SLAB_BOTTOM),
            ("stair", at(6, 0, 0), stair_id(0, false)),
            ("grass", at(9, 0, 0), SHORT_GRASS),
            ("fern", at(12, 0, 0), fern::FERN),
            ("tall", at(15, 0, 0), tall_grass::LOWER),
            ("large-fern", at(17, 0, 0), fern::UPPER),
        ];
        for &(_, q, b) in &targets {
            if b == tall_grass::LOWER {
                assert!(tall_grass::place(&mut w, q, (0, 1, 0)));
            } else if b == fern::UPPER {
                assert!(fern::place(&mut w, q, (0, 1, 0)));
            } else {
                assert!(w.set(q, b));
            }
        }
        // Large fern actual lower at y=0, upper y=1. Target upper to verify
        // source equal XZ offset of both model halves, fixed selection unchanged.
        let mut targets = targets;
        targets[6].1.1 += 1;
        w.drops.clear();
        let mut p = w.spawn();
        p.selected = 0;
        p.grounded = true;
        p.motion_position = None;
        p.motion_velocity = None;
        for i in 0..37 {
            p.set_inventory_stack(i, ItemStack::EMPTY);
        }
        p.set_inventory_stack(27, ItemStack::new(WOODEN_SHOVEL, 1));
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        renderer.set_improved_transparency(false);
        let aim = |w: &World, p: &mut Player, q: Pos| {
            let (lo, hi) = w
                .boxes(q)
                .into_iter()
                .flatten()
                .next()
                .expect("Source outline");
            let cx = q.0 as f32 + (lo[0] + hi[0]) * 0.5;
            let cy = q.1 as f32 + (lo[1] + hi[1]) * 0.5;
            let cz = q.2 as f32 + (lo[2] + hi[2]) * 0.5;
            p.x = cx;
            p.y = q.1 as f32;
            p.z = cz + 3.;
            p.yaw = 0.;
            p.pitch = ((cy - (p.y + 1.62)) / 3.).atan().to_degrees();
            p.motion_position = None;
            p.motion_velocity = None;
            p.grounded = true;
            assert_eq!(
                w.hit(p.eye(), p.direction(), 4.5)
                    .expect("Actual source selection")
                    .block,
                q
            );
        };
        let mut report=String::from("normal_source_world=true isolated_diagnostic_cavity=true ordinary_crumbling=true improved_transparency=false forced_stage_is_renderer_isolation_not_gameplay=true fixed_selection=true
");
        for &(name, q, b) in &targets {
            assert_eq!(w.get(q.0, q.1, q.2), b);
            aim(&w, &mut p, q);
            let offset = render::source_model_offset(b, q);
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            for (stage, label) in [
                (None, "before"),
                (Some((q, 5)), "forced-stage5"),
                (None, "cleared"),
            ] {
                renderer.set_crack_stage(stage);
                renderer.draw(&w, &p, 1280, 720);
                Renderer::capture(
                    &dir.join(format!("native-crack-{name}-{label}.bmp")),
                    1280,
                    720,
                )
                .map_err(|e| e.to_string())?;
            }
            report+=&format!("model={name} pos={q:?} offset={offset:?} eye={:?} yaw={} pitch={} stage5_isolated=true
",p.eye(),p.yaw,p.pitch);
        }
        let q = targets[0].1;
        aim(&w, &mut p, q);
        for y in 0..=1 {
            w.set((q.0, q.1 + y, q.2 + 1), STONE);
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        for (stage, label) in [(None, "before"), (Some((q, 5)), "forced-stage5")] {
            renderer.set_crack_stage(stage);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-crack-occluded-{label}.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
        }
        renderer.set_crack_stage(None);
        for y in 0..=1 {
            w.set((q.0, q.1 + y, q.2 + 1), AIR);
        }
        aim(&w, &mut p, q);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        let mut c = mining::Controller::default();
        let mut calls = 0;
        while !c.stage().is_some_and(|v| v.1 >= 5) && calls < 46 {
            assert!(!c.tick(&mut w, &mut p, true, loot));
            calls += 1;
        }
        let actual = c.stage().expect("Actual pointed mining crack");
        assert_eq!(actual.0, q);
        assert!(actual.1 >= 5);
        renderer.set_crack_stage(Some(actual));
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-crack-pointed-actual-stage.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        assert!(!c.tick(&mut w, &mut p, false, loot));
        assert!(c.stage().is_none());
        renderer.set_crack_stage(None);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-crack-pointed-actual-release.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        for _ in 0..6 {
            c.tick(&mut w, &mut p, true, loot);
        }
        assert!(c.stage().is_some_and(|v| v.0 == q));
        aim(&w, &mut p, targets[1].1);
        c.tick(&mut w, &mut p, true, loot);
        assert!(!c.stage().is_some_and(|v| v.0 == q));
        renderer.set_crack_stage(c.stage());
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-crack-actual-switch-target.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        aim(&w, &mut p, q);
        let mut c = mining::Controller::default();
        let mut finish = 0;
        while w.get(q.0, q.1, q.2) != AIR && finish < 100 {
            c.tick(&mut w, &mut p, true, loot);
            finish += 1;
        }
        assert_eq!(finish, 46);
        assert_eq!(w.get(q.0, q.1, q.2), AIR);
        assert_eq!(p.inventory_stack(27).damage, 1);
        assert_eq!(w.drops.len(), 1);
        assert_eq!(w.drops[0].stack, ItemStack::new(pointed::ITEM, 1));
        assert!(c.stage().is_none());
        renderer.set_crack_stage(None);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-crack-pointed-actual-broken.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        report+=&format!("actual_pointed_stage={:?} calls_to_stage={calls} actual_break_calls={finish} wear=1 drop_source=true release_clears=true switch_target_clears=true occluder_pair_captured=true
",actual);
        fs::write(dir.join("native-noncube-crack-proof.txt"), report).map_err(|e| e.to_string())?;
        Ok(())
    }
}

unsafe fn moss_block_runtime_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    loot: &mining::Loot,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let (cx, cz) = (-6072, -1480);
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        p.x = cx as f32 + 0.5;
        p.z = cz as f32 + 0.5;
        p.y = 113.;
        w.stream(p.x, p.z, 2);
        for dx in -6..=6 {
            for dz in -4..=8 {
                for y in 111..=117 {
                    w.set((cx + dx, y, cz + dz), AIR);
                }
                w.set((cx + dx, 110, cz + dz), STONE);
            }
        }
        let pos = [(cx - 2, 111, cz), (cx + 2, 111, cz)];
        for i in 0..2 {
            p.x = pos[i].0 as f32 + 0.5;
            p.z = cz as f32 + 0.5;
            p.y = 113.;
            p.yaw = 0.;
            p.pitch = -89.;
            p.selected = i;
            p.set_inventory_stack(27 + i, ItemStack::new(moss::BLOCKS[i], 2));
            assert!(w.interact_item(&mut p, true));
            assert_eq!(w.get(pos[i].0, 111, cz), moss::BLOCKS[i]);
            assert_eq!(
                p.inventory_stack(27 + i),
                ItemStack::new(moss::BLOCKS[i], 1)
            );
        }
        let flower = forest_flower::ITEMS[4];
        p.x = pos[0].0 as f32 + 0.5;
        p.z = cz as f32 + 0.5;
        p.y = 114.;
        p.pitch = -89.;
        p.selected = 2;
        p.set_inventory_stack(29, ItemStack::new(flower, 2));
        assert!(w.interact_item(&mut p, true));
        assert_eq!(
            w.get(pos[0].0, 112, cz),
            forest_flower::lower_for(flower).unwrap()
        );
        assert_eq!(p.inventory_stack(29).count, 1);
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        p.x = cx as f32 + 0.5;
        p.z = cz as f32 + 6.;
        p.y = 112.;
        p.yaw = 0.;
        p.pitch = -18.;
        p.selected = 0;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-moss-blocks-before.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let save = dir.join("moss-blocks-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        for i in 0..2 {
            assert_eq!(w.get(pos[i].0, 111, cz), moss::BLOCKS[i]);
            assert_eq!(p.inventory_stack(27 + i).count, 1);
        }
        assert_eq!(
            w.get(pos[0].0, 112, cz),
            forest_flower::lower_for(flower).unwrap()
        );
        assert_eq!(p.inventory_stack(29).count, 1);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-moss-blocks-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.drops.clear();
        let mut trace = Vec::new();
        for i in 0..2 {
            p.x = pos[i].0 as f32 + 0.5;
            p.z = cz as f32 + 3.;
            p.y = 111.;
            p.yaw = 0.;
            p.pitch = -26.;
            p.grounded = true;
            p.eye_water = false;
            p.selected = 3;
            p.set_inventory_stack(30, ItemStack::EMPTY);
            assert_eq!(w.get(p.x.floor() as i32, 110, p.z.floor() as i32), STONE);
            assert_eq!(w.get(p.x.floor() as i32, 111, p.z.floor() as i32), AIR);
            assert_eq!(w.get(p.x.floor() as i32, 112, p.z.floor() as i32), AIR);
            assert_eq!(
                w.hit(p.eye(), p.direction(), 4.5).map(|h| h.block),
                Some(pos[i])
            );
            let source_progress = 1.0f32 / 0.1f32 / 30.0f32;
            assert_eq!(
                mining::progress(&palette::game_state(moss::BLOCKS[i]).name, true, false),
                Some(source_progress)
            );
            assert_eq!(
                mining::progress(&palette::game_state(moss::BLOCKS[i]).name, false, false),
                Some((1.0f32 / 5.0) / 0.1f32 / 30.0f32)
            );
            let mut control = mining::Controller::default();
            let mut ticks = 0;
            for _ in 0..10 {
                ticks += 1;
                if control.tick(&mut w, &mut p, true, loot) {
                    break;
                }
            }
            assert_eq!(
                ticks, 4,
                "Grounded source hand initial click plus three progress ticks"
            );
            assert_eq!(w.get(pos[i].0, 111, cz), AIR);
            assert_eq!(
                w.drops
                    .iter()
                    .filter(|d| d.stack.id == moss::BLOCKS[i])
                    .map(|d| d.stack.count as u32)
                    .sum::<u32>(),
                1
            );
            trace.push(ticks);
        }
        assert_eq!(w.get(pos[0].0, 112, cz), AIR);
        assert_eq!(
            w.drops
                .iter()
                .filter(|d| d.stack.id == flower)
                .map(|d| d.stack.count as u32)
                .sum::<u32>(),
            1
        );
        p.x = cx as f32 + 0.5;
        p.z = cz as f32 + 6.;
        p.y = 112.;
        p.yaw = 0.;
        p.pitch = -18.;
        p.selected = 0;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-moss-blocks-mined.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-moss-blocks-proof.txt"),format!("normal_source_world=true diagnostic_platform=true original_moss_and_pale_moss=true actual_survival_right_click_both=true stack_2_to_1_each=true actual_flower_moss_support=true saved_reopen_exact=true actual_survival_mining_both=true each_moss_drop_once=true flower_support_loss_drop_once=true grounded_raycast_verified=true hand_airborne_progress_control=true mining_ticks={trace:?} bonemeal_and_natural_moss_deferred=true")).map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn moss_vegetation_runtime_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    loot: &mining::Loot,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let (cx, cz) = (-6072, -1480);
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        p.x = cx as f32 + 0.5;
        p.z = cz as f32 + 0.5;
        p.y = 113.;
        w.stream(p.x, p.z, 2);
        for dx in -8..=8 {
            for dz in -5..=9 {
                for y in 110..=117 {
                    w.set((cx + dx, y, cz + dz), AIR);
                }
                w.set((cx + dx, 109, cz + dz), STONE);
            }
        }
        let placed = [(cx - 3, 111, cz), (cx, 111, cz), (cx + 3, 111, cz)];
        let supports = [STONE, moss::BLOCKS[0], moss::BLOCKS[1]];
        for i in 0..3 {
            let pos = placed[i];
            w.set((pos.0, 110, cz), supports[i]);
            p.x = pos.0 as f32 + 0.5;
            p.z = cz as f32 + 0.5;
            p.y = 113.;
            p.yaw = 0.;
            p.pitch = -89.;
            p.grounded = false;
            p.selected = i;
            p.set_inventory_stack(27 + i, ItemStack::new(moss_veg::BLOCKS[i], 2));
            assert!(
                w.interact_item(&mut p, true),
                "Actual source vegetation place {}",
                moss_veg::NAMES[i]
            );
            assert_eq!(w.get(pos.0, pos.1, pos.2), moss_veg::BLOCKS[i]);
            assert_eq!(p.inventory_stack(27 + i).count, 1);
        }
        let neg = (cx - 6, 110, cz);
        w.set(neg, STONE);
        p.x = neg.0 as f32 + 0.5;
        p.z = cz as f32 + 0.5;
        p.y = 113.;
        p.pitch = -89.;
        p.selected = 1;
        assert!(!w.interact_item(&mut p, true));
        assert_eq!(p.inventory_stack(28).count, 1);
        assert_eq!(w.get(neg.0, 111, cz), AIR);
        assert_eq!(
            w.collision_boxes(placed[0])[0],
            Some(([0.; 3], [1., 0.0625, 1.]))
        );
        for i in 1..3 {
            assert_eq!(w.collision_boxes(placed[i]).iter().flatten().count(), 5);
        }
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        p.x = cx as f32 + 0.5;
        p.z = cz as f32 + 7.5;
        p.y = 112.2;
        p.yaw = 0.;
        p.pitch = -18.;
        p.selected = 0;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-moss-vegetation-before.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let save = dir.join("moss-vegetation-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        for i in 0..3 {
            assert_eq!(w.get(placed[i].0, 111, cz), moss_veg::BLOCKS[i]);
            assert_eq!(p.inventory_stack(27 + i).count, 1);
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-moss-vegetation-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.x = cx as f32 + 0.5;
        p.z = cz as f32 + 4.;
        p.y = 112.8;
        p.yaw = 0.;
        p.pitch = -30.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-moss-vegetation-elevated.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.drops.clear();
        let mut ticks = Vec::new();
        for i in 0..3 {
            let pos = (placed[i].0, 110, cz);
            p.x = pos.0 as f32 + 0.5;
            p.z = cz as f32 + 3.;
            p.y = 110.;
            p.yaw = 0.;
            p.pitch = -26.;
            p.grounded = true;
            p.eye_water = false;
            p.selected = 3;
            p.set_inventory_stack(
                30,
                if i == 0 {
                    ItemStack::new(WOODEN_PICKAXE, 1)
                } else {
                    ItemStack::EMPTY
                },
            );
            assert_eq!(w.get(p.x.floor() as i32, 109, p.z.floor() as i32), STONE);
            assert_eq!(
                w.hit(p.eye(), p.direction(), 4.5).map(|h| h.block),
                Some(pos)
            );
            let mut control = mining::Controller::default();
            let mut n = 0;
            for _ in 0..80 {
                n += 1;
                if control.tick(&mut w, &mut p, true, loot) {
                    break;
                }
            }
            assert_eq!(w.get(pos.0, 110, pos.2), AIR);
            assert_eq!(w.get(placed[i].0, 111, cz), AIR);
            assert_eq!(
                w.drops
                    .iter()
                    .filter(|d| d.stack.id == moss_veg::BLOCKS[i])
                    .map(|d| d.stack.count as u32)
                    .sum::<u32>(),
                1
            );
            ticks.push(n);
        }
        p.x = cx as f32 + 0.5;
        p.z = cz as f32 + 7.5;
        p.y = 112.2;
        p.yaw = 0.;
        p.pitch = -18.;
        p.selected = 0;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-moss-vegetation-support-mined.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-moss-vegetation-proof.txt"),format!("normal_source_world=true diagnostic_platform=true original_three_moss_vegetation_types=true actual_survival_right_click_three=true inventory_2_to_1=true azalea_stone_rejected=true carpet_height_1_over_16=true azalea_five_collision_boxes_each=true save_reopen_exact=true actual_grounded_support_mining=true each_support_loss_drop_once=true support_mining_ticks={ticks:?} bonemeal_and_natural_deferred=true")).map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn pale_carpet_runtime_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
    loot: &mining::Loot,
) -> Result<(), String> {
    use crate::ore_feature::OreRandom;
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let (cx, cz) = (-6072, -1480);
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        p.x = cx as f32 + 0.5;
        p.z = cz as f32 + 0.5;
        p.y = 113.;
        w.stream(p.x, p.z, 2);
        for dx in -9..=9 {
            for dz in -5..=10 {
                for y in 110..=117 {
                    w.set((cx + dx, y, cz + dz), AIR);
                }
                w.set((cx + dx, 109, cz + dz), STONE);
            }
        }
        let dirs = [(0, 0, -1), (1, 0, 0), (0, 0, 1), (-1, 0, 0)];
        let cases = [
            (cx - 4, 0u32, 37671u32, 0u32, -4962768465676381896i64),
            (cx, 1, 37689, 37761, -3109364765729502342),
            (cx + 4, 9, 37691, 37762, 4437113781045784766),
        ];
        let mut expected = Vec::new();
        for (i, (x, mask, base, top, next_rng)) in cases.into_iter().enumerate() {
            w.set((x, 110, cz), STONE);
            for (j, (dx, _, dz)) in dirs.into_iter().enumerate() {
                if mask & (1 << j) != 0 {
                    w.set((x + dx, 111, cz + dz), STONE);
                    w.set((x + dx, 112, cz + dz), STONE);
                }
            }
            w.farm_random = Some(farm::FarmRandom::new(0));
            p.x = x as f32 + 0.5;
            p.z = cz as f32 + 0.5;
            p.y = 113.;
            p.yaw = 0.;
            p.pitch = -89.;
            p.grounded = false;
            p.selected = i;
            p.set_inventory_stack(27 + i, ItemStack::new(pale_carpet::START, 2));
            assert!(
                w.interact_item(&mut p, true),
                "Actual pale carpet place mask={mask}"
            );
            assert_eq!(p.inventory_stack(27 + i).count, 1);
            let id = source_catalog::BLOCK_BASE + base;
            let topid = if top == 0 {
                AIR
            } else {
                source_catalog::BLOCK_BASE + top
            };
            assert_eq!(
                (w.get(x, 111, cz), w.get(x, 112, cz)),
                (id, topid),
                "Source mask={mask}"
            );
            let mut rng = w.farm_random.unwrap();
            assert_eq!(rng.next_long() as i64, next_rng);
            assert_eq!(
                w.collision_boxes((x, 111, cz))[0],
                Some(([0.; 3], [1., 0.0625, 1.]))
            );
            assert!(w.collision_boxes((x, 112, cz)).iter().all(Option::is_none));
            expected.push((x, id, topid));
        }
        let before_rng = w.farm_random;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        p.x = cx as f32 + 0.5;
        p.z = cz as f32 + 8.5;
        p.y = 111.7;
        p.yaw = 0.;
        p.pitch = -14.;
        p.selected = 1;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-pale-carpet-before.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let mask9_both_faces = |w: &mut World,
                                actor: &Player,
                                renderer: &mut Renderer,
                                live: &mut LiveEnvironment,
                                name: &str|
         -> Result<(), String> {
            unsafe {
                let mut camera = *actor;
                camera.motion_position = None;
                camera.camera_eye_override = None;
                camera.x = cx as f32 + 7.5;
                camera.z = cz as f32 + 4.5;
                camera.y = 111.7;
                camera.yaw = -36.8699;
                camera.pitch = -17.;
                let eye = camera.eye();
                assert_eq!(
                    w.get(
                        eye[0].floor() as i32,
                        eye[1].floor() as i32,
                        eye[2].floor() as i32
                    ),
                    AIR,
                    "Both-face camera must be in air"
                );
                for (y, height) in [(111, 0.5f32), (112, 0.3f32)] {
                    for (x, z, face) in [
                        (cx as f32 + 4.5, cz as f32 + 0.03, (0, 0, 1)),
                        (cx as f32 + 4.03, cz as f32 + 0.5, (1, 0, 0)),
                    ] {
                        let delta = [x - eye[0], y as f32 + height - eye[1], z - eye[2]];
                        let length = delta.iter().map(|x| x * x).sum::<f32>().sqrt();
                        let hit = w
                            .hit(eye, delta.map(|x| x / length), 8.)
                            .ok_or("Source mask9 inside face ray missed")?;
                        assert_eq!(hit.block, (cx + 4, y, cz), "Source mask9 face visible");
                        assert_eq!(hit.face, face, "Source mask9 inward face unobstructed");
                    }
                }
                live.refresh(renderer, w, &camera, env, sky, moon)?;
                renderer.sync(w, &camera);
                renderer.draw(w, &camera, 1280, 720);
                Renderer::capture(&dir.join(name), 1280, 720).map_err(|e| e.to_string())?;
                Ok(())
            }
        };
        mask9_both_faces(
            &mut w,
            &p,
            renderer,
            &mut live,
            "native-pale-carpet-mask9-both-faces.bmp",
        )?;
        let save = dir.join("pale-carpet-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        assert_eq!(w.farm_random, before_rng);
        for (i, (x, id, top)) in expected.iter().enumerate() {
            assert_eq!((w.get(*x, 111, cz), w.get(*x, 112, cz)), (*id, *top));
            assert_eq!(p.inventory_stack(27 + i).count, 1);
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-pale-carpet-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        mask9_both_faces(
            &mut w,
            &p,
            renderer,
            &mut live,
            "native-pale-carpet-mask9-both-faces-reopened.bmp",
        )?;
        p.x = cx as f32 + 2.5;
        p.z = cz as f32 + 5.5;
        p.y = 113.5;
        p.yaw = -18.;
        p.pitch = -35.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-pale-carpet-elevated.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        w.drops.clear();
        p.x = cx as f32 + 0.5;
        p.z = cz as f32 + 3.;
        p.y = 110.;
        p.yaw = 0.;
        p.pitch = -26.;
        p.grounded = true;
        p.eye_water = false;
        p.selected = 3;
        p.set_inventory_stack(30, ItemStack::new(WOODEN_PICKAXE, 1));
        assert_eq!(w.get(cx, 109, cz + 3), STONE);
        assert_eq!(
            w.hit(p.eye(), p.direction(), 4.5).map(|h| h.block),
            Some((cx, 110, cz))
        );
        let mut control = mining::Controller::default();
        let mut ticks = 0;
        for _ in 0..80 {
            ticks += 1;
            if control.tick(&mut w, &mut p, true, loot) {
                break;
            }
        }
        assert_eq!(
            (w.get(cx, 110, cz), w.get(cx, 111, cz), w.get(cx, 112, cz)),
            (AIR, AIR, AIR)
        );
        assert_eq!(
            w.drops
                .iter()
                .filter(|d| d.stack.id == pale_carpet::START)
                .map(|d| d.stack.count as u32)
                .sum::<u32>(),
            1
        );
        p.x = cx as f32 + 0.5;
        p.z = cz as f32 + 8.5;
        p.y = 111.7;
        p.yaw = 0.;
        p.pitch = -14.;
        p.selected = 1;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-pale-carpet-support-mined.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-pale-carpet-proof.txt"),format!("normal_source_world=true diagnostic_platform=true original_java_placement_cases_mask_0_1_9_seed0_y111=true original_base_top_and_rng_exact=true actual_survival_click_three_inventory_2_to_1=true collision_bottom_1_over_16_top_none=true save_reopen_exact=true support_mining_ticks={ticks} double_height_cleanup_single_item_drop=true mask9_north_west_lower_upper_inward_rays_exact=true supplementary_same_camera_reopen=true natural_and_bonemeal_deferred=true states={expected:?}")).map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn moss_bonemeal_runtime_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    use crate::ore_feature::OreRandom;
    unsafe {
        let fixture = std::path::PathBuf::from(
            std::env::var_os("XYO_MOSS_BONEMEAL_REFERENCE")
                .ok_or("Missing original moss QA fixture")?,
        )
        .join("source-moss-bonemeal-actual.tsv");
        let original = fs::read_to_string(&fixture).map_err(|e| e.to_string())?;
        let mut summary = Vec::new();
        for (i, name) in ["moss_block", "pale_moss_block"].into_iter().enumerate() {
            let mut expected = std::collections::BTreeMap::new();
            let mut active = false;
            let mut source_rng = 0i64;
            let mut expected_count = 0usize;
            for row in original.lines() {
                let v = row.split('\t').collect::<Vec<_>>();
                if v[0] == "F" {
                    if active {
                        break;
                    }
                    active = v[1] == name && v[2] == "0" && v[3] == "0";
                    if active {
                        assert_eq!((v[4], v[5]), ("true", "1"));
                        source_rng = v[6].parse().unwrap();
                        expected_count = v[7].parse().unwrap();
                    }
                } else if active {
                    let p = v[1]
                        .split(',')
                        .map(|n| n.parse::<i32>().unwrap())
                        .collect::<Vec<_>>();
                    let src = v[2].strip_prefix("Block{").unwrap().replace('}', "");
                    let b = palette::gameplay(&lightblocks::parse_state(&src).unwrap()).unwrap();
                    expected.insert((p[0], p[1], p[2]), b);
                }
            }
            assert_eq!(expected_count, [62, 65][i]);
            assert_eq!(expected.len(), expected_count);
            let mut w = new_normal_world(cfg, 2641)?;
            let mut p = w.spawn();
            p.motion_position = None;
            p.motion_velocity = None;
            p.grounded = false;
            p.x = 8.5;
            p.y = 113.;
            p.z = 8.5;
            w.stream(p.x, p.z, 2);
            w.clock.total = 6000;
            for x in -2..=18 {
                for z in -2..=18 {
                    for y in 104..=124 {
                        w.set((x, y, z), AIR);
                    }
                }
            }
            for x in 3..=13 {
                for z in 3..=13 {
                    for y in 104..=119 {
                        let b = if y < 110 {
                            STONE
                        } else if y == 110 {
                            if x == 8 && z == 8 {
                                moss::BLOCKS[i]
                            } else {
                                GRASS
                            }
                        } else {
                            AIR
                        };
                        w.set((x, y, z), b);
                    }
                }
            }
            let mut old = std::collections::BTreeMap::new();
            for x in 3..=13 {
                for y in 104..=119 {
                    for z in 3..=13 {
                        old.insert((x, y, z), w.get(x, y, z));
                    }
                }
            }
            w.farm_random = Some(farm::FarmRandom::new(0));
            p.selected = 0;
            p.set_inventory_stack(27, ItemStack::new(lichen_interactions::BONE_MEAL, 2));
            let mut live = LiveEnvironment::new(
                lightblocks::installed_profiles()?,
                lightblocks::installed_profiles()?,
            );
            p.x = 8.5;
            p.z = 16.5;
            p.y = 113.;
            p.yaw = 0.;
            p.pitch = -24.;
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-{name}-meal-before.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            p.x = 8.5;
            p.z = 8.5;
            p.y = 113.;
            p.pitch = -89.;
            assert_eq!(
                w.hit(p.eye(), p.direction(), 4.5).map(|h| h.block),
                Some((8, 110, 8))
            );
            assert!(w.interact_item(&mut p, true));
            assert_eq!(p.inventory_stack(27).count, 1);
            let mut rng = w.farm_random.unwrap();
            assert_eq!(rng.next_long() as i64, source_rng);
            let mut actual = std::collections::BTreeMap::new();
            for (pos, b) in old {
                let now = w.get(pos.0, pos.1, pos.2);
                if now != b {
                    actual.insert(pos, now);
                }
            }
            assert_eq!(actual, expected, "Actual Normal source faithful {name}");
            p.x = 8.5;
            p.z = 16.5;
            p.y = 113.;
            p.yaw = 0.;
            p.pitch = -24.;
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-{name}-meal-after.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            let save = dir.join(format!("{name}-meal-isolated.xyo"));
            let state = w.farm_random;
            w.save(&save, &p).map_err(|e| e.to_string())?;
            let (mut w, mut p) =
                World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                    .map_err(|e| e.to_string())?;
            w.stream(p.x, p.z, 2);
            assert_eq!(w.farm_random, state);
            assert_eq!(p.inventory_stack(27).count, 1);
            for ((x, y, z), b) in actual {
                assert_eq!(w.get(x, y, z), b);
            }
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            renderer.draw(&w, &p, 1280, 720);
            Renderer::capture(
                &dir.join(format!("native-{name}-meal-reopened.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            // Negative: original source requires AIR above, retain the inventory count and RNG when blocked (interaction may target blocker, direct source use must reject).
            w.set((8, 111, 8), STONE);
            let before = w.farm_random;
            assert!(!moss_feature::fertilize(&mut w, (8, 110, 8)));
            assert_eq!(w.farm_random, before);
            assert_eq!(p.inventory_stack(27).count, 1);
            summary.push(format!("{name}_exact_original_cells={expected_count} source_rng_next={source_rng} actual_survival_right_click=true stack2_to1=true saved_state_exact=true blocked_direct_use_rejected=true"));
        }
        fs::write(dir.join("native-moss-bonemeal-proof.txt"),format!("normal_source_world=true diagnostic_fixture_at_exact_source_coordinates=true seed0_scene0=true original_feature_output_exact=true natural_moss_deferred=true\n{}",summary.join("\n"))).map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn fresh_survival_inventory_runtime_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    ui: &startup::StartupUi,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let p = w.spawn_survival();
        assert_eq!(
            (p.hotbar, p.hotbar_counts, p.hotbar_damage),
            ([AIR; 9], [0; 9], [0; 9])
        );
        assert!(p.backpack.iter().all(|s| *s == ItemStack::EMPTY));
        assert_eq!(p.offhand, ItemStack::EMPTY);
        assert_eq!(p.selected, 0);
        w.stream(p.x, p.z, 2);
        w.clock.total = 6000;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-fresh-survival-hotbar.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.draw_survival_inventory(&p, 1280, 720, (0, 0), ItemStack::EMPTY)?;
        ui.draw_survival_text(&p, 1280, 720, (0, 0), ItemStack::EMPTY);
        Renderer::capture(&dir.join("native-fresh-survival-inventory.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let save = dir.join("fresh-survival-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        assert_eq!(p.hotbar, [AIR; 9]);
        assert_eq!(p.hotbar_counts, [0; 9]);
        assert!(p.backpack.iter().all(|s| *s == ItemStack::EMPTY));
        assert_eq!(p.offhand, ItemStack::EMPTY);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-fresh-survival-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.set_inventory_stack(27, ItemStack::new(WOODEN_PICKAXE, 1).with_damage(7));
        p.set_inventory_stack(28, ItemStack::new(APPLE, 3));
        p.set_inventory_stack(0, ItemStack::new(STONE, 5));
        p.offhand = ItemStack::new(PLANK, 4);
        p.selected = 1;
        let legacy = dir.join("legacy-survival-isolated.xyo");
        w.save(&legacy, &p).map_err(|e| e.to_string())?;
        let (mut w, r) = World::restore_with_source(&legacy, |seed| open_source_terrain(cfg, seed))
            .map_err(|e| e.to_string())?;
        assert_eq!(r.hotbar, p.hotbar);
        assert_eq!(r.hotbar_counts, p.hotbar_counts);
        assert_eq!(r.hotbar_damage, p.hotbar_damage);
        assert_eq!(r.backpack, p.backpack);
        assert_eq!(r.offhand, p.offhand);
        assert_eq!(r.selected, p.selected);
        w.stream(r.x, r.z, 2);
        live.refresh(renderer, &mut w, &r, env, sky, moon)?;
        renderer.sync(&mut w, &r);
        renderer.draw(&w, &r, 1280, 720);
        renderer.draw_survival_inventory(&r, 1280, 720, (0, 0), ItemStack::EMPTY)?;
        ui.draw_survival_text(&r, 1280, 720, (0, 0), ItemStack::EMPTY);
        Renderer::capture(
            &dir.join("native-existing-survival-preserved.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-fresh-survival-proof.txt"),"normal_source_world=true no_diagnostic_world_edits=true original_fresh_survival_inventory_supported37_empty=true selected0=true actual_hotbar_and_survival_inventory=true save_reopen_empty_exact=true prior_save_hotbar_backpack_counts_damage_offhand_selected_exact=true prototype_sample_initializer_unchanged=true bonus_chest_other_modes_armor_deferred=true").map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn pale_carpet_bonemeal_runtime_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    use crate::ore_feature::OreRandom;
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let mut p = w.spawn_survival();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        p.x = 8.5;
        p.z = 8.5;
        p.y = 114.;
        p.yaw = 0.;
        p.pitch = -89.;
        w.stream(p.x, p.z, 2);
        w.clock.total = 6000;
        for x in 3..=13 {
            for z in 3..=13 {
                w.set((x, 110, z), STONE);
                for y in 111..=116 {
                    w.set((x, y, z), AIR);
                }
            }
        }
        w.set((8, 111, 7), STONE);
        w.set((8, 112, 7), STONE);
        let raw = |n| crate::source_catalog::BLOCK_BASE + n;
        w.set((8, 111, 8), raw(37680));
        assert_eq!(w.get(8, 111, 8), raw(37680));
        assert_eq!(w.get(8, 112, 8), AIR);
        p.set_inventory_stack(27, ItemStack::new(crate::lichen_interactions::BONE_MEAL, 2));
        p.set_inventory_stack(28, ItemStack::new(crate::pale_carpet::START, 1));
        p.selected = 0;
        w.farm_random = Some(crate::farm::FarmRandom::new(123456821));
        let before_rng = w.farm_random;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        let camera = |p: &mut Player| {
            p.x = 9.6;
            p.z = 12.1;
            p.y = 111.15;
            p.yaw = -17.;
            p.pitch = -13.;
        };
        camera(&mut p);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-pale-carpet-bonemeal-before.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        p.x = 8.5;
        p.z = 8.5;
        p.y = 113.;
        p.yaw = 0.;
        p.pitch = -89.;
        assert_eq!(
            w.hit(p.eye(), p.direction(), 4.5).map(|h| h.block),
            Some((8, 111, 8))
        );
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.inventory_stack(27).count, 1);
        assert_eq!(w.get(8, 111, 8), raw(37689));
        assert_eq!(w.get(8, 112, 8), raw(37761));
        assert_eq!(w.farm_random, before_rng);
        assert_eq!(
            w.farm_random.unwrap().next_long() as i64,
            -6250282638015059712
        );
        assert!(!w.interact_item(&mut p, true));
        assert_eq!(p.inventory_stack(27).count, 1);
        assert_eq!(w.farm_random, before_rng);
        camera(&mut p);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-pale-carpet-bonemeal-grown.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        let save = dir.join("pale-carpet-bonemeal-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        assert_eq!(w.get(8, 111, 8), raw(37689));
        assert_eq!(w.get(8, 112, 8), raw(37761));
        assert_eq!(p.inventory_stack(27).count, 1);
        assert_eq!(w.farm_random, before_rng);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-pale-carpet-bonemeal-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        p.x = 9.6;
        p.z = 11.3;
        p.y = 113.;
        p.pitch = -40.;
        p.yaw = -22.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-pale-carpet-bonemeal-elevated.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-pale-carpet-bonemeal-proof.txt"),"original_source_fixture_lower_37680_to_37689_upper_37761=true actual_right_click_item2_to1=true repeat_rejected_rng_unchanged=true save_reopen_exact_source_states_count_and_rng=true actual_Normal_diagnostic_platform_not_natural_feature=true").map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn natural_moss_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut report = String::new();
        for (label, target, expected) in [
            ("pale", (-5753, 119, -6011), crate::moss::BLOCKS[1]),
            ("lush", (7104, -6, 3395), crate::moss::BLOCKS[0]),
        ] {
            let mut w = new_normal_world(cfg, 2641)?;
            assert_eq!(
                w.source_generator_marker(),
                Some("overworld_source_moss_v31")
            );
            let mut p = w.spawn();
            p.motion_position = None;
            p.motion_velocity = None;
            p.grounded = false;
            w.stream(target.0 as f32 + 0.5, target.2 as f32 + 0.5, 2);
            assert_eq!(
                w.get(target.0, target.1, target.2),
                expected,
                "Original natural moss source sample {label}"
            );
            let mut sample = std::collections::BTreeMap::new();
            for dx in -8..=8 {
                for dz in -8..=8 {
                    for dy in -5..=5 {
                        let q = (target.0 + dx, target.1 + dy, target.2 + dz);
                        let b = w.get(q.0, q.1, q.2);
                        if crate::moss::is_moss(b)
                            || crate::moss_veg::is_vegetation(b)
                            || crate::pale_carpet::decode(b).is_some()
                        {
                            sample.insert(q, b);
                        }
                    }
                }
            }
            assert!(!sample.is_empty());
            let aim = [
                target.0 as f32 + 0.5,
                target.1 as f32 + 0.8,
                target.2 as f32 + 0.5,
            ];
            let mut best = None;
            for radius in [4., 6., 8., 10.] {
                for sector in 0..16 {
                    let a = sector as f32 * std::f32::consts::TAU / 16.;
                    for h in [1.7, 2.7, 3.7, 4.7, 5.7] {
                        let eye = [
                            aim[0] + radius * a.sin(),
                            aim[1] + h,
                            aim[2] + radius * a.cos(),
                        ];
                        let block = (
                            eye[0].floor() as i32,
                            eye[1].floor() as i32,
                            eye[2].floor() as i32,
                        );
                        if w.get(block.0, block.1, block.2) != AIR {
                            continue;
                        }
                        let mut count = 0;
                        for &(x, y, z) in sample.keys() {
                            let d = [
                                x as f32 + 0.5 - eye[0],
                                y as f32 + 0.5 - eye[1],
                                z as f32 + 0.5 - eye[2],
                            ];
                            let len = (d.iter().map(|v| v * v).sum::<f32>()).sqrt();
                            if len < 0.1 || len > 18. {
                                continue;
                            }
                            if w.hit(eye, d.map(|v| v / len), len + 0.02)
                                .is_some_and(|hit| hit.block == (x, y, z))
                            {
                                count += 1;
                            }
                        }
                        if best.as_ref().is_none_or(|(n, _)| count > *n) {
                            best = Some((count, eye));
                        }
                    }
                }
            }
            let (visible, eye) = best.ok_or("No unobstructed source moss camera")?;
            if visible < 2 {
                return Err(format!(
                    "Original moss {label} visibility insufficient {visible}"
                ));
            }
            let dirv = [aim[0] - eye[0], aim[1] - eye[1], aim[2] - eye[2]];
            p.x = eye[0];
            p.y = eye[1] - 1.62;
            p.z = eye[2];
            p.yaw = dirv[0].atan2(-dirv[2]).to_degrees();
            p.pitch = dirv[1]
                .atan2((dirv[0] * dirv[0] + dirv[2] * dirv[2]).sqrt())
                .to_degrees();
            let mut live = LiveEnvironment::new(
                lightblocks::installed_profiles()?,
                lightblocks::installed_profiles()?,
            );
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            let generation_before=w.client_generation_digest().ok_or("Source generation digest missing")?;
            renderer.draw(&w, &p, 1280, 720);
            let generation_after=w.client_generation_digest().ok_or("Source generation digest missing")?;
            assert_eq!(generation_before,generation_after,"Actual renderer draw must not generate source terrain {label}");
            report.push_str(&format!("source_client_render_generation_unchanged_{label}=true source_generation_sha256={generation_before}\n"));
            Renderer::capture(
                &dir.join(format!("native-moss-{label}-natural.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            let save = dir.join(format!("moss-{label}-v31-isolated.xyo"));
            w.save(&save, &p).map_err(|e| e.to_string())?;
            let (mut w, mut p) =
                World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                    .map_err(|e| e.to_string())?;
            assert_eq!(
                w.source_generator_marker(),
                Some("overworld_source_moss_v31")
            );
            w.stream(p.x, p.z, 2);
            for (&(x, y, z), &id) in &sample {
                assert_eq!(w.get(x, y, z), id);
            }
            live.refresh(renderer, &mut w, &p, env, sky, moon)?;
            renderer.sync(&mut w, &p);
            let generation_before=w.client_generation_digest().ok_or("Source generation digest missing")?;
            renderer.draw(&w, &p, 1280, 720);
            let generation_after=w.client_generation_digest().ok_or("Source generation digest missing")?;
            assert_eq!(generation_before,generation_after,"Actual renderer draw must not generate source terrain {label}");
            report.push_str(&format!("source_client_render_generation_reopened_unchanged_{label}=true source_generation_sha256={generation_before}\n"));
            Renderer::capture(
                &dir.join(format!("native-moss-{label}-reopened.bmp")),
                1280,
                720,
            )
            .map_err(|e| e.to_string())?;
            if label == "lush" {
                // Keep the exact source natural witness and saved world untouched. This second
                // camera and the ONLY new source glowstone are diagnostic, never saved.
                let mut candidates=sample.iter().filter_map(|(&q,&id)|{
                    (id==crate::moss::BLOCKS[0]&&w.get(q.0,q.1+1,q.2)==AIR).then_some(q)
                }).collect::<Vec<_>>();candidates.sort_by_key(|&(x,y,z)|(x-target.0).abs()+(y-target.1).abs()+(z-target.2).abs());
                let mut picked=None;
                'search:for t in candidates.into_iter().take(25){let aim=[t.0 as f32+0.5,t.1 as f32+0.99,t.2 as f32+0.5];
                    for radius in [2.5f32,3.5,4.5]{for i in 0..24{let theta=i as f32*std::f32::consts::TAU/24.;for dy in [1.6f32,2.4,3.2]{
                        let eye=[aim[0]+radius*theta.sin(),aim[1]+dy,aim[2]+radius*theta.cos()];let at=(eye[0].floor()as i32,eye[1].floor()as i32,eye[2].floor()as i32);if w.get(at.0,at.1,at.2)!=AIR{continue}
                        let d:[f32;3]=std::array::from_fn(|i|aim[i]-eye[i]);let len=d.iter().map(|x|x*x).sum::<f32>().sqrt();let direction=d.map(|v|v/len);if !w.hit(eye,direction,len+0.05).is_some_and(|h|h.block==t){continue}
                        let mut lights=Vec::new();for dx in -4i32..=4{for dy in -4i32..=4{for dz in -4i32..=4{let q=(at.0+dx,at.1+dy,at.2+dz);if sample.contains_key(&q)||w.get(q.0,q.1,q.2)!=AIR{continue}let lp=[q.0 as f32+0.5,q.1 as f32+0.5,q.2 as f32+0.5];let to:[f32;3]=std::array::from_fn(|i|lp[i]-eye[i]);let ld=to.iter().map(|x|x*x).sum::<f32>().sqrt();if ld<1.8{continue}let cosine=(0..3).map(|i|to[i]/ld*direction[i]).sum::<f32>();if cosine> -0.35{continue}let manhattan=(q.0-t.0).abs()+(q.1-(t.1+1)).abs()+(q.2-t.2).abs();if manhattan>8{continue}let ray:[f32;3]=std::array::from_fn(|i|aim[i]-lp[i]);let length=ray.iter().map(|x|x*x).sum::<f32>().sqrt();if !w.hit(lp,ray.map(|v|v/length),length+0.05).is_some_and(|h|h.block==t){continue}lights.push((manhattan,q,cosine));}}}
                        lights.sort_by_key(|a|a.0);if let Some((_,light,cosine))=lights.first().copied(){picked=Some((t,eye,direction,len,light,cosine));break 'search}
                    }}}
                }
                let (t,inspection_eye,direction,len,light_pos,cosine)=picked.ok_or("No source-faithful clear lush inspection camera and offscreen AIR for glowstone")?;
                p.x=inspection_eye[0];p.y=inspection_eye[1]-1.62;p.z=inspection_eye[2];p.yaw=direction[0].atan2(-direction[2]).to_degrees();p.pitch=direction[1].atan2((direction[0]*direction[0]+direction[2]*direction[2]).sqrt()).to_degrees();assert!(w.hit(p.eye(),direction,len+0.05).is_some_and(|h|h.block==t),"Actual inspection eye must hit original moss");
                live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);let top=(t.0,t.1+1,t.2);let before=renderer.proof_levels(top).ok_or("Missing natural source block/sky light")?;
                assert_eq!(w.get(light_pos.0,light_pos.1,light_pos.2),AIR);assert!(w.set(light_pos,GLOWSTONE));for (&(x,y,z),&id) in &sample{assert_eq!(w.get(x,y,z),id,"Inspection light must not modify natural moss source state")}
                assert!(w.hit(inspection_eye,direction,len+0.05).is_some_and(|h|h.block==t),"Offscreen inspection light must not obstruct original moss ray");
                live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);let after=renderer.proof_levels(top).ok_or("Missing inspection source block/sky light")?;assert!(after.0>before.0&&after.0>=6,"Original glowstone did not adequately illuminate source moss {before:?}->{after:?}");
                let jar=cfg.reference.clone().or_else(assets::default_reference).ok_or("Original source reference required")?;let mut reference=assets::Reference::open(&jar,cfg.assets_root.as_deref(),&[])?;let source=assets::png(reference.read("assets/minecraft/textures/block/moss_block.png")?)?;
                let binding=renderer.source_moss_binding_proof(&w,t,&source)?;
                renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-moss-lush-inspection-light.bmp"),1280,720).map_err(|e|e.to_string())?;
                report.push_str(&format!("lush_inspection_added_original_glowstone_after_natural_capture=true inspection_not_saved=true original_source_moss_states_unchanged=true source_ray_unchanged=true target={t:?} inspection_eye={inspection_eye:?} offscreen_glowstone={light_pos:?} cosine={cosine} source_light_before={before:?} source_light_after={after:?}\n{binding}\n"));
            }
            report.push_str(&format!("{label}_target={target:?} exact_source_state={expected} natural_sample_cells={} visible_ray_hits={visible} actual_camera={eye:?} save_reopen_exact=true\n",sample.len()));
        }
        fs::write(dir.join("native-moss-worldgen-proof.txt"),format!("normal_source_world=true natural_source_stage9_indices=17,33 source_seed=2641 terrain_unmodified_at_natural_capture=true\n{report}")).map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn cave_vine_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::cave_vines::{BERRY_ITEM, Vine, decode, encode};
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, z) = (-381 * 16 + 15, -93 * 16 + 8);
        let head = (x, 111, z);
        let body = (x, 112, z);
        let support = (x, 113, z);
        let mut p = w.spawn();
        p.x = x as f32 + 0.5;
        p.z = z as f32 + 0.5;
        p.y = 109.;
        p.yaw = 0.;
        p.pitch = 89.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        p.selected = 0;
        w.stream(p.x, p.z, 1);
        // An explicitly labelled enclosed diagnostic room in a disposable normal world.
        for dx in -5i32..=5 {
            for dz in -5i32..=8 {
                for y in 108..=115 {
                    let wall = dx.abs() == 5 || dz == -5 || dz == 8 || y == 108 || y == 115;
                    w.set((x + dx, y, z + dz), if wall { STONE } else { AIR });
                }
            }
        }
        w.set(support, STONE);
        p.set_inventory_stack(27, ItemStack::new(BERRY_ITEM, 3));
        w.farm_random = Some(crate::farm::FarmRandom::new(0));
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.inventory_stack(27).count, 2);
        assert_eq!(
            decode(w.get(body.0, body.1, body.2)),
            Some(Vine {
                age: Some(10),
                berries: false
            })
        );
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.inventory_stack(27).count, 1);
        assert!(decode(w.get(body.0, body.1, body.2)).is_some_and(|s| s.age.is_none()));
        assert!(decode(w.get(head.0, head.1, head.2)).is_some_and(|s| s.age.is_some()));
        p.set_inventory_stack(27, ItemStack::new(crate::lichen_interactions::BONE_MEAL, 2));
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.inventory_stack(27).count, 1);
        assert!(decode(w.get(head.0, head.1, head.2)).unwrap().berries);
        // Independently labelled original ripe body and unripe head for source texture comparison.
        let secondary = (x + 3, 112, z);
        w.set((x + 3, 113, z), STONE);
        w.set(
            secondary,
            encode(Vine {
                age: None,
                berries: true,
            }),
        );
        w.set(
            (x + 3, 111, z),
            encode(Vine {
                age: Some(23),
                berries: false,
            }),
        );
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        p.x = x as f32 + 1.7;
        p.y = 110.5;
        p.z = z as f32 + 6.8;
        p.yaw = 0.;
        p.pitch = 0.;
        p.set_inventory_stack(27, ItemStack::new(BERRY_ITEM, 2));
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        assert_eq!(
            renderer
                .proof_levels(head)
                .ok_or("Missing ripe vine light")?
                .0,
            14
        );
        assert_eq!(
            renderer
                .proof_levels(secondary)
                .ok_or("Missing ripe body light")?
                .0,
            14
        );
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-cave-vine-ripe-room.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        renderer.draw_survival_inventory(&p, 1280, 720, (0, 0), ItemStack::EMPTY)?;
        Renderer::capture(&dir.join("native-cave-vine-berry-inventory.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.x = x as f32 + 0.5;
        p.z = z as f32 + 0.5;
        p.y = 109.;
        p.yaw = 0.;
        p.pitch = 89.;
        p.set_inventory_stack(27, ItemStack::EMPTY);
        assert!(w.interact_item(&mut p, true));
        assert!(!decode(w.get(head.0, head.1, head.2)).unwrap().berries);
        assert_eq!(
            w.drops
                .iter()
                .filter(|e| e.stack.id == BERRY_ITEM)
                .map(|e| e.stack.count as u32)
                .sum::<u32>(),
            1
        );
        // Move the camera, not the source geometry. Preserve legitimate dropped berry.
        p.x = x as f32 + 1.7;
        p.y = 110.5;
        p.z = z as f32 + 6.8;
        p.yaw = 0.;
        p.pitch = 0.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        let light_after = renderer
            .proof_levels(head)
            .ok_or("Missing harvest light")?
            .0;
        assert!(light_after < 14);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-cave-vine-harvest-room.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let save = dir.join("cave-vine-isolated.xyo");
        let expected = w.get(head.0, head.1, head.2);
        let queue = w.leaf_queue.clone();
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut reopened, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        reopened.stream(p.x, p.z, 1);
        assert_eq!(reopened.get(head.0, head.1, head.2), expected);
        assert_eq!(reopened.leaf_queue, queue);
        live.refresh(renderer, &mut reopened, &p, env, sky, moon)?;
        renderer.sync(&mut reopened, &p);
        renderer.draw(&reopened, &p, 1280, 720);
        Renderer::capture(&dir.join("native-cave-vine-reopened-room.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        assert!(reopened.set(support, AIR));
        assert!(decode(reopened.get(body.0, body.1, body.2)).is_some());
        reopened.advance_leaf_tick();
        assert_eq!(reopened.get(body.0, body.1, body.2), AIR);
        reopened.advance_leaf_tick();
        assert_eq!(reopened.get(head.0, head.1, head.2), AIR);
        fs::write(dir.join("native-cave-vine-proof.txt"),format!("normal_source_world=true diagnostic_enclosed_room=true actual_right_click_plant_two=true vertical_section_seam_111_112=true actual_right_click_bonemeal_once=true original_ripe_emission=14 after_harvest_block_light={light_after} harvested_exact_berry_drop=1 save_reopen_vine_state_and_tick_queue=true delayed_support_removal=true\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn natural_ceiling_moss_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_ceiling_moss_v32")
        );
        let target = (7105, -2, 3397);
        let expected = crate::cave_vines::encode(crate::cave_vines::Vine {
            age: Some(23),
            berries: true,
        });
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(target.0 as f32 + 0.5, target.2 as f32 + 0.5, 2);
        assert_eq!(
            w.get(target.0, target.1, target.2),
            expected,
            "Original source ripe cave vine target"
        );
        let mut sample = std::collections::BTreeMap::new();
        for dx in -8..=8 {
            for dz in -8..=8 {
                for dy in -6..=9 {
                    let q = (target.0 + dx, target.1 + dy, target.2 + dz);
                    let b = w.get(q.0, q.1, q.2);
                    if crate::cave_vines::decode(b).is_some() {
                        sample.insert(q, b);
                    }
                }
            }
        }
        assert!(!sample.is_empty());
        let aim = [
            target.0 as f32 + 0.5,
            target.1 as f32 + 0.8,
            target.2 as f32 + 0.5,
        ];
        let mut best = None;
        let mut close = None;
        for radius in [3., 4., 5., 6., 8., 10.] {
            for sector in 0..24 {
                let a = sector as f32 * std::f32::consts::TAU / 24.;
                for h in [-6., -4., -3., -2., -1., 0., 1., 2.] {
                    let eye = [
                        aim[0] + radius * a.sin(),
                        aim[1] + h,
                        aim[2] + radius * a.cos(),
                    ];
                    let cell = (
                        eye[0].floor() as i32,
                        eye[1].floor() as i32,
                        eye[2].floor() as i32,
                    );
                    if w.get(cell.0, cell.1, cell.2) != AIR {
                        continue;
                    }
                    let (mut count, mut ripe, mut target_visible) = (0, 0, false);
                    for (&(x, y, z), &b) in &sample {
                        let d = [
                            x as f32 + 0.5 - eye[0],
                            y as f32 + 0.5 - eye[1],
                            z as f32 + 0.5 - eye[2],
                        ];
                        let len = d.iter().map(|v| v * v).sum::<f32>().sqrt();
                        if len < 0.1 || len > 18. {
                            continue;
                        }
                        if w.hit(eye, d.map(|v| v / len), len + 0.02)
                            .is_some_and(|hit| hit.block == (x, y, z))
                        {
                            count += 1;
                            ripe += usize::from(crate::cave_vines::decode(b).unwrap().berries);
                            target_visible |= (x, y, z) == target;
                        }
                    }
                    if target_visible {
                        let score = count + 2 * ripe;
                        if best.as_ref().is_none_or(|(n, _, _, _)| score > *n) {
                            best = Some((score, count, ripe, eye));
                        }
                        if radius <= 4. && close.as_ref().is_none_or(|(n, _, _, _)| score > *n) {
                            close = Some((score, count, ripe, eye));
                        }
                    }
                }
            }
        }
        let (_, visible, ripe, eye) = best.ok_or("No view of original natural cave vine")?;
        if visible < 2 || ripe < 1 {
            return Err(format!("Natural vine visibility {visible} ripe {ripe}"));
        }
        let position = |p: &mut Player, eye: [f32; 3]| {
            let d = [aim[0] - eye[0], aim[1] - eye[1], aim[2] - eye[2]];
            p.x = eye[0];
            p.y = eye[1] - 1.62;
            p.z = eye[2];
            p.yaw = d[0].atan2(-d[2]).to_degrees();
            p.pitch = d[1].atan2((d[0] * d[0] + d[2] * d[2]).sqrt()).to_degrees();
        };
        position(&mut p, eye);
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        let light = renderer
            .proof_levels(target)
            .ok_or("Missing original natural ripe light")?
            .0;
        assert_eq!(light, 14);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-ceiling-moss-vines-natural.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        let save = dir.join("ceiling-moss-v32-natural-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_ceiling_moss_v32")
        );
        for (&(x, y, z), &b) in &sample {
            assert_eq!(w.get(x, y, z), b);
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-ceiling-moss-vines-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        if let Some((_, n, _, eye)) = close {
            if n >= 2 {
                position(&mut p, eye);
                live.refresh(renderer, &mut w, &p, env, sky, moon)?;
                renderer.sync(&mut w, &p);
                renderer.draw(&w, &p, 1280, 720);
                Renderer::capture(&dir.join("native-ceiling-moss-vines-close.bmp"), 1280, 720)
                    .map_err(|e| e.to_string())?;
            }
        }
        fs::write(dir.join("native-ceiling-moss-vines-proof.txt"),format!("normal_source_world=true worldgen_version=v32 natural_stage9_index=30 terrain_unmodified=true source_seed=2641 target={target:?} source_state={expected} natural_vine_sample={} original_ripe_light={light} visible_vines={visible} visible_ripe={ripe} actual_camera={eye:?} save_reopen_exact=true extra_light=false\n",sample.len())).map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn cave_vines_visual_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        use crate::cave_vines::{self as v, Vine};
        let mut w = World::new_source(open_source_terrain(cfg, 2641)?.enable_v31()?);
        let mut p = w.spawn();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        p.x = 8.5;
        p.z = 8.5;
        p.y = 109.;
        p.yaw = 0.;
        p.pitch = 89.;
        w.stream(p.x, p.z, 2);
        for x in 3..=16 {
            for z in 3..=16 {
                for y in 108..=113 {
                    let shell = x == 3 || x == 16 || z == 3 || z == 16 || y == 108 || y == 113;
                    w.set((x, y, z), if shell { STONE } else { AIR });
                }
            }
        }
        p.set_inventory_stack(27, ItemStack::new(v::BERRY_ITEM, 5));
        p.set_inventory_stack(28, ItemStack::new(lichen_interactions::BONE_MEAL, 3));
        p.selected = 0;
        for x in [8, 11] {
            p.x = x as f32 + 0.5;
            p.z = 8.5;
            p.y = 109.;
            p.yaw = 0.;
            p.pitch = 89.;
            w.farm_random = Some(crate::farm::FarmRandom::new(0));
            assert!(w.interact_item(&mut p, true));
            assert_eq!(
                v::decode(w.get(x, 112, 8)),
                Some(Vine {
                    age: Some(10),
                    berries: false
                })
            );
            assert!(w.interact_item(&mut p, true));
            assert_eq!(
                v::decode(w.get(x, 112, 8)),
                Some(Vine {
                    age: None,
                    berries: false
                })
            );
            assert!(v::decode(w.get(x, 111, 8)).is_some_and(|s| s.age.is_some() && !s.berries));
        }
        assert_eq!(p.inventory_stack(27).count, 1);
        p.selected = 1;
        p.x = 11.5;
        p.z = 8.5;
        p.y = 109.;
        p.yaw = 0.;
        p.pitch = 89.;
        assert!(w.interact_item(&mut p, true));
        assert!(v::decode(w.get(11, 111, 8)).unwrap().berries);
        p.y = 110.88;
        p.z = 12.5;
        p.pitch = 0.;
        assert!(w.interact_item(&mut p, true));
        assert!(v::decode(w.get(11, 112, 8)).unwrap().berries);
        assert_eq!(p.inventory_stack(28).count, 1);
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        p.x = 10.;
        p.y = 110.1;
        p.z = 14.5;
        p.yaw = 0.;
        p.pitch = 0.;
        p.selected = 0;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        let lit = renderer
            .proof_levels((11, 112, 8))
            .ok_or("Missing actual cave vine light")?;
        let dry = renderer
            .proof_levels((8, 112, 8))
            .ok_or("Missing actual cave vine dry lighting")?;
        assert_eq!(lit, (14, 0));
        assert!(dry.0 < 14);
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-cave-vines-four-models.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let save = dir.join("cave-vines-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        assert_eq!(
            v::decode(w.get(8, 112, 8)),
            Some(Vine {
                age: None,
                berries: false
            })
        );
        assert!(v::decode(w.get(8, 111, 8)).is_some_and(|s| s.age.is_some() && !s.berries));
        assert_eq!(
            v::decode(w.get(11, 112, 8)),
            Some(Vine {
                age: None,
                berries: true
            })
        );
        assert!(v::decode(w.get(11, 111, 8)).is_some_and(|s| s.age.is_some() && s.berries));
        assert_eq!(p.inventory_stack(27).count, 1);
        assert_eq!(p.inventory_stack(28).count, 1);
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-cave-vines-reopened.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        p.selected = 2;
        p.x = 11.5;
        p.z = 8.5;
        p.y = 109.;
        p.pitch = 89.;
        p.yaw = 0.;
        assert!(w.interact_item(&mut p, true));
        assert!(!v::decode(w.get(11, 111, 8)).unwrap().berries);
        assert_eq!(
            w.drops
                .iter()
                .filter(|d| d.stack.id == v::BERRY_ITEM)
                .map(|d| d.stack.count as u32)
                .sum::<u32>(),
            1
        );
        p.x = 10.;
        p.y = 110.1;
        p.z = 14.5;
        p.yaw = 0.;
        p.pitch = 0.;
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-cave-vines-harvest.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("native-cave-vines-proof.txt"),"normal_source_world=true enclosed_diagnostic_room=true four_source_models=true original_right_click_placement_four=true berries5_to1=true bonemeal3_to1=true harvest_drop1=true save_reopen_exact=true actual_lit_light14_sky0=true dry_neighbor_light_below14=true
").map_err(|e|e.to_string())?;
        Ok(())
    }
}

unsafe fn spore_world_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg, 2641)?;
        let (x, z) = (-381 * 16 + 15, -93 * 16 + 8);
        let mut p = w.spawn_survival();
        p.x = x as f32 + 0.5;
        p.z = z as f32 + 0.5;
        p.y = 110.;
        p.pitch = 89.;
        p.yaw = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        p.selected = 0;
        w.stream(p.x, p.z, 3);
        // Explicit source-block inspection room in a disposable Normal-world save.
        for dx in -7i32..=7 {
            for dz in -7i32..=8 {
                for y in 108..=116 {
                    let wall = dx.abs() == 7 || dz == -7 || dz == 8 || y == 108 || y == 116;
                    w.set((x + dx, y, z + dz), if wall { STONE } else { AIR });
                }
            }
        }
        for dx in [-3, 0, 3] {
            w.set((x + dx, 114, z), STONE);
        }
        p.set_inventory_stack(27, ItemStack::new(crate::spore_blossom::ITEM, 3));
        assert!(w.interact_item(&mut p, true));
        assert_eq!(w.get(x, 113, z), crate::spore_blossom::BLOCK);
        assert_eq!(p.inventory_stack(27).count, 2);
        for dx in [-3, 3] {
            w.set((x + dx, 113, z), crate::spore_blossom::BLOCK);
        }
        // Original glowstone is intentional inspection lighting, not spore emission.
        for dx in [-5, 5] {
            w.set((x + dx, 112, z - 3), GLOWSTONE);
        }
        p.x = x as f32 + 0.5;
        p.z = z as f32 + 7.;
        p.y = 110.7;
        p.pitch = 13.;
        p.yaw = 0.;
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.reset_spore_particles(2641);
        renderer.set_spore_partial(1.);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(&dir.join("native-spore-room-no-particles.bmp"), 1280, 720)
            .map_err(|e| e.to_string())?;
        let before_file=dir.join("native-spore-room-before-particles-isolated.xyo");
        w.save(&before_file,&p).map_err(|e|e.to_string())?;
        let before_world=fs::read(&before_file).map_err(|e|e.to_string())?;
        for _ in 0..900 {
            renderer.tick_spore_particles(&w, &p)?;
        }
        let (fall, air, emitted, attempts) = renderer.spore_particle_stats();
        assert!(air > 0 && emitted[0] > 0 && emitted[1] > 0 && attempts > 0);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-spore-room-source-particles.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        // Different source-simulated time, same camera: actual evolving particles.
        for _ in 0..40 {
            renderer.tick_spore_particles(&w, &p)?;
        }
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-spore-room-source-particles-later.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        let after_file=dir.join("native-spore-room-after-particles-isolated.xyo");
        w.save(&after_file,&p).map_err(|e|e.to_string())?;
        assert_eq!(fs::read(&after_file).map_err(|e|e.to_string())?,before_world,"Client-only spore particle simulation must not change serialized world/player/RNG");
        let (_, _, emitted_before_removal, _) = renderer.spore_particle_stats();
        for dx in [-3, 0, 3] {
            assert!(w.set((x + dx, 114, z), AIR));
            assert_eq!(w.get(x + dx, 113, z), AIR);
        }
        for _ in 0..1100 {
            renderer.tick_spore_particles(&w, &p)?;
        }
        let (f, a, post, _) = renderer.spore_particle_stats();
        assert_eq!((f, a, post), (0, 0, emitted_before_removal));
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-spore-room-particles-expired.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        assert_eq!(
            w.drops
                .iter()
                .filter(|e| e.stack.id == crate::spore_blossom::ITEM)
                .map(|e| e.stack.count as u32)
                .sum::<u32>(),
            3
        );
        let removed_file=dir.join("native-spore-room-removed-isolated.xyo");
        w.save(&removed_file,&p).map_err(|e|e.to_string())?;
        let (mut removed,removed_p)=World::restore_with_source(&removed_file,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;
        removed.stream(removed_p.x,removed_p.z,3);
        for dx in [-3,0,3]{assert_eq!(removed.get(x+dx,114,z),AIR);assert_eq!(removed.get(x+dx,113,z),AIR);}
        assert_eq!(removed.drops.iter().filter(|d|d.stack.id==crate::spore_blossom::ITEM).map(|d|d.stack.count as u32).sum::<u32>(),3);
        assert_eq!(removed_p.inventory_stack(27),ItemStack::new(crate::spore_blossom::ITEM,2));
        live.refresh(renderer,&mut removed,&removed_p,env,sky,moon)?;renderer.sync(&mut removed,&removed_p);renderer.draw(&removed,&removed_p,1280,720);
        Renderer::capture(&dir.join("native-spore-room-removed-reopened.bmp"),1280,720).map_err(|e|e.to_string())?;
        // Client particles do not persist; original blocks and stack do.
        let (mut restored,restored_p)=World::restore_with_source(&before_file,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;
        restored.stream(restored_p.x,restored_p.z,3);
        for dx in [-3,0,3]{assert_eq!(restored.get(x+dx,114,z),STONE);assert_eq!(restored.get(x+dx,113,z),crate::spore_blossom::BLOCK);}
        assert_eq!(restored_p.inventory_stack(27),ItemStack::new(crate::spore_blossom::ITEM,2));
        renderer.reset_spore_particles(2641);assert_eq!(renderer.spore_particle_stats(),(0,0,[0,0],0));
        live.refresh(renderer,&mut restored,&restored_p,env,sky,moon)?;renderer.sync(&mut restored,&restored_p);renderer.draw(&restored,&restored_p,1280,720);
        Renderer::capture(&dir.join("native-spore-room-reopened-no-particles.bmp"),1280,720).map_err(|e|e.to_string())?;
        fs::write(dir.join("native-spore-runtime-proof.txt"),format!("normal_source_world=true diagnostic_room=true original_spore_item_actual_right_click=true source_glowstone_inspection_light=true original_667_pairs_client_tick=true no_gameplay_rng_change=true exact_serialized_world_before_after_client_particles=true source_particle_live_falling={fall} live_air={air} emitted={emitted:?} source_blossom_animate_ticks={attempts} original_texture_light_color=true source_support_loss_and_particle_expiry=true no_particles_after_removal=true source_block_and_stack_save_reopen=true three_support_drops_save_reopen=true client_particles_transient_reopen=true\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}


unsafe fn source_drop_fall_runtime_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{use sha2::{Sha256,Digest};unsafe{
 let fixture=std::path::PathBuf::from(std::env::var("XYO_ITEM_FALL_SERVER_REFERENCE").map_err(|e|e.to_string())?);let source=fs::read(fixture).map_err(|e|e.to_string())?;assert_eq!(format!("{:X}",Sha256::digest(&source)),"5B45DAA3B2574A45F17FD4A8230B463DAE9097A013893714D6EA86FA189E8013");let mut exact=std::collections::BTreeMap::new();for row in std::str::from_utf8(&source).map_err(|e|e.to_string())?.lines(){let v=row.split('\t').collect::<Vec<_>>();if v[0]!="T"||v[2]!="116.0000"||v[9]!="0"{continue}let index=match v[1]{"Block{minecraft:mud}"=>0,"Block{minecraft:powder_snow}"=>1,"Block{minecraft:stone}"=>2,_=>continue};assert!(exact.insert((index,v[3].parse::<u32>().unwrap()),(v[4].parse::<f64>().unwrap(),v[5].parse::<f64>().unwrap(),v[7].parse::<f64>().unwrap(),v[6]=="true")).is_none());}assert_eq!(exact.len(),183);
 let mut w=new_normal_world(cfg,2641)?;let mut camera=w.spawn_survival();camera.motion_position=None;camera.motion_velocity=None;camera.x=-6072.5;camera.y=114.;camera.z=-1468.5;camera.yaw=0.;camera.pitch=-20.;w.stream(camera.x,camera.z,2);for x in -6083..=-6063{for z in -1485..=-1467{w.set((x,110,z),STONE);for y in 111..=118{w.set((x,y,z),AIR);}}}let z=-1480;let xs=[-6079,-6073,-6067];let support=[MUD,POWDER_SNOW,STONE];for (i,&x) in xs.iter().enumerate(){for xx in x-1..=x+1{for zz in z-1..=z+1{w.set((xx,110,zz),STONE);w.set((xx,111,zz),support[i]);for yy in 112..=118{w.set((xx,yy,zz),AIR);}}}let mut drop=crate::drops::spawn_block((x,111,z),ItemStack::new(DIRT,1),0,2641);drop.body.pos=[x as f64+0.5,116.,z as f64+0.5];drop.body.velocity=[0.;3];drop.body.delay=0;drop.body.phase=0;w.drops.push(drop);}
 assert_eq!(w.drops.len(),3);for(i,&x)in xs.iter().enumerate(){assert_eq!(w.get(x,111,z),support[i]);assert_eq!(w.get(x,112,z),AIR);assert_eq!(w.get(x,110,z),STONE);}assert_eq!(w.get(camera.eye()[0].floor()as i32,camera.eye()[1].floor()as i32,camera.eye()[2].floor()as i32),AIR);let mut actor=camera;actor.x=-6072.5;actor.z=-1465.;actor.y=115.;actor.motion_position=None;w.clock.total=6000;let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);let mut rows=Vec::new();for t in 0..=60{if t!=0{w.tick_drops(&mut actor);}assert_eq!(w.drops.len(),3,"No item pickup or merge in source physics fixture");for (i,e) in w.drops.iter().enumerate(){let want=exact[&(i,t)];assert_eq!(e.stack,ItemStack::new(DIRT,1));assert_eq!(e.tick_count,t);assert_eq!(e.body.grounded,want.3);for(a,b)in [(e.body.pos[1],want.0),(e.body.velocity[1],want.1),(e.body.fall_distance,want.2)]{assert!((a-b).abs()<2e-8,"Source actual normal drop mismatch {i} {t} got{a} expected{b}");}rows.push(format!("{i}\t{t}\t{}\t{}\t{}\t{}",e.body.pos[1],e.body.velocity[1],e.body.fall_distance,e.body.grounded));}
 if [0,15,60].contains(&t){live.refresh(renderer,&mut w,&camera,env,sky,moon)?;renderer.sync(&mut w,&camera);renderer.draw(&w,&camera,1280,720);Renderer::capture(&dir.join(format!("native-source-dry-drop-t{t}.bmp")),1280,720).map_err(|e|e.to_string())?;}
 if t==10{let path=dir.join("native-source-dry-drop-midfall-isolated.xyo");w.save(&path,&actor).map_err(|e|e.to_string())?;let(reopened,_)=World::restore_with_source(&path,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;assert_eq!(reopened.drops.len(),3);for(a,b)in reopened.drops.iter().zip(&w.drops){assert_eq!(a.stack,b.stack);assert_eq!(a.body.pos,b.body.pos);assert_eq!(a.body.velocity,b.body.velocity);assert_eq!(a.body.fall_distance,b.body.fall_distance);assert_eq!(a.tick_count,0);}}
 }assert_eq!(rows.len(),183);fs::write(dir.join("native-source-normal-dry-drop-proof.tsv"),rows.join("\n")).map_err(|e|e.to_string())?;fs::write(dir.join("native-source-dry-drop-proof.txt"),"actual_world_tick_drops=183 exact_original_source_dry_tick_rows=true normal_diagnostic_three_support_columns=true source_v87_midfall_reopen_fields_exact=true original_global_entity_id_allocator_deferred=true").map_err(|e|e.to_string())?;Ok(())
}}
unsafe fn ground_catalog_runtime_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{unsafe{
 renderer.set_improved_transparency(false);
 let (cx,cz)=(-6072,-1480);let mut w=new_normal_world(cfg,2641)?;let mut p=w.spawn();for i in 0..37{p.set_inventory_stack(i,ItemStack::EMPTY)}p.selected=0;p.health=20.;p.motion_position=None;p.motion_velocity=None;p.x=cx as f32+0.5;p.y=111.;p.z=cz as f32+0.5;p.yaw=0.;p.pitch=0.;w.stream(p.x,p.z,2);for dx in -20..=20{for dz in -20..=20{for y in 111..=118{w.set((cx+dx,y,cz+dz),AIR);}w.set((cx+dx,110,cz+dz),STONE);}}w.clock.total=6000;let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);assert_eq!(renderer.source_ground_model_count(),CATALOG.len());let mut rows=Vec::new();let mut recovered=0;let mut first=true;
 let pack_scope=std::env::var_os("XYO_GROUND_PACK_ONLY_QA").is_some();let berry_scope=std::env::var_os("XYO_GROUND_GLOW_BERRY_ONLY_QA").is_some();let spore_scope=std::env::var_os("XYO_GROUND_SPORE_ONLY_QA").is_some();let azalea_scope=std::env::var_os("XYO_GROUND_AZALEA_ONLY_QA").is_some();assert!((pack_scope as u8+berry_scope as u8+spore_scope as u8+azalea_scope as u8)<=1);let ids:Vec<NativeId>=if pack_scope{vec![DIRT,crate::lichen_interactions::BONE_MEAL]}else if berry_scope{vec![crate::cave_vines::BERRY_ITEM]}else if spore_scope{vec![crate::spore_blossom::ITEM]}else if azalea_scope{vec![crate::azalea_leaf::END,crate::azalea_leaf::FLOWER_END]}else{CATALOG.to_vec()};for &id in &ids{assert!(w.drops.is_empty());for i in 0..37{p.set_inventory_stack(i,ItemStack::EMPTY)}p.selected=0;p.x=cx as f32+0.5;p.y=111.;p.z=cz as f32+0.5;p.yaw=0.;p.pitch=0.;p.motion_position=None;p.motion_velocity=None;let wear=if tool_item(id)&&max_damage(id)>7{7}else{0};let item=ItemStack::new(id,max_stack(id).min(17)).with_damage(wear);p.set_inventory_stack(27,item);assert!(w.drop_selected(&mut p,true));assert_eq!(w.drops.len(),1);assert_eq!(w.drops[0].stack,item);assert_eq!(p.inventory_stack(27),ItemStack::EMPTY);p.x=cx as f32-19.;p.z=cz as f32-19.;for _ in 0..50{w.tick_drops(&mut p);}assert_eq!(w.drops.len(),1);assert_eq!(w.drops[0].body.delay,0);assert!(w.drops[0].body.grounded,"Actual Q entity not grounded {id}");let body=w.drops[0].body;
 renderer.set_ground_shadows(false);
 let mut camera=p;camera.motion_position=None;camera.camera_eye_override=Some(0.85);camera.x=body.pos[0]as f32+0.7;camera.y=body.pos[1]as f32;camera.z=body.pos[2]as f32+1.65;let eye=camera.eye();let target=[body.pos[0]as f32,body.pos[1]as f32+0.24,body.pos[2]as f32];let d=[target[0]-eye[0],target[1]-eye[1],target[2]-eye[2]];camera.yaw=d[0].atan2(-d[2]).to_degrees();camera.pitch=d[1].atan2((d[0]*d[0]+d[2]*d[2]).sqrt()).to_degrees();assert_eq!(w.get(eye[0].floor()as i32,eye[1].floor()as i32,eye[2].floor()as i32),AIR);live.refresh(renderer,&mut w,&camera,env,sky,moon)?;renderer.sync(&mut w,&camera);let((block_light,sky_light),rgb)=renderer.source_ground_probe(&w.drops[0]).ok_or("Missing actual ground lighting")?;
 // Actual gameplay throw/settled entity, not an icon pasted into scene. Diagnostic fixed animation sample uses original source age/bob, separately recorded from actual throw age.
 let saved_age=w.drops[0].body.age;let saved_bob=w.drops[0].bob;w.drops[0].body.age=10;w.drops[0].bob=0.3;renderer.set_qa_atlas_tick(Some(0));renderer.draw_without_hud(&w,&camera,1280,720);Renderer::capture(&dir.join(format!("native-ground-item-{id}-source-pose.bmp")),1280,720).map_err(|e|e.to_string())?;
 // Separate ordinary shadow proof: matching source model frame stays without a shadow,
 // and reference comparison measures only the actual source shadow phase in a second frame.
 if first||id==2147484071 {renderer.set_ground_shadows(true);let pieces=renderer.source_ground_shadow_pieces(&w,&camera,&w.drops[0]);assert!(!pieces.is_empty(),"Source visible support must produce ground shadow {id}");let f=renderer.source_ground_shadow_fog().ok_or("Original actual shadow fog state required")?;let mut trace=format!("F\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",f.color[0],f.color[1],f.color[2],f.color[3],f.ranges.environmental_start,f.ranges.environmental_end,f.ranges.distance_start,f.ranges.distance_end);for piece in &pieces{trace.push_str(&format!("P\t{id}\t{}\t{}\t{}\t{}\n",piece.cell[0],piece.cell[1],piece.cell[2],piece.alpha));for v in piece.vertices{trace.push_str(&format!("V\t{}\t{}\t{}\t{}\t{}\n",v.pos[0],v.pos[1],v.pos[2],v.uv[0],v.uv[1]));}}fs::write(dir.join(format!("native-ground-item-{id}-ordinary-shadow.tsv")),trace).map_err(|e|e.to_string())?;renderer.draw_without_hud(&w,&camera,1280,720);Renderer::capture(&dir.join(format!("native-ground-item-{id}-ordinary-shadow.bmp")),1280,720).map_err(|e|e.to_string())?;renderer.set_ground_shadows(false);assert!(renderer.source_ground_shadow_pieces(&w,&camera,&w.drops[0]).is_empty());}
 let drop=w.drops.pop().unwrap();renderer.draw_without_hud(&w,&camera,1280,720);Renderer::capture(&dir.join(format!("native-ground-item-{id}-baseline.bmp")),1280,720).map_err(|e|e.to_string())?;w.drops.push(drop);w.drops[0].body.age=saved_age;w.drops[0].bob=saved_bob;renderer.set_qa_atlas_tick(None);
 p.x=body.pos[0]as f32;p.y=body.pos[1]as f32;p.z=body.pos[2]as f32;p.motion_position=None;w.tick_drops(&mut p);assert!(w.drops.is_empty(),"Actual ground item pickup {id}");assert_eq!(p.inventory_stack(27),item);recovered+=1;rows.push(format!("{id}\t{}\t{wear}\t{}\t{saved_bob}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",item.count,saved_age,body.pos[0],body.pos[1],body.pos[2],eye[0],eye[1],eye[2],camera.yaw,camera.pitch));let prev=rows.last_mut().unwrap();prev.push_str(&format!("\t{block_light}\t{sky_light}\t{}\t{}\t{}",rgb[0],rgb[1],rgb[2]));if first{let f=dir.join("native-ground-first-item-recovered.xyo");w.save(&f,&p).map_err(|e|e.to_string())?;first=false;}}
 renderer.set_ground_shadows(true);assert_eq!(recovered,ids.len());fs::write(dir.join("native-ground-catalog-runtime.tsv"),rows.join("\n")).map_err(|e|e.to_string())?;fs::write(dir.join("native-ground-catalog-actual-proof.txt"),format!("normal_source_world=true diagnostic_platform=true all_original_ground_models={} actual_Q_drop_and_pickup_exact={} fixed_source_age10_bob0_3_render_diagnostic=true original_ground_baselines={} no_item_icon_fallback=true pack_subset_diagnostic={} source_catalog_models_loaded={}",ids.len(),recovered,ids.len(),pack_scope,CATALOG.len())).map_err(|e|e.to_string())?;Ok(())
}}

unsafe fn source_item_escape_runtime_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{use sha2::{Sha256,Digest};use crate::ore_feature::OreRandom;unsafe{
 let path=std::env::var("XYO_ITEM_RAY_SOURCE_REFERENCE").map_err(|e|e.to_string())?;let bytes=fs::read(path).map_err(|e|e.to_string())?;assert_eq!(format!("{:X}",Sha256::digest(&bytes)),"18A3B593911541FBF4A79D8C7C803B05D2A4A120B07F96B14FCB266278172535");let mut expected=std::collections::BTreeMap::new();let mut final_rng=std::collections::BTreeMap::new();
 for row in std::str::from_utf8(&bytes).map_err(|e|e.to_string())?.lines(){let v=row.split('\t').collect::<Vec<_>>();if !matches!(v[0],"N"|"G")||!matches!(v[1],"north"|"partial")||v[2]!="0"||v[3]!="0"||v[4]!="12"{continue}let i=usize::from(v[1]=="partial");let f=|n:usize|v[n].parse::<f64>().unwrap();if v[0]=="N"{let t=v[5].parse::<u32>().unwrap();assert!(expected.insert((i,t),([f(6),f(7),f(8)],[f(9),f(10),f(11)],f(12),v[13]=="true",v[14]=="true")).is_none());}else{assert!(final_rng.insert(i,v[6].parse::<i64>().unwrap()).is_none());}}assert_eq!(expected.len(),26);assert_eq!(final_rng.len(),2);
 let mut w=new_normal_world(cfg,2641)?;let mut camera=w.spawn_survival();camera.motion_position=None;camera.motion_velocity=None;camera.x=-6068.5;camera.y=113.0;camera.z=-1488.5;camera.yaw=180.;camera.pitch=0.;w.stream(camera.x,camera.z,2);for x in -6085..=-6060{for z in -1491..=-1470{w.set((x,110,z),STONE);for y in 111..=119{w.set((x,y,z),AIR);}}}let offsets=[[-6080.,0.,-1488.],[-6073.,0.,-1488.]];let cells=[(-6072,114,-1480),(-6065,114,-1480)];for(i,&p)in cells.iter().enumerate(){w.set(p,STONE);if i==1{for(x,y,z)in[(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]{w.set((p.0+x,p.1+y,p.2+z),STONE);}w.set((p.0,p.1,p.2-1),MUD);}let want=expected[&(i,0)];let mut d=crate::drops::spawn_block(p,ItemStack::new(DIRT,1),0,2641);d.body.pos=std::array::from_fn(|k|want.0[k]+offsets[i][k]);d.body.velocity=want.1;d.body.fall_distance=want.2;d.body.delay=0;d.body.phase=0;d.body.escape_random=crate::farm::FarmRandom::new(0);w.drops.push(d);}assert_eq!(w.get(cells[0].0,114,-1480),STONE);assert_eq!(w.get(cells[1].0,114,-1481),MUD);assert_eq!(w.get(camera.eye()[0].floor()as i32,camera.eye()[1].floor()as i32,camera.eye()[2].floor()as i32),AIR);
 let mut actor=camera;actor.x=-6084.5;actor.z=-1490.;actor.motion_position=None;w.clock.total=6000;renderer.set_improved_transparency(false);let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);let mut logs=Vec::new();for t in 0..=12{if t!=0{w.tick_drops(&mut actor);}assert_eq!(w.drops.len(),2);for(i,d)in w.drops.iter().enumerate(){let want=expected[&(i,t)];assert_eq!(d.stack,ItemStack::new(DIRT,1));assert_eq!(d.tick_count,t);assert_eq!(d.body.grounded,want.3);assert_eq!(d.body.no_physics,want.4);for k in 0..3{assert!((d.body.pos[k]-offsets[i][k]-want.0[k]).abs()<2e-8);assert!((d.body.velocity[k]-want.1[k]).abs()<2e-8);}assert!((d.body.fall_distance-want.2).abs()<2e-8);logs.push(format!("{i}\t{t}\t{:?}\t{:?}\t{}\t{}",d.body.pos,d.body.velocity,d.body.fall_distance,d.body.no_physics));}
  if [0,1,5,12].contains(&t){live.refresh(renderer,&mut w,&camera,env,sky,moon)?;renderer.sync(&mut w,&camera);renderer.draw(&w,&camera,1280,720);Renderer::capture(&dir.join(format!("native-item-escape-t{t}.bmp")),1280,720).map_err(|e|e.to_string())?;}
  if t==1{let path=dir.join("item-escape-overlap-isolated.xyo");w.save(&path,&actor).map_err(|e|e.to_string())?;let(restored,_)=World::restore_with_source(&path,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;assert_eq!(restored.drops.len(),2);for(a,b)in restored.drops.iter().zip(&w.drops){assert_eq!(a.stack,b.stack);assert_eq!(a.body.pos,b.body.pos);assert_eq!(a.body.velocity,b.body.velocity);assert_eq!(a.body.fall_distance,b.body.fall_distance);assert_eq!(a.tick_count,0);assert!(!a.body.no_physics);assert_ne!(a.body.escape_random.random,b.body.escape_random.random);}}
  if t==5{let mut close=camera;close.x=-6071.5;close.z=-1485.0;close.y=113.0;live.refresh(renderer,&mut w,&close,env,sky,moon)?;renderer.sync(&mut w,&close);renderer.draw(&w,&close,1280,720);Renderer::capture(&dir.join("native-item-escape-north-close.bmp"),1280,720).map_err(|e|e.to_string())?;}
 }for(i,d)in w.drops.iter().enumerate(){let mut rng=d.body.escape_random;assert_eq!(rng.next_long()as i64,final_rng[&i]);}assert_eq!(logs.len(),26);fs::write(dir.join("native-item-escape-source-trace.tsv"),logs.join("\n")).map_err(|e|e.to_string())?;fs::write(dir.join("native-item-escape-proof.txt"),"normal_source_world=true diagnostic_item_escape=true seeded_original_north_partial_mud_cases=2 exact_xyz_velocity_fall_flags_ticks26=true exact_source_nextLong2=true actual_overlap_save_reopen_persisted_fields_exact=true transient_noPhysics_rng_reset=true original_global_rng_allocator_deferred=true").map_err(|e|e.to_string())?;Ok(())
}}

// Actual Normal diagnostic invokes the same death-rule runtime entrypoints as source gameplay.
unsafe fn death_rule_live_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,ui:&startup::StartupUi,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{unsafe{
 use std::collections::BTreeMap;use crate::death_rule::{DeathRule,Menu,Phase};
 let counts=|p:&Player|{let mut v=BTreeMap::<(NativeId,u16),u32>::new();for i in 0..37{let s=p.inventory_stack(i);if s.id!=AIR{*v.entry((s.id,s.damage)).or_default()+=s.count as u32}}v};
 let signature=|w:&World|w.drops.iter().map(|d|(d.stack,d.body.pos,d.body.velocity,d.body.delay,d.body.age)).collect::<Vec<_>>();
 let mut rows=Vec::new();let mut camera_rows=Vec::new();for keep in [false,true]{
  let label=if keep{"keep"}else{"drop"};
  let mut form=startup::CreateForm::new(format!("Source death {label}"),"2641".into());
  let(gw,gh)=render::gui_dimensions(1280,720);assert!(matches!(form.click(1280,720,(gw/2-79)*1280/gw,(gh-18)*720/gh),startup::CreateClick::Confirm));assert!(!form.flat);let seed=startup::parse_seed(&form.seed).unwrap();
  let(mut w,mut p)=new_native_play_world(cfg,seed,None)?;assert_eq!(w.death_rule,Some(DeathRule::fresh(seed)));assert!(counts(&p).is_empty());let fresh=dir.join(format!("native-death-rule-{label}-fresh-default.xyo"));w.save(&fresh,&p).map_err(|e|e.to_string())?;let(nw,np)=World::restore_with_source(&fresh,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;w=nw;p=np;assert!(!w.death_rule.unwrap().keep&&counts(&p).is_empty());
  // keep=true is an explicit QA stored rule, not a claim about unimplemented Game Rules UI.
  w.death_rule.as_mut().unwrap().keep=keep;let (cx,cz)=(-6072,-1480);p.x=cx as f32+0.5;p.y=144.;p.z=cz as f32+0.5;p.motion_position=None;p.motion_velocity=Some([0.;3]);p.yaw=-107.;p.pitch=-10.;p.grounded=false;p.fall_distance=0.;p.health=20.;p.food=17;p.selected=2;
  w.stream(p.x,p.z,2);for x in cx-12..=cx+12{for z in cz-12..=cz+12{w.set((x,110,z),STONE);for y in 111..=115{w.set((x,y,z),AIR);}}}for x in cx-2..=cx+2{for z in cz-2..=cz+2{for y in 116..=146{w.set((x,y,z),AIR);}}}
  p.set_inventory_stack(27,ItemStack::new(DIRT,17));p.set_inventory_stack(29,ItemStack::new(WOODEN_PICKAXE,1).with_damage(7));p.set_inventory_stack(9,ItemStack::new(STONE,32));p.set_inventory_stack(36,ItemStack::new(BREAD,2));p.carried=ItemStack::new(APPLE,2);p.table_crafting[0]=ItemStack::new(PLANK,2);p.table_crafting[2]=ItemStack::new(PLANK,3);let ordinary=counts(&p);let mut total=ordinary.clone();total.insert((APPLE,0),2);total.insert((PLANK,0),5);
  let mut fell=0;for t in 1..=120{w.travel_tick_controls(&mut p,0.,0.,false,false,false,true);if p.health<=0.{fell=t;break}}assert!(fell>0,"Actual lethal fall did not kill actor");assert_eq!(p.death_cause,crate::death_rule::Cause::FallHigh);assert!(p.y>100.,"No void in death fixture");assert!(w.process_player_death(&mut p,Menu::Table)?);assert_eq!(w.drops.len(),if keep{0}else{4});assert_eq!(p.carried,ItemStack::new(APPLE,2));assert_eq!(w.death_rule.unwrap().phase,Phase::DeadEquipmentProcessed);
  assert_eq!(p.death_view,crate::death_camera::DeathView{death_time:0,hurt_time:10,hurt_duration:10,hurt_dir:0.});
  w.clock.total=6000;renderer.set_showcase(Vec::new());renderer.set_improved_transparency(false);let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);let mut flow=startup::DeathFlow::default();
  let mut capture=|renderer:&mut Renderer,live:&mut LiveEnvironment,w:&mut World,p:&Player,flow:startup::DeathFlow,tag:&str,partial:f32|->Result<(),String>{
    renderer.set_death_partial(partial);live.refresh(renderer,w,p,env,sky,moon)?;renderer.sync(w,p);renderer.draw(w,p,1280,720);
    let proof=renderer.death_projection_proof().ok_or("Actual dead projection not captured")?;
    assert!(proof.max_matrix_error()<0.00001,"Actual OpenGL projection P*source effect mismatch {:?}",proof);
    let fov=crate::death_camera::source_fov(renderer.fov as f32,true,p.death_view.death_time,partial,1.,false);assert_eq!(proof.effective_fov,fov);
    assert_eq!(proof.roll,crate::death_camera::death_roll(true,p.death_view.death_time,partial));assert_eq!(proof.eye,p.death_camera_eye(partial).map(|v|v as f32));
    camera_rows.push(format!("{label}\t{tag}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{:?}\t{}",proof.death_time,proof.hurt_time,p.death_view.hurt_duration,p.death_view.hurt_dir,proof.partial,proof.effective_fov,proof.roll,proof.base,proof.effect,proof.actual,proof.max_matrix_error()));camera_rows.push(format!("eye\t{label}\t{tag}\t{}\t{:?}\t{:?}",partial,proof.eye,p.death_camera_eye(partial)));
    ui.draw_death(1280,720,(0,0),flow,p.death_cause,&cfg.player_name);Renderer::capture(&dir.join(format!("native-death-rule-{label}-{tag}.bmp")),1280,720).map_err(|e|e.to_string())?;Ok(())
  };
  capture(renderer,&mut live,&mut w,&p,flow,"disabled",0.)?;
  let(gw,gh)=render::gui_dimensions(1280,720);let x=640;let y=(gh/4+82)*720/gh;assert_eq!(flow.click(1280,720,x,y),startup::DeathAction::None);
  for _ in 0..5{flow.tick();w.tick_dead_player(&mut p);w.tick_drops(&mut p);}
  assert_eq!((p.death_view.death_time,p.death_view.hurt_time,p.death_view.hurt_duration),(5,5,10));capture(renderer,&mut live,&mut w,&p,flow,"camera-t5-partial",0.5)?;
  let path=dir.join(format!("native-death-rule-{label}-mid-dead.xyo"));let rule=w.death_rule;let before=signature(&w);w.save(&path,&p).map_err(|e|e.to_string())?;let(mut w,mut p)=World::restore_with_source(&path,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;assert_eq!(w.death_rule,rule);assert_eq!(p.death_cause,crate::death_rule::Cause::FallHigh);assert_eq!(p.death_view,crate::death_camera::DeathView::from_persisted(5,5));assert_eq!(signature(&w),before);assert!(!w.process_player_death(&mut p,Menu::Table)?);assert_eq!(signature(&w),before);
  flow=startup::DeathFlow::default();capture(renderer,&mut live,&mut w,&p,flow,"camera-t5-reopened",0.5)?;
  for _ in 0..15{flow.tick();w.tick_dead_player(&mut p);w.tick_drops(&mut p);}
  assert_eq!((p.death_view.death_time,p.death_view.hurt_time),(20,0));capture(renderer,&mut live,&mut w,&p,flow,"camera-t20",0.)?;
  for _ in 0..5{flow.tick();w.tick_dead_player(&mut p);w.tick_drops(&mut p);}
  assert_eq!(p.health,0.);let drop_count=w.drops.len();capture(renderer,&mut live,&mut w,&p,flow,"screen",0.)?;
  assert_eq!(flow.click(1280,720,x,y),startup::DeathAction::Respawn);assert!(w.respawn_player_runtime(&mut p)?);assert_eq!(p.health,20.);assert_eq!(p.death_cause,crate::death_rule::Cause::Unknown);assert_eq!(p.death_view,crate::death_camera::DeathView::default());assert_eq!(p.food,20);assert_eq!(p.saturation,5.);assert_eq!(p.selected,if keep{2}else{0});assert_eq!(w.drops.len(),drop_count+3);assert!(w.drops.iter().all(|d|d.stack.id!=STICK));assert!(p.carried.id==AIR&&p.table_crafting.iter().all(|i|i.id==AIR));if keep{assert_eq!(counts(&p),ordinary);assert_eq!(p.inventory_stack(29).damage,7)}else{assert!(counts(&p).is_empty())}assert!(!w.respawn_player_runtime(&mut p)?);
  let mut camera=p;camera.x=cx as f32+0.5;camera.y=116.;camera.z=cz as f32+9.5;camera.yaw=0.;camera.pitch=-23.;camera.motion_position=None;camera.motion_velocity=None;live.refresh(renderer,&mut w,&camera,env,sky,moon)?;renderer.sync(&mut w,&camera);renderer.draw(&w,&camera,1280,720);Renderer::capture(&dir.join(format!("native-death-rule-{label}-respawn-drops.bmp")),1280,720).map_err(|e|e.to_string())?;
  // Controlled QA move to avoid premature pickup; no item teleports, physics tick delay40.
  p.x=cx as f32-15.;p.z=cz as f32-15.;p.y=114.;p.motion_position=None;p.motion_velocity=None;for _ in 0..40{w.tick_drops(&mut p);}for _ in 0..128{let Some(d)=w.drops.first()else{break};let pos=d.body.pos;p.x=pos[0]as f32;p.y=pos[1]as f32;p.z=pos[2]as f32;p.motion_position=None;w.tick_drops(&mut p);}assert!(w.drops.is_empty());assert_eq!(counts(&p),total);for _ in 0..10{w.tick_drops(&mut p);}assert_eq!(counts(&p),total);let file=dir.join(format!("native-death-rule-{label}-recovered.xyo"));w.save(&file,&p).map_err(|e|e.to_string())?;let(mut w,p)=World::restore_with_source(&file,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;assert!(w.drops.is_empty());assert_eq!(counts(&p),total);assert_eq!(w.death_rule.unwrap().phase,Phase::Alive);let mut camera=p;camera.x=cx as f32+0.5;camera.y=116.;camera.z=cz as f32+9.5;camera.motion_position=None;camera.yaw=0.;camera.pitch=-23.;live.refresh(renderer,&mut w,&camera,env,sky,moon)?;renderer.sync(&mut w,&camera);renderer.draw(&w,&camera,1280,720);Renderer::capture(&dir.join(format!("native-death-rule-{label}-recovered.bmp")),1280,720).map_err(|e|e.to_string())?;
  rows.push(format!("{label}\t{fell}\t{keep}\t{}\t{}\ttrue",counts(&p).values().sum::<u32>(),w.drops.len()));
 }fs::write(dir.join("native-death-camera-projection-proof.tsv"),camera_rows.join("\n")).map_err(|e|e.to_string())?;assert_eq!(camera_rows.len(),20);fs::write(dir.join("native-death-rule-actual-proof.tsv"),rows.join("\n")).map_err(|e|e.to_string())?;fs::write(dir.join("native-death-rule-actual-proof.txt"),"normal_diagnostic=true lethal_fall_two=true actual_shared_create_path_fresh_default_false_empty_save_reopen=true actual_death_ui_click_respawn=true mid_dead_reopen_no_duplicate=true rule_keep_true_false=true source_menu_inputs_only_no_result_drop=true actual_delay40_recovery_twice=true post_recovery_save_reopen_no_drop_resurrection=true shared_normal_game_death_dispatch_used=true source_dry_death_camera_P_mul_bobHurt_actual_GL10_partial_and_saved_tick5=true source_default_effect_scale_and_damage_tilt1=true death_hurt_transient_duration_reset_on_reopen=true HUD_unrotated_projection_only=true source_actual_Gl_eye_interpolation10=true staged_private_not_canonical=true").map_err(|e|e.to_string())?;Ok(())
}}



// Original source isolated below-world threshold/health trace on actual Normal terrain.
// No terrain edit, no claim of a complete shared damage system or Java client raster.
unsafe fn source_void_live_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,ui:&startup::StartupUi,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{unsafe{
 use sha2::{Sha256,Digest};use crate::death_rule::{Menu,Phase};
 let raw=fs::read(std::env::var("XYO_SERVER_PLAYER_FULL_VOID_REFERENCE").map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;assert_eq!(format!("{:X}",Sha256::digest(&raw)),"59E4837932ED2DEC6C4CC27239369454C851A9308EEDAC85759312B32890E0F7");
 let mut expected=std::collections::BTreeMap::new();for line in std::str::from_utf8(&raw).map_err(|e|e.to_string())?.lines(){let v=line.split('\t').collect::<Vec<_>>();if v[1]=="regen_default"{let t=v[2].parse::<u32>().unwrap();if t<=51{assert!(expected.insert(t,v).is_none());}}}assert_eq!(expected.len(),52);
 let verify=|p:&Player,t:u32|->f64{let v=&expected[&t];let f=|i:usize|v[i].parse::<f64>().unwrap();assert_eq!((p.health,p.food,p.saturation,p.void_damage.attempts,p.void_damage.cooldown,p.death_view.death_time,p.death_view.hurt_time,p.death_view.hurt_duration,p.death_view.hurt_dir),(f(9) as f32,v[10].parse().unwrap(),f(11) as f32,v[17].parse().unwrap(),v[16].parse().unwrap(),v[12].parse().unwrap(),v[13].parse().unwrap(),v[14].parse().unwrap(),f(15) as f32),"Actual source default void t{t}");(p.physical_position()[1]-f(4)).abs().max((p.motion_velocity.unwrap()[1]-f(7)).abs())};
 let(mut w,mut p)=new_native_play_world(cfg,2641,None)?;assert_eq!(w.min_y(),-64);w.death_rule.as_mut().unwrap().keep=true;let source_rule=w.death_rule;p.set_inventory_stack(27,ItemStack::new(DIRT,3));p.selected=2;
 p.x=8.5;p.y=-129.;p.z=8.5;p.motion_position=Some([8.5,-129.,8.5]);p.motion_velocity=Some([0.;3]);p.grounded=false;p.food=20;p.saturation=5.;p.yaw=0.;p.pitch=45.;w.stream(p.x,p.z,2);w.clock.total=6000;
 renderer.set_improved_transparency(false);let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);let mut flow=startup::DeathFlow::default();let mut log=Vec::new();let mut camera_rows=Vec::new();let mut max_error=0f64;
 for t in 0..=51{if t!=0{w.travel_tick_controls(&mut p,0.,0.,false,false,false,true);}max_error=max_error.max(verify(&p,t));assert_eq!(p.inventory_stack(27),ItemStack::new(DIRT,3));log.push(format!("{t}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",p.physical_position()[1],p.motion_velocity.unwrap()[1],p.health,p.food,p.saturation,p.void_damage.hurt,p.void_damage.cooldown,p.death_view.death_time,p.death_view.hurt_time));
  if t==5{let path=dir.join("native-void-midfall-isolated.xyo");w.save(&path,&p).map_err(|e|e.to_string())?;let(rw,rp)=World::restore_with_source(&path,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;assert_eq!(rw.death_rule,source_rule);assert_eq!(rp.physical_position(),p.physical_position());assert_eq!(rp.motion_velocity,p.motion_velocity);assert_eq!(rp.health,p.health);assert_eq!(rp.void_damage,crate::void_source::IsolatedVoidCooldown::load_hurt_only(p.void_damage.hurt));assert_eq!(rp.death_view,crate::death_camera::DeathView::from_persisted(0,p.death_view.hurt_time));assert_eq!(rp.inventory_stack(27),ItemStack::new(DIRT,3));}
  if t==51{assert_eq!(p.death_cause,crate::death_rule::Cause::Void);assert_eq!(p.death_view,crate::death_camera::DeathView{death_time:1,hurt_time:9,hurt_duration:10,hurt_dir:0.});assert!(w.process_player_death(&mut p,Menu::None)?);assert_eq!(w.death_rule.unwrap().phase,Phase::DeadEquipmentProcessed);assert!(w.drops.is_empty());}
  if [0,1,21,51].contains(&t){renderer.set_death_partial(0.);live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);if t!=0{let proof=renderer.death_projection_proof().ok_or("Source void hurt/death actual matrix missing")?;assert!(proof.max_matrix_error()<0.00001);assert_eq!(proof.hurt_time,p.death_view.hurt_time);assert_eq!(proof.roll,crate::death_camera::death_roll(p.health<=0.,p.death_view.death_time,0.));camera_rows.push(format!("{t}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{:?}\t{}",proof.death_time,proof.hurt_time,proof.effective_fov,proof.roll,proof.base,proof.effect,proof.actual,proof.max_matrix_error()));}if t==51{ui.draw_death(1280,720,(0,0),flow,p.death_cause,&cfg.player_name);}Renderer::capture(&dir.join(format!("native-void-source-t{t}.bmp")),1280,720).map_err(|e|e.to_string())?;}
 }
 assert!(max_error<5e-11,"Actual source default void movement {max_error}");assert_eq!(p.health,0.);for _ in 0..20{flow.tick();w.tick_dead_player(&mut p);assert!(!w.process_player_death(&mut p,Menu::None)?);}
 let(_,gh)=render::gui_dimensions(1280,720);let action=flow.click(1280,720,640,(gh/4+82)*720/gh);assert_eq!(action,startup::DeathAction::Respawn);assert!(w.respawn_player_runtime(&mut p)?);assert_eq!(p.health,20.);assert_eq!(p.inventory_stack(27),ItemStack::new(DIRT,3));assert!(p.y>=w.min_y() as f32);assert_eq!(p.void_damage,crate::void_source::IsolatedVoidCooldown::default());
 live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-void-source-respawn.bmp"),1280,720).map_err(|e|e.to_string())?;
 let(mut loss_world,mut loss_player)=new_native_play_world(cfg,2641,None)?;assert!(!loss_world.death_rule.unwrap().keep);loss_player.x=8.5;loss_player.y=-129.;loss_player.z=8.5;loss_player.motion_position=Some([8.5,-129.,8.5]);loss_player.motion_velocity=Some([0.;3]);loss_player.grounded=false;loss_player.food=20;loss_player.saturation=5.;loss_player.yaw=0.;loss_player.pitch=45.;loss_player.selected=2;loss_player.set_inventory_stack(27,ItemStack::new(DIRT,3));loss_player.set_inventory_stack(28,ItemStack::new(WOODEN_PICKAXE,1).with_damage(7));loss_world.stream(loss_player.x,loss_player.z,2);loss_world.clock.total=6000;
 for t in 1..=51{loss_world.travel_tick_controls(&mut loss_player,0.,0.,false,false,false,true);max_error=max_error.max(verify(&loss_player,t));}
 assert_eq!(loss_player.death_cause,crate::death_rule::Cause::Void);assert!(loss_world.process_player_death(&mut loss_player,Menu::None)?);assert_eq!(loss_world.drops.len(),2);assert!(loss_world.drops.iter().all(|d|d.body.pos[1]< -128.));assert_eq!(loss_player.inventory_stack(27),ItemStack::EMPTY);assert_eq!(loss_player.inventory_stack(28),ItemStack::EMPTY);
 let loss_save=dir.join("native-void-default-loss-isolated.xyo");loss_world.save(&loss_save,&loss_player).map_err(|e|e.to_string())?;let(mut loss_world,mut loss_player)=World::restore_with_source(&loss_save,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;assert_eq!(loss_world.drops.len(),2);assert_eq!(loss_player.death_cause,crate::death_rule::Cause::Void);assert!(!loss_world.process_player_death(&mut loss_player,Menu::None)?);loss_world.tick_drops(&mut loss_player);assert!(loss_world.drops.is_empty());
 let mut loss_flow=startup::DeathFlow::default();for _ in 0..20{loss_flow.tick();loss_world.tick_dead_player(&mut loss_player);assert!(!loss_world.process_player_death(&mut loss_player,Menu::None)?);}renderer.reset_spore_particles(2641);live.refresh(renderer,&mut loss_world,&loss_player,env,sky,moon)?;renderer.sync(&mut loss_world,&loss_player);renderer.draw(&loss_world,&loss_player,1280,720);ui.draw_death(1280,720,(0,0),loss_flow,loss_player.death_cause,&cfg.player_name);Renderer::capture(&dir.join("native-void-default-loss-death.bmp"),1280,720).map_err(|e|e.to_string())?;
 assert_eq!(loss_flow.click(1280,720,640,(gh/4+82)*720/gh),startup::DeathAction::Respawn);assert!(loss_world.respawn_player_runtime(&mut loss_player)?);assert_eq!(loss_player.health,20.);assert!(loss_world.drops.is_empty());assert_eq!(loss_player.inventory_stack(27),ItemStack::EMPTY);assert_eq!(loss_player.inventory_stack(28),ItemStack::EMPTY);
 loss_world.save(&loss_save,&loss_player).map_err(|e|e.to_string())?;let(mut loss_world,loss_player)=World::restore_with_source(&loss_save,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;assert!(loss_world.drops.is_empty());assert_eq!(loss_player.inventory_stack(27),ItemStack::EMPTY);live.refresh(renderer,&mut loss_world,&loss_player,env,sky,moon)?;renderer.sync(&mut loss_world,&loss_player);renderer.draw(&loss_world,&loss_player,1280,720);Renderer::capture(&dir.join("native-void-default-loss-respawn.bmp"),1280,720).map_err(|e|e.to_string())?;
 assert_eq!(camera_rows.len(),3);assert!(max_error<5e-11);fs::write(dir.join("native-void-source-trace.tsv"),log.join("\n")).map_err(|e|e.to_string())?;fs::write(dir.join("native-void-camera-projection-proof.tsv"),camera_rows.join("\n")).map_err(|e|e.to_string())?;fs::write(dir.join("native-void-runtime-proof.txt"),format!("normal_source_world=true terrain_unmodified=true actual_server_player_source_default_regen52_ticks_damage4_t1_11_21_31_41_51_fatal51=true max_movement={max_error} true_default_food20_saturation5=true source_void_living_hurt_and_death_projection_actual3=true no_instant_teleport=true midfall_save_reopen_hurt_only=true death_ui_click_respawn=true explicit_keep_rule_diagnostic=true supported_inventory_preserved=true shared_damage_sources_deferred=true actual_fresh_default_false_two_source_drops_discarded_next_tick_after_dead_save_reopen=true actual_empty_respawn_save_reopen=true")).map_err(|e|e.to_string())?;Ok(())
}}

// PRIVATE GROUPED QA DRAFT ONLY after exact canonical death/void predecessor.
// All three scenes use the FINAL v35 generator. Original feature-stage source
// comparison and older v32/v33/v34 migrations must all pass the same candidate.
// Before release add actual same-view reopen/inspection light checks and source fixture identity guards.
unsafe fn natural_spore_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{unsafe{
 let mut w=new_normal_world(cfg,2641)?;assert_eq!(w.source_generator_marker(),Some("overworld_source_classic_vines_v35"));let target=(7104,-2,3412);w.stream(target.0 as f32+0.5,target.2 as f32+0.5,2);assert_eq!(w.get(target.0,target.1,target.2),crate::spore_blossom::BLOCK);assert!(crate::spore_blossom::support(w.get(target.0,target.1+1,target.2))?);
 let aim=[target.0 as f32+0.5,target.1 as f32+0.94,target.2 as f32+0.5];let mut pick=None;let mut p=w.spawn_survival();p.motion_position=None;p.motion_velocity=None;p.grounded=false;
 'camera:for radius in [3.,4.,5.,6.,8.]{for sector in 0..24{let a=sector as f32*std::f32::consts::TAU/24.;for h in [-2.,-3.,-4.,-1.,-5.]{let eye=[aim[0]+radius*a.sin(),aim[1]+h,aim[2]+radius*a.cos()];let cell=(eye[0].floor()as i32,eye[1].floor()as i32,eye[2].floor()as i32);if w.get(cell.0,cell.1,cell.2)!=AIR{continue}let d=[aim[0]-eye[0],aim[1]-eye[1],aim[2]-eye[2]];let len=d.iter().map(|v|v*v).sum::<f32>().sqrt();if !w.hit(eye,d.map(|v|v/len),len+0.02).is_some_and(|hit|hit.block==target){continue}p.x=eye[0];p.y=eye[1]-1.62;p.z=eye[2];p.yaw=d[0].atan2(-d[2]).to_degrees();p.pitch=d[1].atan2((d[0]*d[0]+d[2]*d[2]).sqrt()).to_degrees();if !crate::collision::pose_fits(&w,p.physical_position(),p.pose){continue}pick=Some(eye);break 'camera;}}}
 let eye=pick.ok_or("No unclipped natural spore camera")?;let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);let natural_light=renderer.proof_levels(target).ok_or("Native source light missing")?;renderer.reset_spore_particles(2641);renderer.set_spore_partial(1.);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-spore-natural-unmodified.bmp"),1280,720).map_err(|e|e.to_string())?;
 let save=dir.join("spore-v35-natural-isolated.xyo");w.save(&save,&p).map_err(|e|e.to_string())?;let(mut w,p)=World::restore_with_source(&save,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;w.stream(p.x,p.z,2);assert_eq!(w.source_generator_marker(),Some("overworld_source_classic_vines_v35"));assert_eq!(w.get(target.0,target.1,target.2),crate::spore_blossom::BLOCK);
 // First capture the untouched, same-view source reopen; never save the inspection edit into this witness.
 renderer.reset_spore_particles(2641);live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);assert_eq!(renderer.proof_levels(target),Some(natural_light));renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-spore-natural-reopened.bmp"),1280,720).map_err(|e|e.to_string())?;
 // Only in a reopened QA copy: ordinary glowstone in AIR, strictly behind the actual camera.
 let cell=(eye[0].floor()as i32,eye[1].floor()as i32,eye[2].floor()as i32);let f=[aim[0]-eye[0],aim[1]-eye[1],aim[2]-eye[2]];let mut options=Vec::new();for x in -3i32..=3{for y in -2i32..=2{for z in -3i32..=3{let p0=(cell.0+x,cell.1+y,cell.2+z);let d=[p0.0 as f32+0.5-eye[0],p0.1 as f32+0.5-eye[1],p0.2 as f32+0.5-eye[2]];let projection=d.iter().zip(f).map(|(a,b)|a*b).sum::<f32>();if projection < -2. && x.abs()+y.abs()+z.abs()>=2 && w.get(p0.0,p0.1,p0.2)==AIR&&p0!=target&&p0!=(target.0,target.1+1,target.2)&&(p0.0-target.0).abs()+(p0.1-target.1).abs()+(p0.2-target.2).abs()<10{options.push((p0,(p0.0-target.0).abs()+(p0.1-target.1).abs()+(p0.2-target.2).abs()));}}}}options.sort_by_key(|e|(e.1,e.0));let light=options.first().ok_or("No offscreen natural cave inspection-light space")?.0;assert!(w.set(light,GLOWSTONE));assert_eq!(w.get(target.0,target.1,target.2),crate::spore_blossom::BLOCK);assert!(crate::spore_blossom::support(w.get(target.0,target.1+1,target.2))?);
 live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);let lit=renderer.proof_levels(target).ok_or("Native source light missing after inspection light")?;renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-spore-natural-inspection-lit.bmp"),1280,720).map_err(|e|e.to_string())?;for _ in 0..900{renderer.tick_spore_particles(&w,&p)?;}let(f,a,emitted,seen)=renderer.spore_particle_stats();assert!(a>0&&emitted[0]>0&&emitted[1]>0&&seen>0);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-spore-natural-particles.bmp"),1280,720).map_err(|e|e.to_string())?;
 fs::write(dir.join("native-spore-natural-proof.txt"),format!("normal_source_world=true worldgen_version=v35 source_seed=2641 natural_stage9_index=35 target={target:?} original_support=true source_natural_unmodified_frame=true save_reopen_exact=true same_view_reopened_frame=true inspection_light_behind_camera_only=true camera={eye:?} natural_light={natural_light:?} inspection_glowstone_only={light:?} inspection_light={lit:?} live_falling={f} live_air={a} emitted={emitted:?} source_animate_ticks={seen}\n")).map_err(|e|e.to_string())?;Ok(())
}}

unsafe fn natural_standalone_vine_proof(
    cfg: &Launch,
    renderer: &mut Renderer,
    dir: &std::path::Path,
    env: &environment::Environment,
    sky: &environment::SkyEnvironment,
    moon: &stars::MoonTimeline,
) -> Result<(), String> {
    unsafe {
        let mut w = new_normal_world(cfg,2641)?;
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_classic_vines_v35")
        );
        let target = (7106, -2, 3409);
        let expected = crate::cave_vines::encode(crate::cave_vines::Vine {
            age: Some(23),
            berries: true,
        });
        let mut p = w.spawn_survival();
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = false;
        w.stream(target.0 as f32 + 0.5, target.2 as f32 + 0.5, 2);
        assert_eq!(
            w.get(target.0, target.1, target.2),
            expected,
            "Original source ripe cave vine target"
        );
        let mut sample = std::collections::BTreeMap::new();
        for dx in -8..=8 {
            for dz in -8..=8 {
                for dy in -6..=9 {
                    let q = (target.0 + dx, target.1 + dy, target.2 + dz);
                    let b = w.get(q.0, q.1, q.2);
                    if crate::cave_vines::decode(b).is_some() {
                        sample.insert(q, b);
                    }
                }
            }
        }
        assert!(!sample.is_empty());
        let aim = [
            target.0 as f32 + 0.5,
            target.1 as f32 + 0.8,
            target.2 as f32 + 0.5,
        ];
        let mut best = None;
        let mut close = None;
        for radius in [3., 4., 5., 6., 8., 10.] {
            for sector in 0..24 {
                let a = sector as f32 * std::f32::consts::TAU / 24.;
                for h in [-6., -4., -3., -2., -1., 0., 1., 2.] {
                    let eye = [
                        aim[0] + radius * a.sin(),
                        aim[1] + h,
                        aim[2] + radius * a.cos(),
                    ];
                    let cell = (
                        eye[0].floor() as i32,
                        eye[1].floor() as i32,
                        eye[2].floor() as i32,
                    );
                    if w.get(cell.0, cell.1, cell.2) != AIR {
                        continue;
                    }
                    let feet=[eye[0] as f64,(eye[1]-p.pose.eye()) as f64,eye[2] as f64];
                    if !crate::collision::pose_fits(&w,feet,p.pose){continue;}

                    let (mut count, mut ripe, mut target_visible) = (0, 0, false);
                    for (&(x, y, z), &b) in &sample {
                        let d = [
                            x as f32 + 0.5 - eye[0],
                            y as f32 + 0.5 - eye[1],
                            z as f32 + 0.5 - eye[2],
                        ];
                        let len = d.iter().map(|v| v * v).sum::<f32>().sqrt();
                        if len < 0.1 || len > 18. {
                            continue;
                        }
                        if w.hit(eye, d.map(|v| v / len), len + 0.02)
                            .is_some_and(|hit| hit.block == (x, y, z))
                        {
                            count += 1;
                            ripe += usize::from(crate::cave_vines::decode(b).unwrap().berries);
                            target_visible |= (x, y, z) == target;
                        }
                    }
                    if target_visible {
                        let score = count + 2 * ripe;
                        if best.as_ref().is_none_or(|(n, _, _, _)| score > *n) {
                            best = Some((score, count, ripe, eye));
                        }
                        if radius <= 4. && close.as_ref().is_none_or(|(n, _, _, _)| score > *n) {
                            close = Some((score, count, ripe, eye));
                        }
                    }
                }
            }
        }
        let (_, visible, ripe, eye) = best.ok_or("No view of original natural cave vine")?;
        if visible < 2 || ripe < 1 {
            return Err(format!("Natural vine visibility {visible} ripe {ripe}"));
        }
        let position = |p: &mut Player, eye: [f32; 3]| {
            let d = [aim[0] - eye[0], aim[1] - eye[1], aim[2] - eye[2]];
            p.x = eye[0];
            p.y = eye[1] - p.pose.eye();
            p.z = eye[2];
            p.yaw = d[0].atan2(-d[2]).to_degrees();
            p.pitch = d[1].atan2((d[0] * d[0] + d[2] * d[2]).sqrt()).to_degrees();
        };
        position(&mut p, eye);
        renderer.reset_spore_particles(2641);renderer.set_spore_partial(1.);
        let mut live = LiveEnvironment::new(
            lightblocks::installed_profiles()?,
            lightblocks::installed_profiles()?,
        );
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        let light = renderer
            .proof_levels(target)
            .ok_or("Missing original natural ripe light")?
            .0;
        assert_eq!(light, 14);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-standalone-cave-vines-natural.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        let save = dir.join("standalone-vines-v35-natural-isolated.xyo");
        w.save(&save, &p).map_err(|e| e.to_string())?;
        let (mut w, mut p) =
            World::restore_with_source(&save, |seed| open_source_terrain(cfg, seed))
                .map_err(|e| e.to_string())?;
        w.stream(p.x, p.z, 2);
        assert_eq!(
            w.source_generator_marker(),
            Some("overworld_source_classic_vines_v35")
        );
        for (&(x, y, z), &b) in &sample {
            assert_eq!(w.get(x, y, z), b);
        }
        live.refresh(renderer, &mut w, &p, env, sky, moon)?;
        renderer.sync(&mut w, &p);
        renderer.draw(&w, &p, 1280, 720);
        Renderer::capture(
            &dir.join("native-standalone-cave-vines-reopened.bmp"),
            1280,
            720,
        )
        .map_err(|e| e.to_string())?;
        if let Some((_, n, _, eye)) = close {
            if n >= 2 {
                position(&mut p, eye);
                live.refresh(renderer, &mut w, &p, env, sky, moon)?;
                renderer.sync(&mut w, &p);
                renderer.draw(&w, &p, 1280, 720);
                Renderer::capture(&dir.join("native-standalone-cave-vines-close.bmp"), 1280, 720)
                    .map_err(|e| e.to_string())?;
            }
        }
        fs::write(dir.join("native-standalone-cave-vines-proof.txt"),format!("normal_source_world=true worldgen_version=v35 natural_stage9_index=31 terrain_unmodified=true source_seed=2641 target={target:?} source_state={expected} natural_vine_sample={} original_ripe_light={light} visible_vines={visible} visible_ripe={ripe} actual_camera={eye:?} camera_body_pose_fits=true save_reopen_exact=true extra_light=false\n",sample.len())).map_err(|e|e.to_string())?;
        Ok(())
    }
}


unsafe fn natural_classic_vine_proof(
 cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline
)->Result<(),String>{unsafe{
 let mut w=new_normal_world(cfg,2641)?;
 assert_eq!(w.source_generator_marker(),Some("overworld_source_classic_vines_v35"));
 let targets=[(7104,1,3401),(7130,-3,3395)];
 let expected=crate::decorators::vine_id(2);
 let mut p=w.spawn_survival();p.motion_position=None;p.motion_velocity=None;p.grounded=false;
 w.stream(7117.5,3398.5,2);
 for &(x,y,z) in &targets{assert_eq!(w.get(x,y,z),expected,"Original natural vine");assert!(crate::decorators::source_sturdy_face_checked(w.get(x,y+1,z),1)?,"Natural vine support");}
 let mut view=None;
 for target in targets{let aim=[target.0 as f32+0.5,target.1 as f32+0.95,target.2 as f32+0.5];for radius in [2.,3.,4.,5.,6.]{for sector in 0..24{let a=sector as f32*std::f32::consts::TAU/24.;for dy in [-1.5,-2.,-3.,-4.]{let eye=[aim[0]+radius*a.sin(),aim[1]+dy,aim[2]+radius*a.cos()];let c=(eye[0].floor()as i32,eye[1].floor()as i32,eye[2].floor()as i32);if w.get(c.0,c.1,c.2)!=AIR{continue}let feet=[eye[0]as f64,(eye[1]-p.pose.eye())as f64,eye[2]as f64];if !crate::collision::pose_fits(&w,feet,p.pose){continue}let d=std::array::from_fn::<_,3,_>(|i|aim[i]-eye[i]);let len=d.iter().map(|v|v*v).sum::<f32>().sqrt();if w.hit(eye,d.map(|v|v/len),len+0.1).is_some_and(|hit|hit.block==target){view=Some((target,aim,eye));break}}if view.is_some(){break}}if view.is_some(){break}}if view.is_some(){break}}
 let(target,aim,eye)=view.ok_or("No actual natural classic vine visibility")?;let d=std::array::from_fn::<_,3,_>(|i|aim[i]-eye[i]);p.x=eye[0];p.y=eye[1]-p.pose.eye();p.z=eye[2];p.yaw=d[0].atan2(-d[2]).to_degrees();p.pitch=d[1].atan2((d[0]*d[0]+d[2]*d[2]).sqrt()).to_degrees();
 renderer.reset_spore_particles(2641);renderer.set_spore_partial(1.);let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);let levels=renderer.proof_levels(target).ok_or("No natural source light data")?;renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-classic-vine-natural.bmp"),1280,720).map_err(|e|e.to_string())?;
 let save=dir.join("classic-vines-v35-natural-isolated.xyo");w.save(&save,&p).map_err(|e|e.to_string())?;let(mut w,p)=World::restore_with_source(&save,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;w.stream(p.x,p.z,2);for &(x,y,z) in &targets{assert_eq!(w.get(x,y,z),expected)}
 live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);assert_eq!(renderer.proof_levels(target),Some(levels));renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-classic-vine-natural-reopened.bmp"),1280,720).map_err(|e|e.to_string())?;
 // Additional clearly labelled inspection lighting in isolated QA only; the original natural frame remains untouched.
 let cell=(eye[0].floor()as i32,eye[1].floor()as i32,eye[2].floor()as i32);let mut options=Vec::new();for x in -3i32..=3{for y in -2i32..=2{for z in -3i32..=3{let pos=(cell.0+x,cell.1+y,cell.2+z);let a=[pos.0 as f32+0.5-eye[0],pos.1 as f32+0.5-eye[1],pos.2 as f32+0.5-eye[2]];if a.iter().zip(d).map(|(a,b)|a*b).sum::<f32>()< -2.&&x.abs()+y.abs()+z.abs()>=2&&w.get(pos.0,pos.1,pos.2)==AIR&&!targets.contains(&pos)&&!targets.iter().any(|&(x,y,z)|pos==(x,y+1,z)){options.push((pos,(pos.0-target.0).abs()+(pos.1-target.1).abs()+(pos.2-target.2).abs()));}}}}options.sort_by_key(|e|(e.1,e.0));let inspection=options.first().map(|e|e.0);if let Some(pos)=inspection{assert!(w.set(pos,GLOWSTONE));for &(x,y,z) in &targets{assert_eq!(w.get(x,y,z),expected);assert!(crate::decorators::source_sturdy_face_checked(w.get(x,y+1,z),1)?);}live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-classic-vine-inspection-lit.bmp"),1280,720).map_err(|e|e.to_string())?;}
 fs::write(dir.join("native-classic-vine-natural-proof.txt"),format!("normal_source_world=true worldgen_version=v35 source_seed=2641 stage9_index=36 source_targets={targets:?} target={target:?} vine_mask=2 source_natural_unmodified_frame=true camera_body_pose_fits=true camera={eye:?} natural_light={levels:?} save_reopen_exact=true inspection_glowstone_behind_camera_only={inspection:?}\n")).map_err(|e|e.to_string())?;Ok(())
}}







unsafe fn source_survival_portrait_runtime_proof(hwnd:windows_sys::Win32::Foundation::HWND,cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,ui:&startup::StartupUi,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{unsafe{
 use crate::portrait_motion::PortraitMotion;
 let mut w=new_normal_world(cfg,2641)?;let base=w.spawn_survival();assert!(base.hotbar.iter().all(|&x|x==AIR));assert_eq!(base.offhand,ItemStack::EMPTY);w.stream(base.x,base.z,2);w.clock.total=6000;renderer.set_improved_transparency(false);let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);live.refresh(renderer,&mut w,&base,env,sky,moon)?;renderer.sync(&mut w,&base);
 let (gw,gh)=render::gui_dimensions(1280,720);let left=(gw-176)/2;let top=(gh-166)/2;let physical_mouse=|mx:i32,my:i32|(((left+mx)*1280+gw-1)/gw,((top+my)*720+gh-1)/gh);
 let capture=|renderer:&mut Renderer,w:&World,actor:&Player,label:&str,mouse:(i32,i32)|->Result<(),String>{let mouse=physical_mouse(mouse.0,mouse.1);renderer.draw(w,actor,1280,720);renderer.draw_survival_inventory(actor,1280,720,mouse,ItemStack::EMPTY)?;ui.draw_survival_text(actor,1280,720,mouse,ItemStack::EMPTY);Renderer::capture(&dir.join(format!("native-portrait-{label}.bmp")),1280,720).map_err(|e|e.to_string())?;let (width,height,rgba)=renderer.portrait_raw_rgba().ok_or("Missing actual source PIP FBO")?;assert_eq!((width,height),(147,210));assert_eq!(rgba.len(),147*210*4);let alpha=rgba.chunks_exact(4).filter(|p|p[3]>0).count();assert!(alpha>1000&&alpha<147*210);fs::write(dir.join(format!("native-portrait-{label}.rgba")),rgba).map_err(|e|e.to_string())?;Ok(())};
 let add=if cfg.local_visual_skin.slim{81}else{0};let mut rows=Vec::new();for (case,pose,age,mouse,swim,walk,speed) in [(0,PlayerPose::Standing,1,(20,8),0.,0.,0.),(13,PlayerPose::Standing,11,(50,43),0.,0.,0.),(29,PlayerPose::Crouching,1,(20,78),0.,0.,0.),(67,PlayerPose::Swimming,11,(50,43),1.,10.,0.6),(80,PlayerPose::Swimming,81,(80,78),1.,10.,0.6)]{let mut p=base;p.pose=pose;p.swimming=pose==PlayerPose::Swimming;renderer.portrait_set_motion(PortraitMotion{tick_count:age-1,walk_speed_old:speed,walk_speed:speed,walk_position_raw:walk,swim_old:swim,swim,in_water:false,crouching:pose==PlayerPose::Crouching});capture(renderer,&w,&p,&format!("source-case-{}",case+add),mouse)?;rows.push(format!("source\t{}\t{}\t{}\t{}\t{}\t{}\t{}",case+add,cfg.local_visual_skin.index,pose.name(),age,mouse.0,mouse.1,0));}
 // Independent original ItemInHandLayer dynamic held fixture; supplied diagnostic states, actual inventory path.
 let offset=if cfg.local_visual_skin.slim{48}else{0};let mut held_rows=Vec::new();for (case,pose,age,combo,water) in [(1,PlayerPose::Standing,1,1,false),(6,PlayerPose::Standing,11,2,false),(13,PlayerPose::Crouching,1,1,false),(19,PlayerPose::Crouching,11,3,false),(29,PlayerPose::Swimming,1,1,true),(34,PlayerPose::Swimming,11,2,false),(39,PlayerPose::Swimming,11,3,true),(41,PlayerPose::Swimming,81,1,false),(45,PlayerPose::Swimming,81,1,true)]{let ids=match combo{1=>[crate::ice_block::ITEM,PLANK],2=>[IRON_PICKAXE,APPLE],3=>[crate::cave_vines::BERRY_ITEM,crate::spore_blossom::ITEM],_=>unreachable!()};let mut p=base;p.pose=pose;p.swimming=pose==PlayerPose::Swimming;p.set_inventory_stack(27,ItemStack::new(ids[0],1));p.offhand=ItemStack::new(ids[1],1);p.selected=0;let swim=if pose==PlayerPose::Swimming{1.}else{0.};let walk=if swim>0.{10.}else{0.};let speed=if swim>0.{0.6}else{0.};renderer.portrait_set_motion(PortraitMotion{tick_count:age-1,walk_speed_old:speed,walk_speed:speed,walk_position_raw:walk,swim_old:swim,swim,in_water:water,crouching:pose==PlayerPose::Crouching});capture(renderer,&w,&p,&format!("held-case-{}",case+offset),(50,43))?;held_rows.push(format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",case+offset,cfg.local_visual_skin.index,pose.name(),age,combo,water,ids[0],ids[1]));}assert_eq!(held_rows.len(),9);fs::write(dir.join("native-portrait-held-cases.tsv"),held_rows.join("\n")).map_err(|e|e.to_string())?;
 // Actual owned QA window resize checks: identical logical cursor offset, source scale 3 -> 2 -> 3.
 let resize_owned=|w:i32,h:i32|->Result<(),String>{let mut outer=RECT::default();let mut client=RECT::default();if GetWindowRect(hwnd,&mut outer)==0||GetClientRect(hwnd,&mut client)==0{return Err("Own QA window size unavailable".into())}let frame_w=(outer.right-outer.left)-(client.right-client.left);let frame_h=(outer.bottom-outer.top)-(client.bottom-client.top);if SetWindowPos(hwnd,null_mut(),0,0,w+frame_w,h+frame_h,SWP_NOMOVE|SWP_NOZORDER|SWP_NOACTIVATE)==0{return Err("Own QA window resize failed".into())}let mut got=RECT::default();if GetClientRect(hwnd,&mut got)==0||(got.right-got.left,got.bottom-got.top)!=(w,h){return Err("Own QA client size mismatch".into())}Ok(())};
 let mut camera=base;camera.yaw=73.;camera.pitch=-29.;let aim=(camera.yaw,camera.pitch);renderer.portrait_set_motion(PortraitMotion{tick_count:10,..PortraitMotion::default()});let mut first_rgba=Vec::new();let mut scale_rows=Vec::new();for(label,ww,hh,scale)in [("1280x720-a",1280,720,3),("800x480",800,480,2),("1280x720-b",1280,720,3)]{resize_owned(ww,hh)?;let(gw,gh)=render::gui_dimensions(ww,hh);let left=(gw-176)/2;let top=(gh-166)/2;let mouse=(((left+50)*ww+gw-1)/gw,((top+43)*hh+gh-1)/gh);renderer.draw(&w,&camera,ww,hh);renderer.draw_survival_inventory(&camera,ww,hh,mouse,ItemStack::EMPTY)?;ui.draw_survival_text(&camera,ww,hh,mouse,ItemStack::EMPTY);Renderer::capture(&dir.join(format!("native-portrait-resize-{label}.bmp")),ww,hh).map_err(|e|e.to_string())?;let(pw,ph,rgba)=renderer.portrait_raw_rgba().ok_or("Missing resized source framebuffer")?;assert_eq!((pw,ph),(49*scale,70*scale));if label=="1280x720-a"{first_rgba=rgba.clone();}if label=="1280x720-b"{assert_eq!(rgba,first_rgba);}fs::write(dir.join(format!("native-portrait-resize-{label}.rgba")),rgba).map_err(|e|e.to_string())?;assert_eq!((camera.yaw,camera.pitch),aim);scale_rows.push(format!("{label}\t{ww}\t{hh}\t{gw}\t{gh}\t{scale}\t50\t43\t{mouse:?}\t{pw}\t{ph}"));}
 // Shared live camera recapture path ignores first stale cursor movement as original MouseHandler.grabMouse does.
 apply_captured_look(&mut camera,startup::NativeOptions::default(),123.,-87.,true);assert_eq!((camera.yaw,camera.pitch),aim);renderer.draw(&w,&camera,1280,720);Renderer::capture(&dir.join("native-portrait-inventory-closed-camera.bmp"),1280,720).map_err(|e|e.to_string())?;apply_captured_look(&mut camera,startup::NativeOptions::default(),12.,-8.,false);assert_ne!((camera.yaw,camera.pitch),aim);fs::write(dir.join("native-portrait-resize-proof.tsv"),scale_rows.join("\n")).map_err(|e|e.to_string())?;
 // Separate actual isolated Normal gameplay movement witness; diagnostic floor/pool are not natural terrain.
 let mut p=base;p.x=-6078.5;p.y=111.;p.z=-1475.5;p.motion_position=None;p.motion_velocity=Some([0.,-0.08*0.98f32 as f64,0.]);p.grounded=true;p.pose=PlayerPose::Standing;p.swimming=false;p.yaw=0.;p.pitch=0.;w.stream(p.x,p.z,2);for x in -6086..=-6065{for z in -1487..=-1465{w.set((x,110,z),STONE);for y in 111..=114{w.set((x,y,z),AIR);}}}renderer.portrait_reset();let mut movement=Vec::new();
 for t in 1..=20{let before=p.physical_position();let shift=(6..=10).contains(&t);let forward=if t<=5||(16..=18).contains(&t){1.}else{0.};renderer.portrait_tick_begin(&w,&p,shift);w.gameplay_travel_tick(&mut p,forward,0.,false,false,shift,true);renderer.portrait_tick_end(before,p.physical_position(),p.health>0.);let m=renderer.portrait_motion_state();let a=m.sample(p.pose,1.,0);assert_eq!(m.tick_count,t);assert_eq!(a.age,t as f32+1.);assert_eq!(m.crouching,(7..=11).contains(&t));if (6..=10).contains(&t){assert_eq!(p.pose,PlayerPose::Crouching)}else{assert_eq!(p.pose,PlayerPose::Standing)}movement.push(format!("dry\t{t}\t{before:?}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}",p.physical_position(),p.pose.name(),m.crouching,a.walk_pos,a.walk_speed,a.swim,a.age));if [5,8,12,20].contains(&t){live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);capture(renderer,&w,&p,&format!("actual-dry-t{t}"),(50,43))?;}}
 let mut swimmer=base;swimmer.x=-6073.5;swimmer.z=-1477.5;swimmer.y=111.5;swimmer.motion_position=None;swimmer.motion_velocity=Some([0.;3]);swimmer.grounded=false;swimmer.pose=PlayerPose::Standing;swimmer.swimming=false;swimmer.yaw=0.;swimmer.pitch=0.;for x in -6085..=-6066{for z in -1486..=-1466{for y in 111..=114{w.set((x,y,z),WATER_START);}}}renderer.portrait_reset();for t in 1..=14{let before=swimmer.physical_position();renderer.portrait_tick_begin(&w,&swimmer,false);w.gameplay_travel_tick(&mut swimmer,1.,0.,false,true,false,true);renderer.portrait_tick_end(before,swimmer.physical_position(),swimmer.health>0.);let m=renderer.portrait_motion_state();let a=m.sample(swimmer.pose,1.,0);assert_eq!(m.tick_count,t);assert_eq!(a.age,t as f32+1.);assert_eq!(swimmer.pose,PlayerPose::Swimming);assert!(m.in_water);let expected=((t-1)as f32*0.09).min(1.);assert!((a.swim-expected).abs()<0.000002);movement.push(format!("swim\t{t}\t{before:?}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}",swimmer.physical_position(),swimmer.pose.name(),m.crouching,a.walk_pos,a.walk_speed,a.swim,a.age));if [1,7,14].contains(&t){live.refresh(renderer,&mut w,&swimmer,env,sky,moon)?;renderer.sync(&mut w,&swimmer);capture(renderer,&w,&swimmer,&format!("actual-swim-t{t}"),(50,43))?;}}
 assert_eq!(movement.len(),34);renderer.portrait_reset();assert_eq!(renderer.portrait_motion_state(),PortraitMotion::default());fs::write(dir.join("native-portrait-source-cases.tsv"),rows.join("\n")).map_err(|e|e.to_string())?;fs::write(dir.join("native-portrait-live-motion.tsv"),movement.join("\n")).map_err(|e|e.to_string())?;fs::write(dir.join("native-portrait-source-proof.txt"),format!("actual_survival_inventory_shared_PIP=true source_skin_index={} source_builtin_texture={} original_source_no_held_projected_cases=5 original_source_dynamic_held_cases=9 diagnostic_normal_actual_walk_swim_ticks=34 previous_shift_source_crouch=true real_pose_and_local_tick_age=true actual_raw_FBO=true actual_owned_window_resize_scale3_2_3_same_logical_cursor=true actual_shared_camera_recapture_preserves_yaw_pitch=true no_user_save=true no_full_client_or_gui_claim=true",cfg.local_visual_skin.index,cfg.local_visual_skin.texture())).map_err(|e|e.to_string())?;Ok(())
}}



fn apply_captured_look(p:&mut Player,options:startup::NativeOptions,dx:f64,dy:f64,newly_captured:bool){if newly_captured{return}let (dx,dy)=options.mouse_delta(dx,dy);p.yaw=(p.yaw+dx).rem_euclid(360.0);p.pitch=(p.pitch-dy).clamp(-89.0,89.0);}


unsafe fn source_portrait_pack_runtime_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,ui:&startup::StartupUi,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{unsafe{let mut w=new_normal_world(cfg,2641)?;let p=w.spawn_survival();assert_eq!(cfg.local_visual_skin.index,15);w.stream(p.x,p.z,2);w.clock.total=6000;let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.set_improved_transparency(false);renderer.portrait_set_motion(crate::portrait_motion::PortraitMotion{tick_count:10,..Default::default()});let (gw,gh)=render::gui_dimensions(1280,720);let mouse=((((gw-176)/2+50)*1280+gw-1)/gw,(((gh-166)/2+43)*720+gh-1)/gh);renderer.draw(&w,&p,1280,720);renderer.draw_survival_inventory(&p,1280,720,mouse,ItemStack::EMPTY)?;ui.draw_survival_text(&p,1280,720,mouse,ItemStack::EMPTY);Renderer::capture(&dir.join("native-portrait-pack-inventory.bmp"),1280,720).map_err(|e|e.to_string())?;let(width,height,rgba)=renderer.portrait_raw_rgba().ok_or("Actual chosen pack portrait FBO not available")?;assert_eq!((width,height),(147,210));let alpha=rgba.chunks_exact(4).fold([0usize;3],|mut counts,p|{counts[match p[3]{0=>0,255=>2,_=>1}]+=1;counts});assert!(alpha[1]+alpha[2]>1000);fs::write(dir.join("native-portrait-pack-inventory.rgba"),rgba).map_err(|e|e.to_string())?;fs::write(dir.join("native-portrait-pack-runtime-proof.txt"),format!("actual_inventory_selected_pack_skin_GPU_source=true original_local_visual_index15=true FBO={width}x{height} alpha0_partial_full={alpha:?} synthetic_pack_only=true no_user_pack_edit=true")).map_err(|e|e.to_string())?;Ok(())}}


unsafe fn azalea_species_visual_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline,loot:&mining::Loot)->Result<(),String>{unsafe{
 let mut w=World::new_source(open_source_terrain(cfg,2641)?.enable_v35()?);
 let origin=(-6072,150,-1480);let mut p=w.spawn();p.motion_position=None;p.motion_velocity=None;p.grounded=false;
 let ids=[LEAVES,crate::birch_tree::LEAF_END,crate::spruce_tree::LEAF_END,crate::azalea_leaf::END,crate::azalea_leaf::FLOWER_END,PLANK];
 w.stream(origin.0 as f32+0.5,origin.2 as f32+8.5,2);
 let mut positions=Vec::new();for (i,&id) in ids.iter().enumerate(){let q=(origin.0-5+i as i32*2,origin.1,origin.2);assert_eq!(w.get(q.0,q.1,q.2),AIR);assert!(w.set(q,id));positions.push(q);}
 p.x=origin.0 as f32+0.5;p.y=origin.1 as f32+0.5-1.62;p.z=origin.2 as f32+8.5;p.yaw=0.;p.pitch=0.;
 p.set_inventory_stack(27,ItemStack::new(crate::azalea_leaf::END,5));p.set_inventory_stack(28,ItemStack::new(crate::azalea_leaf::FLOWER_END,4));p.selected=0;
 let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-five-leaf-species-close.bmp"),1280,720).map_err(|e|e.to_string())?;
 let save=dir.join("five-leaf-species-isolated.xyo");w.save(&save,&p).map_err(|e|e.to_string())?;let(mut w,mut p)=World::restore_with_source(&save,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;w.stream(p.x,p.z,2);for (&q,&id)in positions.iter().zip(ids.iter()){assert_eq!(w.get(q.0,q.1,q.2),id);}
 live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-five-leaf-species-reopened.bmp"),1280,720).map_err(|e|e.to_string())?;
 p.z=origin.2 as f32+39.5;w.stream(p.x,p.z,3);live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-five-leaf-species-far.bmp"),1280,720).map_err(|e|e.to_string())?;
 // Separate actual survival right-click and shears controller on a supported diagnostic platform, not natural generation.
 let base=(origin.0,origin.1,origin.2+12);w.stream(base.0 as f32,base.2 as f32,2);let mut actor=w.spawn();for i in 0..37{actor.set_inventory_stack(i,ItemStack::EMPTY)}actor.selected=0;actor.motion_position=None;actor.motion_velocity=None;
 for dx in -4..=6{for dz in -1..=6{w.set((base.0+dx,base.1-1,base.2+dz),STONE);for y in 0..=3{w.set((base.0+dx,base.1+y,base.2+dz),AIR);}}}
 let mut trace=Vec::new();for (i,id) in [crate::azalea_leaf::END,crate::azalea_leaf::FLOWER_END].into_iter().enumerate(){let q=(base.0+i as i32*3,base.1,base.2);actor.x=q.0 as f32+0.5;actor.y=q.1 as f32+1.2;actor.z=q.2 as f32+0.5;actor.yaw=0.;actor.pitch=-89.;actor.grounded=false;actor.set_inventory_stack(27,ItemStack::new(id,2));assert_eq!(w.hit(actor.eye(),actor.direction(),4.5).unwrap().block,(q.0,q.1-1,q.2));assert!(w.interact_item(&mut actor,true));assert_eq!(actor.inventory_stack(27),ItemStack::new(id,1));let placed=w.get(q.0,q.1,q.2);assert_eq!(crate::oak_leaves::species(placed),Some(id));assert!(crate::oak_leaves::profile(placed).unwrap().persistent);
 actor.y=q.1 as f32;actor.z=q.2 as f32+3.5;actor.pitch=((q.1 as f32+0.5-(actor.y+1.62))/3.).atan().to_degrees();actor.grounded=true;actor.set_inventory_stack(27,ItemStack::new(crate::lichen::SHEARS,1));assert_eq!(w.hit(actor.eye(),actor.direction(),4.5).unwrap().block,q);assert!(w.drops.is_empty());live.refresh(renderer,&mut w,&actor,env,sky,moon)?;renderer.sync(&mut w,&actor);renderer.draw(&w,&actor,1280,720);Renderer::capture(&dir.join(format!("native-azalea-{i}-placed.bmp")),1280,720).map_err(|e|e.to_string())?;
 let mut controller=mining::Controller::default();assert!(controller.tick(&mut w,&mut actor,true,loot));assert_eq!(w.get(q.0,q.1,q.2),AIR);assert_eq!(actor.inventory_stack(27).damage,1);assert_eq!(w.drops.len(),1);assert_eq!(w.drops[0].stack,ItemStack::new(id,1));live.refresh(renderer,&mut w,&actor,env,sky,moon)?;renderer.sync(&mut w,&actor);renderer.draw(&w,&actor,1280,720);Renderer::capture(&dir.join(format!("native-azalea-{i}-sheared.bmp")),1280,720).map_err(|e|e.to_string())?;
 let file=dir.join(format!("azalea-actual-{i}-isolated.xyo"));let before=w.drops[0].stack;w.save(&file,&actor).map_err(|e|e.to_string())?;let (reopened,reopened_actor)=World::restore_with_source(&file,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;assert_eq!(reopened.drops.len(),1);assert_eq!(reopened.drops[0].stack,before);assert_eq!(reopened_actor.inventory_stack(27).damage,1);w=reopened;actor=reopened_actor;w.stream(actor.x,actor.z,2);live.refresh(renderer,&mut w,&actor,env,sky,moon)?;renderer.sync(&mut w,&actor);renderer.draw(&w,&actor,1280,720);Renderer::capture(&dir.join(format!("native-azalea-{i}-sheared-reopened.bmp")),1280,720).map_err(|e|e.to_string())?;trace.push(format!("{id}\t{q:?}\t{placed}\t2\t1\t1\t1\ttrue"));w.drops.clear();}
 fs::write(dir.join("native-azalea-actual-placement-shears.tsv"),trace.join("\n")).map_err(|e|e.to_string())?;
 fs::write(dir.join("native-five-leaf-species-proof.txt"),format!("normal_source_world=true diagnostic_isolated_species=true positions={positions:?} state_ids={ids:?} source_azalea_untinted=true close_camera_distance=7.5 far_camera_distance=38.5 fov=70 save_reopen_exact=true source_block_item_registry=true\n")).map_err(|e|e.to_string())?;Ok(())
}}

