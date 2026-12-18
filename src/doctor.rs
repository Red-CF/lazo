//! Conformance checks over one Cargo project.
//! Severity: Fail = real drift in a core gate; Warn = optional convention
//! missing; Info = worth knowing, nothing to do.

use std::path::Path;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    Pass,
    Info,
    Warn,
    Fail,
}

#[derive(Debug)]
pub struct Outcome {
    pub label: &'static str,
    pub status: Status,
    pub note: String,
}

fn pass(label: &'static str) -> Outcome {
    Outcome { label, status: Status::Pass, note: String::new() }
}
fn warn(label: &'static str, note: impl Into<String>) -> Outcome {
    Outcome { label, status: Status::Warn, note: note.into() }
}
fn fail(label: &'static str, note: impl Into<String>) -> Outcome {
    Outcome { label, status: Status::Fail, note: note.into() }
}

pub fn run(projects: &[std::path::PathBuf]) {
    let mut any_fail = false;
    for p in projects {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("?");
        let outcomes = check(p);

        println!("\n{name}/");
        for o in &outcomes {
            let (mark, color) = match o.status {
                Status::Pass => ("\u{2713}", "\x1b[32m"),
                Status::Info => ("\u{25CB}", "\x1b[36m"),
                Status::Warn => ("!", "\x1b[33m"),
                Status::Fail => ("x", "\x1b[31m"),
            };
            let note = if o.note.is_empty() { String::new() } else { format!(" — {}", o.note) };
            println!("  {color}{mark}\x1b[0m {:<10}{}", o.label, note);
        }
        if outcomes.iter().any(|o| o.status == Status::Fail) {
            any_fail = true;
        }
    }

    println!();
    if any_fail {
        println!("\x1b[31mdrift found\x1b[0m — fix the x rows above");
        std::process::exit(2);
    }
    println!("no fail-level drift (warnings are optional conventions)");
}


struct Ctx<'a> {
    root: &'a Path,
}

impl Ctx<'_> {
    fn file(&self, sub: &str) -> Option<String> {
        std::fs::read_to_string(self.root.join(sub)).ok()
    }
    fn exists(&self, sub: &str) -> bool {
        self.root.join(sub).is_file()
    }
}

