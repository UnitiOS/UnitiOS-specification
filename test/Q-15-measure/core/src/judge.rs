//! The judge of a filled store (step 5, stage 5.3), over all its data.
//!
//! Rung 3 — the fast paths against the slow path. Per property of an
//! entity, in the order of the per-entity index:
//! - "which facts are valid at T, as known at R", as the store that runs on
//!   answers it (`Live::valid_facts`, from the index rows), against the slow
//!   path straight from the facts (`Store::valid_facts_slow`), at each
//!   fact's valid and recorded time and at the end of both, in both modes;
//! - the two-range cards kept per group (cards.duckdb), against step 4's
//!   construction of the cards from the facts (`fast::cards_of`).
//!
//! Rung 4 — the journal against what was derived from it while following:
//! every fingerprint holds; the actions, the per-entity index and who
//! refers to whom, built again from the journal alone into a new file, are
//! the same rows as those written while following.
//!
//!   core judge <cases-root> <case> <data-dir> [3] [4]

use crate::json::{canonical, parse, J};
use crate::kernel::{decode, Kernel};
use crate::live::Live;
use crate::ops::instant_of;
use crate::store::{Action, Fact, Store};
use crate::value::*;
use rusqlite::{params, Connection, OpenFlags};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::rc::Rc;
use std::time::Instant as Clock;

type K<T> = Result<T, String>;

fn e<T: std::fmt::Display>(x: T) -> String {
    x.to_string()
}

fn int(j: Option<&J>) -> Option<i64> {
    j?.as_str()?.parse().ok()
}

fn recorded_of(text: &str) -> K<Instant> {
    let rec = parse(text)?;
    let a = rec.as_arr().ok_or("a recorded time")?;
    Ok(Instant {
        us: a[0].as_str().ok_or("us")?.parse::<i128>().map_err(e)?,
        off: a[1].as_str().ok_or("off")?.parse::<i64>().map_err(e)?,
    })
}

#[derive(Default)]
struct Found {
    pairs: usize,
    facts: usize,
    questions: usize,
    cards: usize,
    differ: usize,
    shown: Vec<String>,
}

impl Found {
    fn differ(&mut self, what: String) {
        self.differ += 1;
        if self.shown.len() < 20 {
            self.shown.push(what);
        }
    }
}

/// A card as a set member: mode, fact, valid range, known range; a card
/// known over consecutive ranges is one.
type CardRow = (bool, usize, i64, i64, i64, i64);

fn joined(mut rows: Vec<CardRow>) -> BTreeSet<CardRow> {
    rows.sort();
    let mut out: Vec<CardRow> = Vec::new();
    for c in rows {
        match out.last_mut() {
            Some(l) if (l.0, l.1, l.2, l.3) == (c.0, c.1, c.2, c.3) && l.5 == c.4 => l.5 = c.5,
            _ => out.push(c),
        }
    }
    out.into_iter().collect()
}

pub fn judge(zone: i64, dir: &Path, rungs: &[u32]) -> K<()> {
    if rungs.contains(&4) {
        rung4(zone, dir)?;
    }
    if rungs.contains(&3) {
        rung3(zone, dir)?;
    }
    Ok(())
}

