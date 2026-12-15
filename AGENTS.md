## Structure

- `docs/spec/`: source of truth for the language design. The implementation follows it; change the spec first.
- `crates/ambient`: the implementation, a library. Module docs name the spec page each module implements.
- `crates/ambient-cli`: the `ambient` binary, which hands the library's command line the launcher (`cli::Launcher`) from `ambient-archive`.
- `crates/ambient-archive`: the launcher as an archive, compressed, which its build script builds with a cargo of its own. Only the binary and the tests that link depend on it, so the compiler builds without waiting for the launcher that holds it.
- `crates/ambient-host`: what loads and runs a compiled program, with no compiler in it: trees, values, parts, the native loader, the native side of `system`, and launching. `ambient` gives its modules again at the paths they had (`ambient::core`, `backend::native`, `host`), which is how the bullets below name them.
- `crates/ambient-native`: what a native bundle is built against: the one list of the runtime's entry points a bundle may call, and nothing of the runtime. `ambient header` writes the C header from it.
- `crates/ambient-launcher`: what a built program is put after, as an archive the machine's linker makes that file of. It links `ambient-host`, and the compiler built without the command (`ambient`, no default features), and names no group of the native side (`host::GROUPS`, or the compiler's `host::GROUP`), so an executable holds only the groups its program reaches; keep it so.
- `packages/js`: the JavaScript target, an Ambient package: the tool that builds a program for a JavaScript host, and the host (`host/host.js`). `crates/ambient-js` holds its tests.
- `packages/logging`: structured logs as an ability, an Ambient package with no native code. `examples/logs` uses it.
- `integrations/neovim`: a Neovim plugin for `.ab` files: filetype, highlighting by pattern, and comment settings. It follows `docs/spec/syntax.md` by hand; change it when the syntax changes.
- `crates/ambient-runtime`: what compiled code calls. Built natively into the compiler, and for wasm32 by `crates/ambient/build.rs` as one relocatable object.
- Each crate but the launcher and the archive, and each package, has an `AGENTS.md` of its own invariants. Read it before working there, and put a new invariant in the crate that must uphold it.

## Invariants

What spans crates:

- A backend only translates `lir`; anything about semantics belongs in `lower.rs` or the runtime, so both backends get it.
- Layouts and the calling convention are defined once, in `ambient-runtime`; never restate an offset in a backend.
- Compiled code reaches native code only through `amb_native` and an index the loader fills in; a host supplies `Natives` by package and the extern's module path and name.
- A host that sees the entry unwind while suspending calls `amb_schedule` and the entry again, on either backend: natively `amb_start` runs the root on a stack and that second call resumes it.
- Compiled code is position-independent: it reaches definitions through slots and the runtime through entry points, never by address.

## Testing

- The compiler's tests are one program, `crates/ambient/tests/suite.rs`, of which each file beside it is a module: a new file is named there, and `every_file_is_a_module` fails for one that is not. A program to a file is a link of the whole compiler each, which CI has no disk for.
- Tests build a `Workspace` in memory and run an `Engine` over a `MemoryStore`; nothing touches disk, except `tests/disk.rs`, `tests/fetched.rs`, and `tests/linked.rs`, which test the `DiskStore`, fetching with `git`, and linking a native bundle with `cc`, and `crates/ambient-cli/tests`, which runs the binary, under the system's temporary directory.
- Programs are built with builders. Text is for tests of the reader, of library methods (`support::text`), and of whole packages.
- A program is run with `support::run` or `support::run_with`, which run it natively and in wasmtime and fail if they disagree or if either leaks an object.
- An incremental test builds twice over one store and asserts on `Engine::ran` and `Engine::reused`.
- JavaScript is tested only in `crates/ambient-js`, against a program built by `packages/js`.

## Committing

Keep all of these passing:

- `treefmt --ci` (`treefmt` to fix).
- `cargo clippy --workspace --all-targets --quiet`. Lints live in `[workspace.lints]`; every crate opts in with `[lints] workspace = true`.
- `cargo nextest run --workspace`.

## Releasing

- A release is a tag `v` and the workspace's version in `Cargo.toml`, pushed: `.github/workflows/release.yml` tests, builds, and tries the command on each machine, then attaches the binaries to a GitHub release.
- Run by hand (`gh workflow run release.yml`), the workflow does all but publish. Do that before tagging when a machine CI does not cover may have broken.
