# ZenLauncher

ZenLauncher is an unofficial Android fork of **Starling**, the Android port of **Horizon: Minecraft Rust Edition**. The native Rust game engine is intentionally untouched in this first phase; the work here replaces the launcher shell and visual system.

- Upstream: https://github.com/starling-client/starling
- Upstream branch: `starling`
- Base commit: `f7104d9e49374e834aa0ff3b76a2b6f8a8ae1e75`
- Horizon: https://playhorizon.dev/

## Design direction

**Zen Glass** combines three references without copying their assets:

1. **Apple Liquid Glass hierarchy** — glass is reserved for navigation, floating controls and modal chrome. Content cards keep normal materials so the interface does not become generic glassmorphism.
2. **Vault Launcher atmosphere** — cinematic dark depth, ambient violet/cyan glow, strong hero composition and compact information density.
3. **Horizon/Starling functionality** — the existing native Android launcher, profiles, catalogs, accounts, worlds, packs, diagnostics and engine launch path remain the foundation.

The bundled background is original AI-generated voxel key art. No Minecraft code, textures, sounds or other proprietary game assets are included.

## Implemented in this branch

- New default `ZenGlass` theme preset.
- Original voxel-landscape launcher background with legibility veils and restrained accent bloom.
- Vector `Z` brand mark and ZenLauncher boot/header branding.
- Liquid-Glass-style functional panels for navigation, account pill, control hub and primary action.
- Glass primary/secondary button treatment.
- `RUST EDITION` status badge and native-engine launch copy.
- Visible app/folder/notification rebranding to ZenLauncher.
- Settings attribution line pointing back to Starling.

## Performance scope

A launcher UI cannot create in-game FPS. Horizon's performance comes from its native Rust client, no JVM/GC, native graphics backends, multithreaded world generation/lighting, efficient draw batching and lower memory use. ZenLauncher preserves that engine.

Launcher-level improvements to pursue next:

- Cache manifest/catalog metadata and avoid repeated filesystem scans.
- Prewarm install/resource checks off the UI thread.
- Keep heavy animations disabled while the game is starting.
- Minimize/hide the launcher immediately after a successful launch handoff.
- Add launch-time and world-ready benchmarks separate from FPS benchmarks.
- Add a low-power/reduced-motion mode that disables ambient blooms and long transitions.

## Build status

The APK has **not** been built in this workspace yet. The sandbox currently has Rust 1.85, JDK 21 and no Android SDK/NDK, while upstream requires a newer Rust toolchain, JDK 25 and Android SDK/NDK components.

Expected upstream requirements:

- Rust 1.90+ (the historical Android branch documents Rust 1.95)
- `aarch64-linux-android` target and `cargo-ndk`
- JDK 25
- Android SDK platform 36, build-tools 35.0.0, NDK r28c
- Python 3.10+

Build command after installing the required toolchain:

```bash
python3 packaging/android/build_apk.py
```

## License and fork obligations

This fork follows the upstream **PolyForm Shield License 1.0 with the Starling Additional Terms**. Code published before upstream commit `97dd36553a67cbd7af3038603464f7725b9efaa0` remains under its original MIT license; dependencies retain their own licenses.

Before distributing a ZenLauncher build:

- Keep the complete source public and free of charge.
- Do not add ads, paid tiers, paid cosmetics, pay-to-win or sign-up/payment gates.
- Keep ZenLauncher's own name, icon and signing identity.
- State that ZenLauncher is based on Starling and link to the upstream repository.
- Do not use Starling's sign-in, update, telemetry, mod-build or signing services unless the upstream policy explicitly permits it. A release needs its own Microsoft app registration/client ID and release signing key.
- Preserve all required notices in `LICENSE`, `LICENSES/` and `THIRD_PARTY_NOTICES.md`.

Minecraft is a trademark of Mojang Synergies AB. Minecraft code and assets belong to Mojang and Microsoft and are covered by the Minecraft EULA. ZenLauncher is not approved by or associated with Mojang or Microsoft.
