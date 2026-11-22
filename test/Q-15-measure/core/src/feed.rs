//! Filling the store that runs on (step 5, stage 5.3): a file of actions,
//! one call of a kind of action per line, each through the path of
//! writing — the call turned into facts, the write gate, the single writer
//! in groups. A filling stops and goes on later where it stopped (D-124).
//!
//!   core feed <cases-root> <case> <actions> <data-dir> [--to N] [--group G] [--sync TRUTH|FULL|NORMAL] [--every K]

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
    let mode: &str = match o.sync.as_str() {
        "FULL" => "FULL",
        "NORMAL" => "NORMAL",
        _ => "TRUTH",
    };
    let mut kernel = Kernel::open(dir, zone, mode, o.cache_mb)?;
    // How far the filling came: the lines read and the actions written, for
    // the last group written and the one being written (stage 5.4). A group
    // the journal holds in part was never waited for: dropped whole.
    let progress = dir.join("progress");
    let (done, done_actions, next, next_actions) = read_progress(&progress, kernel.actions);
    let done = if kernel.actions == next_actions {
        next
    } else if kernel.actions >= done_actions && kernel.actions < next_actions {
        if kernel.actions > done_actions && !crate::value::fault(61) {
            kernel.truncate_to(done_actions)?;
        }
        done
    } else {
        return Err(format!(
            "the journal holds {} actions; the filling wrote {done_actions} after line {done}, and was writing {next_actions} after line {next}",
            kernel.actions
        ));
    };
    let mut live = Live::new(kernel, zone)?;
    if !o.no_cards {
        let every = if mode == "TRUTH" { 64 } else { 1 };
        live.cards = Some(crate::live::Cards::open(dir, every, live.actions())?);
        let n = live.recover_cards()?;
        if n > 0 {
            eprintln!("settled: the cards of {n} actions kept again from the index");
        }
    }
    let live = Rc::new(live);
    if done > 0 {
        eprintln!("going on after line {done}: who read what starts empty (not kept between runs)");
        keep_lines_upto(&dir.join("rejected.jsonl"), done, |l| {
            // the reader of JSON refuses numbers: the line number read as text
            let at = l.rfind("\"seq\":")? + 6;
            l[at..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok()
        })?;
        keep_lines_upto(&dir.join("times.tsv"), done, |l| l.split('\t').next().and_then(|x| x.parse().ok()))?;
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
    let mut last = (done, live.actions());
    let mut in_group = 0usize;
    let mut slowest: Vec<(u64, usize, String)> = Vec::new();
    for line in reader.lines().skip(done) {
        if n >= o.to {
            break;
        }
        let line = line.map_err(|e| e.to_string())?;
        n += 1;
        let t0 = Clock::now();
        let kept_before = crate::agg::spent();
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
        let t_check = Clock::now();
        let r = check(&set, &before, &after, n_before, &action, p).map_err(|e| format!("line {n}: {e:?}"))?;
        let check_us = t_check.elapsed().as_micros() as u64;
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
        let mut write_us = 0u64;
        let cards_before = live.stats.borrow().cards_ns;
        if in_group >= o.group {
            write_progress(&progress, last, (n, live.actions()))?;
            let t_write = Clock::now();
            live.write_group()?;
            write_us = t_write.elapsed().as_micros() as u64;
            in_group = 0;
            last = (n, live.actions());
            write_progress(&progress, last, last)?;
        }
        let us = t0.elapsed().as_micros() as u64;
        // the parts of the time: the gate's check, the kept values (built,
        // the difference, applied), the group written, of it the cards
        let kept = crate::agg::spent();
        let kept_us = |i: usize| (kept[i] - kept_before[i]) / 1000;
        let cards_us = (live.stats.borrow().cards_ns - cards_before) / 1000;
        writeln!(
            times,
            "{n}\t{kind_name}\t{us}\t{check_us}\t{}\t{}\t{}\t{write_us}\t{cards_us}",
            kept_us(0),
            kept_us(1),
            kept_us(2)
        )
        .map_err(|e| e.to_string())?;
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
    write_progress(&progress, last, (n, live.actions()))?;
    live.write_group()?;
    write_progress(&progress, (n, live.actions()), (n, live.actions()))?;
    if let Some(c) = &live.cards {
        c.flush()?;
    }
    let r = crate::kernel::take_report();
    eprintln!(
        "done: line {n}; {accepted} accepted, {rejected} rejected, {misfit} do not fit, in {:.0} s; the slowest: {:?}; differences: {:?}",
        began.elapsed().as_secs_f64(),
        &slowest[..slowest.len().min(10)],
        r.differ
    );
    Ok(())
}

/// The progress of a filling: `line actions line actions` — the last group
/// written, and the one being written. Written whole by a rename; not
/// waited for, so it serves a stop of the process, not of the machine
/// (stage 5.4). An older progress holds the line alone.
fn read_progress(path: &Path, actions: usize) -> (usize, usize, usize, usize) {
    let text = fs::read_to_string(path).unwrap_or_default();
    let x: Vec<usize> = text.split_whitespace().filter_map(|w| w.parse().ok()).collect();
    match x.as_slice() {
        [a, b, c, d] => (*a, *b, *c, *d),
        [a] => (*a, actions, *a, actions),
        _ => (0, 0, 0, 0),
    }
}

fn write_progress(path: &Path, done: (usize, usize), next: (usize, usize)) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, format!("{} {} {} {}\n", done.0, done.1, next.0, next.1)).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/// The lines of a log of the filling kept up to line `n` of the actions:
/// those after were written by a run stopped before its group was stored.
fn keep_lines_upto(path: &Path, n: usize, seq: impl Fn(&str) -> Option<usize>) -> Result<(), String> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return Ok(()),
    };
    let kept: String = text.split_inclusive('\n').filter(|l| l.ends_with('\n') && seq(l.trim_end()).map(|s| s <= n).unwrap_or(false)).collect();
    if kept.len() != text.len() {
        fs::write(path, kept).map_err(|e| e.to_string())?;
    }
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

