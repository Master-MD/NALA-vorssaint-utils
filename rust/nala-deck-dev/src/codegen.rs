// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! Live verbatim Swift test-contract generator (100% Pure Safe Rust, 0% Python).
//! Evaluates `Tests/contracts.nala` against live `Sources/` on every run.

use crate::spec::SpecReader;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(Debug)]
enum Expr {
    Lit(String),
    Decl {
        path: String,
        prefix: String,
        scope: Option<String>,
        closing: String,
    },
    DeclOverloads {
        path: String,
        prefix: String,
        scope: Option<String>,
        closing: String,
        overloads: usize,
    },
    ReadFile(String),
    Concat(Vec<Expr>),
    Replace {
        inner: Box<Expr>,
        old: String,
        new: String,
        count: i64, // -1 = all
    },
    SplitAt {
        inner: Box<Expr>,
        sep: String,
        maxsplit: i64, // -1 = unlimited
        index: usize,
    },
    FilterLinesNotPrefix {
        inner: Box<Expr>,
        prefix: String,
        add_trailing_newline: bool,
    },
    LocalizationCatalog,
}

fn parse_expr(r: &mut SpecReader<'_>) -> Result<Expr, String> {
    let tag = r.read_line()?;
    match tag {
        "LIT" => Ok(Expr::Lit(r.read_str()?)),
        "DECL" => {
            let path = r.read_str()?;
            let prefix = r.read_str()?;
            let scope = r.read_opt_str()?;
            let closing = r.read_str()?;
            Ok(Expr::Decl {
                path,
                prefix,
                scope,
                closing,
            })
        }
        "DECL_OVERLOADS" => {
            let path = r.read_str()?;
            let prefix = r.read_str()?;
            let scope = r.read_opt_str()?;
            let closing = r.read_str()?;
            let overloads = r.read_usize()?;
            Ok(Expr::DeclOverloads {
                path,
                prefix,
                scope,
                closing,
                overloads,
            })
        }
        "READ" => Ok(Expr::ReadFile(r.read_str()?)),
        "CAT" => {
            let n = r.read_usize()?;
            let mut items = Vec::with_capacity(n);
            for _ in 0..n {
                items.push(parse_expr(r)?);
            }
            Ok(Expr::Concat(items))
        }
        "REP" => {
            let old = r.read_str()?;
            let new = r.read_str()?;
            let count = r.read_i64()?;
            let inner = Box::new(parse_expr(r)?);
            Ok(Expr::Replace {
                inner,
                old,
                new,
                count,
            })
        }
        "SPLIT" => {
            let sep = r.read_str()?;
            let maxsplit = r.read_i64()?;
            let index = r.read_usize()?;
            let inner = Box::new(parse_expr(r)?);
            Ok(Expr::SplitAt {
                inner,
                sep,
                maxsplit,
                index,
            })
        }
        "FILTER_NOT_PREFIX" => {
            let prefix = r.read_str()?;
            let add_nl = r.read_line()? == "1";
            let inner = Box::new(parse_expr(r)?);
            Ok(Expr::FilterLinesNotPrefix {
                inner,
                prefix,
                add_trailing_newline: add_nl,
            })
        }
        "LOC_CATALOG" => Ok(Expr::LocalizationCatalog),
        other => Err(format!("unknown expr tag: {:?}", other)),
    }
}

struct EvalCtx<'a> {
    root: &'a Path,
    file_cache: HashMap<String, String>,
}

impl<'a> EvalCtx<'a> {
    fn new(root: &'a Path) -> Self {
        Self {
            root,
            file_cache: HashMap::new(),
        }
    }

    fn read_cached(&mut self, rel: &str) -> Result<String, String> {
        if let Some(s) = self.file_cache.get(rel) {
            return Ok(s.clone());
        }
        let full = self.root.join(rel);
        let text = fs::read_to_string(&full)
            .map_err(|e| format!("failed to read {}: {e}", full.display()))?;
        self.file_cache.insert(rel.to_string(), text.clone());
        Ok(text)
    }

