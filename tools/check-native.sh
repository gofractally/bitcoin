#!/bin/sh
# Supply a local PSIO checkout while retaining the Git identities in Cargo.lock.
set -eu
if [ "$#" -ne 1 ] || [ ! -f "$1/Cargo.toml" ]; then
    echo 'usage: tools/check-native.sh PATH_TO_PSIO/rust/psio' >&2
    exit 2
fi
crate=$(CDPATH='' cd "$1" && pwd -P)
cd "$(dirname "$0")/../rust"
pin=$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml","rb"))["workspace"]["dependencies"]["psio"]["rev"])')
if [ "$(git -C "$crate" rev-parse --show-prefix)" != "rust/psio/" ] ||
   [ "$(git -C "$crate" rev-parse HEAD)" != "$pin" ] ||
   [ -n "$(git -C "$crate" status --porcelain -- . ../psio-macros)" ]; then
    echo "Use a clean checkout of gofractally/psio at $pin. See rust/README.md." >&2
    exit 1
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# A path patch would change Cargo.lock. Instead, export only the two pinned
# crates and describe them as a temporary Cargo directory source.
git -C "$crate/../.." archive --format=tar --output="$work/source.tar" "$pin" rust/psio rust/psio-macros
tar -xf "$work/source.tar" -C "$work"
python3 - "$work" <<'PY'
import hashlib, json, pathlib, sys, tomllib

work = pathlib.Path(sys.argv[1])
with open("Cargo.toml", "rb") as manifest:
    source = tomllib.load(manifest)["workspace"]["dependencies"]["psio"]
for crate in (work / "rust").iterdir():
    files = {p.relative_to(crate).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
             for p in crate.rglob("*") if p.is_file()}
    (crate / ".cargo-checksum.json").write_text(json.dumps({"files": files, "package": None}))
(work / "source.toml").write_text(f"""
[source.locked-psio]
git = {json.dumps(source["git"])}
rev = {json.dumps(source["rev"])}
replace-with = "local-psio"
[source.local-psio]
directory = {json.dumps(str((work / 'rust').resolve()), ensure_ascii=False)}
""")
PY
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$work/target}"
cargo test --locked --workspace --all-features --config "$work/source.toml"
