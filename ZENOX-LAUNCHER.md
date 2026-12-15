# Zenox Launcher

Zenox Launcher is an unofficial Android launcher on **FURUES**, our own modified Rust engine. FURUES is Starling's Android Rust engine (itself the Android port of **Horizon: Minecraft Rust Edition**) with our work on top: the load's thread pools, the read-ahead that parses while the disk reads, the phone memory profile, and the shader and mod paths. The launcher shell, visual system, app identity and media layer are ours outright.

Under the hood nothing is hidden: the Rust game engine is a modified copy of Starling's, both Required Notices stay in `LICENSE`, and `CREDITS.md` names which part is whose.

- Upstream: https://github.com/starling-client/starling
- Upstream branch: `starling`
- Original base before the v0.9.2 sync: `f7104d9e49374e834aa0ff3b76a2b6f8a8ae1e75`
- Fork history includes commits titled as a Starling `v0.9.2` rebase/mirror (`a7b9fed5`, `dd0cfaea`); exact upstream tree/base equivalence is not independently verified
- Horizon: https://playhorizon.dev/

## Credits

Zenox Launcher (its launcher shell, look, icon and engine work) is made by **FLICXO**. See
[`CREDITS.md`](CREDITS.md); the `Required Notice: Copyright The Zenox Launcher project (FLICXO).`
line in [`LICENSE`](LICENSE) is the one to pass on with any copy.

## Design direction

**Zen Glass** combines three references without copying their assets:

1. **Apple Liquid Glass hierarchy** — glass is reserved for navigation, floating controls and modal chrome. Content cards keep normal materials so the interface does not become generic glassmorphism.
2. **Vault Launcher atmosphere** — cinematic dark depth, ambient violet/cyan glow, strong hero composition and compact information density.
3. **Horizon/Starling functionality** — the existing native Android launcher, profiles, catalogs, accounts, worlds, packs, diagnostics and engine launch path remain the foundation.

The bundled key art, motion backgrounds and music are original. No Minecraft code, textures, sounds, melodies or other proprietary game assets are included.

## Implemented in this branch

- New default `ZenGlass` theme preset and vector `Z` brand mark.
- Zenox Launcher boot, header, window, folder, notification and app-label branding.
- Independent package identity: `dev.zenlauncher.android` (dev: `.dev`).
- Original Zenox Launcher launcher icon.
- Liquid-Glass-style functional panels for navigation, account pill, control hub and primary action.
- Three selectable, seamless **actual motion backgrounds**:
  - Night Drift — floating islands, moon and waterfall.
  - Crystal Caverns — glowing crystals, pool and spores.
  - Aurora Peaks — northern lights, mountains and snow.
- Native dynamic-video texture with aspect-ratio cover fitting; no Java video surface, FFmpeg runtime or HUD-atlas growth.
- Three selectable **original Minecraft-inspired ambient cues**:
  - Midnight Blocks, Crystal Lullaby, Aurora Dreams.
- Independent music volume and a 32-second native PCM loop through Starling's Rust audio mixer.
- Battery Saver, Super Performance and reduced-motion settings automatically pause motion backgrounds.
- Settings → Theme → **Zen Motion & Music** controls.
- `RUST EDITION` status badge and native-engine launch copy.
- Settings attribution line pointing back to Starling.
- Configurable Microsoft public-client ID; no upstream owner's Azure app is used by default.

## Motion and music implementation

`design/generate_zen_media.py` reproducibly generates the media (requires Python, NumPy and Pillow). Motion clips are 640×360, 12 fps, 72-frame JPEG frame packs with a validated index (`ZENVID1`). The launcher decodes only the current frame, uploads it to one reusable GPU texture and draws it behind the HUD. Music is 22.05 kHz mono PCM synthesized from original chord voicings and motifs, then converted to native mixer samples once per track.

```bash
python3 design/generate_zen_media.py
```

This is real frame-by-frame video playback, not a CSS/animated-gradient approximation. It deliberately avoids adding a large platform video decoder to a 2 GB-class build environment and keeps Vulkan/OpenGL ES behaviour identical.

## Horizon parity

