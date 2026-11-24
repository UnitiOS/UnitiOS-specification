//! Step 6 of the joint session (D-146): the heavy report through the
//! two-range cards, as the analytical copy was designed (D-117, path 3) —
//! the cards in DuckDB filtered by range, handed sorted per entity of the
//! report, computed by the evaluator in batches. Step 5's report read the
//! facts one entity at a time from the per-entity index instead.
//!
//!   core cards-build <data-dir>
//!       the facts' contents copied into DuckDB beside the cards (`fact_copy`),
//!       and who refers to whom (`ref_copy`): derived storage, built from the
//!       index. The cards of step 5 hold only the number of a fact.
//!
//!   core report-cards <cases-root> <case> <data-dir> <group> <property> <T> <R>...
//!       the report. Per R, once: the members of every policy — the entities
//!       whose fact of `group` in force names it — then the cards in force at
//!       (T, R) of the policies and their members, with their facts' contents,
//!       written ordered by policy into a work file beside the store (removed
//!       at the end). Threads take batches of policies from it and compute them
//!       with the evaluator; rules are never put into SQL. The properties
//!       handed are those the evaluator asked for in a first batch handed whole;
//!       any other is read from the index, and counted as falling back.
//!
//! Env: CORE_THREADS (4), CORE_BATCH (policies a batch, 250), CORE_DUCK_MB
//! (DuckDB's memory while it hands the cards, 1600), CORE_DUCK_READ_MB (while
//! the threads compute, 256), CORE_DUCK_THREADS (CORE_THREADS, at most 4),
//! CORE_NO_PROJECTION (every property handed), CORE_REPORT_LIMIT,
//! CORE_HAND_NOSORT (measuring only). Faults: 66 the valid range read one too
//! far; 67 a card closed in knowledge still read; 68 a member of a policy lost.

use crate::eval::Set;
use crate::json::{canonical, obj, J};
use crate::kernel::Kernel;
use crate::live::{AtCards, Live, RawFact};
use crate::store::Store;
use crate::value::*;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex};

type K<T> = Result<T, String>;

fn e<T: std::fmt::Display>(x: T) -> String {
    x.to_string()
}

fn env_n(k: &str) -> Option<usize> {
    std::env::var(k).ok().and_then(|x| x.parse::<usize>().ok())
}

fn duck(dir: &Path, threads: usize, mb: usize) -> K<duckdb::Connection> {
    let config = duckdb::Config::default()
        .threads(threads as i64)
        .map_err(e)?
        .max_memory(&format!("{mb}MB"))
        .map_err(e)?;
    let db = duckdb::Connection::open_with_flags(dir.join("cards.duckdb"), config).map_err(e)?;
    let tmp = dir.join("duck-tmp");
    let _ = std::fs::create_dir_all(&tmp);
    db.execute_batch(&format!("SET temp_directory = '{}'; SET preserve_insertion_order = false;", tmp.display())).map_err(e)?;
    Ok(db)
}

