param([switch]$PreflightOnly,[switch]$ProfileLoadersOnly,[switch]$LegacyOnly)
if($ProfileLoadersOnly-or$LegacyOnly){$PreflightOnly=$true}
$env:XYO_SOURCE_FLUID_ORIGINAL_DIR="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit"
$env:XYO_SOURCE_SURVIVAL_FLUID_DAMAGE="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-survival-fluid-damage.tsv"
$env:XYO_SOURCE_SURVIVAL_BREATH_CYCLE="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-survival-breath-cycle.tsv"
$env:XYO_SOURCE_SURVIVAL_LAVA_EXTINGUISH_PAIR="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-survival-lava-extinguish-pair.tsv"
$env:XYO_SOURCE_SURVIVAL_FLUID_REOPEN="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-survival-fluid-reopen.tsv"
$env:XYO_SOURCE_FIRE_SCREEN_OVERLAY="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fire-screen-overlay.tsv"
$env:XYO_VOID_ACTUAL_LEGACY_DIR="D:\dev\26.4.1 Rust\qa\milestone-510dev-fluid-entity-interaction-prestage\full-void-reopen-output"
$env:XYO_SOURCE_FLUID_MIXED_TICKS="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-mixed-ticks.tsv"
$env:XYO_SOURCE_FLUID_SCHEDULER_FASTUTIL="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-scheduler-fastutil.tsv"
$env:XYO_SOURCE_MIXED_FLUID_WORLD="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-mixed-fluid-world-scheduler.tsv"
$env:XYO_MIXED_FLUID_WORLD_REPORT="$PSScriptRoot\exact-full-mixed-world.tsv"
$env:XYO_SOURCE_FLUID_CHUNK_UNLOAD="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-chunk-unload.tsv"
$env:XYO_SOURCE_FLUID_PARKED_TICKS="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-parked-ticks.tsv"
$env:XYO_SOURCE_FLUID_CHUNK_ALWAYS="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-chunk-always-active.tsv"
$env:XYO_FLUID_CHUNK_UNLOAD_REPORT="$PSScriptRoot\exact-full-unload-world.tsv"
$env:XYO_FLUID_CHUNK_ALWAYS_REPORT="$PSScriptRoot\exact-full-unload-always.tsv"
$env:XYO_SOURCE_HOSTED_FLUID_INTERACTION="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-hosted-fluid-interaction.tsv"
$env:XYO_ENTITY_STREAM_BIOME_DIR="D:\dev\26.4.1 Rust\qa\milestone-39dev-biome-reference"
$env:XYO_SOURCE_FLUID_TRANSITION="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-transition.tsv"
$env:XYO_SOURCE_ITEM_FLUID_INTERACTION="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-item-fluid-interaction.tsv"
$env:XYO_SOURCE_LEGACY_FLUID_DIR="D:\dev\26.4.1 Rust\qa\milestone-64dev-fluid-motion-reference"
$env:XYO_SOURCE_LEGACY_AIR_DIR="D:\dev\26.4.1 Rust\qa\milestone-68dev-air-reference"
$env:XYO_SOURCE_LEGACY_FLUID_MOTION="$env:XYO_SOURCE_LEGACY_FLUID_DIR\source-fluid-motion.tsv"
$env:XYO_SOURCE_LEGACY_FLUID_TRAVEL="$env:XYO_SOURCE_LEGACY_FLUID_DIR\source-fluid-travel.tsv"
$env:XYO_SOURCE_LEGACY_AIR="$env:XYO_SOURCE_LEGACY_AIR_DIR\source-air.tsv"
$env:XYO_MIXED_LEGACY_WORLD_DIR="D:\dev\26.4.1 Rust\qa\milestone-508dev-mixed-fluid-scheduler-prestage\legacy-source-world-v73"
$env:XYO_SOURCE_VERTICAL_PITCH="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-vertical-pitch.tsv"
$env:XYO_SOURCE_MANUAL_BUCKET_PROFILE="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-manual-bucket-profile.tsv"
$env:XYO_SOURCE_WET_FENCE_STAIR_BUCKET="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-wet-fence-stair-bucket.tsv"
$env:XYO_SOURCE_MANUAL_BUCKET="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-manual-bucket.tsv"
$env:XYO_SOURCE_MANUAL_CONTAINED_BUCKET="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-manual-contained-bucket.tsv"
$env:XYO_SOURCE_WET_HAND_BUCKET_STACK="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-wet-hand-bucket-stack.tsv"
$env:XYO_WET_FENCE_STAIR_BUCKET_REPORT="$PSScriptRoot\exact-full-wet-legal.tsv"
$env:XYO_MANUAL_BUCKET_REPORT="$PSScriptRoot\exact-full-manual-pure-plant.tsv"
$env:XYO_MANUAL_CONTAINED_BUCKET_REPORT="$PSScriptRoot\exact-full-manual-contained.tsv"
$env:XYO_WET_HAND_BUCKET_STACK_REPORT="$PSScriptRoot\exact-full-wet-hand-inventory.tsv"
$env:XYO_SOURCE_FLUID_RUNTIME_PROFILE="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-runtime-profile.tsv"
$env:XYO_SOURCE_FLUID_BOUNDARY_SLICE="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-boundary-slice.tsv"
$env:XYO_SOURCE_FLUID_SUPPORTED_NEIGHBOR="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-supported-neighbor.tsv"
$env:XYO_SOURCE_FLUID_CONTAINED_EVENT="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-contained-event.tsv"
$env:XYO_SOURCE_FLUID_WASHED_LOOT="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-washed-block-loot.tsv"
$env:XYO_SOURCE_FLUID_DROP_LAVA_DELAY="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-drop-lava-delay.tsv"
$env:XYO_SOURCE_FLUID_POINTED_EVENT="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-pointed-event.tsv"
$env:XYO_FLUID_SUPPORTED_NEIGHBOR_REPORT="$PSScriptRoot\exact-full-fluid-neighbors.tsv"
$env:XYO_FLUID_CONTAINED_REPORT="$PSScriptRoot\exact-full-fluid-contained.tsv"
$env:XYO_FLUID_WASHED_REPORT="$PSScriptRoot\exact-full-fluid-washed.tsv"
$env:XYO_FLUID_DROP_LAVA_REPORT="$PSScriptRoot\exact-full-fluid-drop-lava.tsv"
$env:XYO_FLUID_POINTED_REPORT="$PSScriptRoot\exact-full-fluid-pointed.tsv"
$env:XYO_FLUID_FOG_DIRECTORY="D:\dev\26.4.1 Rust\qa\milestone-130dev-fluid-fog-reference"
$env:XYO_SOURCE_FLUID_VISUAL_LIGHT="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-visual-light.tsv"
$env:XYO_SOURCE_WATER_BIOME_BLEND="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-water-biome-blend.tsv"
$env:XYO_SOURCE_FLUID_STATE_PROFILE="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-state-profile-1011-v2.tsv"
$env:XYO_SOURCE_FLUID_COMPACT_PROFILE="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-compact-registry-v2.tsv"
$env:XYO_SOURCE_FLUID_MIP_MATERIAL="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-mip-material.tsv"
$env:XYO_SOURCE_UNDERWATER_OVERLAY="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-underwater-screen-overlay.tsv"
$env:XYO_SOURCE_WATERLOGGED_CAMERA="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-waterlogged-camera.tsv"
$env:XYO_SOURCE_FLUID_ROOM_LIGHT="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-fluid-room-light-engine.tsv"
$env:XYO_SOURCE_WATER_CLASSIC_TICK="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-water-classic-tick.tsv"
$env:XYO_SOURCE_WATER_FRAME_SCHEDULER="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-water-frame-scheduler.tsv"
$env:XYO_SOURCE_WATER_NEARBY_OCTREE="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-water-nearby-octree.tsv"
$env:XYO_SOURCE_WATER_PACK_ANIMATION="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-water-pack-animation.tsv"
$env:XYO_SOURCE_WATER_MISSING_SPRITE="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-water-missing-sprite.tsv"
$env:XYO_SOURCE_WATER_DARK_CUTOUT_BIAS="$env:XYO_SOURCE_FLUID_ORIGINAL_DIR\source-water-dark-cutout-bias.tsv"
$env:XYO_FLUID_FOG_REFERENCE="$env:XYO_FLUID_FOG_DIRECTORY\source-fluid-fog.tsv"
$env:XYO_CACTUS_FLOWER_RAY_DIR="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit";$env:XYO_CACTUS_FLOWER_RAY_REFERENCE="$env:XYO_CACTUS_FLOWER_RAY_DIR\source-cactus-flower-ray.tsv";if((Get-FileHash $env:XYO_CACTUS_FLOWER_RAY_REFERENCE).Hash-ne'FD66ECDF3E11EB02E563933F037D0A71F17F1292C02C0E42153C8063BD028C87'){throw "Original cactus flower ray oracle changed"}
$env:XYO_CACTUS_SHADOW_SOURCE_ORIGIN_DIR="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit";
$env:XYO_CANE_OBSTRUCTION_SOURCE_DIR="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit";$env:XYO_CANE_OBSTRUCTION_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-cane-obstruction-v2.tsv";if((Get-FileHash $env:XYO_CANE_OBSTRUCTION_REFERENCE).Hash-ne'A82E1E52461D6DD506E1DA4554F3C00948CCEC9DB982ED3393AAEC6EDAE948C8'){throw "Exact original placement or obstruction oracle changed"}
$env:XYO_PLANT_PLACEMENT_COLLISION_DIR="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit";$env:XYO_PLANT_PLACEMENT_COLLISION_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-plant-placement-collision.tsv";if((Get-FileHash $env:XYO_PLANT_PLACEMENT_COLLISION_REFERENCE).Hash-ne'585A61EAA199264138671AB8D56B151374B186289DB952095B6C113E6CDBD2CD'){throw "Source placement collision changed"}
# Reject existing QA outputs before any new result creation.
$plannedOutputs=@('full-death-camera-save','full-death-source-catalog174','full-death-source-cause','full-death-source-migration','full-death-source-mixed','full-death-source-ordinary','full-ground-source-output','full-void-death-rule-output','full-void-reopen-output')
foreach($n in $plannedOutputs){$out=Join-Path $PSScriptRoot $n;if(Test-Path -LiteralPath $out){throw "Fresh output required: $out; preserve prior result before retry"}}
"QA_OUTPUT_PREFLIGHT_PASS count=$($plannedOutputs.Count) all_absent=true"

