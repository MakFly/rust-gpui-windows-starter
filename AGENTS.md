# Development guidance

- Use the stable Rust MSVC toolchain on Windows. Keep `Cargo.lock` checked in and run `cargo check --locked` during edits. Run `cargo build --locked` to verify linking before changing build settings or dependencies.
- Keep dev debug information at line-table level for workspace code and disabled for external dependencies. Leave incremental compilation off in the shared profile. Use `cargo build --locked -j 2` if concurrent compiler processes use too much RAM.
- Treat `target/` as disposable. Store screenshots and other work products outside it. Preview `cargo clean --profile dev --dry-run` before removing old dev outputs.
- Keep GPUI rendering lightweight. Move blocking I/O and expensive computations off the UI thread, and send results back through the owning entity. Call `cx.notify()` when UI-visible state changes. Use virtualized lists when the visible list is a small part of the data.
- Keep build artifacts out of Git and avoid caching the entire `target/` directory in CI. Document any new profile, target triple, or feature set that creates a second set of build artifacts.
