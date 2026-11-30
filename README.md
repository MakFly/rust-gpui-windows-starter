# Rust + GPUI Windows starter

A minimal native GPUI window and a Cargo configuration that keeps dev artifacts small and limits concurrent compiler processes. The starter targets Windows x64 with the MSVC toolchain and pins GPUI 0.2.2.

## Get started

Install stable Rust with the `x86_64-pc-windows-msvc` toolchain and Visual Studio Build Tools with the **Desktop development with C++** workload and a Windows SDK.

```powershell
cargo check --locked
cargo run --locked
cargo build --release --locked
```

Use `cargo check` during source edits. It checks types without linking the final app, although build scripts and procedural macros still compile. Use `cargo run` to verify behavior and `cargo build --release` to produce the executable for distribution.

## Disk space and RAM

| Setting | Effect | Trade-off |
| --- | --- | --- |
| `jobs = 4` in `.cargo/config.toml` | Caps concurrent Cargo jobs. Use `-j 2` if builds put the machine under memory pressure. | Lower concurrency can lengthen a full build. A single linker can still use substantial RAM. |
| `debug = "line-tables-only"` in `profile.dev` | Retains source locations for application backtraces. | Local variables may be unavailable in a debugger. |
| `debug = false` for external dependencies | Reduces dependency artifacts and debug information passed to the linker. | Dependency-level debugging has less detail. |
| `incremental = false` | Avoids retaining the incremental compilation cache. | Recompiling edited crates can take longer. Cargo can still reuse unchanged outputs. |
| `opt-level = 2` for external dependencies | Gives GPUI and its dependencies useful runtime optimization in dev builds. | A cold build takes more work than with unoptimized dependencies. |

After switching profiles in an existing project, reclaim stale dev artifacts once builds are idle and local debug executables are closed. These commands leave `target/release` and `dist` available.

```powershell
cargo clean --profile dev --dry-run
cargo clean --profile dev
```

The dry run reports the size of the files Cargo would remove. Run it again when disk use grows after switching branches, features or toolchains. Cargo may retain separate sets of artifacts for those configurations.

For a debugger session that needs local variables, set `$env:CARGO_PROFILE_DEV_DEBUG = 'full'`, then rebuild. Remove that environment variable when done. To put compilation output on another drive, set `CARGO_TARGET_DIR` to a directory dedicated to this repository. Keep screenshots and deliverables outside the Cargo target directory.

## Developing with GPUI

Keep `Render` implementations focused on describing the current view. Run blocking I/O and expensive processing off the UI thread. Store results on the appropriate entity and call `cx.notify()` after a UI-visible change. For large lists, use GPUI's list widgets so only visible rows need to be rendered.

The checked-in [`AGENTS.md`](AGENTS.md) records the same development rules for coding agents. The Windows workflow checks formatting and links the app on each push and pull request.

See the [Cargo profiles reference](https://doc.rust-lang.org/cargo/reference/profiles.html), [Cargo build cache guide](https://doc.rust-lang.org/cargo/reference/build-cache.html), and [GPUI 0.2.2 documentation](https://docs.rs/gpui/0.2.2/gpui/).

Licensed under [MIT](LICENSE).
