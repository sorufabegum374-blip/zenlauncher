#!/bin/sh
# ZenLauncher low-memory rustc wrapper for constrained machines (< 4 GB RAM).
# Caps Rust's internal worker pool for the largest workspace crates so a
# single-job Android build (CARGO_BUILD_JOBS=1) fits in ~2 GB of RAM.
#
# Usage:
#   export RUSTC_WORKSPACE_WRAPPER="$PWD/tools/zenlauncher-rustc-lowmem.sh"
#   export MALLOC_ARENA_MAX=1 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
#   python3 packaging/android/build_apk.py --dev --profile dev --zip
#
# The wrapper only adds flags for the largest crates; everything else compiles normally.
case " $* " in
  *" --crate-name mod_vocab "*|*" --crate-name horizon_world "*|*" --crate-name horizon_client "*|*" --crate-name horizon_client_render "*)
    exec "$@" -Zthreads=1 -Zno-parallel-backend -Zfewer-names
    ;;
  *) exec "$@" ;;
esac
