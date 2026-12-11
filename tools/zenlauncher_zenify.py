"""Turn the remaining 'Horizon Android' explanations into ZenLauncher's voice.

Only comments and doc comments. Attribution headers (mod.rs:1-3, "Adapted from ... MIT",
"written by ...", THIRD_PARTY_NOTICES, LICENSE) are never touched: that is provenance, not
branding. Functional names ('Horizontal ...', `.hmod`, `HorizonAndroid` folders, the
horizon_java registry fixture's own id/name) stay exactly as they are.
"""
import pathlib, re, sys

ROOT = pathlib.Path("crates")
SKIP_LINE = re.compile(
    r"Adapted from|written by|Copyright|THIRD_PARTY_NOTICES|LICENSE|MIT\)|contributors"
)
# The substitutions: the product name in prose becomes the launcher's own name.
SUBS = [
    ("Horizon Android's", "ZenLauncher's"),
    ("Horizon Android", "ZenLauncher"),
    ("Horizon's", "ZenLauncher's"),
]

def do(path: pathlib.Path) -> int:
    lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
    changed = 0
    for i, line in enumerate(lines):
        stripped = line.lstrip()
        is_comment = stripped.startswith("//") or stripped.startswith("*") or stripped.startswith("/*")
        if not is_comment or SKIP_LINE.search(line):
            continue
        # never touch a comment that carries an attribution or a path/URL
        if "http" in line or "github.com" in line:
            continue
        new = line
        for a, b in SUBS:
            if a in new:
                new = new.replace(a, b)
        if new != line:
            lines[i] = new
            changed += 1
    if changed:
        path.write_text("".join(lines), encoding="utf-8")
    return changed

total = 0
for p in ROOT.rglob("*.rs"):
    total += do(p)
print(f"comments rewritten: {total}")