/// A heavy report (stage 5.4): one property of every policy at a valid time
/// T, as known at each recorded time R given, timed whole. The policies are
/// the entities the generator names `p…`. Each R is asked twice, to show the
/// cost when the caches are cold and when they are warm.
///
/// Tuned in stage 5.4: who refers to a policy is read in bulk (`Live::bulk`),
/// and the policies are shared among threads (CORE_THREADS, 4 by default —
/// the cores of Nusantara's machine), each with its own reading connection
/// and caches. The answers are put back in the order of the policies; their
/// fingerprint is the same however many threads.
///
///   core report <cases-root> <case> <data-dir> <property> <T> <R>...
pub fn report(root: &Path, case: &str, dir: &Path, prop: &str, t: &str, rs: &[String]) -> Result<(), String> {
    let pools = crate::pools(root);
    let (_, _, pool) = pools.into_iter().find(|(c, _, _)| c == case).ok_or(format!("no case {case}"))?;
    let pool = pool?;
    let set = Set::new(&pool, 0).map_err(|e| format!("{e:?}"))?;
    let zone_card = obj(vec![("zone", J::s("+07:00"))]);
    let zone = crate::examples::Run::new(&set, 0, &zone_card).map_err(|e| format!("{e:?}"))?.zone;
    let env_n = |k: &str| std::env::var(k).ok().and_then(|x| x.parse::<usize>().ok());
    let threads = env_n("CORE_THREADS").unwrap_or(4).max(1);
    let t0 = Clock::now();
    let mut policies: Vec<String> = {
        let kernel = Kernel::open(dir, zone, "FULL", 256)?;
        eprintln!("the store opened in {:.1} s", t0.elapsed().as_secs_f64());
        let t1 = Clock::now();
        let live = Live::new(kernel, zone)?;
        let out = live.typed_starting('p');
        eprintln!("the policies listed in {:.2} s", t1.elapsed().as_secs_f64());
        out
    };
    if let Some(n) = env_n("CORE_REPORT_LIMIT") {
        policies.truncate(n);
    }
    // CORE_NO_WARM (stage 5.5): each time asked once, the process started fresh
    let kinds: &[&str] = if std::env::var("CORE_NO_WARM").is_ok() { &["cold"] } else { &["cold", "warm"] };
    let passes: Vec<(String, &str)> = rs.iter().flat_map(|r| kinds.iter().map(move |p| (r.clone(), *p))).collect();
    let barrier = std::sync::Barrier::new(threads + 1);
    // per thread: per pass, the answers (place, text); and its counts
    type Out = (Vec<Vec<(usize, String)>>, String);
    let mut times: Vec<f64> = Vec::new();
    let outs: Vec<Out> = std::thread::scope(|sc| {
        let handles: Vec<_> = (0..threads)
            .map(|k| {
                let (policies, passes, barrier) = (&policies, &passes, &barrier);
                sc.spawn(move || -> Out {
                    let prepared = (|| -> Result<_, String> {
                        let pools = crate::pools(root);
                        let (_, _, pool) = pools.into_iter().find(|(c, _, _)| c == case).ok_or(format!("no case {case}"))?;
                        let pool = pool?;
                        let kernel = Kernel::open_read(dir, zone, env_n("CORE_READ_CACHE_MB").unwrap_or(512) as i64)?;
                        let live = Rc::new(Live::new(kernel, zone)?);
                        live.bulk.set(std::env::var("CORE_NO_BULK").is_err());
                        let n = env_n("CORE_CACHE_FACTS").unwrap_or(8_000_000);
                        live.cache_facts.set(n);
                        live.cache_lists.set(n);
                        live.aggs.limit.set(env_n("CORE_CACHE_KEPT").unwrap_or(0));
                        Ok((pool, live))
                    })();
                    let mut per_pass = Vec::new();
                    let (pool, live) = match prepared {
                        Ok(x) => x,
                        Err(e) => {
                            for _ in passes {
                                barrier.wait();
                                barrier.wait();
                            }
                            return (vec![], format!("thread {k}: {e}"));
                        }
                    };
                    let set = Set::new(&pool, 0).expect("the model");
                    let zone_card = obj(vec![("zone", J::s("+07:00"))]);
                    let mine: Vec<(usize, Rc<str>)> =
                        policies.iter().enumerate().filter(|(i, _)| i % threads == k).map(|(i, p)| (i, live.name(p))).collect();
                    for (r_text, _) in passes {
                        let questions: Vec<Vec<J>> = mine
                            .iter()
                            .map(|(_, p)| {
                                prop.split(',').map(|x| obj(vec![("entity", J::s(p)), ("property", J::s(x)), ("T", J::s(t)), ("R", J::s(r_text))])).collect()
                            })
                            .collect();
                        barrier.wait();
                        let mut answers = Vec::with_capacity(mine.len());
                        let mut run = crate::examples::Run::new(&set, 0, &zone_card).expect("a run");
                        let r = run.to_instant(r_text).expect("R");
                        let view = Store::view(&live, live.len(), live.latest.get());
                        let ev = crate::eval::Ev::new(&set, &view, r);
                        for ((i, p), qs) in mine.iter().zip(&questions) {
                            for q in qs {
                                let mut run = crate::examples::Run::new(&set, 0, &zone_card).expect("a run");
                                let answer = run.entity_named(p).and_then(|_| run.ask(&ev, q));
                                answers.push((*i, canonical(&crate::examples::neutral_result(&answer))));
                            }
                        }
                        barrier.wait();
                        per_pass.push(answers);
                    }
                    let stats = format!("thread {k}: {} policies; {:?}", mine.len(), live.stats.borrow());
                    (per_pass, stats)
                })
            })
            .collect();
        for _ in &passes {
            barrier.wait();
            let t1 = Clock::now();
            barrier.wait();
            times.push(t1.elapsed().as_secs_f64());
        }
        handles.into_iter().map(|h| h.join().expect("a thread of the report")).collect()
    });
    for (j, (r_text, pass)) in passes.iter().enumerate() {
        let mut all: Vec<&(usize, String)> = outs.iter().filter_map(|o| o.0.get(j)).flatten().collect();
        all.sort_by_key(|x| x.0); // stable: the properties of a policy stay in their order
        let answered = all.iter().filter(|x| x.1.starts_with("{\"value\"")).count();
        let mut print = std::collections::hash_map::DefaultHasher::new();
        for x in &all {
            std::hash::Hash::hash(&x.1, &mut print);
        }
        eprintln!(
            "report: {prop} of {} policies at T {t}, as known at {r_text}, {pass}, {threads} threads: {:.2} s; {answered} answers, {} not; fingerprint {:016x}",
            policies.len(),
            times[j],
            all.len() - answered,
            std::hash::Hasher::finish(&print)
        );
    }
    for o in &outs {
        eprintln!("  {}", o.1);
    }
    Ok(())
}
