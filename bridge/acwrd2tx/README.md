# The AcWrd2Tx library in Pretty Finder™

The Rust files in this folder and the [BSD 2-Clause license](LICENSE) come from [AcWrd2Tx 0.0.2](https://github.com/AlfredoLlaquet/AcWrd2Tx/tree/03b783b78f7e54725a306cde1a0c074f327fd8c1). The library reads Microsoft Word documents saved in several older binary formats. The [compatibility guide](https://github.com/AlfredoLlaquet/AcWrd2Tx/blob/v0.0.2/docs/compatibility.md) lists the supported formats and known limitations.

We copied the release's entire `src` directory except `main.rs`, which belongs to the standalone command-line program. Each remaining Rust source file is unchanged. The local Cargo manifest selects only the Rust library. The [worker's manifest](../Cargo.toml) keeps arithmetic overflow checks enabled for the library in release builds.

To update the library, compare the selected release's license and public functions with this copy. Replace the library sources as a unit, retain the matching license, and update the version in both Cargo manifests, the worker's lockfile and this provenance record. Run `cargo test --locked --workspace --manifest-path bridge/Cargo.toml` from the Pretty Finder repository root to test both the library and the worker. Then run [the installed application checks](../../tests/desktop/acwrd2tx_checks.py) against the new worker.
