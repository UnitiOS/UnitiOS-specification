//! The core of the check Q-15-core: module → the small compiler →
//! evaluator (stage 4.1). The compiler's sources are used as they are.
//!
//!   core run <cases-root> <answers-folder>
//!       every example of every case, run on the compiled model, one line
//!       per example in the neutral form: compute (core.jsonl, and the sweep
//!       in core-sweep.jsonl), accept and reject (core-actions.jsonl), and
//!       calls of kinds of action (core-calls.jsonl), the system's forms
//!       (core-forms.jsonl, core-spoiled.jsonl); every fact store through
//!       storage, and what criterion 3 found per case (core-replay.jsonl)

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

mod actions;
mod agg;
mod cardreport;
mod eval;
mod examples;
mod fast;
mod feed;
mod forms;
mod gate;
mod judge;
mod kept;
mod kernel;
mod live;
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
pub fn pools(root: &Path) -> Vec<(String, usize, Result<link::Pool, String>)> {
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

fn write(out: &Path, file: &str, mut lines: Vec<String>) -> usize {
    lines.sort();
    let mut text = lines.join("\n");
    text.push('\n');
    fs::write(out.join(file), text).expect("the answers are written");
    lines.len()
}

/// Every example of every case, by its kind: compute (with the sweep),
/// accept and reject, and call.
fn run(root: &Path, out: &Path) {
    let mut lines: Vec<String> = Vec::new();
    let mut sweeps: Vec<String> = Vec::new();
    let mut actions: Vec<String> = Vec::new();
    let mut calls: Vec<String> = Vec::new();
    let mut forms_lines: Vec<String> = Vec::new();
    let mut spoiled: Vec<String> = Vec::new();
    let mut replay: Vec<String> = Vec::new();
    for (case, n, pool) in pools(root) {
        kernel::take_report();
        let pool = match pool {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{case}: {e}");
                lines.push(canonical(&obj(vec![("case", J::s(&case)), ("error", J::s("not compiled"))])));
                continue;
            }
        };
        // The read rules of the set installed together: one that cannot be
        // installed stops every example of the set (read_rules.Installed).
        let refused = (0..n).any(|m| eval::Set::new(&pool, m).map(|s| forms::rules_refused(&s, m)).unwrap_or(false));
        for m in 0..n {
            let module = pool.modules[m].full_name();
            let whole = !pool.modules[m].applies_to.is_empty();
            let set = match eval::Set::new(&pool, m) {
                Ok(s) => s,
                Err(_) => {
                    lines.push(canonical(&obj(vec![("case", J::s(&case)), ("module", J::s(&module)), ("error", J::s("no module set"))])));
                    continue;
                }
            };
            let tag = |x: J| canonical(&x.with("case", J::s(&case)).with("module", J::s(&module)));
            for (name, line) in forms::run_forms(&set, m, refused) {
                let line = tag(line.with("example", J::s(&name)));
                if case.starts_with("99") {
                    spoiled.push(line);
                } else {
                    forms_lines.push(line);
                }
            }
            for it in &pool.modules[m].content {
                if it.kind != model::Kind::Example {
                    continue;
                }
                match it.card.get("kind").and_then(|k| k.as_str()) {
                    Some("compute") => {
                        lines.push(tag(examples::run_compute(&set, m, &it.name, &it.card)));
                        if let Some(s) = examples::sweep(&set, m, &it.name, &it.card) {
                            sweeps.push(tag(s));
                        }
                    }
                    Some("accept" | "reject") => actions.push(tag(actions::run_action(&set, m, &it.name, &it.card))),
                    Some("call") => calls.push(tag(actions::run_call(&set, m, &it.name, &it.card, whole))),
                    _ => {}
                }
            }
        }
        let r = kernel::take_report();
        replay.push(canonical(&obj(vec![
            ("case", J::s(&case)),
            ("stores", J::Int(r.stores as i64)),
            ("actions", J::Int(r.actions as i64)),
            ("facts", J::Int(r.facts as i64)),
            ("reads", J::Int(r.reads as i64)),
            ("past", J::Int(r.past as i64)),
            ("kept", J::Int(r.kept as i64)),
            ("asked", J::Int(r.asked as i64)),
            ("asked_past", J::Int(r.asked_past as i64)),
            ("differ", J::Arr(r.differ.iter().map(|x| J::s(x)).collect())),
        ])));
    }
    let questions: usize = sweeps.iter().map(|l| l.matches("\"property\":").count()).sum();
    let c = write(out, "core.jsonl", lines);
    write(out, "core-sweep.jsonl", sweeps);
    let a = write(out, "core-actions.jsonl", actions);
    let k = write(out, "core-calls.jsonl", calls);
    let f = write(out, "core-forms.jsonl", forms_lines);
    let sp = write(out, "core-spoiled.jsonl", spoiled);
    write(out, "core-replay.jsonl", replay);
    println!("{c} compute examples; the sweep: {questions} questions; {a} accept and reject; {k} calls; {f} of the system's forms; {sp} in spoiled sets");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("run") if args.len() == 4 => {
            fs::create_dir_all(&args[3]).expect("the folder of the answers");
            run(Path::new(&args[2]), Path::new(&args[3]))
        }
        Some("feed") if args.len() >= 6 => {
            let opt = |name: &str, default: &str| -> String {
                args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned().unwrap_or_else(|| default.to_string())
            };
            let o = feed::Options {
                to: opt("--to", &usize::MAX.to_string()).parse().expect("--to"),
                group: opt("--group", "100").parse().expect("--group"),
                sync: opt("--sync", "TRUTH"),
                every: opt("--every", "10000").parse().expect("--every"),
                cache_mb: opt("--cache-mb", "1024").parse().expect("--cache-mb"),
                no_cards: args.iter().any(|a| a == "--no-cards"),
            };
            if let Err(e) = feed::feed(Path::new(&args[2]), &args[3], Path::new(&args[4]), Path::new(&args[5]), &o) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("ask") if args.len() == 7 => {
            if let Err(e) = feed::ask(Path::new(&args[2]), &args[3], Path::new(&args[4]), Path::new(&args[5]), Path::new(&args[6])) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("report") if args.len() >= 8 => {
            if let Err(e) = feed::report(Path::new(&args[2]), &args[3], Path::new(&args[4]), &args[5], &args[6], &args[7..]) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("cards-build") if args.len() == 3 => {
            if let Err(e) = cardreport::build(Path::new(&args[2])) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("cards-look") if args.len() == 4 => {
            if let Err(e) = cardreport::look(Path::new(&args[2]), &args[3]) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("report-cards") if args.len() >= 9 => {
            if let Err(e) = cardreport::report(Path::new(&args[2]), &args[3], Path::new(&args[4]), &args[5], &args[6], &args[7], &args[8..]) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("cut") if args.len() == 4 => {
            if let Err(e) = kernel::Kernel::cut(Path::new(&args[2]), args[3].parse().expect("<actions>")) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("judge") if args.len() >= 5 => {
            let pools = pools(Path::new(&args[2]));
            let (_, _, pool) = pools.into_iter().find(|(c, _, _)| *c == args[3]).expect("the case");
            let pool = pool.expect("the case");
            let set = eval::Set::new(&pool, 0).expect("the model");
            let zone_card = obj(vec![("zone", J::s("+07:00"))]);
            let zone = examples::Run::new(&set, 0, &zone_card).expect("the zone").zone;
            let mut rungs: Vec<u32> = args[5..].iter().filter_map(|a| a.parse().ok()).collect();
            if rungs.is_empty() {
                rungs = vec![3, 4];
            }
            if let Err(e) = judge::judge(zone, Path::new(&args[4]), &rungs) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        _ => {
            eprintln!("usage: core run <cases-root> <answers-folder>");
            eprintln!("       core feed <cases-root> <case> <actions> <data-dir> [--to N] [--group G] [--sync TRUTH|FULL|NORMAL] [--every K] [--cache-mb M]");
            std::process::exit(2);
        }
    }
    fast::close();
}