/// All checks for one project, in display order.
pub fn check(p: &Path) -> Vec<Outcome> {
    vec![
        ci_checks(p),
        installer_checks(p),
        docs_checks(p),
        readme_checks(p),
        license_checks(p),
        cargo_checks(p),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn ci_checks(p: &Path) -> Vec<Outcome> {    let ci = match std::fs::read_to_string(p.join(".github/workflows/ci.yml")) {
        Ok(t) => t,
        Err(_) => {
            // workspaces may split them; accept ci-*.yml and ci-*.yaml
            let mut alt = String::new();
            if let Ok(rd) = std::fs::read_dir(p.join(".github/workflows")) {
                rd.filter_map(|e| e.ok())
                    .filter(|e| e.file_name().into_string().is_ok_and(|n| n != "ci.yml" && n.ends_with(".yml")))
                    .filter_map(|e| std::fs::read_to_string(e.path()).ok())
                    .for_each(|t| alt.push_str(&t));
            }
            if alt.trim().is_empty() {
                return vec![fail("ci.yml", ".github/workflows/ci.yml missing — shared gate absent")];
            }
            alt
        }
    };
    let has = |needle: &str| ci.contains(needle);
    vec![
        if has("cargo clippy") && has("-D warnings") {
            pass("clippy")
        } else {
            fail("clippy", "ci.yml must run `cargo clippy --all-targets -- -D warnings`")
        },
        if has("audit-check") {
            pass("audit")
        } else {
            warn("audit", "no RustSec advisory gate (rustsec/audit-check)")
        },
        if has("llvm-cov") {
            if has("gh-pages") {
                pass("coverage")
            } else {
                warn("coverage", "llvm-cov present but no gh-pages badge push")
            }
        } else {
            warn("coverage", "no cargo llvm-cov coverage gate")
        },
        if has("cargo publish") {
            let guarded = has("version must be new") || has("new to crates.io");
            if guarded { pass("publish") } else { warn("publish", "publish without version-new guard") }
        } else {
            warn("publish", "no crates.io publish job")
        },
        if has("matrix:") {
            let os = ["macos", "ubuntu", "windows"].iter().filter(|os| ci.contains(*os)).count();
            match os {
                3 => pass("platforms"),
                0 => fail("platforms", "matrix: declared but no known OS names"),
                _ => Outcome { label: "platforms", status: Status::Info, note: format!("{os}/3 OS in matrix") },
            }
        } else {
            Outcome { label: "platforms", status: Status::Info, note: "single-OS test job".to_string() }
        },
    ]
}

fn installer_checks(p: &Path) -> Vec<Outcome> {
    let ctx = Ctx { root: p };
    let install = ctx.exists("install.sh");
    let uninstall = ctx.exists("uninstall.sh");
    match (install, uninstall) {
        (true, true) => vec![pass("install.sh")],
        (true, false) => vec![warn("install.sh", "present without uninstall.sh")],
        (false, false) => vec![Outcome { label: "install.sh", status: Status::Info, note: "none — fine for source-only projects".to_string() }],
        (false, true) => vec![warn("install.sh", "uninstall.sh without install.sh")],
    }
}

const KNOWN_DOCS: &[&str] = &["COMMANDS.md", "ARCHITECTURE.md", "ROADMAP.md", "BENCHMARKS.md", "PLAN.md"];

fn docs_checks(p: &Path) -> Vec<Outcome> {
    let Some(rd) = std::fs::read_dir(p.join("docs")).ok() else {
        return vec![warn("docs", "no docs/ directory")];
    };
    let names: Vec<String> = rd
        .filter_map(|e| e.ok().and_then(|e| e.file_name().into_string().ok()))
        .filter(|n| n.ends_with(".md"))
        .collect();
    if names.is_empty() {
        return vec![warn("docs", "docs/ exists but is empty")];
    }
    let known: Vec<&str> = names.iter().filter(|n| KNOWN_DOCS.contains(&n.as_str())).map(|s| &**s).collect();
    if known.is_empty() {
        return vec![warn("docs", format!("docs/ holds {} but none of the known {KNOWN_DOCS:?}", names.join(", ")))];
    }
    vec![Outcome { label: "docs", status: Status::Pass, note: known.join(", ") }]
}

fn readme_checks(p: &Path) -> Vec<Outcome> {
    let Some(readme) = Ctx { root: p }.file("README.md") else {
        return vec![warn("README", "no README.md")];
    };
    if readme.contains("[![CI") {
        vec![pass("README")]
    } else {
        vec![warn("README", "no CI badge `[![CI`")]
    }
}

fn license_checks(p: &Path) -> Vec<Outcome> {
    match std::fs::read_to_string(p.join("LICENSE")) {
        Ok(txt) if txt.contains("Apache License") => vec![pass("LICENSE")],
        Ok(_) => vec![warn("LICENSE", "exists but is not Apache-2.0")],
        Err(_) => vec![warn("LICENSE", "no LICENSE file")],
    }
}

fn cargo_checks(p: &Path) -> Vec<Outcome> {
    let Some(toml) = Ctx { root: p }.file("Cargo.toml") else {
        return vec![]; // collect_projects already guarantees Cargo.toml
    };
    let has = |n: &str| toml.contains(n);
    let profile = toml.contains("[profile.release]") && has("lto");
    vec![
        if profile {
            pass("release profile")
        } else {
            warn("release profile", "[profile.release] missing lto")
        },
        if toml.contains("edition = \"2024\"") || toml.contains("edition = \"2021\"") {
            pass("edition")
        } else {
            warn("edition", "no explicit edition")
        },
    ]
}
