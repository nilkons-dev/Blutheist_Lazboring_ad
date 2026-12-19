#!/bin/bash
# core ক্রেটের টেস্ট চালায় একটি স্ক্র্যাচ workspace-এ (পুরনো cargo Cargo.lock v4 পড়তে পারে না)।
# ব্যবহার: tools/core_test.sh [cargo test আর্গুমেন্ট]
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
S="${TMPDIR:-/tmp}/lz_core_scratch"; rm -rf "$S/crates"; mkdir -p "$S/crates"
cp -r "$ROOT/crates/core" "$S/crates/"
printf '[workspace]\nmembers=["crates/core"]\nresolver="2"\n' > "$S/Cargo.toml"
cd "$S" && cargo test -p lazboring-core "$@" 2>&1 | tail -${TAILN:-30}
