//! One runnable check: `lazo new` writes every shared file and leaves no
//! placeholder behind.

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_writes_everything() {
        let name = "lazo-new-demo";
        let slug = format!("Red-CF/{name}");
        let tmp = std::env::temp_dir().join(format!("lazo-new-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        lazo::new::run_at(name, &tmp, None).expect("scaffold succeeds on a fresh name");
        let root = tmp.join(name);
        for f in [
            "Cargo.toml",
            ".github/workflows/ci.yml",
            "LICENSE",
            "install.sh",
            "uninstall.sh",
            ".gitignore",
            "README.md",
            "docs/COMMANDS.md",
            "src/main.rs",
        ] {
            assert!(root.join(f).is_file(), "missing {f}");
        }
        let ci = std::fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();
        assert!(ci.contains(&slug), "slug substituted, got ci={ci}");
        for leftover in ["{{NAME}}", "{{CRATE}}", "{{REPO_SLUG}}"] {
            assert!(!ci.contains(leftover), "placeholder {leftover} leaked");
        }
        assert!(
            std::fs::read_to_string(root.join("README.md"))
                .unwrap()
                .contains(name),
            "README title uses the project name"
        );
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn refuse_existing_dir() {
        let tmp = std::env::temp_dir().join(format!("lazo-new-exists-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("taken")).unwrap();
        let err = lazo::new::run_at("taken", &tmp, None);
        assert!(matches!(err, Err(ref e) if e.contains("already exists")), "got {err:?}");
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
