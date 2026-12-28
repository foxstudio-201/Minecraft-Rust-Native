$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-141dev-lichen-stage9\dry-run'
$env:XYO_WIDE_ID_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-139dev-wide-native-id';$env:XYO_LICHEN_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-140dev-glow-lichen-reference';$env:XYO_REFERENCE_JAR='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$env:CARGO_TARGET_DIR='D:\dev\26.4.1 Rust\target\lichen-stage9-private'
cargo test --offline --release --quiet source_stage9_lichen_when_supplied -- --nocapture
[string]$LASTEXITCODE|Set-Content ..\private-stage-test1-exit.txt
