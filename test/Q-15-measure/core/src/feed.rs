//! Filling the store that runs on (step 5, stage 5.3): a file of actions,
//! one call of a kind of action per line, each through the path of
//! writing — the call turned into facts, the write gate, the single writer
//! in groups. A filling stops and goes on later where it stopped (D-124).
//!
//!   core feed <cases-root> <case> <actions> <data-dir> [--to N] [--group G] [--sync FULL|NORMAL] [--every K]

use crate::actions::{actor_of, expand_on, facts_of, parts};
use crate::eval::Set;
use crate::gate::{check, neutral_rejections};
use crate::json::{canonical, obj, parse, J};
use crate::kernel::Kernel;
use crate::live::Live;
use crate::model::Kind;
use crate::store::{Action, Store};
use crate::value::*;
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::rc::Rc;
use std::time::Instant as Clock;

pub struct Options {
    pub to: usize,
    pub group: usize,
    pub sync: String,
    pub every: usize,
    pub cache_mb: i64,
    pub no_cards: bool,
}

fn rss_mb() -> u64 {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("VmRSS:")).and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok()))
        .unwrap_or(0)
        / 1024
}

/// The time of one action through the path of writing, in microseconds.
pub struct Timing {
    pub seq: usize,
    pub us: u64,
}

pub fn feed(root: &Path, case: &str, file: &Path, dir: &Path, o: &Options) -> Result<(), String> {
    let pools = crate::pools(root);
    let (_, _, pool) = pools.into_iter().find(|(c, _, _)| c == case).ok_or(format!("no case {case}"))?;
    let pool = pool?;
    let set = Set::new(&pool, 0).map_err(|e| format!("{e:?}"))?;
    let zone_card = obj(vec![("zone", J::s("+07:00"))]);
    let zone = crate::examples::Run::new(&set, 0, &zone_card).map_err(|e| format!("{e:?}"))?.zone;
    let sync: &str = if o.sync == "NORMAL" { "NORMAL" } else { "FULL" };
    let kernel = Kernel::open(dir, zone, sync, o.cache_mb)?;
    let mut live = Live::new(kernel, zone)?;
    if !o.no_cards {
        live.cards = Some(crate::live::Cards::open(dir)?);
    }
    let live = Rc::new(live);
    let progress = dir.join("progress");
    let done: usize = fs::read_to_string(&progress).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    if done > 0 {
        eprintln!("going on after line {done}: who read what starts empty (stage 5.3 does not keep it between runs)");
    }
    let mut rejected_log = OpenOptions::new().create(true).append(true).open(dir.join("rejected.jsonl")).map_err(|e| e.to_string())?;
    let mut times = OpenOptions::new().create(true).append(true).open(dir.join("times.tsv")).map_err(|e| e.to_string())?;
    let mut kinds: HashMap<String, &J> = HashMap::new();
    for (i, it) in pool.modules[0].content.iter().enumerate() {
        if it.kind == Kind::System("action_kind".into()) {
            kinds.insert(it.name.clone(), &pool.modules[0].content[i].card);
        }
    }
    let reader = BufReader::with_capacity(1 << 20, fs::File::open(file).map_err(|e| e.to_string())?);
    let began = Clock::now();
    let mut window = Clock::now();
    let (mut n, mut accepted, mut rejected, mut misfit) = (done, 0usize, 0usize, 0usize);
    let mut in_group = 0usize;
    let mut slowest: Vec<(u64, usize, String)> = Vec::new();
    for line in reader.lines().skip(done) {
        if n >= o.to {
            break;
        }
        let line = line.map_err(|e| e.to_string())?;
        n += 1;
        let t0 = Clock::now();
        let d = parse(&line)?;
        let call = d.get("call").ok_or("a line without its call")?;
        let kind_name = call.get("action_kind").and_then(|k| k.as_str()).unwrap_or("");
        let kind = *kinds.get(kind_name).ok_or(format!("line {n}: no kind of action {kind_name}"))?;
        let mut run = crate::examples::Run::new(&set, 0, &zone_card).map_err(|e| format!("{e:?}"))?;
        let all = Store::view(&live, live.len(), live.latest.get());
        let (_, stored, wrong) = expand_on(&mut run, kind, call, Some(&all)).map_err(|e| format!("line {n}: {e:?}"))?;
        if !wrong.is_empty() {
            misfit += 1;
            writeln!(rejected_log, "{}", canonical(&obj(vec![("seq", J::Int(n as i64)), ("does_not_fit", J::Arr(wrong.iter().map(|w| J::s(w)).collect()))])))
                .map_err(|e| e.to_string())?;
            continue;
        }
        let recorded = run.to_instant(call.get("recorded").and_then(|r| r.as_str()).unwrap_or("")).map_err(|e| format!("{e:?}"))?;
        let (actor, approver) = actor_of(&mut run, call).map_err(|e| format!("{e:?}"))?;
        let n_before = live.len();
        let mut facts = facts_of(&mut run, &stored, recorded, live.actions(), n_before).map_err(|e| format!("line {n}: {e:?}"))?;
        for f in facts.iter_mut() {
            f.entity = live.name(&f.entity);
            if let Value::Entity(x) = &f.value {
                f.value = Value::Entity(live.name(x));
            }
        }
        live.stage(facts);
        let p = parts(&mut run, call, actor.clone(), approver.clone()).map_err(|e| format!("{e:?}"))?;
        let latest = live.latest.get();
        let before = Store::view(&live, n_before, latest);
        let after = Store::view(&live, live.len(), latest.max(recorded.us));
        let action = Action { recorded, actor, approver };
        let r = check(&set, &before, &after, n_before, &action, p).map_err(|e| format!("line {n}: {e:?}"))?;
        drop((before, after, all));
        if r.is_empty() {
            live.accept(action, n_before);
            accepted += 1;
            in_group += 1;
        } else {
            live.unstage(n_before);
            rejected += 1;
            writeln!(rejected_log, "{}", canonical(&obj(vec![("seq", J::Int(n as i64)), ("rejections", neutral_rejections(&r))])))
                .map_err(|e| e.to_string())?;
        }
        if in_group >= o.group {
            live.write_group()?;
            in_group = 0;
            fs::write(&progress, n.to_string()).map_err(|e| e.to_string())?;
        }
        let us = t0.elapsed().as_micros() as u64;
        writeln!(times, "{n}\t{kind_name}\t{us}").map_err(|e| e.to_string())?;
        if slowest.len() < 20 || us > slowest.last().unwrap().0 {
            slowest.push((us, n, kind_name.to_string()));
            slowest.sort_by(|a, b| b.0.cmp(&a.0));
            slowest.truncate(20);
        }
        if n % o.every == 0 {
            let secs = window.elapsed().as_secs_f64();
            window = Clock::now();
            let (f, p, w, rd) = live.cache_sizes();
            eprintln!(
                "{n} actions; {:.0} a second in the last {}; {accepted} accepted, {rejected} rejected, {misfit} do not fit; {:.0} s in all; {} MB; caches: facts {f}, pairs {p}, referring {w}, read by {rd}; {:?}",
                o.every as f64 / secs,
                o.every,
                began.elapsed().as_secs_f64(),
                rss_mb(),
                live.stats.borrow()
            );
        }
    }
    live.write_group()?;
    fs::write(&progress, n.to_string()).map_err(|e| e.to_string())?;
    let r = crate::kernel::take_report();
    eprintln!(
        "done: line {n}; {accepted} accepted, {rejected} rejected, {misfit} do not fit, in {:.0} s; the slowest: {:?}; differences: {:?}",
        began.elapsed().as_secs_f64(),
        &slowest[..slowest.len().min(10)],
        r.differ
    );
    Ok(())
}

