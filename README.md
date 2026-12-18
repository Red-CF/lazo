# harness

Shared dev harness for the Red-CF Rust projects (gkv, baztet, log-cardio, mentl...).
It exists because those repos each hand-copied the same conventions — CI gates,
install scripts, docs skeleton, README badges, release profile — and every copy
drifted a little. harness holds the one canon and keeps the rest honest.

## Commands

### doctor

```sh
harness doctor              # every Cargo project under ~/proy
harness doctor ~/proy/gkv   # explicit projects or parent dirs
```

Reads only. Reports, per repo, where the project drifts from the shared setup:

- `.github/workflows/ci.yml` with `cargo clippy --all-targets -- -D warnings`
  and the RustSec audit gate (missing either = fail)
- coverage through `llvm-cov` plus the gh-pages badge push (warn)
- a `cargo publish` job guarded by a version-new check (warn)
- install and uninstall scripts, `docs/` skeleton against the known files,
  README CI badge, Apache-2.0 LICENSE, `[profile.release]` with lto (warn)

Severity: **x** fail = core gate missing, exit code 2 · **!** warn = optional
convention not followed · **○** info.

### new  (planned)

Scaffolds a new Rust project from the same templates, so the next repo starts
conforming instead of being retrofitted.

### sync  (planned)

Rewrites the shared files (CI, installers, docs skeleton) from the templates,
with a diff preview. Never touches `src/`, test bodies or README prose.

## License

Apache-2.0
