// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! Pure Safe Rust mutation verifier (replaces Tests/mutation_checks.py, 0% Python).

use crate::spec::SpecReader;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Mutation {
    name: String,
    group: String,
    relative: String,
    before: String,
    after: String,
    diagnostic: String,
}

fn load_mutations(root: &Path) -> Result<Vec<Mutation>, String> {
    let spec_path = root.join("Tests/mutations.nala");
    let raw = fs::read(&spec_path)
        .map_err(|e| format!("failed to read {}: {e}", spec_path.display()))?;
    let mut r = SpecReader::new(&raw);
    let header = r.read_line()?;
    if header != "NALA_MUTATIONS_SPEC_V1" {
        return Err(format!("invalid mutations.nala header: {:?}", header));
    }
    let count = r.read_usize()?;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(Mutation {
            name: r.read_str()?,
            group: r.read_str()?,
            relative: r.read_str()?,
            before: r.read_str()?,
            after: r.read_str()?,
            diagnostic: r.read_str()?,
        });
    }
    Ok(out)
}

fn run_build(dir: &Path, args: &[&str]) -> Result<(i32, String), String> {
    let mut child = Command::new("./build.sh")
        .args(args)
        .current_dir(dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn ./build.sh: {e}"))?;

    let deadline = Instant::now() + Duration::from_secs(600);
    loop {
        if let Some(_status) = child
            .try_wait()
            .map_err(|e| format!("wait ./build.sh: {e}"))?
        {
            break;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Mutation run timed out; this is not a detected regression".to_string());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("collect output: {e}"))?;
    let mut combined = String::from_utf8_lossy(&output.stdout).into_owned();
    combined.push_str(&String::from_utf8_lossy(&output.stderr));
    Ok((output.status.code().unwrap_or(1), combined))
}

struct TempDirGuard(PathBuf);
impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn run(root: &Path, filter: Option<&str>) -> Result<(), String> {
    let all_mutations = load_mutations(root)?;
    let mutations: Vec<&Mutation> = all_mutations
        .iter()
        .filter(|m| match filter {
            Some(f) => m.name.contains(f) || m.group.contains(f),
            None => true,
        })
        .collect();

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let temp = TempDirGuard(std::env::temp_dir().join(format!("nala-deck-mutation-{stamp}")));
    fs::create_dir_all(&temp.0).map_err(|e| format!("mkdir temp: {e}"))?;

    let tracked = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git ls-files: {e}"))?;
    if !tracked.status.success() {
        return Err("git ls-files failed".to_string());
    }
    let mut top_entries = BTreeSet::new();
    for chunk in tracked.stdout.split(|&b| b == 0) {
        if chunk.is_empty() {
            continue;
        }
        let s = String::from_utf8_lossy(chunk);
        if let Some(first) = s.split('/').next() {
            if !first.is_empty() {
                top_entries.insert(first.to_string());
            }
        }
    }
    for name in &top_entries {
        let src = root.join(name);
        if !src.exists() {
            continue;
        }
        let dst = temp.0.join(name);
        let status = Command::new("/bin/cp")
            .args(["-cRp"])
            .arg(&src)
            .arg(&dst)
            .status()
            .map_err(|e| format!("cp -cRp {name}: {e}"))?;
        if !status.success() {
            return Err(format!("cp -cRp failed for {name}"));
        }
    }
    for rel in ["objects/tests", "generated-tests", "metrics-tests"] {
        let src = root.join("build").join(rel);
        if src.exists() {
            let dst = temp.0.join("build").join(rel);
            if let Some(parent) = dst.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = Command::new("/bin/cp")
                .args(["-cRp"])
                .arg(&src)
                .arg(&dst)
                .status();
        }
    }

    println!("Checking unmodified baseline…");
    let (status, output) = run_build(&temp.0, &["--test"])?;
    if status != 0 || !output.contains("TESTS OK") {
        let tail: String = output
            .chars()
            .rev()
            .take(6000)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        return Err(format!("Baseline failed:\n{tail}"));
    }

    for m in &mutations {
        let path = temp.0.join(&m.relative);
        let original =
            fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", m.relative))?;
        if original.matches(m.before.as_str()).count() != 1 {
            return Err(format!("Mutation fixture needs updating: {}", m.name));
        }
        println!("Checking: {}…", m.name);
        fs::write(&path, original.replacen(m.before.as_str(), m.after.as_str(), 1))
            .map_err(|e| format!("write {}: {e}", m.relative))?;
        let suite_flag = format!("--test-suite={}", m.group);
        let res = run_build(&temp.0, &[&suite_flag]);
        let _ = fs::write(&path, &original);
        let (st, out) = res?;
        if st != 1 || !out.contains("TESTS FAILED") || !out.contains(m.diagnostic.as_str()) {
            return Err(format!(
                "Mutation was not caught by intended assertion: {}",
                m.name
            ));
        }
        println!("DETECTED: {}", m.name);
    }
    println!(
        "MUTATION CHECKS OK ({} regressions detected, 0% Python)",
        mutations.len()
    );
    Ok(())
}
