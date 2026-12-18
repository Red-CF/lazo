//! `lazo new NAME`: scaffold a new Rust project from templates/canonical.

use std::path::Path;

pub fn run(name: &str, repo_slug: Option<&str>) -> Result<(), String> {
    run_at(name, ".", repo_slug)
}

pub fn run_at(name: &str, parent: impl AsRef<Path>, repo_slug: Option<&str>) -> Result<(), String> {
    let root = parent.as_ref().join(name);
    if root.exists() {
        return Err(format!("{name} already exists here, choose another name"));
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        || name.is_empty()
        || name.chars().next().is_some_and(|c| c.is_ascii_digit())
    {
        return Err(format!("\"{name}\" is not a valid crate/product name"));
    }

    let slug = repo_slug.map_or_else(|| format!("Red-CF/{name}"), str::to_string);
    // ponytail: crate name equals the product name here (cardio needed the
    // split, we do not). If that changes, add a --crate flag.
    let sub = |s: &str| {
        s.replace("{{NAME}}", name)
            .replace("{{CRATE}}", name)
            .replace("{{REPO_SLUG}}", &slug)
    };
    let write = |rel: &str, body: &str| -> Result<(), String> {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(path, body).map_err(|e| e.to_string())
    };

    write("Cargo.toml", &cargo_toml(name, repo_slug))?;
    write(".github/workflows/ci.yml", &sub(include_str!("../templates/ci.yml")))?;
    write("LICENSE", include_str!("../templates/LICENSE"))?;
    write("install.sh", &sub(include_str!("../templates/install.sh")))?;
    write("uninstall.sh", &sub(include_str!("../templates/uninstall.sh")))?;
    write(".gitignore", &sub(include_str!("../templates/gitignore")))?;
    write("README.md", &sub(include_str!("../templates/README.md")))?;
    write("docs/COMMANDS.md", &sub(include_str!("../templates/docs/COMMANDS.md")))?;
    write("src/main.rs", &format!("fn main() {{\n    println!(\"{name} works\");\n}}\n"))?;

    // git init: the user writes the first commit, in their words
    let ok = std::process::Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(root)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        eprintln!("note: git init failed, run it by hand in {name}/");
    }

    println!("created {name}/ with the shared setup: ci.yml (audit, clippy, coverage, test, build, version gate, release), LICENSE Apache-2.0, install.sh, uninstall.sh, docs/COMMANDS.md, README badges");
    println!("next: edit Cargo.toml description, write the first commit, then publish the repo under Red-CF and push");
    Ok(())
}

fn cargo_toml(name: &str, repo_slug: Option<&str>) -> String {
    let repo = repo_slug
        .map(|s| format!("repository = \"https://github.com/{s}\"\n"))
        .unwrap_or_default();
    format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\ndescription = \"TODO: what {name} does and who uses it\"\nlicense = \"Apache-2.0\"\n{repo}\n[profile.release]\nlto = true\nstrip = true\n"
    )
}

