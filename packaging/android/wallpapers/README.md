# Zenox Launcher video wallpapers

`yellow-background.mp4` and `purple-background.mp4` are the `background01.file` clips from the
Drive-supplied `RussoViller-Yellow-Theme.cryo` and `RussoViller-Purple-Theme.cryo` bundles. Zenox Launcher has one full-screen backdrop, so these are the two bundle slots mapped into its
selectable Yellow and Purple presets; hero, portrait, and file-manager clips are not packaged.

The public redistribution permission was explicitly confirmed by the user on 2026-12-09. This is a
record of that confirmation, not an independent legal review. `NOTICE.txt` travels with the APK.

SHA-256 pins (also enforced by `packaging/android/build_apk.py`):

- Yellow: `462af2b60f8b787a1337160bb13329b802e35c1549e998b02d5bb0312f5dbedb`
- Purple: `945c40d787e86c49ae2587dbae31a7adb4d8c19e25368d22628614e2467b850a`

The MP4s are stored without ZIP compression in the APK so `AssetManager.openFd` can pass their
file descriptors and offsets to `MediaExtractor`; the app does not unpack them to shared storage.
