# Pretty Finder™

Created and directed by **Alfredo Llaquet-Alsina**. Implemented by **ChatGPT**.

Pretty Finder searches the documents on your computer and shows each match in context. The first release is in preparation. [Hello Needle 1.2.0 remains available](https://github.com/AlfredoLlaquet/helloneedle/releases/tag/v1.2.0).

## Building the application

The [project guide](https://github.com/AlfredoLlaquet/prettyfinderapp#readme) accompanies the release. For a build from source, install CMake 3.21 or later, Ninja, a C++17 compiler, Qt 6.4 or later with Widgets, SVG and Test, SQLite 3, Rust 1.85 or later with Cargo, Python 3.9 or later and Poppler’s pdftotext and pdftoppm. Open a terminal in the source directory. Run each command in order.

```sh
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build build --parallel 2
cargo test --locked --workspace --manifest-path bridge/Cargo.toml
python3 tests/desktop/worker_suite.py --worker build/bin/prettyfinder-worker --require-doc
```

On Windows use the UCRT64 shell from MSYS2 and add `.exe` to the worker name. On other systems, start the desktop with `build/bin/prettyfinder`. The AcWrd2Tx library is included. See [NOTICE.md](NOTICE.md) for licenses and credits.
