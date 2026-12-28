$ErrorActionPreference='Stop'
$root='D:\dev\26.4.1 Rust'
$q=Join-Path $root 'qa\milestone-249dev-cactus-visual-runtime-reference'
$env:XYO_REFERENCE_JAR='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar'
$env:XYO_CACTUS_MODEL_REFERENCE=Join-Path $root 'qa\milestone-248dev-cactus-model-reference'
$env:XYO_CACTUS_REFERENCE=Join-Path $root 'qa\milestone-239dev-cactus-reference'
$env:XYO_CACTUS_RUNTIME_REFERENCE=Join-Path $root 'qa\milestone-240dev-cactus-runtime-reference'
$env:CARGO_TARGET_DIR=Join-Path $root 'target\integrated-sugar-cane-visual-private'
Set-Location "$q\native-run"
cargo test --release source_cactus -- --nocapture *> "$q\private-cactus-visual-source.log"
$LASTEXITCODE | Set-Content "$q\private-cactus-visual-source-exit.txt"