$env:XYO_WEATHER_STACK_RESTORE_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-489dev-azalea-leaves-after-portrait-prestage\failed-F9DD48D7-weather-stack\milestone-489dev-azalea-runtime-extended-moody"
$env:XYO_AZALEA_STACK_RESTORE_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-489dev-azalea-leaves-after-portrait-prestage\failed-07E0F3F1-stack\runtime-focused";$env:XYO_AZALEA_STACK_BIOME_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-39dev-biome-reference"
$env:XYO_SPORE_BILLBOARD_REFERENCE_DIR="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit";$env:XYO_SPORE_BILLBOARD_REFERENCE="$env:XYO_SPORE_BILLBOARD_REFERENCE_DIR\source-spore-billboard.tsv";
$ErrorActionPreference='Stop'
$env:XYO_ITEM_RAY_SOURCE_DIR='D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit';$env:XYO_ITEM_RAY_SOURCE_REFERENCE="$env:XYO_ITEM_RAY_SOURCE_DIR\source-item-ray-no-physics.tsv";
$rootPath='D:\dev\26.4.1 Rust';$thisQa=$PSScriptRoot;$env:XYO_GROUND_CATALOG_REFERENCE="$rootPath\qa\milestone-444dev-original-all-catalog-ground-reference";$env:XYO_GROUND_CUBE_SOURCE_DIR="$rootPath\qa\milestone-407dev-original-all-simple-held-models-reference";$env:XYO_GROUND_GENERATED_SOURCE_DIR="$rootPath\qa\milestone-413dev-original-generated-catalog-reference";$env:XYO_GROUND_SHADOW_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit";$env:XYO_GROUND_TRACE_SOURCE_DIR="$rootPath\qa\milestone-445dev-ground-item-catalog-runtime-focused";$env:XYO_GROUND_SHADOW_SUPPORT_DIR="$rootPath\qa\milestone-497dev-cactus-runtime-prestage";$env:XYO_GROUND_SHADOW_SUPPORT_REFERENCE="$env:XYO_GROUND_SHADOW_SUPPORT_DIR\source-ground-shadow-support.tsv";$env:XYO_GROUND_CATALOG_TEST_OUTPUT="$thisQa\full-ground-source-output";$env:XYO_GROUND_SHADOW_SUPPORT_AUDIT_OUTPUT="$env:XYO_GROUND_CATALOG_TEST_OUTPUT\native-shadow-support-mismatches.tsv";if(!$PreflightOnly){if(Test-Path $env:XYO_GROUND_CATALOG_TEST_OUTPUT){throw 'Full catalog source output exists; preserve previous run and use new exact output'};New-Item -ItemType Directory $env:XYO_GROUND_CATALOG_TEST_OUTPUT|Out-Null;foreach($f in 'ground-lower-fixture.zip','ground-upper-fixture.zip'){$from="$rootPath\qa\milestone-445dev-ground-item-catalog-runtime\$f";$to=Join-Path $env:XYO_GROUND_CATALOG_TEST_OUTPUT $f;Copy-Item -LiteralPath $from -Destination $to;if((Get-FileHash $from).Hash-ne(Get-FileHash $to).Hash){throw 'Synthetic source pack fixture mismatch'}}}
$rootPath='D:\dev\26.4.1 Rust';$env:XYO_ITEM_FALL_SERVER_DIR="$rootPath\qa\visual-source-leaf-audit";$env:XYO_ITEM_FALL_VINE_DIR="$rootPath\qa\milestone-468dev-item-fall-collision-source\vine-source";$env:XYO_ITEM_FALL_SERVER_REFERENCE="$env:XYO_ITEM_FALL_SERVER_DIR\source-item-fall-server-tick.tsv";$env:XYO_ITEM_FALL_VINE_REFERENCE="$env:XYO_ITEM_FALL_VINE_DIR\source-item-fall-vine-valid.tsv"
$env:XYO_SOURCE_ATLAS_PADDING_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-atlas-padding-oracle.tsv"
$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
Set-Location 'D:\dev\26.4.1 Rust'
$ErrorActionPreference='Stop'
$env:XYO_ICEBERG_REFERENCE=(Resolve-Path qa\milestone-112dev-iceberg-reference).Path
$env:XYO_BADLANDS_REFERENCE=(Resolve-Path qa\milestone-111dev-badlands-extension-reference).Path
$env:XYO_LIVE_COPPER_REFERENCE=(Resolve-Path qa\milestone-109dev-copper-reference\source-live-copper.tsv).Path
$env:XYO_LIVE_IRON_REFERENCE=(Resolve-Path qa\milestone-108dev-live-iron-reference\source-live-iron-tagged.tsv).Path
$env:XYO_TERRAIN_MATERIALS_REFERENCE=(Resolve-Path qa\milestone-107dev-terrain-materials-reference\source-terrain-materials.tsv).Path
$env:XYO_ORDERED_ORE_REFERENCE=(Resolve-Path qa\milestone-110dev-ordered-ore-reference).Path
$env:XYO_CANYON_CARVER_REFERENCE=(Resolve-Path qa\milestone-114dev-canyon-reference\all-carved).Path
$env:XYO_CAVE_CARVER_REFERENCE=(Resolve-Path qa\milestone-113dev-carver-reference\cave-tagged).Path
$env:XYO_POWDER_SNOW_REFERENCE=(Resolve-Path qa\milestone-115dev-powder-snow-reference\source-powder-snow.tsv).Path
$env:XYO_POWDER_TRAVEL_REFERENCE=(Resolve-Path qa\milestone-115dev-powder-snow-reference\source-powder-travel.tsv).Path
$env:XYO_SOURCE_GENERATION_POST=(Resolve-Path qa\milestone-115dev-generation-fluid-reference\post).Path
$env:XYO_BLOB_REFERENCE=(Resolve-Path qa\milestone-117dev-all-features-reference).Path
$env:XYO_REFERENCE_JAR='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar'
$env:XYO_DEEP_ORE_REFERENCE=(Resolve-Path qa\milestone-118dev-deep-ore-reference).Path
$env:XYO_DEEP_MINING_REFERENCE=(Resolve-Path qa\milestone-119dev-deep-ore-mining-reference).Path
$env:XYO_REDSTONE_REFERENCE=(Resolve-Path qa\milestone-119dev-redstone-state-reference).Path
$env:XYO_RUNTIME_LIGHT_PROFILES=(Resolve-Path qa\milestone-134dev-ice-decoration-reference\profiles).Path
$env:XYO_CLOCK_REFERENCE=(Resolve-Path qa\milestone-121dev-clock-reference).Path
$env:XYO_WEATHER_REFERENCE=(Resolve-Path qa\milestone-123dev-weather-reference).Path
$env:XYO_ICE_ORE_REFERENCE=(Resolve-Path qa\milestone-122dev-ice-cave-ore-reference).Path
$env:XYO_BIOME_VISUAL_REFERENCE=(Resolve-Path qa\milestone-125dev-biome-visual-reference).Path
$env:XYO_CLOUD_REFERENCE=(Resolve-Path qa\milestone-124dev-cloud-reference).Path
$env:XYO_ATMOSPHERIC_FOG_REFERENCE=(Resolve-Path qa\milestone-127dev-atmospheric-fog-reference).Path
$env:XYO_REMAINING_UNDERGROUND_REFERENCE=(Resolve-Path qa\milestone-126dev-remaining-underground-reference).Path
$env:XYO_WEATHER_HEIGHT_REFERENCE=(Resolve-Path qa\milestone-134dev-ice-decoration-reference\profiles).Path
$env:XYO_UNDERGROUND_MINING_REFERENCE=(Resolve-Path qa\milestone-132dev-underground-mining-reference).Path
$env:XYO_SPRINGS_REFERENCE=(Resolve-Path qa\milestone-133dev-springs-reference).Path
$env:XYO_ICE_DECOR_REFERENCE=(Resolve-Path qa\milestone-134dev-ice-decoration-reference).Path
$env:XYO_ICE_MINING_REFERENCE=(Resolve-Path qa\milestone-135dev-ice-mining-reference).Path
$env:XYO_ICE_NEIGHBOR_REFERENCE=(Resolve-Path qa\milestone-136dev-ice-neighbor-reference).Path
$env:XYO_WIDE_ID_REFERENCE=(Resolve-Path qa\milestone-139dev-wide-native-id).Path
$env:XYO_SNOWBALL_REFERENCE=(Resolve-Path qa\milestone-137dev-snowball-reference\source-snowball.tsv).Path
$env:XYO_SNOWBALL_LAUNCH_REFERENCE=(Resolve-Path qa\milestone-137dev-snowball-reference).Path
$env:XYO_LICHEN_REFERENCE=(Resolve-Path qa\milestone-140dev-glow-lichen-reference).Path
$env:XYO_RUNTIME_LIGHT_PROFILES=(Resolve-Path qa\milestone-143dev-dripstone-reference\profiles).Path
$env:XYO_WEATHER_HEIGHT_REFERENCE=(Resolve-Path qa\milestone-143dev-dripstone-reference\profiles).Path
$env:XYO_LICHEN_INTERACTIONS=(Resolve-Path qa\milestone-142dev-lichen-interactions).Path
$env:XYO_DRIPSTONE_REFERENCE=(Resolve-Path qa\milestone-143dev-dripstone-reference).Path
$env:XYO_SUGAR_CANE_FEATURE_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-235dev-sugar-cane-feature-reference';$env:XYO_PLACED_SUGAR_CANE_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-236dev-placed-sugar-cane-reference';$env:XYO_SUGAR_CANE_WORLDGEN_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-237dev-sugar-cane-worldgen-reference';
$env:XYO_CACTUS_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-239dev-cactus-reference';$env:XYO_CACTUS_RUNTIME_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-240dev-cactus-runtime-reference';$env:XYO_CACTUS_CONTACT_SOURCE_DIR='D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit';$env:XYO_CACTUS_GROUND_SOURCE_DIR='D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\cactus-ground-increment';$env:XYO_CACTUS_HELD_SOURCE_DIR='D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\cactus-held-increment';$env:XYO_CACTUS_MODEL_GEOMETRY_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-248dev-cactus-model-reference';$env:XYO_CACTUS_BIASED_MIP_DIR=$env:XYO_CACTUS_CONTACT_SOURCE_DIR;$env:XYO_CACTUS_PLAYER_MOVE_REFERENCE="$env:XYO_CACTUS_CONTACT_SOURCE_DIR\source-server-player-cactus-move.tsv";$env:XYO_CACTUS_ITEM_SERVER_TICK_REFERENCE="$env:XYO_CACTUS_CONTACT_SOURCE_DIR\source-cactus-item-server-tick.tsv";
$env:XYO_CACTUS_BIASED_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-cactus-biased-mip.tsv";if((Get-FileHash $env:XYO_CACTUS_BIASED_MIP_REFERENCE).Hash-ne'8F76DE4066CE3935BD196F079F2057B24BBA60D587D4E11C17624A713D48D5A6'){throw 'Original cactus biased mip oracle changed'}
Set-Location qa\milestone-511dev-fluid-survival-prestage\native-run
$env:CARGO_TARGET_DIR='D:\dev\26.4.1 Rust\target\fluid-survival-private'
$env:XYO_POINTED_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-145dev-pointed-dripstone-reference"
$env:XYO_RUNTIME_LIGHT_PROFILES="D:\dev\26.4.1 Rust\qa\milestone-158dev-fern-reference\profiles"
$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES
$env:XYO_WIDE_MIGRATION_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-144dev-wide-migration-reference"
$env:XYO_LARGE_DRIPSTONE_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-146dev-large-dripstone-reference"
$env:XYO_DRIPSTONE_CLUSTER_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-147dev-dripstone-cluster-reference"
$env:XYO_POINTED_GEN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-148dev-pointed-worldgen-reference"
$env:XYO_FREEZE_SURFACE_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-149dev-freeze-surface-reference"
$env:XYO_ICE_BLOCK_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-150dev-ice-block-reference"
$env:XYO_FREEZE_WORLDGEN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-151dev-freeze-worldgen-reference"
$env:XYO_ICE_RANDOM_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-152dev-ice-melt-reference"
$env:XYO_SNOW_RANDOM_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-153dev-snow-melt-reference'
$env:XYO_PRECIPITATION_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-154dev-precipitation-reference'
$env:XYO_GRASS_GENERATION_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-155dev-grass-generation-reference'
$env:XYO_TALL_GRASS_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-156dev-tall-grass-reference'
$env:XYO_TALL_GRASS_GENERATION_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-157dev-tall-grass-generation-reference'
$env:XYO_FERN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-158dev-fern-reference"
$env:XYO_FERN_GENERATION_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-159dev-fern-generation-reference"
$env:XYO_OAK_TREE_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-160dev-oak-tree-reference"
$env:XYO_FANCY_OAK_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-161dev-fancy-oak-reference"
$env:XYO_BEEHIVE_OAK_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-163dev-beehive-oak-reference"
$env:XYO_FALLEN_OAK_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-162dev-fallen-oak-reference'
$env:XYO_HIVE_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-163dev-beehive-oak-reference'
$env:XYO_DUAL_LEAF_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-161dev-fancy-oak-reference'
$env:XYO_RUNTIME_LIGHT_PROFILES='D:\dev\26.4.1 Rust\qa\milestone-163dev-beehive-oak-reference\profiles'
$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES
$env:XYO_SAPLING_GROWTH_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-165dev-oak-sapling-reference"
$env:XYO_RUNTIME_LIGHT_PROFILES="D:\dev\26.4.1 Rust\qa\milestone-165dev-oak-sapling-reference\profiles"
$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES
$env:XYO_SAPLING_RANDOM_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-166dev-sapling-random-light-reference"
$env:XYO_BIRCH_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-167dev-birch-tree-reference"
$env:XYO_RUNTIME_LIGHT_PROFILES="$env:XYO_BIRCH_REFERENCE\profiles"
$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES
& pwsh -NoProfile -File 'D:\dev\26.4.1 Rust\tools\cleanup-completed\Ensure-BuildSpace.ps1' -Phase '19.5-cactus-runtime-full-test';if($LASTEXITCODE){exit 1}
$env:XYO_BIRCH_SAPLING_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-168dev-birch-sapling-reference'
$env:XYO_FALLEN_BIRCH_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-169dev-fallen-birch-reference"
$env:XYO_BIRCH_WORLDGEN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-170dev-birch-worldgen-reference"
$env:XYO_SPRUCE_PINE_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-171dev-spruce-pine-reference"
$env:XYO_RUNTIME_LIGHT_PROFILES="$env:XYO_SPRUCE_PINE_REFERENCE\profiles"
$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES
$env:XYO_MEGA_SPRUCE_PINE_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-172dev-mega-spruce-pine-reference"
$env:XYO_FALLEN_SPRUCE_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-173dev-fallen-spruce-reference";$env:XYO_FARMLAND_NEIGHBOR_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-174dev-farmland-neighbor-reference";$env:XYO_SPRUCE_WORLDGEN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-175dev-spruce-worldgen-reference";$env:XYO_WINDSWEPT_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-177dev-windswept-tree-reference";$env:XYO_FLOWER_FOREST_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-178dev-flower-forest-tree-reference";$env:XYO_FOREST_FLOWER_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-179dev-forest-flower-reference";$env:XYO_FOREST_FLOWER_WORLDGEN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-180dev-forest-flower-worldgen-reference";$env:XYO_SINGLE_FLOWER_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-182dev-single-flower-reference";$env:XYO_RUNTIME_LIGHT_PROFILES="$env:XYO_SINGLE_FLOWER_REFERENCE\profiles";$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES;$env:XYO_ICE_DECOR_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-134dev-ice-decoration-reference";$env:XYO_NOISE_FLOWER_WORLDGEN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-183dev-noise-flower-worldgen-reference";$env:XYO_PLAYER_MINING_AUDIT_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-316dev-player-mining-progress-audit-reference";$env:XYO_PLAYER_GATE_SOURCE_REGRESSION="D:\dev\26.4.1 Rust\qa\milestone-323dev-player-gate-source-regression";$env:XYO_SHEARS_CANONICAL_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-330dev-shears-canonical-patch";$env:XYO_PLANT_OFFSET_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit";$env:XYO_SOURCE_CRACK_GEOMETRY_REFERENCE=$env:XYO_PLANT_OFFSET_REFERENCE;$env:XYO_MOSS_BLOCK_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-184dev-moss-block-reference";$env:XYO_RUNTIME_LIGHT_PROFILES="D:\dev\26.4.1 Rust\qa\milestone-429dev-pale-carpet-rebase\profiles";$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES;$env:XYO_MOSS_VEGETATION_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-185dev-moss-vegetation-reference";$env:XYO_PALE_MOSS_CARPET_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-186dev-pale-moss-carpet-reference";$env:XYO_MOSS_BONEMEAL_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-187dev-moss-bonemeal-reference";$env:XYO_FRESH_PLAYER_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-435dev-original-fresh-player-reference";$env:XYO_PALE_CARPET_BONEMEAL_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-188dev-pale-carpet-bonemeal-reference";$env:XYO_NATURAL_MOSS_PATCH_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-189dev-natural-moss-patch-reference";$env:XYO_PLACED_MOSS_PATCH_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-190dev-placed-moss-patch-reference";$env:XYO_MOSS_REGION_RNG_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-191dev-moss-region-rng-reference";$env:XYO_MOSS_WORLDGEN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-192dev-moss-worldgen-reference";$env:XYO_RUNTIME_LIGHT_PROFILES="$rootPath\qa\milestone-193dev-cave-vines-reference\profiles";$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES;$env:XYO_CAVE_VINES_REFERENCE="$rootPath\qa\milestone-193dev-cave-vines-reference";$env:XYO_CAVE_VINES_FALL_REFERENCE="$rootPath\qa\visual-source-leaf-audit";$env:XYO_GLOW_BERRIES_GROUND_SOURCE_DIR="$env:XYO_CAVE_VINES_FALL_REFERENCE\glow-berries-ground-increment";$env:XYO_CAVE_VINE_COLUMN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-194dev-cave-vine-column-reference";$env:XYO_CEILING_MOSS_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-195dev-ceiling-moss-patch-reference";$env:XYO_CEILING_MOSS_PLACED_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-196dev-ceiling-moss-placed-reference";$env:XYO_CEILING_MOSS_WORLDGEN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-197dev-ceiling-moss-worldgen-reference";$env:XYO_SPORE_BLOSSOM_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-198dev-spore-blossom-reference";$env:XYO_SPORE_PARTICLE_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-199dev-spore-particle-reference";$env:XYO_SPORE_MOTION_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-200dev-spore-particle-motion-reference";$env:XYO_SPORE_COLLISION_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-201dev-spore-particle-collision-reference";$env:XYO_SPORE_GROUND_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit\spore-blossom-ground-increment";$env:XYO_RUNTIME_LIGHT_PROFILES="$rootPath\qa\milestone-231dev-sugar-cane-reference\profiles";$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES;$env:XYO_DEATH_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit";$env:XYO_DEATH_INVENTORY_REFERENCE="$env:XYO_DEATH_SOURCE_DIR\source-death-inventory-v2.tsv";$env:XYO_DEATH_CONTAINER_REFERENCE="$env:XYO_DEATH_SOURCE_DIR\source-death-held-container.tsv";$env:XYO_DEATH_MIXED_REFERENCE="$env:XYO_DEATH_SOURCE_DIR\source-death-supported-single-cursor-mixed-menus.tsv";$env:XYO_DEATH_CATALOG_LIMITS_ROOT="$rootPath\qa";$env:XYO_DEATH_TEST_OUTPUT="$thisQa\full-death-source-ordinary";$env:XYO_DEATH_MIXED_OUTPUT="$thisQa\full-death-source-mixed";$env:XYO_DEATH_ALL_CATALOG_OUTPUT="$thisQa\full-death-source-catalog174";$env:XYO_DEATH_RULE_MIGRATION_OUTPUT="$thisQa\full-death-source-migration";$env:XYO_DEATH_CAUSE_OUTPUT="$thisQa\full-death-source-cause";$env:XYO_VOID_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit";$env:XYO_VOID_PLAYER_REFERENCE="$env:XYO_VOID_SOURCE_DIR\source-void-player.tsv";$env:XYO_VOID_REOPEN_REFERENCE="$env:XYO_VOID_SOURCE_DIR\source-void-reopen.tsv";$env:XYO_VOID_BOUNDARY_REFERENCE="$env:XYO_VOID_SOURCE_DIR\source-void-boundary.tsv";$env:XYO_VOID_ITEM_SOURCE_REFERENCE="$env:XYO_VOID_SOURCE_DIR\source-death-cause-item-void.tsv";$env:XYO_VOID_ACTUAL_OUTPUT="$thisQa\full-void-reopen-output";$env:XYO_VOID_DEATH_RULE_OUTPUT="$thisQa\full-void-death-rule-output";$env:XYO_DEATH_CAMERA_REFERENCE="$env:XYO_DEATH_SOURCE_DIR\source-death-camera.tsv";$env:XYO_DEATH_TICK_VISUAL_REFERENCE="$env:XYO_DEATH_SOURCE_DIR\source-death-tick-visual-v2.tsv";$env:XYO_DEATH_CAMERA_REOPEN_REFERENCE="$env:XYO_DEATH_SOURCE_DIR\source-death-camera-reopen.tsv";$env:XYO_SERVER_PLAYER_DEATH_MOTION_REFERENCE="$env:XYO_DEATH_SOURCE_DIR\source-server-player-death-motion.tsv";$env:XYO_SERVER_PLAYER_DEATH_CAMERA_ALIGN_REFERENCE="$env:XYO_DEATH_SOURCE_DIR\source-server-player-death-camera-align.tsv";$env:XYO_DEATH_CAMERA_SAVE_OUTPUT="$thisQa\full-death-camera-save";$env:XYO_LOCAL_PLAYER_DEATH_TRAVEL_REFERENCE="$env:XYO_VOID_SOURCE_DIR\source-local-player-death-travel.tsv";$env:XYO_LOCAL_PLAYER_DEATH_TRAVEL_CAMERA_REFERENCE="$env:XYO_VOID_SOURCE_DIR\source-local-player-death-travel-camera.tsv";$env:XYO_SERVER_PLAYER_VOID_BOUNDARY_REOPEN_REFERENCE="$env:XYO_VOID_SOURCE_DIR\source-server-player-void-boundary-reopen.tsv";$env:XYO_SERVER_PLAYER_FULL_VOID_REFERENCE="$env:XYO_VOID_SOURCE_DIR\source-server-player-full-void.tsv";$env:XYO_SERVER_PLAYER_VOID_DEATH_MOTION_REFERENCE="$env:XYO_VOID_SOURCE_DIR\source-server-player-void-death-motion.tsv";$env:XYO_SPORE_PLACED_REFERENCE="$rootPath\qa\milestone-203dev-spore-blossom-placed-reference";$env:XYO_SPORE_WORLDGEN_REFERENCE="$rootPath\qa\milestone-204dev-spore-blossom-worldgen-reference";$env:XYO_STANDALONE_CAVE_VINE_REFERENCE="$rootPath\qa\milestone-205dev-standalone-cave-vine-column-reference";$env:XYO_STANDALONE_CAVE_VINE_PLACED_REFERENCE="$rootPath\qa\milestone-206dev-standalone-cave-vine-placed-reference";$env:XYO_STANDALONE_VINES_WORLDGEN_REFERENCE="$rootPath\qa\milestone-207dev-standalone-vines-worldgen-reference";$env:XYO_CLASSIC_VINE_REFERENCE="$rootPath\qa\milestone-208dev-classic-vine-feature-reference";$env:XYO_CLASSIC_VINE_PLACED_REFERENCE="$rootPath\qa\milestone-209dev-classic-vine-placed-reference";$env:XYO_CLASSIC_VINES_WORLDGEN_REFERENCE="$rootPath\qa\milestone-210dev-classic-vines-worldgen-reference";$env:XYO_PORTRAIT_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit";$env:XYO_PORTRAIT_HELD_MODEL_REFERENCE="$rootPath\qa\milestone-453dev-original-inventory-held-models-reference";$env:XYO_PORTRAIT_HELD_NORMAL_DIR="$rootPath\qa\milestone-457dev-original-inventory-held-light-reference";$env:XYO_PORTRAIT_HELD_SOCKET_DIR="$rootPath\qa\milestone-451dev-original-inventory-held-layer-reference";$env:XYO_PORTRAIT_HELD_INCREMENT_DIR="$env:XYO_PORTRAIT_SOURCE_DIR\berry-spore-held-increment";$env:XYO_DEFAULT_SKIN_REFERENCE="$env:XYO_PORTRAIT_SOURCE_DIR\source-default-skin-v2.tsv";$env:XYO_DEFAULT_SKIN_ASSETS_REFERENCE="$env:XYO_PORTRAIT_SOURCE_DIR\source-default-skin-assets.tsv";$env:XYO_UUID_LENIENT_SOURCE_DIR=$env:XYO_PORTRAIT_SOURCE_DIR;$env:XYO_DYNAMIC_PORTRAIT_REFERENCE="$env:XYO_PORTRAIT_SOURCE_DIR\source-dynamic-portrait-projected.tsv";$env:XYO_DYNAMIC_PORTRAIT_JOINT_REFERENCE="$env:XYO_PORTRAIT_SOURCE_DIR\source-dynamic-portrait-joints.tsv";$env:XYO_DYNAMIC_HELD_PORTRAIT_REFERENCE="$env:XYO_PORTRAIT_SOURCE_DIR\source-dynamic-held-portrait-projected-v2.tsv";$env:XYO_LOCAL_WALK_SWIM_REFERENCE="$env:XYO_PORTRAIT_SOURCE_DIR\source-local-walk-swim.tsv";$env:XYO_LOCAL_HUMANOID_EXTRACT_REFERENCE="$env:XYO_PORTRAIT_SOURCE_DIR\source-local-humanoid-extract.tsv";$env:XYO_SKIN_PACK_SOURCE_REFERENCE="$env:XYO_PORTRAIT_SOURCE_DIR\source-skin-pack-metadata.tsv";$env:XYO_SKIN_PACK_FIXTURE_DIR="$rootPath\qa\milestone-488dev-inventory-portrait-source-foundation\skin-pack-fixtures";$env:XYO_PORTRAIT_PACK_PLAN_DIR="$rootPath\qa\milestone-488dev-inventory-portrait-source-foundation";$env:XYO_AZALEA_LEAF_REFERENCE="$rootPath\qa\milestone-211dev-azalea-leaf-lifecycle-reference";$env:XYO_AZALEA_LEAF_RUNTIME_REFERENCE="$rootPath\qa\milestone-212dev-azalea-leaf-runtime-reference";$env:XYO_AZALEA_GROUND_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit\azalea-leaf-ground-increment";$env:XYO_AZALEA_HELD_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit\azalea-leaf-held-increment";$env:XYO_HANGING_ROOTS_REFERENCE="$rootPath\qa\milestone-214dev-hanging-roots-reference";$env:XYO_HANGING_ROOTS_RUNTIME_REFERENCE="$rootPath\qa\milestone-215dev-hanging-roots-runtime-reference";$env:XYO_ROOTS_GROUND_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit\rooted-hanging-ground-increment";$env:XYO_ROOTS_HELD_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit\rooted-hanging-held-increment";$env:XYO_ROOTED_DIRT_WEIGHT_REFERENCE_DIR="$rootPath\qa\visual-source-leaf-audit";$env:XYO_ROOTED_DIRT_WEIGHT_REFERENCE="$env:XYO_ROOTED_DIRT_WEIGHT_REFERENCE_DIR\source-rooted-dirt-weighted.tsv";$env:XYO_AZALEA_TREE_REFERENCE="$rootPath\qa\milestone-213dev-azalea-tree-feature-reference\wide-reference";$env:XYO_AZALEA_ORACLE_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit";$env:XYO_AZALEA_MEAL_REFERENCE="$env:XYO_AZALEA_ORACLE_SOURCE_DIR\source-azalea-meal-wide.tsv";$env:XYO_AZALEA_MEAL_FLUID_REFERENCE="$env:XYO_AZALEA_ORACLE_SOURCE_DIR\source-azalea-meal-fluid.tsv";$env:XYO_AZALEA_MEAL_RETRY_REFERENCE="$env:XYO_AZALEA_ORACLE_SOURCE_DIR\source-azalea-meal-retry.tsv";$env:XYO_AZALEA_EMPTY_QUEUE_REFERENCE=$env:XYO_AZALEA_ORACLE_SOURCE_DIR;$env:XYO_AZALEA_NARROW_REFERENCE_DIR="$rootPath\qa\milestone-213dev-azalea-tree-feature-reference";$env:XYO_AZALEA_TREE_NARROW_REFERENCE="$env:XYO_AZALEA_NARROW_REFERENCE_DIR\source-azalea-tree-feature.tsv";$env:XYO_AZALEA_OLD_EMPTY_NATIVE_REFERENCE="$rootPath\qa\milestone-491dev-azalea-tree-meal-prestage\failed-native-retry-empty-fluid-v4";$env:XYO_ROOTED_AZALEA_REFERENCE="$rootPath\qa\milestone-216dev-rooted-azalea-feature-reference";$env:XYO_ROOTED_AZALEA_PLACED_REFERENCE="$rootPath\qa\milestone-217dev-rooted-azalea-placed-reference";$env:XYO_ROOTED_AZALEA_WORLDGEN_REFERENCE="$rootPath\qa\milestone-218dev-rooted-azalea-worldgen-reference";$env:XYO_SMALL_DRIPLEAF_REFERENCE="$rootPath\qa\milestone-219dev-small-dripleaf-reference";$env:XYO_BIG_DRIPLEAF_REFERENCE="$rootPath\qa\milestone-220dev-big-dripleaf-reference";$env:XYO_DRIPLEAF_RUNTIME_REFERENCE="$rootPath\qa\milestone-221dev-dripleaf-runtime-reference";$env:XYO_DRIPLEAF_POWER_REFERENCE="$rootPath\qa\milestone-225dev-big-dripleaf-redstone-reference";$env:XYO_DRIPLEAF_MODEL_GEOMETRY_REFERENCE="$rootPath\qa\milestone-223dev-dripleaf-model-geometry-reference";$env:XYO_GUI_ITEM_PROJECTION_REFERENCE="$rootPath\qa\milestone-224dev-source-gui-item-projection-reference";$env:XYO_DRIPLEAF_STEM_POWER_REFERENCE_DIR="$rootPath\qa\visual-source-leaf-audit";$env:XYO_DRIPLEAF_GROUND_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit\dripleaf-redstone-ground-increment";$env:XYO_DRIPLEAF_HELD_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit\dripleaf-redstone-held-increment";$env:XYO_DRIPLEAF_OBSTRUCTED_PLACEMENT_DIR="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit";$env:XYO_DRIPLEAF_OBSTRUCTED_PLACEMENT_REFERENCE="$env:XYO_DRIPLEAF_OBSTRUCTED_PLACEMENT_DIR\source-dripleaf-obstructed-placement-v2.tsv";if((Get-FileHash $env:XYO_DRIPLEAF_OBSTRUCTED_PLACEMENT_REFERENCE).Hash-ne'30E399CED60F378720609B4CF35E25ABB4D2BA28AC4865A24E4E5E0301E3BC40'){throw 'Original actual obstruction oracle changed'};
$env:XYO_DRIPLEAF_STEM_POWER_REFERENCE="$env:XYO_DRIPLEAF_STEM_POWER_REFERENCE_DIR\source-dripleaf-stem-power.tsv";$env:XYO_DRIPLEAF_FEATURE_REFERENCE="$rootPath\qa\milestone-227dev-dripleaf-feature-reference";$env:XYO_LUSH_CLAY_PATCH_REFERENCE="$rootPath\qa\milestone-228dev-lush-clay-patch-reference";$env:XYO_PLACED_LUSH_CLAY_REFERENCE="$rootPath\qa\milestone-229dev-placed-lush-clay-reference";$env:XYO_LUSH_CLAY_WORLDGEN_REFERENCE="$rootPath\qa\milestone-230dev-lush-clay-worldgen-reference";$env:XYO_SUGAR_CANE_REFERENCE="$rootPath\qa\milestone-231dev-sugar-cane-reference";$env:XYO_RUNTIME_LIGHT_PROFILES="$env:XYO_CACTUS_REFERENCE\profiles";$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES;$env:XYO_NEGATIVE_REDSTONE_LIGHT_DIR="$rootPath\qa\milestone-225dev-big-dripleaf-redstone-reference\profiles";$env:XYO_GRASS_TINT_GRID_REFERENCE="$rootPath\qa\milestone-233dev-source-grass-tint-reference";$env:XYO_SUGAR_CANE_RUNTIME_REFERENCE="$rootPath\qa\milestone-232dev-sugar-cane-runtime-reference";$env:XYO_SUGAR_CANE_MODEL_GEOMETRY_REFERENCE="$rootPath\qa\milestone-234dev-sugar-cane-model-reference";$env:XYO_SUGAR_CANE_PENDING_DIR="$rootPath\qa\visual-source-leaf-audit";$env:XYO_SUGAR_CANE_PENDING_REFERENCE="$env:XYO_SUGAR_CANE_PENDING_DIR\source-sugar-cane-pending.tsv";$env:XYO_SUGAR_CANE_DROP_REFERENCE="$env:XYO_SUGAR_CANE_PENDING_DIR\source-sugar-cane-drop.tsv";$env:XYO_SUGAR_CANE_GROUND_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit\sugar-cane-ground-increment";$env:XYO_SUGAR_CANE_HELD_SOURCE_DIR="$rootPath\qa\visual-source-leaf-audit\sugar-cane-held-increment";& pwsh -NoProfile -File "D:\dev\26.4.1 Rust\tools\qa-preflight\Assert-SourceFixture.ps1" -Manifest "D:\dev\26.4.1 Rust\qa\milestone-511dev-fluid-survival-prestage\source-fixture-fluid-runtime.preview.json";if($LASTEXITCODE){throw "Source fixture preflight failed"};if($LegacyOnly){$meta=gc "$PSScriptRoot\test-source-metadata.json" -Raw|ConvertFrom-Json;if((Get-FileHash $meta.testExePath).Hash-ne$meta.testExeSha256-or(Get-FileHash "$env:CARGO_TARGET_DIR\release\xyocraft2641.exe").Hash-ne$meta.candidateSha256){throw 'Exact old-save proof test binding mismatch'};$out="$PSScriptRoot\legacy-v73-exact.stdout.log";$err="$PSScriptRoot\legacy-v73-exact.stderr.log";if(Test-Path $out){throw 'Existing legacy exact output'};$p=Start-Process -FilePath $meta.testExePath -ArgumentList @('--exact','world::older_source_world_border_and_fluid_if_supplied','--nocapture','--test-threads=1') -WorkingDirectory (Get-Location).Path -WindowStyle Hidden -RedirectStandardOutput $out -RedirectStandardError $err -PassThru;if(!$p.WaitForExit(1200000)){throw 'Old-save exact test wait timeout'};$c=$p.ExitCode;$c|Set-Content "$PSScriptRoot\legacy-v73-exact.exit.txt";$lines=@(gc $out;gc $err);$lines|Write-Output;if($c-or($lines -join "`n")-notmatch '1 passed; 0 failed'-or@($lines|Where-Object {$_ -match 'actual historical v73 and new v94/v95 exact clocks/edits/queues/events preserved'}).Count-ne2){throw 'Exact original old-save continuation test failed'};"EXACT_LEGACY_V73_VALIDATION_PASS candidate=$($meta.candidateSha256)";exit 0};if($ProfileLoadersOnly){$meta=gc "$PSScriptRoot\test-source-metadata.json" -Raw|ConvertFrom-Json;if((Get-FileHash $meta.testExePath).Hash-ne$meta.testExeSha256-or(Get-FileHash "$env:CARGO_TARGET_DIR\release\xyocraft2641.exe").Hash-ne$meta.candidateSha256){throw 'Exact profile preflight test binding mismatch'};$tests=[ordered]@{'manual_bucket::original_manual_bucket_eligibility_when_supplied'='source_manual_bucket_eligibility_profiles=1011 exact';'decorators::source_decorator_profiles_and_lifecycle_when_supplied'='source_decorator_support_states=1011';'ice_block::source_ice_block_profiles_when_supplied'='source_ice_profiles=1019 native_support_cases=';'ice_decor::source_ice_decor_shapes_when_supplied'='source_ice_decor_shape_states=20 outline_and_collision_exact=true';'ice_placement::source_ice_neighbor_when_supplied'='source_ice_neighbor_actual_cases=';'lichen::source_lichen_shapes_and_survival_when_supplied'='source_lichen_shapes=';'flower_gen::source_forest_flowers_placed_when_supplied'='source_forest_flowers_original_placed_runs='};foreach($name in $tests.Keys){$slug=$name.Replace('::','-');$out="$PSScriptRoot\profile-loader-$slug.stdout.log";$err="$PSScriptRoot\profile-loader-$slug.stderr.log";if(Test-Path $out){throw 'Existing profile-loader actual output'};$p=Start-Process -FilePath $meta.testExePath -ArgumentList @('--exact',$name,'--nocapture','--test-threads=1') -WorkingDirectory (Get-Location).Path -WindowStyle Hidden -RedirectStandardOutput $out -RedirectStandardError $err -PassThru;if(!$p.WaitForExit(1200000)){throw "Exact profile loader actual wait timeout $name"};$c=$p.ExitCode;$c|Set-Content "$PSScriptRoot\profile-loader-$slug.exit.txt";$lines=@(gc $out;gc $err);$lines|Write-Output;if($c-or($lines -join "`n")-notmatch '1 passed; 0 failed'-or($lines -join "`n")-notmatch [regex]::Escape($tests[$name])){throw "Exact source profile loader test failed $name"}};"EXACT_SOURCE_PROFILE_LOADER_PREFLIGHT_PASS tests=7 candidate=$($meta.candidateSha256)";exit 0};if($PreflightOnly){"EARLY_SOURCE_FIXTURE_PREFLIGHT_PASS";exit 0};cargo test --offline --release --quiet -- --nocapture --test-threads=4      
[string]$LASTEXITCODE|Set-Content "D:\dev\26.4.1 Rust\qa\milestone-511dev-fluid-survival-prestage\private-rebase-full-exit.txt"






