fn rung3(zone: i64, dir: &Path) -> K<()> {
    let began = Clock::now();
    let kernel = Kernel::open(dir, zone, "NORMAL", 1024)?;
    let live = Rc::new(Live::new(kernel, zone)?);
    let limit = live.len();
    let db =
        Connection::open_with_flags(dir.join("index.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(e)?;
    db.execute_batch("PRAGMA cache_size=-1048576;").map_err(e)?;
    let mut q = db
        .prepare(
            "SELECT f.entity, f.prop, f.pos, f.valid, a.recorded, f.kind, f.target, f.label, v.enc
             FROM fact f INDEXED BY per_entity JOIN action a ON a.pos = f.action JOIN value v ON v.ref = f.ref
             ORDER BY f.entity, f.prop, f.valid_key, f.pos",
        )
        .map_err(e)?;
    let mut rows = q.query([]).map_err(e)?;
    // the cards kept, in the same order
    let cards_path = dir.join("cards.duckdb");
    let cdb = if cards_path.exists() {
        let config = duckdb::Config::default()
            .access_mode(duckdb::AccessMode::ReadOnly)
            .map_err(e)?
            .threads(2)
            .map_err(e)?
            .max_memory("4GB")
            .map_err(e)?;
        Some(duckdb::Connection::open_with_flags(&cards_path, config).map_err(e)?)
    } else {
        None
    };
    let mut cstmt = match &cdb {
        Some(c) => Some(
            c.prepare(
                "SELECT entity, prop, many, fact, valid_from, valid_until, known_from, known_until FROM card
                 ORDER BY entity, prop",
            )
            .map_err(e)?,
        ),
        None => None,
    };
    let mut crows = match cstmt.as_mut() {
        Some(s) => Some(s.query([]).map_err(e)?),
        None => None,
    };
    let mut card_next = next_card(&mut crows)?;
    let mut found = Found::default();
    let mut pair: Option<(String, String)> = None;
    let mut members: Vec<(usize, Fact)> = Vec::new();
    while let Some(x) = rows.next().map_err(e)? {
        let entity: String = x.get(0).map_err(e)?;
        let prop: String = x.get(1).map_err(e)?;
        let key = (entity, prop);
        if pair.as_ref() != Some(&key) {
            if let Some(p) = &pair {
                flush(
                    &live,
                    zone,
                    limit,
                    &began,
                    p,
                    &mut members,
                    &mut found,
                    &mut card_next,
                    &mut crows,
                )?;
            }
            pair = Some(key.clone());
        }
        let pos = x.get::<_, i64>(2).map_err(e)? as usize;
        let valid: String = x.get(3).map_err(e)?;
        let recorded: String = x.get(4).map_err(e)?;
        let enc: String = x.get(8).map_err(e)?;
        members.push((
            pos,
            Fact {
                entity: Rc::from(""),
                prop: key.1.clone(),
                value: decode(&parse(&enc)?)?,
                valid: decode(&parse(&valid)?)?,
                recorded: recorded_of(&recorded)?,
                kind: x.get(5).map_err(e)?,
                target: x.get::<_, Option<i64>>(6).map_err(e)?.map(|t| t as usize),
                label: x.get(7).map_err(e)?,
                order: 0,
                action: 0,
            },
        ));
    }
    if let Some(p) = &pair {
        flush(
            &live,
            zone,
            limit,
            &began,
            p,
            &mut members,
            &mut found,
            &mut card_next,
            &mut crows,
        )?;
    }
    while let Some((k, c)) = card_next.take() {
        found.differ(format!("{} {}: a card kept of no facts: {c:?}", k.0, k.1));
        card_next = next_card(&mut crows)?;
    }
    eprintln!(
        "rung 3 done: {} pairs, {} facts, {} questions, {} cards{}; {} differ, in {:.0} s",
        found.pairs,
        found.facts,
        found.questions,
        found.cards,
        if cdb.is_none() {
            " (no cards kept)"
        } else {
            ""
        },
        found.differ,
        began.elapsed().as_secs_f64()
    );
    for s in &found.shown {
        eprintln!("  {s}");
    }
    if found.facts != limit {
        return Err(format!(
            "rung 3: {} facts read through the index, {limit} in the store",
            found.facts
        ));
    }
    if found.differ > 0 {
        return Err("rung 3: differences".into());
    }
    Ok(())
}

fn flush(
    live: &Rc<Live>,
    zone: i64,
    limit: usize,
    began: &Clock,
    pair: &(String, String),
    members: &mut Vec<(usize, Fact)>,
    found: &mut Found,
    card_next: &mut Option<((String, String), CardRow)>,
    crows: &mut Option<duckdb::Rows<'_>>,
) -> K<()> {
    members.sort_by_key(|m| m.0);
    let local: HashMap<usize, usize> = members.iter().enumerate().map(|(i, m)| (m.0, i)).collect();
    let entity: Rc<str> = live.name(&pair.0);
    let mut facts = Vec::with_capacity(members.len());
    let mut actions = Vec::with_capacity(members.len());
    for (i, (_, f)) in members.iter().enumerate() {
        let mut f = f.clone();
        f.entity = entity.clone();
        if let Some(t) = f.target {
            match local.get(&t) {
                Some(&l) => f.target = Some(l),
                None => found.differ(format!(
                    "{} {}: fact {t}, the target of a fact, is of another property",
                    pair.0, pair.1
                )),
            }
        }
        f.order = i + 1;
        f.action = i;
        actions.push(Action {
            recorded: f.recorded,
            actor: Rc::from("-"),
            approver: None,
        });
        facts.push(f);
    }
    let global: Vec<usize> = members.iter().map(|m| m.0).collect();
    let store = Store::in_memory(facts, actions, zone);
    // which facts are valid, at each fact's times and at the end of both
    let end = Instant {
        us: 4_000_000_000_000_000_000,
        off: 0,
    };
    let mut points: Vec<(Value, Instant)> = store
        .facts
        .iter()
        .map(|f| (f.valid.clone(), f.recorded))
        .collect();
    points.push((Value::Instant(end), end));
    for (t, r) in &points {
        for single in [true, false] {
            let slow: Vec<usize> = store
                .valid_facts_slow(&entity, &pair.1, t, *r, single)
                .into_iter()
                .map(|i| global[i])
                .collect();
            let fast = live.valid_facts(
                &entity,
                &pair.1,
                instant_of(t, zone).us,
                r.us,
                single,
                limit,
            );
            found.questions += 1;
            if slow != fast {
                found.differ(format!(
                    "{} {} at {t:?} as known at {}, {}: the index {fast:?}, the facts {slow:?}",
                    pair.0,
                    pair.1,
                    r.us,
                    if single { "one" } else { "many" }
                ));
            }
        }
    }
    // the cards
    if crows.is_some() {
        let built: Vec<CardRow> = crate::fast::cards_of(&store.facts, zone)
            .into_iter()
            .map(|(_, _, many, c, from, until)| {
                (many, global[c.fact], c.from, c.until, from, until)
            })
            .collect();
        let mut kept: Vec<CardRow> = Vec::new();
        while let Some((k, c)) = card_next.take() {
            if k.0.as_str() < pair.0.as_str() || (k.0 == pair.0 && k.1.as_str() < pair.1.as_str()) {
                found.differ(format!("{} {}: a card kept of no facts: {c:?}", k.0, k.1));
                *card_next = next_card(crows)?;
                continue;
            }
            if k == *pair {
                kept.push(c);
                *card_next = next_card(crows)?;
                continue;
            }
            *card_next = Some((k, c));
            break;
        }
        let mut seen = std::collections::HashSet::new();
        for c in &kept {
            if !seen.insert(*c) {
                found.differ(format!("{} {}: a card kept twice: {c:?}", pair.0, pair.1));
            }
        }
        let (built, kept) = (joined(built), joined(kept));
        found.cards += built.len();
        if built != kept {
            let extra: Vec<&CardRow> = kept.difference(&built).take(3).collect();
            let missing: Vec<&CardRow> = built.difference(&kept).take(3).collect();
            found.differ(format!(
                "{} {}: cards kept, not built {extra:?}; built, not kept {missing:?}",
                pair.0, pair.1
            ));
        }
    }
    found.pairs += 1;
    found.facts += members.len();
    if found.pairs % 1_000_000 == 0 {
        eprintln!(
            "rung 3: {} pairs, {} facts, {} questions, {} cards; {} differ; {:.0} s",
            found.pairs,
            found.facts,
            found.questions,
            found.cards,
            found.differ,
            began.elapsed().as_secs_f64()
        );
    }
    members.clear();
    Ok(())
}

type Next = Option<((String, String), CardRow)>;

fn next_card(crows: &mut Option<duckdb::Rows<'_>>) -> K<Next> {
    let r = match crows.as_mut() {
        Some(r) => r,
        None => return Ok(None),
    };
    match r.next().map_err(e)? {
        None => Ok(None),
        Some(x) => Ok(Some((
            (
                x.get::<_, String>(0).map_err(e)?,
                x.get::<_, String>(1).map_err(e)?,
            ),
            (
                x.get::<_, bool>(2).map_err(e)?,
                x.get::<_, i64>(3).map_err(e)? as usize,
                x.get(4).map_err(e)?,
                x.get(5).map_err(e)?,
                x.get(6).map_err(e)?,
                x.get(7).map_err(e)?,
            ),
        ))),
    }
}

fn rung4(zone: i64, dir: &Path) -> K<()> {
    let began = Clock::now();
    let built = dir.join("rebuilt.sqlite");
    for x in ["", "-wal", "-shm", "-journal"] {
        let _ = std::fs::remove_file(format!("{}{x}", built.display()));
    }
    let db = Connection::open(&built).map_err(e)?;
    db.execute_batch(&format!(
        "PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF; PRAGMA cache_size=-1048576;
         ATTACH '{}' AS o;
         CREATE TABLE action(pos INTEGER PRIMARY KEY, recorded TEXT NOT NULL, recorded_us INTEGER NOT NULL, actor TEXT NOT NULL, approver TEXT);
         CREATE TABLE fact(pos INTEGER PRIMARY KEY, entity TEXT NOT NULL, prop TEXT NOT NULL,
             valid_key INTEGER NOT NULL, valid TEXT NOT NULL, action INTEGER NOT NULL, kind TEXT NOT NULL,
             target INTEGER, label TEXT, ref INTEGER NOT NULL);
         CREATE TABLE refs(prop TEXT NOT NULL, target TEXT NOT NULL, entity TEXT NOT NULL, pos INTEGER NOT NULL);",
        dir.join("index.sqlite").display()
    ))
    .map_err(e)?;
    let file = std::fs::File::open(dir.join("journal")).map_err(e)?;
    let reader = BufReader::with_capacity(1 << 22, file);
    let mut prev = [0u8; 32];
    let hex = |b: &[u8]| -> String { b.iter().map(|x| format!("{x:02x}")).collect() };
    let (mut n, mut fpos) = (0i64, 0i64);
    let tx = db.unchecked_transaction().map_err(e)?;
    {
        let mut act = tx.prepare("INSERT INTO action(pos, recorded, recorded_us, actor, approver) VALUES (?1, ?2, ?3, ?4, ?5)").map_err(e)?;
        let mut fct = tx
            .prepare(
                "INSERT INTO fact(pos, entity, prop, valid_key, valid, action, kind, target, label, ref)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )
            .map_err(e)?;
        let mut val = tx
            .prepare("SELECT enc FROM o.value WHERE ref = ?1")
            .map_err(e)?;
        let mut refs = tx
            .prepare("INSERT INTO refs(prop, target, entity, pos) VALUES (?1, ?2, ?3, ?4)")
            .map_err(e)?;
        for line in reader.lines() {
            let line = line.map_err(e)?;
            let j = parse(&line)?;
            // the fingerprint, over the one before
            let stated = j
                .get("fingerprint")
                .and_then(|x| x.as_str())
                .ok_or("a fingerprint")?
                .to_string();
            let body = J::Obj(
                j.as_obj()
                    .ok_or("a record")?
                    .iter()
                    .filter(|(k, _)| k != "fingerprint")
                    .cloned()
                    .collect(),
            );
            if body.get("previous").and_then(|x| x.as_str()) != Some(hex(&prev).as_str()) {
                return Err(format!(
                    "journal record {n}: the previous fingerprint differs"
                ));
            }
            let mut h = Sha256::new();
            h.update(prev);
            h.update(canonical(&body).as_bytes());
            let hash: [u8; 32] = h.finalize().into();
            if hex(&hash) != stated {
                return Err(format!("journal record {n}: the fingerprint does not hold"));
            }
            prev = hash;
            let pos = int(j.get("position")).ok_or("a position")?;
            if pos != n {
                return Err(format!("journal record {n} has position {pos}"));
            }
            let recorded = j.get("recorded").ok_or("recorded")?;
            let rec = recorded_of(&canonical(recorded))?;
            act.execute(params![
                pos,
                canonical(recorded),
                rec.us as i64,
                j.get("actor").and_then(|x| x.as_str()),
                j.get("approver").and_then(|x| x.as_str())
            ])
            .map_err(e)?;
            for f in j.get("facts").and_then(|f| f.as_arr()).ok_or("facts")? {
                let valid = decode(f.get("valid").ok_or("valid")?)?;
                let entity = f.get("entity").and_then(|x| x.as_str()).ok_or("entity")?;
                let prop = f
                    .get("property")
                    .and_then(|x| x.as_str())
                    .ok_or("property")?;
                let rf = int(f.get("value")).ok_or("value")?;
                fct.execute(params![
                    fpos,
                    entity,
                    prop,
                    instant_of(&valid, zone).us as i64,
                    canonical(f.get("valid").unwrap()),
                    pos,
                    f.get("kind").and_then(|x| x.as_str()).ok_or("kind")?,
                    int(f.get("target")),
                    f.get("label").and_then(|x| x.as_str()),
                    rf
                ])
                .map_err(e)?;
                let enc: String = val
                    .query_row(params![rf], |x| x.get(0))
                    .map_err(|x| format!("value {rf}: {x}"))?;
                if let Value::Entity(x) = decode(&parse(&enc)?)? {
                    refs.execute(params![prop, x.to_string(), entity, fpos])
                        .map_err(e)?;
                }
                fpos += 1;
            }
            n += 1;
            if n % 1_000_000 == 0 {
                eprintln!(
                    "rung 4: {n} journal records read, {fpos} facts; {:.0} s",
                    began.elapsed().as_secs_f64()
                );
            }
        }
    }
    tx.commit().map_err(e)?;
    eprintln!("rung 4: the journal read again: {n} records, {fpos} facts, every fingerprint holds; {:.0} s", began.elapsed().as_secs_f64());
    let mut differ = 0i64;
    for (table, cols) in [
        ("action", "pos, recorded, recorded_us, actor, approver"),
        (
            "fact",
            "pos, entity, prop, valid_key, valid, action, kind, target, label, ref",
        ),
        ("refs", "prop, target, entity, pos"),
    ] {
        let count =
            |d: &str| -> K<i64> { db_count(&db, &format!("SELECT count(*) FROM {d}.{table}")) };
        let (a, b) = (count("main")?, count("o")?);
        let only_built = db_count(&db, &format!("SELECT count(*) FROM (SELECT {cols} FROM main.{table} EXCEPT SELECT {cols} FROM o.{table})"))?;
        let only_kept = db_count(&db, &format!("SELECT count(*) FROM (SELECT {cols} FROM o.{table} EXCEPT SELECT {cols} FROM main.{table})"))?;
        eprintln!("rung 4: {table}: {a} rows built again, {b} written while following; {only_built} only built again, {only_kept} only written");
        differ += (a - b).abs() + only_built + only_kept;
    }
    // every value named by one fact, none left by a record never journaled (stage 5.4)
    let values = db_count(&db, "SELECT count(*) FROM o.value")?;
    let unnamed = db_count(&db, "SELECT count(*) FROM o.value WHERE ref NOT IN (SELECT ref FROM o.fact)")?;
    let facts = db_count(&db, "SELECT count(*) FROM o.fact")?;
    eprintln!("rung 4: value: {values} values, {facts} facts; {unnamed} named by no fact");
    differ += (values - facts).abs() + unnamed;
    drop(db);
    for x in ["", "-wal", "-shm", "-journal"] {
        let _ = std::fs::remove_file(format!("{}{x}", built.display()));
    }
    eprintln!(
        "rung 4 done in {:.0} s; {differ} differ",
        began.elapsed().as_secs_f64()
    );
    if differ > 0 {
        return Err("rung 4: differences".into());
    }
    Ok(())
}

fn db_count(db: &Connection, sql: &str) -> K<i64> {
    db.query_row(sql, [], |r| r.get(0)).map_err(e)
}