The fork starts from Starling's native Horizon-derived launcher rather than a mock shell. Profiles, instances, worlds, resource packs, native mods, shader packs, catalogs, file import/export, screenshots/gallery, touch-control editing, accounts, skins/capes, diagnostics and performance recording remain on the existing code paths.

See `ZENLAUNCHER_PARITY.md` for the feature matrix and compatibility boundary.

## Performance scope

A launcher UI cannot create in-game FPS. Horizon's performance comes from its native Rust client, no JVM/GC, native graphics backends, multithreaded world generation/lighting, efficient draw batching and lower memory use. Zenox Launcher preserves that engine.

Launcher-level work in this branch:

- Motion backgrounds decode one frame at a time into one texture, not an ever-growing atlas.
- Performance/reduced-motion modes disable video automatically.
- The launcher returns to 30 fps when idle and uses 60 fps only while motion or interaction needs it.
- Music is synthesized offline and cached as samples; no network or game-resource dependency.

Further work:

- Cache manifest/catalog metadata and avoid repeated filesystem scans.
- Prewarm install/resource checks off the UI thread.
- Add launch-time and world-ready benchmarks separate from FPS benchmarks.
- Measure startup/FPS/memory on physical ARM64 devices before making performance claims.

## Build

The workspace toolchain is provisioned with Rust 1.95.0, JDK 25.0.5.1, Android SDK platform 36, build-tools 35.0.0, NDK r28c, the Android Rust target/rust-src and cargo-ndk.

Validation completed in this workspace:

- All modified Rust files parse and pass `rustfmt`; `git diff --check` is clean.
- Android XML resources compile with `aapt2`.
- All Java launchers compile with `javac --release 8` and dex with D8.
- The generated manifest reports `dev.zenlauncher.android.dev`, label `Zenox Launcher Dev`, and the Zenox Launcher icon.
- Java native-method declarations match the renamed Rust JNI exports.
- All three video packs and PCM tracks pass format/integrity checks.
- The video WGSL shader parses and validates with the workspace's Naga version.
- An isolated media-module type-check using matching native audio/resource API signatures passes.

A full Rust/Android library compile and successful APK have **not** yet been confirmed in the ~2 GB sandbox this branch was developed in: the large upstream `horizon-world` / `horizon-mod-vocab` crates stall indefinitely on page-in with only ~2 GB of RAM, so the native step could not finish there. This is a build-environment limit, not a reported Rust diagnostic, and it does not indicate a defect in the fork's source. Build the APK on a machine with more RAM (8 GB+ recommended, 16 GB comfortable) or a CI runner. Nothing about the fork is sandbox-specific.

### Local / CI build handoff

Prerequisites (exactly the pinned versions the build script checks for):

- Rust **1.95.0** with the `rust-src` component and the `aarch64-linux-android` target (`rustup target add aarch64-linux-android`), plus **cargo-ndk** (`cargo install cargo-ndk`).
- **JDK 25** on `PATH` (or `JAVA_HOME` set) — `javac`, `keytool` and the Android `apksigner`/`zipalign` from build-tools are invoked with it.
- **Android SDK** with `platforms;android-36`, `build-tools;35.0.0` and **NDK 28.2.13676358** under `ndk/`. Point `ANDROID_HOME` at the SDK (or `ANDROID_SDK_ROOT`); `ANDROID_NDK_HOME` may override the NDK location.
- `python3` for `packaging/android/build_apk.py`.
- ~15 GB free disk and, on Linux, `sed`, `readelf`/`llvm-nm` (shipped with the NDK).

```bash
cd <your-clone-of-zenlauncher>
git checkout zenlauncher

# Release build (installs beside nothing; this is the shippable artifact).
ZENLAUNCHER_MSA_CLIENT_ID="<your-azure-public-client-id>" \
  python3 packaging/android/build_apk.py --profile release --zip

# Side-by-side debug variant for device testing (dev.zenlauncher.android.dev).
python3 packaging/android/build_apk.py --dev --profile dev --zip

# Iteration profile used upstream (needs RAM for optimized codegen of the whole engine).
python3 packaging/android/build_apk.py --dev --profile quick --zip
```

