// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

mod codegen;
mod lyrics;
mod mutations;
mod package;
mod sheriff;
mod spec;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn find_repo_root() -> PathBuf {
    if let Ok(root) = env::var("NALA_DECK_ROOT") {
        return PathBuf::from(root);
    }
    let mut cur = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    loop {
        if cur.join("build.sh").is_file() && cur.join("Sources").is_dir() {
            return cur;
        }
        if !cur.pop() {
            break;
        }
    }
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn usage() {
    eprintln!(
        "nala-deck-dev v{} — 100% Pure Safe Rust (0% Python, 0 crates)\n\
         Usage:\n\
           nala-deck-dev generate-tests [--output DIR]\n\
           nala-deck-dev mutate [--filter SUBSTR]\n\
           nala-deck-dev check-lyrics [--all] [--metrics] [--title TITLE]\n\
           nala-deck-dev pack-deb --arch amd64|arm64 --bin PATH --mcp PATH [--icon PNG] --out DEB\n\
           nala-deck-dev sheriff-audit [--strict] [--check-binaries]\n",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
        return ExitCode::from(2);
    }
    let root = find_repo_root();
    let res = match args[0].as_str() {
        "generate-tests" => {
            let mut out = root.join("build/generated-tests");
            let mut i = 1;
            while i < args.len() {
                if args[i] == "--output" && i + 1 < args.len() {
                    out = PathBuf::from(&args[i + 1]);
                    i += 2;
                } else {
                    i += 1;
                }
            }
            codegen::run(&root, &out)
        }
        "mutate" => {
            let mut filter: Option<String> = None;
            let mut i = 1;
            while i < args.len() {
                if args[i] == "--filter" && i + 1 < args.len() {
                    filter = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    i += 1;
                }
            }
            mutations::run(&root, filter.as_deref())
        }
        "check-lyrics" => lyrics::run(&root, &args[1..]),
        "pack-deb" => package::pack_deb(&root, &args[1..]),
        "sheriff-audit" => {
            let strict = args.iter().any(|a| a == "--strict");
            let check_binaries = args.iter().any(|a| a == "--check-binaries");
            sheriff::run(&root, strict, check_binaries)
        }
        "-h" | "--help" => {
            usage();
            Ok(())
        }
        other => Err(format!("unknown subcommand: {other}")),
    };

    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("✗ nala-deck-dev: {err}");
            ExitCode::FAILURE
        }
    }
}
