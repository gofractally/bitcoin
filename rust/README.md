# Native tests

Start in a project materialized by `psidk deps fetch`. The source under
`libraries/` is verified against `dependencies.lock`. The local Cargo
workspace runs these same sources with the native dependencies in
`rust/Cargo.lock`. Its vector fixtures and test harnesses stay in this repo.

Use Rust 1.100, Git and a C compiler. The native workspace exercises bridge, relay and signing rules with local vectors. No chain, account, credentials or Psibase checkout is required. The service, client plugin and browser tests use PsiDE and the project manifest one directory above.

## Cargo setup

From the Bitcoin repository root, fetch the packages and the pinned PSIO Git revision once. Subsequent runs work offline with that Cargo cache.

```sh
cd rust
cargo fetch --locked
cargo test --offline --locked --workspace --all-features
```

## Using a local PSIO checkout

With cached registry crates and no PSIO Git cache, point the runner at the PSIO crate from a prepared Psibase checkout. The runner also uses Python 3.11 or later and tar. From the Bitcoin repository root, run

```sh
CARGO_NET_OFFLINE=true tools/check-native.sh "$PSIBASE/external/psio/rust/psio"
```

For a standalone checkout, prepare PSIO once while connected.

```sh
git clone https://github.com/gofractally/psio.git ../psio
git -C ../psio checkout --detach c9504032f069cdb49c6d6b7f6cf6a7add4a0413d
tools/check-native.sh ../psio/rust/psio
```

The runner checks the revision in `rust/Cargo.toml` and requires a clean `psio` and `psio-macros`. The pin matches Psibase `7c5cb13a14bc1841c935dbe57b0d503233a7c828`. It exports those crates to a temporary Cargo directory source and runs the locked tests. The checkout, manifests and lock stay unchanged. Set `CARGO_TARGET_DIR` to an absolute path outside the project to keep compiled artifacts.