/// Questions asked of a filled store (rung 2 of the judge): one per line,
/// `{"id", "entity", "property", "T", "R"}`; one answer per line, in the
/// neutral form of the examples, with the time it took.
///
///   core ask <cases-root> <case> <data-dir> <questions> <answers>
pub fn ask(root: &Path, case: &str, dir: &Path, questions: &Path, answers: &Path) -> Result<(), String> {
    let pools = crate::pools(root);
    let (_, _, pool) = pools.into_iter().find(|(c, _, _)| c == case).ok_or(format!("no case {case}"))?;
    let pool = pool?;
    let set = Set::new(&pool, 0).map_err(|e| format!("{e:?}"))?;
    let zone_card = obj(vec![("zone", J::s("+07:00"))]);
    let zone = crate::examples::Run::new(&set, 0, &zone_card).map_err(|e| format!("{e:?}"))?.zone;
    let kernel = Kernel::open(dir, zone, "FULL", 1024)?;
    let live = Rc::new(Live::new(kernel, zone)?);
    let mut out = fs::File::create(answers).map_err(|e| e.to_string())?;
    let text = fs::read_to_string(questions).map_err(|e| e.to_string())?;
    let parsed: Vec<J> = text.lines().filter(|l| !l.is_empty()).map(parse).collect::<Result<_, _>>()?;
    for q in &parsed {
        let mut run = crate::examples::Run::new(&set, 0, &zone_card).map_err(|e| format!("{e:?}"))?;
        let t0 = Clock::now();
        let entity = q.get("entity").and_then(|x| x.as_str()).unwrap_or("");
        let result = (|| {
            run.entity_named(entity)?;
            let r = run.to_instant(q.get("R").and_then(|x| x.as_str()).unwrap_or(""))?;
            let view = Store::view(&live, live.len(), live.latest.get());
            let ev = crate::eval::Ev::new(&set, &view, r);
            run.ask(&ev, q)
        })();
        let us = t0.elapsed().as_micros() as i64;
        let line = crate::examples::neutral_result(&result)
            .with("id", q.get("id").cloned().unwrap_or(J::Null))
            .with("us", J::Int(us));
        writeln!(out, "{}", canonical(&line)).map_err(|e| e.to_string())?;
    }
    let r = crate::kernel::take_report();
    eprintln!("{} questions; kept values used {}; differences: {:?}", parsed.len(), r.kept, r.differ);
    Ok(())
}
