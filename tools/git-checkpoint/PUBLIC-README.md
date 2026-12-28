# Minecraft Rust Native — 26.4.1

An independent, unofficial Rust-native voxel engine aimed at the behavior, content and visual fidelity of Minecraft Java Edition 26.4.1, with a future native runtime option for XyoLauncher.

## Project status

- Experimental development, targeting Windows x86-64; the native game runtime does not require a JVM.
- Local source-driven resource and model loading, terrain/chunk foundations, input, rendering and native world storage are under active development.
- Complete Minecraft compatibility, original world generation, gameplay, Java saves/servers/mods, shader support and XyoLauncher integration are not yet established.

## Build

Install the stable Rust toolchain with the Windows MSVC target and Visual Studio Build Tools (C++ and Windows SDK).

```powershell
cargo build --release
cargo test
```

## Run

Use a legally obtained local Minecraft Java 26.4.1 reference client and its asset directory. The engine reads reference resources at runtime; it does not distribute them.

```powershell
.\target\release\xyocraft2641.exe --world "<native-world-path>" --seed 2641 --reference-jar "<local 26.4.1 client JAR>" --assets-root "<local Minecraft assets directory>"
```

Use a separate native world path. Do not point it at an existing Java world. The project contains independently developed Rust source only; proprietary Minecraft client JARs, textures, sounds, screenshots, binaries, local credentials and personal saves are not included.

Minecraft is a trademark of Mojang Studios / Microsoft. This independent project is not affiliated with or endorsed by them.