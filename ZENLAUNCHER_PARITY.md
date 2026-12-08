# ZenLauncher / Horizon parity audit

This audit separates **inherited Horizon/Starling capability** from **new ZenLauncher work**. It is a source audit, not a claim of device runtime testing.

## Feature matrix

| Area | Horizon/Starling baseline | ZenLauncher status |
|---|---|---|
| Native engine | Horizon Minecraft logic rewritten in Rust; Android NativeActivity + Vulkan/GLES | Preserved. No JVM game engine or standalone mock shell. |
| Launcher before game | Profiles, Play handoff, onboarding/setup, resource preparation | Preserved and rebranded. |
| Instances/profiles | Isolated profile folders and per-profile settings | Preserved. |
| Worlds/world files | World listing, open/import/export, file manager | Preserved. |
| Resource packs | Install, enable, import/export, catalog | Preserved. |
| Shader packs | Catalog, import, enable, device-oriented choices | Preserved. Java GLSL packs are translated/validated by the existing shader pipeline; not every desktop pack is compatible. |
| Mods | Native `.hmod`/Horizon mod packages, catalogs, per-profile enable/disable | Local native mods preserved. Upstream prebuilt builds are not queried; compilation requires a compatible server selected by the player. Fabric/Forge `.jar` mods do **not** run in the Rust engine. |
| Content | Packs, screenshots/gallery, local file management | Preserved. |
| Accounts | Microsoft device-code flow, Ely.by, offline profiles, saved account selection | Preserved. Microsoft now requires ZenLauncher's own Azure client ID; Ely.by/offline work without one. |
| Skins/capes | Wardrobe, local/cloud skin library, 3D preview, account skin selection | Preserved and accessible from the launcher. |
| Touch controls | MCPE/GoyControl layouts, editor, gyro, controller and keyboard/mouse modes | Preserved. |
| Diagnostics | Local logs, crash/startup recovery, diagnostic ZIP, performance recording | Preserved. |
| Appearance | Theme presets, light/dark, gradients, DPI scaling, motion settings | Preserved and extended with Zen Glass and original media. |
| App identity | Starling label/package/folder/icon | Rebranded to ZenLauncher, `dev.zenlauncher.android`, ZenLauncher folders and a new original icon. |
| Backgrounds | Static/gradient themes | Extended with three real selectable frame-pack videos. |
| Music | Game music/sounds from prepared resources | Extended with three original native launcher cues and independent volume. |

## Compatibility boundary

### Java mods

Fabric, Forge, NeoForge and other JVM mods require the Java game runtime, mixins and Minecraft class mappings. Starling/Horizon does not provide that runtime. ZenLauncher therefore supports:

- Native Horizon/Starling `.hmod` mods.
- Resource and data packs through the existing pack pipeline.
- Shader packs accepted by the native shader translator.
- Mod catalogs and downloads for compatible native content.

A Java `.jar` is not silently presented as compatible. Supporting it would require a separate Java edition launcher/runtime, which is outside this native Rust fork.

### Shaders

Desktop shader packs are not universally portable. The existing native translator and device profiles remain the compatibility gate. ZenLauncher does not claim Java shader-pack parity beyond packs the native pipeline can actually translate and run.

### Accounts and services

Microsoft OAuth requires an Azure public-client application owned by the project. Set `ZENLAUNCHER_MSA_CLIENT_ID` at build time. The APK contains no client secret. ZenLauncher must not reuse Starling's app registration, update server, telemetry, mod-build service or signing key without permission.

## New ZenLauncher-only work

- Zen Glass visual language and original `Z` identity.
- Original motion backgrounds rendered by a reusable native GPU video plane.
- Original ambient music synthesized offline and played by the Rust mixer.
- Media controls integrated into the Theme studio.
- Automatic motion shutdown for Battery Saver, Super Performance and reduced motion.
- Independent Android package/icon/folder identity.
- Explicit release-credential boundary for Microsoft sign-in.

## Runtime validation still required

A source checkout and successful compile are not device validation. Before release:

1. Install the ARM64 APK on Android 9+ devices with Vulkan and GLES fallback hardware.
2. Complete first-run preparation with the user's own licensed Minecraft copy.
3. Exercise Play, launcher return, profiles, worlds, packs, shaders and native mods.
4. Test Microsoft with the project's Azure app, plus Ely.by and offline sign-in.
5. Test skin/cape selection and cloud/library refresh.
6. Verify all three motion clips in portrait/landscape and after suspend/resume.
7. Verify music toggle, track changes, volume, backgrounding and output-device changes.
8. Record cold start, time-to-launcher, time-to-world, FPS and peak memory on physical hardware.
9. Verify release signing, update behaviour and diagnostic export.
