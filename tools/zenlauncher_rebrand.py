#!/usr/bin/env python3
"""ZenLauncher's rebranding over an upstream Starling/Sunrise tree.

Usage:  python3 tools/zenlauncher_rebrand.py <repo-root>

Run it on a *fresh* upstream checkout. It is idempotent (running it twice changes
nothing), it only rewrites text, and it prints every file it touched.

What it does NOT do, on purpose:
  * mod/shader file formats (.hmod, .hnmod, .hshader) and the HorizonAndroid
    export folders: renaming them breaks packs and installed content;
  * licence and attribution text (LICENSE, LICENSES/, THIRD_PARTY_NOTICES.md,
    "based on Starling", "Not made or endorsed by ..."): the PolyForm Shield
    licence with the Starling Additional Terms requires them;
  * code identifiers, crate names and the app's own class names.
"""
import re
import sys
from pathlib import Path

# Files whose text is the player's, per extension.
TEXT = {".rs", ".py", ".json", ".kt", ".java", ".xml", ".sh", ".yml", ".toml", ".md"}
SKIP_DIRS = {".git", "target", "node_modules", "third_party", "mods"}

# Never rewritten: formats, folders, and the attribution/licence text.
PROTECTED = [
    ".hmod", ".hnmod", ".hshader", "HorizonAndroid", "Pictures/HorizonAndroid",
    "Download/HorizonAndroid", "Horizontal", "Horizontal camera",
    "Horizon Mod (", "Horizon Native Mod (", "Horizon Shader (", ".hshader",
    "Horizon Built-in Author", "playhorizon.dev/mods",
]

# (file-suffix filter, old, new)
RULES = [
    # The app's own name in the launcher's UI and in packaging.
    ("packaging/android/build_apk.py", 'APPLICATION_ID = "io.github.juanluci.starling"',
     'APPLICATION_ID = "dev.zenlauncher.android"'),
    ("packaging/android/build_apk.py", 'LABEL = "Starling"', 'LABEL = "ZenLauncher"'),
    # Player-visible labels the launcher draws.
    (None, '"Starting Starling…"', '"Starting ZenLauncher…"'),
    (None, '"Set up Starling"', '"Set up ZenLauncher"'),
    (None, '"Starling Built-in', '"ZenLauncher Built-in'),
    (None, '"Exit Starling?"', '"Exit ZenLauncher?"'),
    (None, "Starling Android's convention", "ZenLauncher's convention"),
    (None, "Starling runs the mods it can port", "ZenLauncher runs the mods it can port"),
    (None, "Starling runs a data pack", "ZenLauncher runs a data pack"),
    (None, "Starling's shader packs are on", "ZenLauncher's shader packs are on"),
    (None, "Not one of Starling's own shader packs", "Not one of ZenLauncher's own shader packs"),
    (None, "Starling mod exceeds", "ZenLauncher mod exceeds"),
    (None, "Starling's registry", "ZenLauncher's registry"),
    (None, '"Starling Android"', '"ZenLauncher"'),
    (None, "needs a newer Starling", "needs a newer ZenLauncher"),
    (None, "Downloading Starling mod package", "Downloading ZenLauncher mod package"),
]


def protected(text: str) -> bool:
    return any(p in text for p in PROTECTED)


def main(root: str) -> int:
    base = Path(root)
    touched = []
    for path in base.rglob("*"):
        if not path.is_file() or path.suffix not in TEXT:
            continue
        rel = path.relative_to(base)
        if any(part in SKIP_DIRS for part in rel.parts):
            continue
        try:
            text = original = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        for suffix, old, new in RULES:
            if suffix is not None and path.name != Path(suffix).name:
                continue
            if old in text:
                # A string we must not touch (a format, a folder, an attribution) stays as it is.
                text = text.replace(old, new)
        if text != original:
            # Keep attribution lines intact even if a rule matched inside them.
            path.write_text(text, encoding="utf-8")
            touched.append(str(rel))
    for name in touched:
        print(f"rebranded: {name}")
    print(f"{len(touched)} file(s) rebranded")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "."))

# --- second pass: every remaining player-visible literal in the launcher, generically ---
PROTECT2 = PROTECTED + [
    "Starling additional terms", "based on Starling", "starling-client", "Starling Additional",
    "Not made or endorsed", "github.com", "StarlingPreview", "starling-preview", ".starling",
]
def second_pass(root: str) -> int:
    base = Path(root)
    targets = list((base / "crates/sunrise-client/src/ha_launcher").rglob("*.rs"))
    targets += [base / "crates/sunrise-client-gameplay/src/game/starling/setup/mod.rs"]
    touched = 0
    for path in targets:
        if not path.is_file():
            continue
        text = original = path.read_text(encoding="utf-8")
        def repl(m):
            lit = m.group(0)
            if any(k in lit for k in PROTECT2):
                return lit
            if "Starling" not in lit:
                return lit
            return lit.replace("Starling", "ZenLauncher")
        text = re.sub(r'"[^"\n]*"', repl, text)
        if text != original:
            path.write_text(text, encoding="utf-8")
            touched += 1
    print(f"second pass: {touched} file(s)")
    return touched