    fn declaration(
        &mut self,
        path: &str,
        prefix: &str,
        scope: Option<&str>,
        closing: &str,
        overloads: Option<usize>,
    ) -> Result<String, String> {
        let text = self.read_cached(path)?;
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        let (mut lower, mut upper) = (0usize, lines.len());

        if let Some(sc) = scope {
            let scopes: Vec<usize> = lines
                .iter()
                .enumerate()
                .filter_map(|(i, l)| if l.starts_with(sc) { Some(i) } else { None })
                .collect();
            if scopes.len() != 1 {
                return Err(format!(
                    "Expected one scope {:?} in {}, found {}",
                    sc,
                    path,
                    scopes.len()
                ));
            }
            lower = scopes[0] + 1;
            upper = (lower..lines.len())
                .find(|&i| lines[i].trim_end() == "}")
                .ok_or_else(|| format!("Unclosed scope {:?} in {}", sc, path))?;
        }

        let starts: Vec<usize> = (lower..upper)
            .filter(|&i| lines[i].starts_with(prefix))
            .collect();
        if let Some(expected) = overloads {
            if starts.len() != expected {
                return Err(format!(
                    "Expected {} declarations {:?} in {}, found {}",
                    expected,
                    prefix,
                    path,
                    starts.len()
                ));
            }
        } else if starts.len() != 1 {
            return Err(format!(
                "Expected one declaration {:?} in {}, found {}",
                prefix,
                path,
                starts.len()
            ));
        }

        let indent_len = prefix.len() - prefix.trim_start().len();
        let expected_end = format!("{}{}", &prefix[..indent_len], closing);
        let escaped_path = json_escape_str(path);
        let mut combined = String::new();
        for start in starts {
            let end = ((start + 1)..lines.len())
                .find(|&i| lines[i].trim_end() == expected_end)
                .ok_or_else(|| {
                    format!(
                        "Missing closing {:?} for declaration {:?} in {}",
                        expected_end, prefix, path
                    )
                })?;
            let mut body = String::new();
            for line in &lines[start..=end] {
                body.push_str(line);
            }
            combined.push_str(&format!(
                "#sourceLocation(file: {}, line: {})\n{}\n#sourceLocation()\n",
                escaped_path,
                start + 1,
                body
            ));
        }
        Ok(combined)
    }

    fn localization_catalog(&self) -> Result<String, String> {
        let core_dir = self.root.join("Sources/Vorssaint/Core");
        let mut entries: Vec<_> = fs::read_dir(&core_dir)
            .map_err(|e| format!("read_dir {}: {e}", core_dir.display()))?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.ends_with("Strings.swift"))
                    .unwrap_or(false)
            })
            .collect();
        entries.sort();

        let mut factories: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();

        for path in entries {
            let source = fs::read_to_string(&path)
                .map_err(|e| format!("read {}: {e}", path.display()))?;
            if !source.contains("extension FeatureStrings") && !source.contains("enum FeatureStrings")
            {
                continue;
            }
            let lines: Vec<&str> = source.lines().collect();
            let mut in_scope = false;
            let mut found_here = 0usize;
            for line in lines {
                if !in_scope {
                    if line.starts_with("extension FeatureStrings {")
                        || line.starts_with("enum FeatureStrings {")
                    {
                        in_scope = true;
                    }
                    continue;
                }
                if line == "}" {
                    in_scope = false;
                    continue;
                }
                if let Some(name) = parse_language_factory_name(line) {
                    if !seen.insert(name.clone()) {
                        return Err(format!("Duplicate localization factory: {name}"));
                    }
                    factories.push(name);
                    found_here += 1;
                }
            }
            if found_here == 0 {
                return Err(format!("No language factory found in {}", path.display()));
            }
        }
        if factories.is_empty() {
            return Err("Missing localization factories".to_string());
        }

        let mut out = String::from(
            "extension LocalizationTests {\nstatic let factories: [(String, (AppLanguage) -> Any)] = [\n",
        );
        for name in factories {
            out.push_str(&format!("(\"{name}\", {{ FeatureStrings.{name}($0) }}),\n"));
        }
        out.push_str("]\n}\n");
        Ok(out)
    }

    fn eval(&mut self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Lit(s) => Ok(s.clone()),
            Expr::Decl {
                path,
                prefix,
                scope,
                closing,
            } => self.declaration(path, prefix, scope.as_deref(), closing, None),
            Expr::DeclOverloads {
                path,
                prefix,
                scope,
                closing,
                overloads,
            } => self.declaration(path, prefix, scope.as_deref(), closing, Some(*overloads)),
            Expr::ReadFile(path) => self.read_cached(path),
            Expr::Concat(parts) => {
                let mut out = String::new();
                for p in parts {
                    out.push_str(&self.eval(p)?);
                }
                Ok(out)
            }
            Expr::Replace {
                inner,
                old,
                new,
                count,
            } => {
                let s = self.eval(inner)?;
                if *count < 0 {
                    Ok(s.replace(old.as_str(), new.as_str()))
                } else {
                    Ok(s.replacen(old.as_str(), new.as_str(), *count as usize))
                }
            }
            Expr::SplitAt {
                inner,
                sep,
                maxsplit,
                index,
            } => {
                let s = self.eval(inner)?;
                let parts: Vec<&str> = if *maxsplit < 0 {
                    s.split(sep.as_str()).collect()
                } else {
                    s.splitn((*maxsplit as usize) + 1, sep.as_str()).collect()
                };
                parts
                    .get(*index)
                    .map(|p| (*p).to_string())
                    .ok_or_else(|| format!("split index {} out of range ({})", index, parts.len()))
            }
            Expr::FilterLinesNotPrefix {
                inner,
                prefix,
                add_trailing_newline,
            } => {
                let s = self.eval(inner)?;
                let kept: Vec<&str> = s
                    .lines()
                    .filter(|l| !l.starts_with(prefix.as_str()))
                    .collect();
                let mut out = kept.join("\n");
                if *add_trailing_newline {
                    out.push('\n');
                }
                Ok(out)
            }
            Expr::LocalizationCatalog => self.localization_catalog(),
        }
    }
}

