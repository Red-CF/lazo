//! One runnable check: a fake conforming repo passes, a bare one fails.
//! The fixture is built in a tempdir; no fixtures dir.

#[cfg(test)]
mod tests {
    use harness::doctor::{self, Status};
    use std::path::{Path, PathBuf};

    const CI_GOOD: &str = r#"
jobs:
  audit:
    - uses: rustsec/audit-check@v2
  lint:
    run: cargo clippy --all-targets -- -D warnings
  coverage:
    run: cargo llvm-cov --lcov
    run: git push origin gh-pages
  test:
    strategy:
      matrix:
        os: [macos, ubuntu, windows]
  publish:
    name: version must be new to crates.io
    run: cargo publish
"#;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("harness-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join(".github/workflows")).unwrap();
        d
    }

    fn touch(p: &Path, rel: &str, body: &str) {
        let f = p.join(rel);
        if let Some(parent) = f.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(f, body).unwrap();
    }

    fn cargo_toml() -> String {
        "[package]\nname = \"x\"\nedition = \"2024\"\n\n[profile.release]\nlto = true\n".into()
    }

    #[test]
    fn conforming_repo_has_zero_fail() {
        let good = tmp("good");
        touch(&good, "Cargo.toml", &cargo_toml());
        touch(&good, ".github/workflows/ci.yml", CI_GOOD);
        touch(&good, "install.sh", "#!/bin/sh\n");
        touch(&good, "uninstall.sh", "#!/bin/sh\n");
        touch(&good, "README.md", "# x\n[![CI](https://x)]\n");
        touch(&good, "LICENSE", "Apache License, Version 2.0\n");
        touch(&good, "docs/ARCHITECTURE.md", "# arch\n");
        let out = doctor::check(&good);
        let fails: Vec<_> = out.iter().filter(|o| o.status == Status::Fail).collect();
        assert!(fails.is_empty(), "conforming repo must have zero FAIL, got {fails:?}");
        let _ = std::fs::remove_dir_all(&good);
    }

    #[test]
    fn bare_repo_fails_only_on_ci() {
        let bare = tmp("bare");
        touch(&bare, "Cargo.toml", "[package]\nname = \"x\"\nedition = \"2024\"\n");
        let out = doctor::check(&bare);
        assert!(
            out.iter().any(|o| o.label == "ci.yml" && o.status == Status::Fail),
            "bare repo must fail ci.yml"
        );
        let other_fails = out
            .iter()
            .any(|o| o.status == Status::Fail && o.label != "ci.yml");
        assert!(!other_fails, "bare repo: no fail-level check outside ci.yml");
        let _ = std::fs::remove_dir_all(&bare);
    }
}
