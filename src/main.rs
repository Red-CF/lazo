use clap::{Parser, Subcommand};
use std::path::PathBuf;

use lazo::doctor;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Check repos for drift against the shared repo conventions.
    /// With no DIRs, scans every Cargo project under ~/proy.
    Doctor {
        /// Projects (or a parent directory) to check
        dirs: Vec<PathBuf>,
    },
    /// Scaffold a new Rust project from the shared templates. (planned)
    New {
        #[arg()]
        _name: String,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Doctor { dirs } => {
            let roots = if dirs.is_empty() { vec![home_root()] } else { dirs };
            let projects = collect_projects(&roots);
            doctor::run(&projects);
        }
        Cmd::New { .. } => {
            eprintln!("lazo new: not implemented yet (Phase 2)");
            std::process::exit(9);
        }
    }
}

fn home_root() -> PathBuf {
    // ponytail: one-liner HOME read; home-dir crate only if this grows
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|h| h.join("proy"))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// One project per directory that holds a Cargo.toml. A root that is itself
/// a project counts once; otherwise the root is a parent dir (like ~/proy)
/// and each direct child with a Cargo.toml is a project.
fn collect_projects(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for r in roots {
        if r.join("Cargo.toml").is_file() {
            out.push(r.clone());
            continue;
        }
        let Ok(rd) = std::fs::read_dir(r) else {
            eprintln!("lazo: not a directory: {}", r.display());
            continue;
        };
        let mut kids: Vec<PathBuf> = rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .collect();
        kids.sort();
        out.extend(kids.into_iter().filter(|p| p.join("Cargo.toml").is_file()));
    }
    out
}

