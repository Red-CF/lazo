# lazo

*lazo* is Spanish for the tie, the lasso — the rope that holds things together
and lets you guide them. That's what this tool does for my Rust projects: one
canon for repo conventions, instead of hand-copied files drifting apart.

It is part product, part practice. The product side keeps the Red-CF projects
(gkv, baztet, log-cardio, mentl...) consistent: CI gates, install scripts,
docs skeleton, README badges, release profiles. The practice side is the real
reason it exists — I use it to sharpen how I harness AI agents for
development: shared standards, feedback loops and guardrails that make
LLM-driven work land well. The repos are the proving ground, not the point.

## Commands

### doctor

```sh
lazo doctor              # every Cargo project under ~/proy
lazo doctor ~/proy/gkv   # explicit projects or parent dirs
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
tied instead of being retrofitted.

### sync  (planned)

Rewrites the shared files (CI, installers, docs skeleton) from the templates,
with a diff preview. Never touches `src/`, test bodies or README prose.

## License

Apache-2.0
