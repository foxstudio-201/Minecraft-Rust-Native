Set-Location 'D:\dev\26.4.1 Rust'
$ErrorActionPreference='Stop'
try {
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
$env:XYO_RUNTIME_LIGHT_PROFILES=(Resolve-Path qa\milestone-140dev-glow-lichen-reference\profiles).Path
$env:XYO_CLOCK_REFERENCE=(Resolve-Path qa\milestone-121dev-clock-reference).Path
$env:XYO_WEATHER_REFERENCE=(Resolve-Path qa\milestone-123dev-weather-reference).Path
$env:XYO_ICE_ORE_REFERENCE=(Resolve-Path qa\milestone-122dev-ice-cave-ore-reference).Path
$env:XYO_BIOME_VISUAL_REFERENCE=(Resolve-Path qa\milestone-125dev-biome-visual-reference).Path
$env:XYO_CLOUD_REFERENCE=(Resolve-Path qa\milestone-124dev-cloud-reference).Path
$env:XYO_ATMOSPHERIC_FOG_REFERENCE=(Resolve-Path qa\milestone-127dev-atmospheric-fog-reference).Path
$env:XYO_REMAINING_UNDERGROUND_REFERENCE=(Resolve-Path qa\milestone-126dev-remaining-underground-reference).Path
$env:XYO_WEATHER_HEIGHT_REFERENCE=(Resolve-Path qa\milestone-140dev-glow-lichen-reference\profiles).Path
$env:XYO_UNDERGROUND_MINING_REFERENCE=(Resolve-Path qa\milestone-132dev-underground-mining-reference).Path
$env:XYO_SPRINGS_REFERENCE=(Resolve-Path qa\milestone-133dev-springs-reference).Path
$env:XYO_ICE_DECOR_REFERENCE=(Resolve-Path qa\milestone-134dev-ice-decoration-reference).Path
$env:XYO_ICE_MINING_REFERENCE=(Resolve-Path qa\milestone-135dev-ice-mining-reference).Path
$env:XYO_ICE_NEIGHBOR_REFERENCE=(Resolve-Path qa\milestone-136dev-ice-neighbor-reference).Path
$env:XYO_SNOWBALL_REFERENCE=(Resolve-Path qa\milestone-137dev-snowball-reference\source-snowball.tsv).Path
$env:XYO_SNOWBALL_LAUNCH_REFERENCE=(Resolve-Path qa\milestone-137dev-snowball-reference).Path
$env:XYO_WIDE_ID_REFERENCE=(Resolve-Path qa\milestone-139dev-wide-native-id).Path
$env:XYO_LICHEN_REFERENCE=(Resolve-Path qa\milestone-140dev-glow-lichen-reference).Path
$env:XYO_LICHEN_INTERACTIONS=(Resolve-Path qa\milestone-142dev-lichen-interactions).Path
$env:XYO_RUNTIME_LIGHT_PROFILES=(Resolve-Path qa\milestone-145dev-pointed-dripstone-reference\profiles).Path
$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES
$env:XYO_DRIPSTONE_REFERENCE=(Resolve-Path qa\milestone-143dev-dripstone-reference).Path
$env:XYO_WIDE_MIGRATION_REFERENCE=(Resolve-Path qa\milestone-144dev-wide-migration-reference).Path
$env:XYO_POINTED_REFERENCE=(Resolve-Path qa\milestone-145dev-pointed-dripstone-reference).Path
$env:XYO_LARGE_DRIPSTONE_REFERENCE=(Resolve-Path qa\milestone-146dev-large-dripstone-reference).Path
$env:XYO_DRIPSTONE_CLUSTER_REFERENCE=(Resolve-Path qa\milestone-147dev-dripstone-cluster-reference).Path
$env:XYO_POINTED_GEN_REFERENCE=(Resolve-Path qa\milestone-148dev-pointed-worldgen-reference).Path
$env:XYO_FREEZE_SURFACE_REFERENCE=(Resolve-Path qa\milestone-149dev-freeze-surface-reference).Path
$env:XYO_ICE_BLOCK_REFERENCE=(Resolve-Path qa\milestone-150dev-ice-block-reference).Path
$env:XYO_FREEZE_WORLDGEN_REFERENCE=(Resolve-Path qa\milestone-151dev-freeze-worldgen-reference).Path
$env:XYO_RUNTIME_LIGHT_PROFILES=(Resolve-Path qa\milestone-149dev-freeze-surface-reference\profiles).Path
$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES
$env:XYO_ICE_RANDOM_REFERENCE=(Resolve-Path qa\milestone-152dev-ice-melt-reference).Path
$env:XYO_SNOW_RANDOM_REFERENCE=(Resolve-Path qa\milestone-153dev-snow-melt-reference).Path
$env:XYO_PRECIPITATION_REFERENCE=(Resolve-Path qa\milestone-154dev-precipitation-reference).Path
$env:XYO_GRASS_GENERATION_REFERENCE=(Resolve-Path qa\milestone-155dev-grass-generation-reference).Path
$env:XYO_TALL_GRASS_REFERENCE=(Resolve-Path qa\milestone-156dev-tall-grass-reference).Path
$env:XYO_RUNTIME_LIGHT_PROFILES=(Resolve-Path qa\milestone-156dev-tall-grass-reference\profiles).Path
$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES
$env:XYO_TALL_GRASS_GENERATION_REFERENCE=(Resolve-Path qa\milestone-157dev-tall-grass-generation-reference).Path
$env:XYO_FERN_REFERENCE=(Resolve-Path qa\milestone-158dev-fern-reference).Path
$env:XYO_RUNTIME_LIGHT_PROFILES=(Resolve-Path qa\milestone-158dev-fern-reference\profiles).Path
$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES
$env:XYO_FERN_GENERATION_REFERENCE=(Resolve-Path qa\milestone-159dev-fern-generation-reference).Path
$env:XYO_OAK_TREE_REFERENCE=(Resolve-Path qa\milestone-160dev-oak-tree-reference).Path
$env:XYO_FANCY_OAK_REFERENCE=(Resolve-Path qa\milestone-161dev-fancy-oak-reference).Path
$env:XYO_DUAL_LEAF_REFERENCE=$env:XYO_FANCY_OAK_REFERENCE
$env:XYO_FALLEN_OAK_REFERENCE=(Resolve-Path qa\milestone-162dev-fallen-oak-reference).Path
$env:XYO_HIVE_REFERENCE=(Resolve-Path qa\milestone-163dev-beehive-oak-reference).Path
$env:XYO_BEEHIVE_OAK_REFERENCE=$env:XYO_HIVE_REFERENCE
$env:XYO_RUNTIME_LIGHT_PROFILES=(Resolve-Path qa\milestone-163dev-beehive-oak-reference\profiles).Path
$env:XYO_WEATHER_HEIGHT_REFERENCE=$env:XYO_RUNTIME_LIGHT_PROFILES
    & pwsh -NoProfile -File 'D:\dev\26.4.1 Rust\tools\cleanup-completed\Ensure-BuildSpace.ps1' -Phase '15.9-full-test';if($LASTEXITCODE){throw 'Disk gate failed'}
cargo test --offline --release --target-dir target\stage-04 --quiet;if($LASTEXITCODE){throw 'Native tests failed'}
    & pwsh -NoProfile -File 'D:\dev\26.4.1 Rust\tools\cleanup-completed\Ensure-BuildSpace.ps1' -Phase '15.9-canonical-build';if($LASTEXITCODE){throw 'Disk gate failed'}
cargo build --offline --release --target-dir target\stage-04;if($LASTEXITCODE){throw 'Native build failed'}
    & pwsh -NoProfile -File 'D:\dev\26.4.1 Rust\tools\cleanup-completed\Ensure-BuildSpace.ps1' -Phase '15.9-focused-gpu';if($LASTEXITCODE){throw 'Disk gate failed'}
& pwsh -NoProfile -File qa\milestone-164dev-plains-tree-worldgen-reference\Run-PlainsFocused.ps1;if($LASTEXITCODE){throw "Actual lichen focused QA failed"}
    & pwsh -NoProfile -File 'D:\dev\26.4.1 Rust\tools\cleanup-completed\Ensure-BuildSpace.ps1' -Phase '15.9-extended-gpu';if($LASTEXITCODE){throw 'Disk gate failed'}
& qa\milestone-129dev-oit-reference\Run-SourceRegression-Extended.ps1 -Checkpoint 'milestone-159dev-plains-tree-live-final'
'PASS' | Set-Content 'qa\milestone-164dev-plains-tree-worldgen-reference\regression-final-exit.txt'
} catch { $_ | Out-String | Set-Content 'qa\milestone-164dev-plains-tree-worldgen-reference\regression-final-exit.txt'; exit 1 }








































