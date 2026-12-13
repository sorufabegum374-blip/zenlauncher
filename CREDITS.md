# Zenox Launcher — Credits

**Zenox Launcher** is an unofficial Android launcher, made by **FLICXO** (the Zenox
Launcher project, https://github.com/sorufabegum374-blip/zenlauncher). It runs
**FURUES**, our own name for the Rust engine it is built on — a modified engine, not a
new one written from nothing.

## The engine mix-up, stated plainly

FURUES is the Starling + Sunrise Rust engine **with our changes on top**, and both
halves are named here and in `LICENSE`:

- the **base** — Starling's Android client and Horizon/Sunrise's engine, under their own
  terms and their own Required Notices, which stay exactly as they were;
- the **modifications** — ours, named below and carried under our Required Notice.

Neither half is presented as the other's. The base projects keep their credit, and the
changes over them are the Zenox Launcher project's own work.

## What Zenox Launcher made (the FURUES engine included)

- The launcher shell: Play page, hero and splash, tab bar, catalog pages, settings, the
  violet theme family (`#9320F8` on `#07030C`), the Z-and-rocket mark and its icons.
- The engine work in this fork: the phone start-up profile (8-chunk play profile, 128 MiB
  block-texture budget on 2 GB devices), the start-up trace a phone can write, the FPS
  request read from the game folder, and the launch-path work that moved the control
  textures' download off the critical path.
- The FURUES engine work: the persistent worker pools and their pooled parallel passes
  (load phases and chunk work, no thread starts per phase), the start-up load order, the
  phone memory and texture budgets, and the renderer and shader-path changes in this
  fork.
- The release builds, the Bengali notes and the pre-release channel.

## What it stands on (and never claims as its own)

- **Starling** — the Android client and its launcher code:
  https://github.com/starling-client/starling — LGPL-3.0+ with the Starling Additional Terms.
- **Horizon: Minecraft Rust Edition** — the engine Starling runs: https://playhorizon.dev/ —
  its notices are kept in `LICENSES/`.
- **Sunrise** — the engine upstream: https://github.com/sunrise-org/sunrise — PolyForm Shield
  1.0.0 with the Sunrise Additional Terms, whose `Required Notice:` line stays at the top of
  `LICENSE`.

If you pass Zenox Launcher or FURUES on, pass `LICENSE`, `LICENSING.md`, `THIRD_PARTY_NOTICES.md` and this
file with it.

## Notice

Zenox Launcher is **not** an official Minecraft product. It is not approved by or associated with
Mojang or Microsoft. Minecraft is a trademark of Mojang Synergies AB. Zenox Launcher ships no
Minecraft code, textures, sounds or other game assets: the game files are downloaded onto the
phone from the player's own copy.