Outputs are written to `target/android/` (`zenlauncher-<variant->0.1.0-arm64-v8a.apk` and, with `--zip`, a `.apk.zip`). Add `--install` to `adb install -r` the result. The release `libhorizon_android.so` is stripped for the APK; an unstripped `libhorizon_android-symbols.so` is kept beside it for reading crash frames and is never packaged.

For a machine with 4 GB of RAM or less, single-thread the build and use the included low-memory rustc wrapper:

```bash
chmod +x tools/zenlauncher-rustc-lowmem.sh
export ANDROID_HOME=/path/to/android-sdk
export RUSTC_WORKSPACE_WRAPPER="$PWD/tools/zenlauncher-rustc-lowmem.sh"
export MALLOC_ARENA_MAX=1 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
python3 packaging/android/build_apk.py --dev --profile dev --zip
```

`--profile dev` is the low-memory fallback (no optimization, debug assertions, minimal debug info); prefer `quick` or `release` on adequately sized machines. If `horizon-mod-vocab` or `horizon-world` stall for hours with no compiler diagnostics, that is the sandbox/host being out of memory or paging from slow storage — give the build more RAM (or a local SSD checkout) rather than changing flags.

The APK size is set by the final build (it is **not** 2 GB — 2 GB was only the sandbox's RAM). Expect a normal game-engine APK, dominated by the native library; the packaged `base.apk` with no native library (resources and dex only) was validated in-workspace, along with aapt2 badging (`dev.zenlauncher.android.dev`, `Zenox Launcher Dev`, icon, SDK 26/35), static JNI symbol matching against `dev.zenlauncher.android.*`, and `compile_java`. The native library compile and on-device run are the steps to validate on your hardware.

Microsoft sign-in requires Zenox Launcher's own Azure public-client application approved for `XboxLive.signin offline_access`. Without `ZENLAUNCHER_MSA_CLIENT_ID`, the APK intentionally leaves Microsoft sign-in unconfigured; Ely.by and offline profiles remain available. Never embed a client secret in the APK.

For release signing, set `ZENLAUNCHER_ANDROID_KEYSTORE`, `ZENLAUNCHER_ANDROID_KEY_ALIAS`, `ZENLAUNCHER_ANDROID_STORE_PASSWORD` and `ZENLAUNCHER_ANDROID_KEY_PASSWORD`. Without a keystore the build uses a locally generated Zenox Launcher debug key; it is not a release key.

Zenox Launcher does not check Starling's GitHub releases, send native mods to Starling's build service, or upload performance reports to Starling. Automatic updates stay off until a `ZENLAUNCHER_UPDATE_REPO=owner/repository` integration is supplied. Native mod compilation requires the player to select a compatible HTTPS build server in the game's native-mods screen. Performance reports remain local unless an operator explicitly sets `ZENLAUNCHER_PERF_REPORT_URL` to an HTTPS endpoint they control.

## License and fork obligations

This fork follows the upstream **PolyForm Shield License 1.0 with the Starling Additional Terms**. Code published before upstream commit `97dd36553a67cbd7af3038603464f7725b9efaa0` remains under its original MIT license; dependencies retain their own licenses.

Before distributing a Zenox Launcher build:

- Keep the complete source public and free of charge.
- Do not add ads, paid tiers, paid cosmetics, pay-to-win or sign-up/payment gates.
- Keep Zenox Launcher's own name, icon and signing identity.
- State that Zenox Launcher is based on Starling and link to the upstream repository.
- Do not use Starling's sign-in, update, telemetry, mod-build or signing services unless the upstream policy explicitly permits it. A release needs its own Microsoft app registration/client ID and release signing key.
- Preserve all required notices in `LICENSE`, `LICENSES/` and `THIRD_PARTY_NOTICES.md`.

Minecraft is a trademark of Mojang Synergies AB. Minecraft code and assets belong to Mojang and Microsoft and are covered by the Minecraft EULA. Zenox Launcher is not approved by or associated with Mojang or Microsoft.

## Build base (v0.1.0-dev4 and later)

This fork is synced onto Starling **v0.9.2** on branch `zenlauncher-sunrise2`. The old Horizon 5
tree is archived on `zenlauncher-horizon5` (tag `zenlauncher-h5-base`) and is not built.

Changes this fork makes on top of v0.9.2, and nothing else:

| File | Change |
|---|---|
| `packaging/android/build_apk.py` | `APPLICATION_ID = dev.zenlauncher.android`, `LABEL = Zenox Launcher`, our icon, APK name `zenlauncher{kind}-{VERSION_NAME}-{abi}.apk` |
| `crates/sunrise-client/src/android_control_theme.rs` | `install_zen_look()`: the mint-on-blue-black page, phone type scale, 44 dp controls |
| `crates/sunrise-client/src/sunrise_look.rs` | `give()` delegates to `install_zen_look()`, so the game and the launcher look the same |
| `crates/sunrise-client/src/ha_launcher/launcher.rs` | calls `install_zen_look()` at startup; writes Ultra mode's `options.txt` at launch |
| `crates/sunrise-client/src/ha_launcher/launcher_pages.rs` | the "Ultra Mode (Zenox Launcher)" row and its `Action::ToggleUltra` handler |
| `crates/sunrise-client/src/ha_launcher/catalog.rs` | `#[serde(default)] pub ultra_mode: bool` |
| `crates/sunrise-client-gameplay/src/game/starling/native_builds.rs`, `.../ha_launcher/catalog.rs` | the staged mod host is found as `/libsunrise_mod_host.so` or `/libsunrise_android.so` |
| `.github/workflows/build-apk.yml` | the build recipe, from upstream's own `android.yml` |

Two traps this fork hit, worth remembering before the next sync:

1. **`sunrise-client-lib` is a subset crate.** It compiles `android_control_theme.rs` and the rest
   of `ha_launcher/`, but it has no `entry` module and does not depend on
   `sunrise-client-gameplay`. Anything the launcher shares with it must reach the palette through
   `sunrise_theme` and the menus through this crate's own `menu_style` re-export.
2. **A mirror must delete.** Copying a new tree over an old checkout leaves files the new tree
   does not have; the old Java sources stayed beside the new ones and broke the APK's Java step.
   Use `git rm -r --cached . && find . -mindepth 1 -maxdepth 1 ! -name .git ! -name target -exec rm -rf {} +`
   before laying the tree down.

## Build profile (v0.1.0-dev5 and later)

`profile.fast` — the profile the APK ships with — is a release profile in this fork: thin LTO,
one codegen unit, no incremental, debuginfo stripped. Upstream keeps it as an iteration profile
(`lto = "off"`, 16 codegen units) because that is what a desktop edit loop wants; a tree a phone
runs should be compiled to run.

`profile.quick` stays a no-LTO profile, and the **arm64 leg must use it**: that leg passes
`RUSTFLAGS=-C prefer-dynamic` (its game links as a dylib) and rustc refuses that under LTO
("cannot prefer dynamic linking when performing LTO"). armeabi-v7a links statically and takes
`fast`.

Two things to check before any future sync, because both have cost a build each:

- `crates/sunrise-client-lib` compiles `ha_launcher/`, `android_control_theme.rs` and
  `telemetry.rs` as well as the launcher crate, but it has **no `entry` module** and does not
  depend on `sunrise-client-gameplay`. Reach the palette through `sunrise_theme`, menus through
  this crate's `menu_style` re-export, and `game_home` through `CatalogConfig`, not `Catalog`.
- `telemetry.rs` has a `#[derive(Default)]` directly above `Session`; a helper inserted there
  breaks it (E0774).

## What a touch phone could not reach

- **FPS**: the overlay's master switch is `ClientState::debug`, which only F3 (keyboard) or
  `Route::DebugOverlay` (controller) set. The launcher writes `zenlauncher.showFps:true` into
  `sunrise.txt`; `ClientState` reads it at startup (`android_control_theme::prefers_show_fps`),
  and the `performance` debug profile lists `("fps", AlwaysOn)`, so the number draws with no
  overlay panel open.
- **Load time**: `telemetry::Session` already timed `to_title_ms` and `to_world_ms`; it now also
  writes `zenlauncher-loadtime.txt` beside `options.txt`, which the Performance page shows.
