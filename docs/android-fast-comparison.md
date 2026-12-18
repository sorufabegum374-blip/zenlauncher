# Zenox Android performance comparison

## What was compared

- Zenox: `dd29678c41fbcbe99961c082372b5dafaf9f91b0`, the source of the published ARMv7 and ARM64 Dev APKs.
- Horizon reference: `MocLG/horizon-android` at `a7e7101547ba5aa778ce791e3ac004584bc7759e`. This is a source reference, not a confirmed match for the Horizon APK on the test phone. There are multiple Android ports; the installed build's version and package name matter.
- Fast experiment: same Zenox source, APK packager, Android ABI, variant and feature defaults as Dev, with Cargo profile `fast` instead of `dev`. No staged ARM64 build or `--dev` switch, so those do not confound the experiment.

| Area | Horizon reference | Zenox | Interpretation |
| --- | --- | --- | --- |
| Native optimization | `android/build.sh` defaults to `release`, which uses ThinLTO and one codegen unit in `Cargo.toml`. This Android build script targets ARM64. | Published APKs use `dev`; Zenox `fast` inherits release and uses ThinLTO and one codegen unit. | The clearest verified build mismatch. Test each ABI separately; the Horizon reference script does not establish ARMv7 performance. |
| Android launcher and packaging | Separate Android build path under `android/`, with Gradle and `horizon.zip`. Matching exporter classes can be included to avoid on-device compilation. | `packaging/android/build_apk.py` packages `libsunrise_android.so`, builds exporter classes and includes them in `prepare-kit.zip`. | Exporter precompilation is not missing in Zenox. Initial resource preparation is a separate measurement from normal game startup. |
| Animated launcher wallpaper | The reference Android packaging does not include Zenox's MP4 wallpaper player. | `VideoWallpaper` can decode selected MP4 wallpapers via MediaCodec, but the default is Off. | Measure with the default first. Do not blame the optional decoder for a stock-config FPS result. |
| Android frame hints and timing | Startup markers include `title.shown` and `world.first_frame`. | Zenox already has Android `frame_hint` and the same timing markers. `entry.rs` supports a local `zenlauncher-startup-trace.json`. | Do not copy another frame hint implementation blindly. Use the existing trace to separate startup and world-load delay. |

## Device test

1. Back up worlds before swapping APKs. The Fast builds use the same app variant; do not assume Dev and Fast install side by side. Record phone model, Android version, installed Horizon version, ABI, GPU backend, resolution, render/simulation distances and FPS cap.
2. Finish one-time setup first. Alternate Dev and Fast on the same device at a similar temperature. Run at least three trials per build. Record median Play → title screen and world selection → controllable player. Test loading a saved world separately from generating a new one from the same seed.
3. Measure the same location for 60 seconds standing and 60 seconds moving. Record average FPS and frame-time spikes/1% lows when available. First compare stock settings; then match render resolution, distances, renderer, FPS cap and mods across launchers.
4. If loading is still slow, compare `title.shown` and `world.first_frame` alongside the nearby startup trace markers and the wall-clock timings. Profile asset/renderer initialization for startup, and spawn preparation, meshing and uploads for world load before changing defaults or removing features.

User-reported baseline at default settings: Horizon opens in 3–4 s and enters a world in 2–3 s; Zenox opens in 10–15 s and enters a world in 13–16 s. These are device observations, not independently reproduced benchmark data. No Fast speedup has been measured here.
