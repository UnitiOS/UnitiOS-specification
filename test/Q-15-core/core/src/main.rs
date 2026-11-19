//! The core of the check Q-15-core: module → the small compiler →
//! evaluator (stage 4.1). The compiler's sources are used as they are.
//!
//!   core compute <cases-root> <out.jsonl>
//!       every compute example of every case, run on the compiled model;
//!       one line per example, with the neutral answer to each question

#![allow(dead_code)]

#[path = "../../../Q-15-compiler/compiler/src/check.rs"]
mod check;
#[path = "../../../Q-15-compiler/compiler/src/json.rs"]
mod json;
#[path = "../../../Q-15-compiler/compiler/src/link.rs"]
mod link;
#[path = "../../../Q-15-compiler/compiler/src/model.rs"]
mod model;
#[path = "../../../Q-15-compiler/compiler/src/standard.rs"]
mod standard;
#[path = "../../../Q-15-compiler/compiler/src/system.rs"]
mod system;

mod eval;
mod examples;
mod ops;
mod store;
mod value;

use json::{canonical, obj, J};
use std::fs;
use std::path::{Path, PathBuf};

fn documents_of(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(rd) => rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().map(|x| x == "json").unwrap_or(false)).collect(),
        Err(_) => vec![],
    };
    files.sort();
    files
}

fn read_case(dir: &Path) -> Result<Vec<model::Module>, String> {
    let mut out = Vec::new();
    for f in documents_of(dir) {
        let text = fs::read_to_string(&f).map_err(|e| e.to_string())?;
        let doc = json::parse(&text).map_err(|e| format!("{}: {e}", f.display()))?;
        let problems = check::check(&doc);
        if !problems.is_empty() {
            return Err(format!("{}: not well formed: {:?}", f.display(), problems));
        }
        out.push(model::read_module(&doc).map_err(|e| format!("{}: {e}", f.display()))?);
    }
    Ok(out)
}

fn cases(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root)
        .expect("the root of the cases")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    names
}

/// Every case with its pool: its own modules, then those of the content
/// library (the cases whose name does not start with a digit), itself left out.
fn pools(root: &Path) -> Vec<(String, usize, Result<link::Pool, String>)> {
    let names = cases(root);
    let library: Vec<&String> = names.iter().filter(|n| !n.starts_with(|c: char| c.is_ascii_digit())).collect();
    let mut out = Vec::new();
    for case in &names {
        let own = match read_case(&root.join(case)) {
            Ok(m) => m,
            Err(e) => {
                out.push((case.clone(), 0, Err(e)));
                continue;
            }
        };
        let n = own.len();
        let mut all = own;
        let mut failed = None;
        for l in &library {
            if *l != case {
                match read_case(&root.join(l)) {
                    Ok(m) => all.extend(m),
                    Err(e) => {
                        failed = Some(e);
                        break;
                    }
                }
            }
        }
        match failed {
            Some(e) => out.push((case.clone(), n, Err(e))),
            None => out.push((case.clone(), n, link::Pool::new(all))),
        }
    }
    out
}

fn compute(root: &Path, out: &Path) {
    let mut lines: Vec<String> = Vec::new();
    let mut sweeps: Vec<String> = Vec::new();
    for (case, n, pool) in pools(root) {
        let pool = match pool {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{case}: {e}");
                lines.push(canonical(&obj(vec![("case", J::s(&case)), ("error", J::s("not compiled"))])));
                continue;
            }
        };
        for m in 0..n {
            let module = pool.modules[m].full_name();
            let set = match eval::Set::new(&pool, m) {
                Ok(s) => s,
                Err(_) => {
                    lines.push(canonical(&obj(vec![("case", J::s(&case)), ("module", J::s(&module)), ("error", J::s("no module set"))])));
                    continue;
                }
            };
            for it in &pool.modules[m].content {
                if it.kind != model::Kind::Example || it.card.get("kind").and_then(|k| k.as_str()) != Some("compute") {
                    continue;
                }
                let line = examples::run_compute(&set, m, &it.name, &it.card)
                    .with("case", J::s(&case))
                    .with("module", J::s(&module));
                lines.push(canonical(&line));
                if let Some(s) = examples::sweep(&set, m, &it.name, &it.card) {
                    sweeps.push(canonical(&s.with("case", J::s(&case)).with("module", J::s(&module))));
                }
            }
        }
    }
    lines.sort();
    let mut text = lines.join("\n");
    text.push('\n');
    fs::write(out, text).expect("the answers are written");
    sweeps.sort();
    let questions: usize = sweeps.iter().map(|l| l.matches("\"property\":").count()).sum();
    fs::write(out.with_file_name("core-sweep.jsonl"), sweeps.join("\n") + "\n").expect("the sweep is written");
    println!("{} compute examples; the sweep: {} questions", lines.len(), questions);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("compute") if args.len() == 4 => compute(Path::new(&args[2]), Path::new(&args[3])),
        _ => {
            eprintln!("usage: core compute <cases-root> <out.jsonl>");
            std::process::exit(2);
        }
    }
}
