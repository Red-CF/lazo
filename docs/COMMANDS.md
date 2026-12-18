# lazo, the command contract

This file is the contract between lazo and its users: every command, flag
and output someone can rely on lives here. Changes that break it break the
project.

## doctor

Reads existing repos and reports where they differ from the shared repo
conventions. It only reads files.

```
sh
lazo doctor                 # every Cargo project under ~/proy
lazo doctor ~/proy/gkv      # explicit projects or parent dirs
```

A project is a directory with a Cargo.toml. A parent directory counts as the
list of its direct children with a Cargo.toml.

Exit code 2 when any core gate is missing. Warnings and info checks do not
change the exit code.

| check          | severity | meaning |
|----------------|----------|---------|
| ci.yml         | fail     | `.github/workflows/ci.yml` missing |
| clippy         | fail     | CI does not run `cargo clippy --all-targets -- -D warnings` |
| audit          | warn     | no RustSec audit-check job |
| coverage       | warn     | no llvm-cov coverage job with gh-pages badge push |
| publish        | warn     | no `cargo publish` job, or the version-new guard is missing |
| platforms      | info     | how many OS the test matrix runs |
| install.sh     | info/warn| installer scripts present or absent |
| docs           | warn     | docs/ skeleton missing, or no known file in it |
| README         | warn     | no README.md or no CI badge |
| LICENSE        | warn     | missing, or not Apache-2.0 |
| release profile| warn     | [profile.release] without lto |
| edition        | warn     | no explicit edition in Cargo.toml |

## new

Scaffolds a Rust project with the shared setup from `templates/`.

```
sh
lazo new NAME
lazo new NAME --repo Red-CF/NAME   # explicit GitHub slug
```

Creates `NAME/` in the current directory with: Cargo.toml, ci.yml, LICENSE,
install.sh, uninstall.sh, .gitignore, README.md with badges, docs/COMMANDS.md
and a hello `src/main.rs`. Inits git on main. It does not commit anything, so
the first commit stays in the owner's words.

Fails when the directory exists, or the name is not a valid crate name.
