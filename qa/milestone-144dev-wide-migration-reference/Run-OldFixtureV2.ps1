$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-144dev-wide-migration-reference\old-13.4'
$env:XYO_WIDE_MIGRATION_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-144dev-wide-migration-reference';$env:XYO_REFERENCE_JAR='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$env:XYO_ICE_DECOR_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-134dev-ice-decoration-reference';$env:XYO_ICE_MINING_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-135dev-ice-mining-reference';$env:CARGO_TARGET_DIR='D:\dev\26.4.1 Rust\target\migration-old-private'
cargo test --offline --release --quiet old_134_u8_wide_migration_source_fixture -- --nocapture
[string]$LASTEXITCODE|Set-Content ..\old-fixture-v2-exit.txt

