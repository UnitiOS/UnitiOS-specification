//! The small compiler of the check Q-15-compiler.
//!
//!   compiler check <list-file> <out.json>
//!       every document named in the list: readable, its problems of form,
//!       its fingerprint
//!   compiler dump <documents-root> <out-root>
//!       every module of every case, compiled in its module set, written as
//!       the neutral dump
//!   compiler time <documents-root> [rounds]
//!       the time to read, check, link, and dump every set
//!   compiler memory <documents-root>
//!       the memory of the compiled models, and of one shared

mod check;
mod json;
mod link;
mod model;
mod standard;
mod system;

use json::{canonical, obj, J};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

fn fingerprint(doc: &J) -> String {
    let digest = Sha256::digest(canonical(doc).as_bytes());
    let mut out = String::from("sha256:");
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn verdict_of(text: &str) -> J {
    match json::parse(text) {
        Err(_) => obj(vec![("verdict", J::s("unreadable"))]),
        Ok(doc) => {
            let mut problems = check::check(&doc);
            problems.sort();
            if problems.is_empty() {
                obj(vec![("verdict", J::s("accepted")), ("fingerprint", J::s(&fingerprint(&doc)))])
                    .with("compiles", J::Bool(model::read_module(&doc).is_ok()))
            } else {
                obj(vec![("verdict", J::s("refused")), ("problems", J::Arr(problems.iter().map(|p| J::s(p)).collect()))])
            }
        }
    }
}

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

fn own_names(dir: &Path) -> Vec<(String, String)> {
    documents_of(dir)
        .iter()
        .filter_map(|f| json::parse(&fs::read_to_string(f).ok()?).ok())
        .filter_map(|d| Some((d.get("module")?.as_str()?.to_string(), d.get("version")?.as_str()?.to_string())))
        .collect()
}

fn cases(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root)
        .expect("the root of the documents")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    names
}

/// Every case with its pool: its own modules, and those of the content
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

/// The resident memory of this process, from Linux.
fn rss_kib() -> i64 {
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    status
        .lines()
        .find(|l| l.starts_with("VmRSS:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("check") => {
            let list = fs::read_to_string(&args[2]).expect("the list of documents");
            let mut result = Vec::new();
            for line in list.lines().filter(|l| !l.trim().is_empty()) {
                let text = fs::read(line).expect("a document");
                let verdict = match String::from_utf8(text) {
                    Ok(t) => verdict_of(&t),
                    Err(_) => obj(vec![("verdict", J::s("unreadable"))]),
                };
                result.push((line.to_string(), verdict));
            }
            fs::write(&args[3], canonical(&J::Obj(result)) + "\n").expect("written");
        }
        Some("dump") => {
            let root = Path::new(&args[2]);
            let out = Path::new(&args[3]);
            let mut count = 0;
            let mut refused = 0;
            for (case, n, pool) in pools(root) {
                let dir = out.join(&case);
                fs::create_dir_all(&dir).unwrap();
                match pool {
                    Err(e) => {
                        // A pool that cannot be built refuses every set of the case.
                        for (address, version) in own_names(&root.join(&case)) {
                            let d = obj(vec![
                                ("verdict", J::s("refused")),
                                ("set_of", J::s(&format!("{address}@{version}"))),
                                ("reason", J::s(&e)),
                            ]);
                            refused += 1;
                            count += 1;
                            let name = format!("{}@{}.json", address.replace('/', "."), version);
                            fs::write(dir.join(name), canonical(&d) + "\n").unwrap();
                        }
                    }
                    Ok(pool) => {
                        for top in 0..n {
                            let d = pool.dump(top);
                            if d.get("verdict").and_then(|v| v.as_str()) == Some("refused") {
                                refused += 1;
                            }
                            let m = &pool.modules[top];
                            let name = format!("{}@{}.json", m.address.replace('/', "."), m.version);
                            fs::write(dir.join(name), canonical(&d) + "\n").unwrap();
                            count += 1;
                        }
                    }
                }
            }
            println!("{count} module sets dumped, {refused} refused");
        }
        Some("memory") => {
            // The memory of the compiled models: every pool of the root read,
            // checked, and linked, and kept; then one model handed to many
            // organisations with the same set, by reference.
            let root = Path::new(&args[2]);
            let before = rss_kib();
            let all: Vec<std::sync::Arc<link::Pool>> = pools(root).into_iter().filter_map(|(_, _, p)| p.ok()).map(std::sync::Arc::new).collect();
            let modules: usize = all.iter().map(|p| p.modules.len()).sum();
            let after = rss_kib();
            println!("{} pools, {} modules held: {} KiB more resident memory, {:.1} KiB a module", all.len(), modules, after - before, (after - before) as f64 / modules as f64);
            let organisations: Vec<std::sync::Arc<link::Pool>> = (0..100_000).map(|_| all[0].clone()).collect();
            let shared = rss_kib();
            println!("one model shared by {} organisations: {} KiB more", organisations.len(), shared - after);
        }
        Some("time") => {
            let root = Path::new(&args[2]);
            let rounds: usize = args.get(3).and_then(|r| r.parse().ok()).unwrap_or(20);
            let start = std::time::Instant::now();
            let mut sets = 0;
            for _ in 0..rounds {
                for (_, n, pool) in pools(root) {
                    if let Ok(pool) = pool {
                        for top in 0..n {
                            let _ = pool.dump(top);
                            sets += 1;
                        }
                    }
                }
            }
            let t = start.elapsed();
            println!("{sets} sets read, checked, linked, and dumped in {:.3} s: {:.3} ms a set", t.as_secs_f64(), t.as_secs_f64() * 1000.0 / sets as f64);
        }
        _ => {
            eprintln!("usage: compiler check <list> <out.json> | dump <root> <out> | time <root> [rounds]");
            std::process::exit(2);
        }
    }
}
