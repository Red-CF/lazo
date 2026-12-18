# lazo

Lazo is a Spanish word for a rope used to tie something down or catch it. That
is the job of this tool: it holds the shared conventions of my Rust projects in
one place, so each project reads from the same source instead of slowly
gathering small differences over time.

It has two purposes. The first is practical. It keeps the Red-CF projects
(gkv, baztet, log-cardio, mentl, and others) consistent in their CI gates,
install scripts, docs skeleton, README badges and release profiles. The second
is why I write it: I want to get better at working with AI agents when
building software. Having a tool that enforces standards, gives fast feedback,
and makes the guardrails explicit is a good way to practice that. The repos
are the testing ground. What I learn here applies to whatever comes after.

## Commands

### doctor

```
lazo doctor              # every Cargo project under ~/proy
lazo doctor ~/proy/gkv   # explicit projects or parent dirs
```

It reads files only. For each repo it reports where the project differs from
the shared setup:

- `.github/workflows/ci.yml` must run `cargo clippy --all-targets --
  -D warnings` and the RustSec audit gate
- coverage runs through llvm-cov and pushes the gh-pages badge
- the publish job carries a version-new check before `cargo publish`
- install and uninstall scripts
- the docs skeleton with the known filenames
- the README CI badge
- the Apache-2.0 LICENSE file
- the release profile with lto

The exit code is 2 when a core gate is missing. Warnings mean an optional
convention is not followed, and they do not change the exit code. Some checks
only report information.

### new  (planned)

Scaffolds a new Rust project from the same shared files, so the next project
starts tied instead of being patched later.

### sync  (planned)

Rewrites the shared files (CI, installers, docs skeleton) from the templates
after showing a diff. It never touches `src/`, test bodies or README prose.

## License

Apache-2.0