/// The facts' contents and who refers to whom, copied beside the cards.
pub fn build(dir: &Path) -> K<()> {
    let t0 = std::time::Instant::now();
    let sql = rusqlite::Connection::open_with_flags(dir.join("index.sqlite"), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(e)?;
    sql.execute_batch("PRAGMA cache_size=-262144; PRAGMA mmap_size=0;").map_err(e)?;
    let db = duck(dir, 4, 4096)?;
    let upto: i64 = db.query_row("SELECT actions FROM kept_upto", [], |r| r.get(0)).map_err(e)?;
    let actions: i64 = sql.query_row("SELECT count(*) FROM action", [], |r| r.get(0)).map_err(e)?;
    let cards: i64 = db.query_row("SELECT count(*) FROM card", [], |r| r.get(0)).map_err(e)?;
    eprintln!("the cards: {cards} rows, kept for {upto} actions of {actions}");
    if upto != actions {
        return Err(format!("the cards are kept for {upto} actions, the index holds {actions}: start the store once to keep them"));
    }
    db.execute_batch(
        "DROP TABLE IF EXISTS fact_copy; DROP TABLE IF EXISTS ref_copy;
         CREATE TABLE fact_copy(pos BIGINT, entity VARCHAR, prop VARCHAR, valid VARCHAR, action BIGINT, kind VARCHAR,
             target BIGINT, label VARCHAR, enc VARCHAR, recorded VARCHAR, recorded_us BIGINT);
         CREATE TABLE ref_copy(pos BIGINT, target VARCHAR);",
    )
    .map_err(e)?;
    let mut n = 0usize;
    {
        let mut app = db.appender("fact_copy").map_err(e)?;
        let mut q = sql
            .prepare(
                "SELECT f.pos, f.entity, f.prop, f.valid, f.action, f.kind, f.target, f.label, v.enc, a.recorded, a.recorded_us
                 FROM fact f JOIN value v ON v.ref = f.ref JOIN action a ON a.pos = f.action ORDER BY f.pos",
            )
            .map_err(e)?;
        let mut rows = q.query([]).map_err(e)?;
        while let Some(x) = rows.next().map_err(e)? {
            app.append_row(duckdb::params![
                x.get::<_, i64>(0).map_err(e)?,
                x.get::<_, String>(1).map_err(e)?,
                x.get::<_, String>(2).map_err(e)?,
                x.get::<_, String>(3).map_err(e)?,
                x.get::<_, i64>(4).map_err(e)?,
                x.get::<_, String>(5).map_err(e)?,
                x.get::<_, Option<i64>>(6).map_err(e)?,
                x.get::<_, Option<String>>(7).map_err(e)?,
                x.get::<_, String>(8).map_err(e)?,
                x.get::<_, String>(9).map_err(e)?,
                x.get::<_, i64>(10).map_err(e)?
            ])
            .map_err(e)?;
            n += 1;
            if n % 5_000_000 == 0 {
                eprintln!("  {n} facts copied, {:.0} s", t0.elapsed().as_secs_f64());
            }
        }
        app.flush().map_err(e)?;
    }
    let mut m = 0usize;
    {
        let mut app = db.appender("ref_copy").map_err(e)?;
        let mut q = sql.prepare("SELECT pos, target FROM refs").map_err(e)?;
        let mut rows = q.query([]).map_err(e)?;
        while let Some(x) = rows.next().map_err(e)? {
            app.append_row(duckdb::params![x.get::<_, i64>(0).map_err(e)?, x.get::<_, String>(1).map_err(e)?]).map_err(e)?;
            m += 1;
        }
        app.flush().map_err(e)?;
    }
    db.execute_batch("CHECKPOINT").map_err(e)?;
    eprintln!("built: {n} facts and {m} references copied beside the cards in {:.1} s", t0.elapsed().as_secs_f64());
    Ok(())
}

/// A card in force with its fact's contents, as the query hands it.
struct CardRow {
    i: usize,
    entity: String,
    prop: String,
    many: bool,
    fact: i64,
    vkey: i64,
    rkey: i64,
    refto: Option<String>,
}

/// The times put into a statement of several parts, which takes no parameters.
fn bind(sql: &str, t: i64, r: i64) -> String {
    // the members' table is made before; only the times are put in
    sql.replace("$1", &t.to_string()).replace("$2", &r.to_string())
}

fn clamp(x: i128) -> i64 {
    x.clamp(i64::MIN as i128, i64::MAX as i128 - 1) as i64
}

/// The rows of the policies from..upto, from the table handed for one R.
fn batch_rows(conn: &duckdb::Connection, from: usize, upto: usize) -> K<(Vec<CardRow>, HashMap<usize, RawFact>)> {
    let mut q = conn
        .prepare_cached(
            "SELECT i, entity, prop, many, fact, vkey, rkey, refto, valid, action, kind, target, label, enc, recorded
             FROM work.handed WHERE i >= ? AND i < ?",
        )
        .map_err(e)?;
    let mut rows = q.query(duckdb::params![from as i64, upto as i64]).map_err(e)?;
    let mut out = Vec::new();
    let mut raw = HashMap::new();
    while let Some(x) = rows.next().map_err(e)? {
        let row = CardRow {
            i: x.get::<_, i64>(0).map_err(e)? as usize,
            entity: x.get(1).map_err(e)?,
            prop: x.get(2).map_err(e)?,
            many: x.get(3).map_err(e)?,
            fact: x.get(4).map_err(e)?,
            vkey: x.get(5).map_err(e)?,
            rkey: x.get(6).map_err(e)?,
            refto: x.get(7).map_err(e)?,
        };
        if let std::collections::hash_map::Entry::Vacant(v) = raw.entry(row.fact as usize) {
            v.insert(RawFact {
                entity: row.entity.clone(),
                prop: row.prop.clone(),
                valid: x.get(8).map_err(e)?,
                action: x.get(9).map_err(e)?,
                kind: x.get(10).map_err(e)?,
                target: x.get(11).map_err(e)?,
                label: x.get(12).map_err(e)?,
                enc: x.get(13).map_err(e)?,
                recorded: x.get(14).map_err(e)?,
            });
        }
        out.push(row);
    }
    Ok((out, raw))
}

/// The cards of a batch arranged for the evaluator: per entity and property,
/// and who refers to each policy.
#[allow(clippy::too_many_arguments)]
fn arrange(
    live: &Live,
    rows: Vec<CardRow>,
    raw: HashMap<usize, RawFact>,
    t: i128,
    r: i128,
    group: &Rc<str>,
    redacted: Arc<HashSet<usize>>,
    projected: Option<HashSet<(Rc<str>, bool)>>,
) -> AtCards {
    let mut at = AtCards {
        t,
        r,
        group: group.clone(),
        entities: HashSet::new(),
        inforce: HashMap::new(),
        members: HashMap::new(),
        raw,
        made: Default::default(),
        redacted,
        projected,
        asked: Default::default(),
    };
    for g in &rows {
        let name = live.name(&g.entity);
        let p = live.text(&g.prop);
        at.entities.insert(name.clone());
        at.inforce.entry((name.clone(), p.clone(), g.many)).or_default().push((g.fact as usize, g.vkey, g.rkey));
        if !g.many && &p == group {
            if let Some(x) = &g.refto {
                let list = at.members.entry(live.name(x)).or_default();
                if !list.contains(&name) {
                    list.push(name.clone());
                }
            }
        }
    }
    for ((_, _, many), v) in at.inforce.iter_mut() {
        if *many {
            v.sort_by_key(|x| (x.1, x.2, x.0));
        } else {
            v.sort_by_key(|x| x.0);
        }
    }
    // the members in the order of their fact naming the policy
    for list in at.members.values_mut() {
        list.sort_by_key(|m| {
            at.inforce.get(&(m.clone(), group.clone(), false)).and_then(|v| v.iter().map(|x| x.0).min()).unwrap_or(usize::MAX)
        });
    }
    if fault(68) {
        if let Some(list) = at.members.values_mut().find(|l| l.len() > 1) {
            list.pop(); // a member lost
        }
    }
    at
}

/// The policies from..upto computed by the evaluator over the cards set in `live`.
#[allow(clippy::too_many_arguments)]
fn evaluate(live: &Rc<Live>, set: &Set, policies: &[String], from: usize, upto: usize, props: &[String], t: &str, r_text: &str) -> Vec<(usize, String)> {
    let zone_card = obj(vec![("zone", J::s("+07:00"))]);
    let view = Store::view(live, live.len(), live.latest.get());
    let mut run0 = crate::examples::Run::new(set, 0, &zone_card).expect("a run");
    let r = run0.to_instant(r_text).expect("R");
    let ev = crate::eval::Ev::new(set, &view, r);
    let mut answers = Vec::new();
    for (i, p) in policies.iter().enumerate().take(upto).skip(from) {
        for x in props {
            let q = obj(vec![("entity", J::s(p)), ("property", J::s(x)), ("T", J::s(t)), ("R", J::s(r_text))]);
            let q: &'static J = Box::leak(Box::new(q));
            let mut run = crate::examples::Run::new(set, 0, &zone_card).expect("a run");
            let answer = run.entity_named(p).and_then(|_| run.ask(&ev, q));
            answers.push((i, canonical(&crate::examples::neutral_result(&answer))));
        }
    }
    answers
}

#[allow(clippy::too_many_arguments)]
pub fn report(root: &Path, case: &str, dir: &Path, group: &str, prop: &str, t: &str, rs: &[String]) -> K<()> {
    // the evaluator reads the facts at (T, R); the kept timelines are not the source here
    std::env::set_var("CORE_NO_KEPT", "1");
    let pools = crate::pools(root);
    let (_, _, pool) = pools.into_iter().find(|(c, _, _)| c == case).ok_or(format!("no case {case}"))?;
    let pool = pool?;
    let set = Set::new(&pool, 0).map_err(|x| format!("{x:?}"))?;
    let zone_card = obj(vec![("zone", J::s("+07:00"))]);
    let run = crate::examples::Run::new(&set, 0, &zone_card).map_err(|x| format!("{x:?}"))?;
    let zone = run.zone;
    let t_us = crate::ops::instant_of(&parse_time(t).map_err(|x| format!("{x:?}"))?, zone).us;
    let r_us: Vec<i128> = rs.iter().map(|r| run.to_instant(r).map(|x| x.us).map_err(|x| format!("{x:?}"))).collect::<K<_>>()?;
    let threads = env_n("CORE_THREADS").unwrap_or(4).max(1);
    let batch = env_n("CORE_BATCH").unwrap_or(250).max(1);
    let t0 = std::time::Instant::now();
    let main_live = Rc::new(Live::new(Kernel::open_read(dir, zone, 64)?, zone)?);
    eprintln!("the store opened in {:.1} s", t0.elapsed().as_secs_f64());
    let t1 = std::time::Instant::now();
    let mut policies: Vec<String> = main_live.typed_starting('p');
    eprintln!("the policies listed in {:.2} s", t1.elapsed().as_secs_f64());
    if let Some(n) = env_n("CORE_REPORT_LIMIT") {
        policies.truncate(n);
    }
    let hand_mb = env_n("CORE_DUCK_MB").unwrap_or(1600);
    let read_mb = env_n("CORE_DUCK_READ_MB").unwrap_or(256);
    let db = duck(dir, env_n("CORE_DUCK_THREADS").unwrap_or(threads.min(4)), hand_mb)?;
    // the report's own tables, in a file of their own beside the store, made anew and removed at the end:
    // seen by every connection of the threads, and written out when memory is short
    let work = dir.join("report-work.duckdb");
    let _ = std::fs::remove_file(&work);
    let _ = std::fs::remove_file(dir.join("report-work.duckdb.wal"));
    db.execute_batch(&format!(
        "ATTACH '{}' AS work; CREATE OR REPLACE TEMP TABLE wanted0(policy VARCHAR, i BIGINT)",
        work.display()
    ))
    .map_err(e)?;
    {
        let mut app = db.appender("wanted0").map_err(e)?;
        for (i, p) in policies.iter().enumerate() {
            app.append_row(duckdb::params![p.as_str(), i as i64]).map_err(e)?;
        }
        app.flush().map_err(e)?;
    }
    db.execute_batch(
        "CREATE OR REPLACE TABLE work.wanted AS SELECT * FROM wanted0;
         CREATE OR REPLACE TABLE work.projection(prop VARCHAR, many BOOLEAN);",
    )
    .map_err(e)?;
    let (valid_cmp, known_cmp) = (if fault(66) { "<=" } else { "<" }, if fault(67) { "OR TRUE" } else { "" });
    let range = format!("valid_from <= $1 AND $1 {valid_cmp} valid_until AND known_from <= $2 AND ($2 < known_until {known_cmp})");
    // per R, once: the members of every policy — the entities whose fact of the group in force names it
    let members_sql = format!(
        "CREATE OR REPLACE TABLE work.members AS
         SELECT c.entity, w.i FROM card c JOIN ref_copy rc ON rc.pos = c.fact JOIN work.wanted w ON w.policy = rc.target
         WHERE c.prop = $3 AND NOT c.many AND {range}"
    );
    // per R, once: the cards in force of the policies and their members, with their facts' contents, in the
    // order of the policies; the properties the evaluator asked for in the first batch, or all of them for it
    let group_sql = group.replace('\'', "''");
    // CORE_HAND_NOSORT: for measuring only — the contents joined without the order (each batch then reads all)
    let order = if std::env::var("CORE_HAND_NOSORT").is_ok() { "" } else { "ORDER BY h.i" };
    let handed_sql = |probe: bool| {
        let (limit, only) = if probe {
            (format!("WHERE i < {batch}"), String::new())
        } else {
            (String::new(), "AND EXISTS (SELECT 1 FROM work.projection p WHERE p.prop = c.prop AND p.many = c.many)".to_string())
        };
        // in two steps, so that each join builds on the smaller side: the cards in force first, then their contents
        format!(
            "CREATE OR REPLACE TABLE work.inforce AS
             WITH e AS (SELECT * FROM (SELECT entity, i FROM work.members UNION ALL SELECT policy AS entity, i FROM work.wanted) {limit})
             SELECT e.i, c.entity, c.prop, c.many, c.fact, c.vkey, c.rkey
             FROM e JOIN card c ON c.entity = e.entity
             WHERE {range} {only};
             CREATE OR REPLACE TABLE work.handed AS
             SELECT h.i, h.entity, h.prop, h.many, h.fact, h.vkey, h.rkey,
                    CASE WHEN h.prop = '{group_sql}' AND NOT h.many THEN rc.target END AS refto,
                    f.valid, f.action, f.kind, f.target, f.label, f.enc, f.recorded
             FROM work.inforce h JOIN fact_copy f ON f.pos = h.fact
             LEFT JOIN ref_copy rc ON rc.pos = h.fact
             {order};
             DROP TABLE work.inforce;"
        )
    };
    // the facts redacted as known at each R: one small query each, its time added to the pass
    let mut redactions: Vec<(Arc<HashSet<usize>>, f64)> = Vec::new();
    for r in &r_us {
        let t1 = std::time::Instant::now();
        let mut q = db
            .prepare("SELECT target FROM fact_copy WHERE kind = 'redaction' AND target IS NOT NULL AND recorded_us <= ?")
            .map_err(e)?;
        let mut rows = q.query(duckdb::params![clamp(*r)]).map_err(e)?;
        let mut set = HashSet::new();
        while let Some(x) = rows.next().map_err(e)? {
            set.insert(x.get::<_, i64>(0).map_err(e)? as usize);
        }
        redactions.push((Arc::new(set), t1.elapsed().as_secs_f64()));
    }
    let props: Vec<String> = prop.split(',').map(|x| x.to_string()).collect();
    let group_main: Rc<str> = main_live.text(group);
    let learn = std::env::var("CORE_NO_PROJECTION").is_err();
    let next: Vec<AtomicUsize> = rs.iter().map(|_| AtomicUsize::new(0)).collect();
    let projection: Mutex<Option<HashSet<(String, bool)>>> = Mutex::new(None);
    let barrier = Barrier::new(threads + 1);
    let mut times: Vec<(f64, f64, usize)> = Vec::new(); // the pass, the handing, rows handed
    let mut failed: Option<String> = None;
    type Out = (Vec<Vec<(usize, String)>>, String, Option<String>);
    let outs: Vec<Out> = std::thread::scope(|sc| {
        let handles: Vec<_> = (0..threads)
            .map(|k| {
                let (policies, props, barrier, redactions, next, r_us, projection) =
                    (&policies, &props, &barrier, &redactions, &next, &r_us, &projection);
                let conn = db.try_clone();
                sc.spawn(move || -> Out {
                    let prepared = (|| -> K<_> {
                        let conn = conn.map_err(e)?;
                        let pools = crate::pools(root);
                        let (_, _, pool) = pools.into_iter().find(|(c, _, _)| c == case).ok_or(format!("no case {case}"))?;
                        let pool = pool?;
                        let kernel = Kernel::open_read(dir, zone, env_n("CORE_READ_CACHE_MB").unwrap_or(64) as i64)?;
                        let live = Rc::new(Live::new(kernel, zone)?);
                        Ok((conn, pool, live))
                    })();
                    let (conn, pool, live) = match prepared {
                        Ok(x) => x,
                        Err(x) => {
                            eprintln!("thread {k}: {x}");
                            for _ in 0..r_us.len() {
                                barrier.wait();
                                barrier.wait();
                            }
                            return (vec![], format!("thread {k}: {x}"), Some(x));
                        }
                    };
                    let set = Set::new(&pool, 0).expect("the model");
                    let group_rc: Rc<str> = live.text(group);
                    let mut per_pass = Vec::new();
                    let mut done = 0usize;
                    let mut error: Option<String> = None;
                    let (mut query_s, mut eval_s) = (0.0f64, 0.0f64);
                    for (j, r_text) in rs.iter().enumerate() {
                        barrier.wait();
                        let projected: Option<HashSet<(Rc<str>, bool)>> = projection
                            .lock()
                            .unwrap()
                            .as_ref()
                            .map(|p| p.iter().map(|(a, b)| (live.text(a), *b)).collect());
                        let mut answers = Vec::new();
                        while error.is_none() {
                            let from = next[j].fetch_add(batch, Ordering::SeqCst);
                            if from >= policies.len() {
                                break;
                            }
                            let upto = (from + batch).min(policies.len());
                            let tq = std::time::Instant::now();
                            let (rows, raw) = match batch_rows(&conn, from, upto) {
                                Ok(x) => x,
                                Err(x) => {
                                    error = Some(x);
                                    break;
                                }
                            };
                            let at = arrange(&live, rows, raw, t_us, r_us[j], &group_rc, redactions[j].0.clone(), projected.clone());
                            *live.at_cards.borrow_mut() = Some(at);
                            query_s += tq.elapsed().as_secs_f64();
                            let te = std::time::Instant::now();
                            answers.extend(evaluate(&live, &set, policies, from, upto, props, t, r_text));
                            done += upto - from;
                            *live.at_cards.borrow_mut() = None;
                            eval_s += te.elapsed().as_secs_f64();
                        }
                        barrier.wait();
                        per_pass.push(answers);
                    }
                    let stats = format!(
                        "thread {k}: {done} policies; cards read and arranged in {query_s:.2} s, computed in {eval_s:.2} s; {:?}",
                        live.stats.borrow()
                    );
                    (per_pass, stats, error)
                })
            })
            .collect();
        for j in 0..rs.len() {
            let t1 = std::time::Instant::now();
            let mut rows = 0usize;
            let mut handing = 0.0;
            if failed.is_none() {
                let made = (|| -> K<()> {
                    // DuckDB has the memory while it hands; the threads, while they compute
                    db.execute_batch(&format!("SET memory_limit = '{hand_mb}MB'")).map_err(e)?;
                    let params = duckdb::params![t_us as i64, clamp(r_us[j]), group];
                    db.execute(&members_sql, params).map_err(e)?;
                    let mut first = projection.lock().unwrap().is_none() && learn;
                    if first {
                        // the first batch handed whole, to learn what the evaluator asks for
                        db.execute_batch(&bind(&handed_sql(true), t_us as i64, clamp(r_us[j]))).map_err(e)?;
                        let (r, raw) = batch_rows(&db, 0, batch)?;
                        let at = arrange(&main_live, r, raw, t_us, r_us[j], &group_main, redactions[j].0.clone(), None);
                        *main_live.at_cards.borrow_mut() = Some(at);
                        evaluate(&main_live, &set, &policies, 0, batch.min(policies.len()), &props, t, &rs[j]);
                        let at = main_live.at_cards.borrow_mut().take().expect("the probe's cards");
                        let mut asked: HashSet<(String, bool)> = at.asked.into_inner().into_iter().map(|(p, m)| (p.to_string(), m)).collect();
                        asked.insert((group.to_string(), false));
                        db.execute_batch("DELETE FROM work.projection").map_err(e)?;
                        for (p, m) in &asked {
                            db.execute("INSERT INTO work.projection VALUES (?, ?)", duckdb::params![p, *m]).map_err(e)?;
                        }
                        *projection.lock().unwrap() = Some(asked);
                        first = false;
                    }
                    if !learn && projection.lock().unwrap().is_none() {
                        db.execute_batch(&bind(&handed_sql(true).replace(&format!("WHERE i < {batch}"), ""), t_us as i64, clamp(r_us[j]))).map_err(e)?;
                    } else if !first {
                        let mut parts = Vec::new();
                        for part in bind(&handed_sql(false), t_us as i64, clamp(r_us[j])).split(';').filter(|x| !x.trim().is_empty()) {
                            let tp = std::time::Instant::now();
                            db.execute_batch(part).map_err(e)?;
                            parts.push(format!("{:.1}", tp.elapsed().as_secs_f64()));
                        }
                        eprintln!("  handing at R {}: the cards in force, their contents, dropped: {} s", rs[j], parts.join(" / "));
                    }
                    rows = db.query_row("SELECT count(*) FROM work.handed", [], |r| r.get::<_, i64>(0)).map_err(e)? as usize;
                    db.execute_batch(&format!("SET memory_limit = '{read_mb}MB'")).map_err(e)?;
                    Ok(())
                })();
                handing = t1.elapsed().as_secs_f64();
                if let Err(x) = made {
                    failed = Some(x);
                }
            }
            if failed.is_some() {
                next[j].store(policies.len(), Ordering::SeqCst);
            }
            barrier.wait();
            barrier.wait();
            times.push((t1.elapsed().as_secs_f64() + redactions[j].1, handing, rows));
        }
        handles.into_iter().map(|h| h.join().expect("a thread of the report")).collect()
    });
    let _ = db.execute_batch("DETACH work");
    let _ = std::fs::remove_file(&work);
    let _ = std::fs::remove_file(dir.join("report-work.duckdb.wal"));
    if let Some(x) = failed.or_else(|| outs.iter().find_map(|o| o.2.clone())) {
        return Err(x);
    }
    for (j, r_text) in rs.iter().enumerate() {
        let mut all: Vec<&(usize, String)> = outs.iter().filter_map(|o| o.0.get(j)).flatten().collect();
        all.sort_by_key(|x| x.0);
        let answered = all.iter().filter(|x| x.1.starts_with("{\"value\"")).count();
        let mut print = std::collections::hash_map::DefaultHasher::new();
        for x in &all {
            std::hash::Hash::hash(&x.1, &mut print);
        }
        eprintln!(
            "report (cards): {prop} of {} policies at T {t}, as known at {r_text}, {threads} threads: {:.2} s, of it {:.2} s handing {} cards in force; {} redacted; {answered} answers, {} not; fingerprint {:016x}",
            policies.len(),
            times[j].0,
            times[j].1,
            times[j].2,
            redactions[j].0.len(),
            all.len() - answered,
            std::hash::Hasher::finish(&print)
        );
    }
    if let Some(p) = projection.lock().unwrap().as_ref() {
        let mut v: Vec<String> = p.iter().map(|(a, b)| format!("{a}{}", if *b { "*" } else { "" })).collect();
        v.sort();
        eprintln!("  handed: {}", v.join(", "));
    }
    for o in &outs {
        eprintln!("  {}", o.1);
    }
    Ok(())
}

/// A look into the cards, for checking: one SQL, its rows printed.
pub fn look(dir: &Path, sql: &str) -> K<()> {
    let db = duck(dir, 4, 4096)?;
    let mut q = db.prepare(sql).map_err(e)?;
    let mut rows = q.query([]).map_err(e)?;
    while let Some(x) = rows.next().map_err(e)? {
        let n = x.as_ref().column_count();
        let v: Vec<String> = (0..n).map(|i| format!("{:?}", x.get::<_, duckdb::types::Value>(i).unwrap())).collect();
        println!("{}", v.join(" | "));
    }
    Ok(())
}