fn parse_language_factory_name(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let rest = trimmed.strip_prefix("static")?;
    let rest = rest.trim_start().strip_prefix("func")?.trim_start();
    let paren = rest.find('(')?;
    let name = rest[..paren].trim();
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    let after_paren = &rest[paren + 1..];
    let close = after_paren.find(')')?;
    let params = after_paren[..close].trim();
    let after_close = after_paren[close + 1..].trim_start();
    if !after_close.starts_with("->") {
        return None;
    }
    let params = params.strip_prefix('_')?.trim_start();
    let colon = params.find(':')?;
    let param_name = params[..colon].trim();
    let param_type = params[colon + 1..].trim();
    if param_name.is_empty()
        || !param_name.chars().all(|c| c.is_alphanumeric() || c == '_')
        || param_type != "AppLanguage"
    {
        return None;
    }
    Some(name.to_string())
}

fn json_escape_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn extract_declaration(
    root: &Path,
    path: &str,
    prefix: &str,
    scope: Option<&str>,
    closing: &str,
) -> Result<String, String> {
    let mut ctx = EvalCtx::new(root);
    ctx.declaration(path, prefix, scope, closing, None)
}

pub fn run(root: &Path, output: &Path) -> Result<(), String> {
    let spec_path = root.join("Tests/contracts.nala");
    let raw = fs::read(&spec_path)
        .map_err(|e| format!("failed to read {}: {e}", spec_path.display()))?;
    let mut r = SpecReader::new(&raw);
    let header = r.read_line()?;
    if header != "NALA_CONTRACTS_SPEC_V1" {
        return Err(format!("invalid contracts.nala header: {:?}", header));
    }

    fs::create_dir_all(output)
        .map_err(|e| format!("failed to create {}: {e}", output.display()))?;

    let mut ctx = EvalCtx::new(root);
    let mut written = 0usize;
    let mut unchanged = 0usize;

    while !r.is_eof() {
        let cmd = r.read_line()?;
        match cmd {
            "UNLINK" => {
                let name = r.read_str()?;
                let p = output.join(name);
                if p.exists() {
                    let _ = fs::remove_file(p);
                }
            }
            "WRITE" => {
                let name = r.read_str()?;
                let expr = parse_expr(&mut r)?;
                let content = ctx.eval(&expr)?;
                let target = output.join(&name);
                let needs_write = match fs::read_to_string(&target) {
                    Ok(existing) => existing != content,
                    Err(_) => true,
                };
                if needs_write {
                    fs::write(&target, content)
                        .map_err(|e| format!("write {}: {e}", target.display()))?;
                    written += 1;
                } else {
                    unchanged += 1;
                }
            }
            "" => continue,
            other => return Err(format!("unknown spec directive: {:?}", other)),
        }
    }

    println!(
        "✓ nala-deck-dev generate-tests: {} contracts ready ({} updated, {} cached, 0% Python)",
        written + unchanged,
        written,
        unchanged
    );
    Ok(())
}
