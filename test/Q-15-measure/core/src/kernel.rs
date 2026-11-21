//! The kernel on storage (stage 4.4), stack B (D-121): a journal file of our
//! own, one record per action, only appended, each record fingerprinted over
//! the one before it; the value store in SQLite, the journal holding only a
//! reference to each value; the per-entity index in SQLite (entity,
//! property, valid time, position). A single writer stores checked actions
//! in groups: one wait for the disk per group.
//!
//! Every fact store the core builds passes through here: written, then read
//! back from storage. Criterion 3 is checked on every one of them: writing
//! in groups gives what writing one at a time gives, and an index rebuilt
//! from the journal is the index written while following.
//!
//! All values go to the value store (the simpler of the two ways the kernel
//! names; which is faster is step 5's). Reliability — crashes, cutting the
//! power — is S7's, not this stage's.

use crate::json::{canonical, parse, J};
use crate::ops::instant_of;
use crate::store::{Action, Fact, Store};
use crate::value::*;
use num_bigint::BigInt;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

type K<T> = Result<T, String>;

// --- Values, written ---------------------------------------------------------

fn st(s: &str) -> J {
    J::s(s)
}

pub fn encode(v: &Value) -> J {
    match v {
        Value::Empty => J::Arr(vec![st("e")]),
        Value::Bool(b) => J::Arr(vec![st("b"), J::Bool(*b)]),
        Value::Num(n, u) => {
            let text = if fault(35) {
                // through a machine fraction
                let f = n.numer().to_string().parse::<f64>().unwrap_or(0.0) / n.denom().to_string().parse::<f64>().unwrap_or(1.0);
                match Q::from_float(f) {
                    Some(x) => format!("{}/{}", x.numer(), x.denom()),
                    None => format!("{}/{}", n.numer(), n.denom()),
                }
            } else {
                format!("{}/{}", n.numer(), n.denom())
            };
            let unit = J::Arr(u.0.iter().map(|(c, p)| J::Arr(vec![st(c), int_j(*p)])).collect());
            J::Arr(vec![st("n"), st(&text), unit])
        }
        Value::Text(t, l) => J::Arr(vec![st("t"), st(t), l.as_ref().map(|x| st(x)).unwrap_or(J::Null)]),
        Value::Date(d) => J::Arr(vec![st("d"), int_j(d.y), int_j(d.m), int_j(d.d)]),
        Value::Instant(i) => J::Arr(vec![st("i"), st(&i.us.to_string()), int_j(i.off)]),
        Value::Choice(c) => J::Arr(vec![st("c"), st(c)]),
        Value::Entity(e) => J::Arr(vec![st("x"), st(e)]),
        Value::Concept(c) => J::Arr(vec![st("k"), st(c)]),
        Value::Record(r) => J::Arr(vec![st("r"), J::Arr(r.iter().map(|(k, x)| J::Arr(vec![st(k), encode(x)])).collect())]),
        Value::Coll(c, ordered) => J::Arr(vec![st("l"), J::Arr(c.iter().map(encode).collect()), J::Bool(*ordered)]),
        Value::Range(r) => J::Arr(vec![st("g"), encode(&r.0), encode(&r.1)]),
    }
}

/// A whole number, written as text: the reader of the documents takes no
/// JSON numbers.
fn int_j(i: i64) -> J {
    J::s(&i.to_string())
}

fn text_of(j: Option<&J>) -> K<String> {
    j.and_then(|x| x.as_str()).map(|s| s.to_string()).ok_or_else(|| "a text is missing".to_string())
}

fn int_of(j: Option<&J>) -> K<i64> {
    text_of(j)?.parse::<i64>().map_err(|_| "a whole number is missing".to_string())
}

pub fn decode(j: &J) -> K<Value> {
    let a = j.as_arr().ok_or("a value is not a list")?;
    let tag = text_of(a.first())?;
    Ok(match tag.as_str() {
        "e" => Value::Empty,
        "b" => Value::Bool(matches!(a.get(1), Some(J::Bool(true)))),
        "n" => {
            let text = text_of(a.get(1))?;
            let (p, q) = text.split_once('/').ok_or("a number without its fraction")?;
            let n = Q::new(p.parse::<BigInt>().map_err(|e| e.to_string())?, q.parse::<BigInt>().map_err(|e| e.to_string())?);
            let mut unit = Vec::new();
            for x in a.get(2).and_then(|u| u.as_arr()).ok_or("a number without its unit")? {
                let pair = x.as_arr().ok_or("a part of a unit")?;
                unit.push((text_of(pair.first())?, int_of(pair.get(1))?));
            }
            Value::Num(n, Unit(unit))
        }
        "t" => Value::Text(
            Rc::from(text_of(a.get(1))?.as_str()),
            match a.get(2) {
                Some(J::Null) | None => None,
                x => Some(Rc::from(text_of(x)?.as_str())),
            },
        ),
        "d" => Value::Date(Date { y: int_of(a.get(1))?, m: int_of(a.get(2))?, d: int_of(a.get(3))? }),
        "i" => Value::Instant(Instant {
            us: text_of(a.get(1))?.parse::<i128>().map_err(|e| e.to_string())?,
            off: int_of(a.get(2))?,
        }),
        "c" => Value::Choice(Rc::from(text_of(a.get(1))?.as_str())),
        "x" => Value::Entity(Rc::from(text_of(a.get(1))?.as_str())),
        "k" => Value::Concept(Rc::from(text_of(a.get(1))?.as_str())),
        "r" => {
            let mut parts = Vec::new();
            for x in a.get(1).and_then(|r| r.as_arr()).ok_or("a record without parts")? {
                let pair = x.as_arr().ok_or("a part of a record")?;
                parts.push((text_of(pair.first())?, decode(pair.get(1).ok_or("a part without its value")?)?));
            }
            Value::Record(Rc::new(parts))
        }
        "l" => Value::Coll(
            Rc::new(a.get(1).and_then(|c| c.as_arr()).ok_or("a collection")?.iter().map(decode).collect::<K<Vec<_>>>()?),
            matches!(a.get(2), Some(J::Bool(true))),
        ),
        "g" => Value::Range(Rc::new((decode(a.get(1).ok_or("a range")?)?, decode(a.get(2).ok_or("a range")?)?))),
        other => return Err(format!("unknown kind of value: {other}")),
    })
}

fn instant_j(i: &Instant) -> J {
    J::Arr(vec![st(&i.us.to_string()), int_j(i.off)])
}

fn instant_from(j: Option<&J>) -> K<Instant> {
    let a = j.and_then(|x| x.as_arr()).ok_or("an instant")?;
    Ok(Instant { us: text_of(a.first())?.parse::<i128>().map_err(|e| e.to_string())?, off: int_of(a.get(1))? })
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

// --- The kernel ----------------------------------------------------------------

/// One action as the single writer receives it: checked, with its facts.
pub struct Written {
    pub action: Action,
    pub facts: Vec<Fact>,
}

/// One fact as the per-entity index holds it.
#[derive(Clone, Debug)]
pub struct Row {
    pub pos: usize,
    pub valid: i64,
    pub recorded: i64,
    pub kind: String,
    pub target: Option<usize>,
    pub known: bool,
}

pub struct Kernel {
    pub dir: PathBuf,
    journal: File,
    pub db: Connection,
    zone: i64,
    prev: [u8; 32],
    pub actions: usize,
    pub facts: usize,
    /// Removed when dropped: the stores of the examples (step 4).
    temporary: bool,
    /// Which stores wait for the disk (D-142): TRUTH — the values and the
    /// journal only, the default; FULL — all, as in step 4; NORMAL — the
    /// journal only, a measure.
    mode: String,
    /// The `synchronous` of SQLite now set.
    sync_now: String,
    /// The groups written in this run, for the planted stops (CORE_STOP).
    groups: usize,
    /// The one writer of a store that stays: held while it is open (stage 5.4).
    _lock: Option<File>,
}

/// A stop planted on purpose (stage 5.4): CORE_STOP=<point>:<group>, the
/// group counted from 1 in this run; the process ends at once, as if it
/// were killed. Points: `values` (stored, the journal not), `torn` (half
/// of the group's records in the journal, no wait), `journal` (the journal
/// waited for, the index not), `index` (the index stored, the cards not).
pub fn stop_at(point: &str, group: usize) -> bool {
    std::env::var("CORE_STOP").map(|v| v == format!("{point}:{group}")).unwrap_or(false)
}

pub fn stop(point: &str, group: usize) {
    if stop_at(point, group) {
        eprintln!("stopped on purpose: {point}, group {group}");
        std::process::abort();
    }
}

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS value(ref INTEGER PRIMARY KEY, enc TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS action(pos INTEGER PRIMARY KEY, recorded TEXT NOT NULL, recorded_us INTEGER NOT NULL, actor TEXT NOT NULL, approver TEXT);
    CREATE TABLE IF NOT EXISTS fact(pos INTEGER PRIMARY KEY, entity TEXT NOT NULL, prop TEXT NOT NULL,
        valid_key INTEGER NOT NULL, valid TEXT NOT NULL, action INTEGER NOT NULL, kind TEXT NOT NULL,
        target INTEGER, label TEXT, ref INTEGER NOT NULL);
    CREATE INDEX IF NOT EXISTS per_entity ON fact(entity, prop, valid_key, pos);
    CREATE TABLE IF NOT EXISTS refs(prop TEXT NOT NULL, target TEXT NOT NULL, entity TEXT NOT NULL, pos INTEGER NOT NULL);
    CREATE INDEX IF NOT EXISTS who_refers ON refs(prop, target, pos);
    CREATE INDEX IF NOT EXISTS typed ON fact(pos, entity) WHERE prop = 'standard/type';";

const INDEX: &str = "
    CREATE TABLE IF NOT EXISTS action(pos INTEGER PRIMARY KEY, recorded TEXT NOT NULL, recorded_us INTEGER NOT NULL, actor TEXT NOT NULL, approver TEXT);
    CREATE TABLE IF NOT EXISTS fact(pos INTEGER PRIMARY KEY, entity TEXT NOT NULL, prop TEXT NOT NULL,
        valid_key INTEGER NOT NULL, valid TEXT NOT NULL, action INTEGER NOT NULL, kind TEXT NOT NULL,
        target INTEGER, label TEXT, ref INTEGER NOT NULL);
    CREATE INDEX IF NOT EXISTS per_entity ON fact(entity, prop, valid_key, pos);
    CREATE TABLE IF NOT EXISTS refs(prop TEXT NOT NULL, target TEXT NOT NULL, entity TEXT NOT NULL, pos INTEGER NOT NULL);
    CREATE INDEX IF NOT EXISTS who_refers ON refs(prop, target, pos);
    CREATE INDEX IF NOT EXISTS typed ON fact(pos, entity) WHERE prop = 'standard/type';";

static KERNELS: AtomicUsize = AtomicUsize::new(0);

fn e<T: std::fmt::Display>(x: T) -> String {
    x.to_string()
}

impl Kernel {
    pub fn create(zone: i64) -> K<Kernel> {
        let n = KERNELS.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join("q15-kernel").join(format!("{}-{n}", std::process::id()));
        if dir.exists() {
            fs::remove_dir_all(&dir).map_err(e)?;
        }
        fs::create_dir_all(&dir).map_err(e)?;
        let journal = OpenOptions::new().create(true).append(true).read(true).open(dir.join("journal")).map_err(e)?;
        let db = Connection::open(dir.join("index.sqlite")).map_err(e)?;
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;").map_err(e)?;
        db.execute_batch(SCHEMA).map_err(e)?;
        Ok(Kernel {
            dir,
            journal,
            db,
            zone,
            prev: [0; 32],
            actions: 0,
            facts: 0,
            temporary: true,
            mode: "FULL".into(),
            sync_now: "FULL".into(),
            groups: 0,
            _lock: None,
        })
    }

    /// A kernel that stays (step 5): opened in `dir`, created if new; an
    /// existing one goes on after its last record. `mode`: which stores wait
    /// for the disk (D-142). On opening, what a stop in the middle of writing
    /// left is put right from the journal (`settle`).
    pub fn open(dir: &std::path::Path, zone: i64, mode: &str, cache_mb: i64) -> K<Kernel> {
        fs::create_dir_all(dir).map_err(e)?;
        // one process at a time: found when a stopped filling was started
        // again while the one before still ran, and only the cards refused it
        let lock = OpenOptions::new().create(true).truncate(false).write(true).open(dir.join("lock")).map_err(e)?;
        if !fault(62) {
            lock.try_lock().map_err(|_| format!("{}: another process holds this store", dir.display()))?;
        }
        let journal = OpenOptions::new().create(true).append(true).read(true).open(dir.join("journal")).map_err(e)?;
        let db = Connection::open(dir.join("index.sqlite")).map_err(e)?;
        db.execute_batch(&format!("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA cache_size=-{};", cache_mb * 1024)).map_err(e)?;
        db.execute_batch(SCHEMA).map_err(e)?;
        let mut k = Kernel {
            dir: dir.to_path_buf(),
            journal,
            db,
            zone,
            prev: [0; 32],
            actions: 0,
            facts: 0,
            temporary: false,
            mode: mode.to_string(),
            sync_now: "FULL".into(),
            groups: 0,
            _lock: Some(lock),
        };
        k.settle()?;
        Ok(k)
    }

    /// A store opened to read only, beside its writer (stage 5.4, a heavy
    /// report read by several threads): no lock, nothing settled, nothing
    /// written; the facts and actions as far as the index holds them.
    pub fn open_read(dir: &std::path::Path, zone: i64, cache_mb: i64) -> K<Kernel> {
        let journal = OpenOptions::new().read(true).open(dir.join("journal")).map_err(e)?;
        let db = Connection::open_with_flags(dir.join("index.sqlite"), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(e)?;
        db.execute_batch(&format!("PRAGMA cache_size=-{};", cache_mb * 1024)).map_err(e)?;
        let next = |t: &str| -> K<usize> {
            let n: Option<i64> = db.query_row(&format!("SELECT max(pos) FROM {t}"), [], |r| r.get(0)).map_err(e)?;
            Ok(n.map(|x| x as usize + 1).unwrap_or(0))
        };
        let (actions, facts) = (next("action")?, next("fact")?);
        Ok(Kernel {
            dir: dir.to_path_buf(),
            journal,
            db,
            zone,
            prev: [0; 32],
            actions,
            facts,
            temporary: false,
            mode: "READ".into(),
            sync_now: "FULL".into(),
            groups: 0,
            _lock: None,
        })
    }

    fn set_sync(&mut self, s: &str) -> K<()> {
        if self.sync_now != s {
            self.db.execute_batch(&format!("PRAGMA synchronous={s};")).map_err(e)?;
            self.sync_now = s.to_string();
        }
        Ok(())
    }

    /// The records of the journal from position `from` on, read from its
    /// end: each with its length in bytes, the newline counted.
    fn journal_from(&self, from: usize) -> K<Vec<String>> {
        use std::io::{Read, Seek, SeekFrom};
        let path = self.dir.join("journal");
        let len = fs::metadata(&path).map_err(e)?.len();
        let mut back = len.min(1 << 20);
        loop {
            let mut f = File::open(&path).map_err(e)?;
            f.seek(SeekFrom::Start(len - back)).map_err(e)?;
            let mut buf = Vec::with_capacity(back as usize);
            f.read_to_end(&mut buf).map_err(e)?;
            let text = String::from_utf8_lossy(&buf).into_owned();
            let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
            if back < len {
                lines.remove(0); // a part of a record
            }
            let first = match lines.first() {
                Some(l) => int_of(parse(l.trim_end())?.get("position"))? as usize,
                None => usize::MAX,
            };
            if first <= from || back == len {
                let mut out = Vec::new();
                for l in lines {
                    if int_of(parse(l.trim_end())?.get("position"))? as usize >= from {
                        out.push(l.to_string());
                    }
                }
                return Ok(out);
            }
            back = (back * 4).min(len);
        }
    }

    /// What a stop in the middle of writing left, put right (D-142): a
    /// record cut short at the end of the journal dropped (it was never
    /// waited for); the records the index lacks built into it from the
    /// journal; the values no fact names dropped (stored before a journal
    /// that was not). The journal is the truth: an index ahead of it is an
    /// error.
    pub fn settle(&mut self) -> K<()> {
        use std::io::{Read, Seek, SeekFrom};
        let path = self.dir.join("journal");
        let len = fs::metadata(&path).map_err(e)?.len();
        if len > 0 {
            let mut f = File::open(&path).map_err(e)?;
            f.seek(SeekFrom::Start(len - 1)).map_err(e)?;
            let mut last = [0u8; 1];
            f.read_exact(&mut last).map_err(e)?;
            if last[0] != b'\n' {
                // back to the last whole record
                let mut back = len.min(1 << 20);
                let cut = loop {
                    f.seek(SeekFrom::Start(len - back)).map_err(e)?;
                    let mut buf = vec![0u8; back as usize];
                    f.read_exact(&mut buf).map_err(e)?;
                    if let Some(i) = buf.iter().rposition(|&b| b == b'\n') {
                        break len - back + i as u64 + 1;
                    }
                    if back == len {
                        break 0;
                    }
                    back = (back * 4).min(len);
                };
                if !fault(58) {
                    OpenOptions::new().write(true).open(&path).map_err(e)?.set_len(cut).map_err(e)?;
                    eprintln!("settled: a record cut short at the end of the journal dropped ({} bytes)", len - cut);
                }
            }
        }
        let indexed: i64 = self.db.query_row("SELECT count(*) FROM action", [], |r| r.get(0)).map_err(e)?;
        let indexed = indexed as usize;
        let len = fs::metadata(&path).map_err(e)?.len();
        let mut journaled = 0usize;
        if len > 0 {
            // the last record: its position and fingerprint
            let mut f = File::open(&path).map_err(e)?;
            let back = len.min(1 << 20);
            f.seek(SeekFrom::Start(len - back)).map_err(e)?;
            let mut tail = String::new();
            f.read_to_string(&mut tail).map_err(e)?;
            let j = parse(tail.trim_end().rsplit('\n').next().ok_or("an empty journal")?)?;
            journaled = int_of(j.get("position"))? as usize + 1;
            let hexed = text_of(j.get("fingerprint"))?;
            for (i, b) in self.prev.iter_mut().enumerate() {
                *b = u8::from_str_radix(&hexed[2 * i..2 * i + 2], 16).map_err(e)?;
            }
        } else {
            self.prev = [0; 32];
        }
        if indexed > journaled {
            return Err(format!("the index holds {indexed} actions, the journal {journaled}: the index is ahead of the truth"));
        }
        if indexed < journaled && journaled - indexed <= 100_000 {
            let records = self.journal_from(indexed)?;
            self.index_records(&records)?;
            eprintln!("settled: {} actions built into the index from the journal", records.len());
        } else if indexed < journaled {
            // far behind (the derived storage rebuilt): the journal read
            // through, not held whole, and stored a million actions at a time
            use std::io::BufRead;
            let reader = std::io::BufReader::with_capacity(1 << 22, File::open(&path).map_err(e)?);
            let mut batch: Vec<String> = Vec::new();
            for (n, line) in reader.lines().enumerate() {
                if n < indexed {
                    continue;
                }
                batch.push(line.map_err(e)?);
                if batch.len() == 1_000_000 {
                    self.index_records(&batch)?;
                    batch.clear();
                    eprintln!("settled: {} actions built into the index so far", n + 1);
                }
            }
            self.index_records(&batch)?;
            eprintln!("settled: {} actions built into the index from the journal", journaled - indexed);
        }
        let actions: i64 = self.db.query_row("SELECT count(*) FROM action", [], |r| r.get(0)).map_err(e)?;
        let facts: i64 = self.db.query_row("SELECT count(*) FROM fact", [], |r| r.get(0)).map_err(e)?;
        self.actions = actions as usize;
        self.facts = facts as usize;
        // the values stored for records the journal never held
        let named: i64 = self.db.query_row("SELECT ifnull((SELECT ref FROM fact ORDER BY pos DESC LIMIT 1), 0)", [], |r| r.get(0)).map_err(e)?;
        let dropped = self.db.execute("DELETE FROM value WHERE ref > ?1", params![named]).map_err(e)?;
        if dropped > 0 {
            eprintln!("settled: {dropped} values no fact names dropped");
        }
        Ok(())
    }

    /// Records of the journal built into the index, in order: their actions,
    /// facts, and who refers to whom, from the values the facts name.
    fn index_records(&mut self, records: &[String]) -> K<()> {
        let mut fpos: i64 = self.db.query_row("SELECT count(*) FROM fact", [], |r| r.get(0)).map_err(e)?;
        let zone = self.zone;
        self.set_sync("FULL")?;
        let tx = self.db.transaction().map_err(e)?;
        {
            let mut act =
                tx.prepare("INSERT INTO action(pos, recorded, recorded_us, actor, approver) VALUES (?1, ?2, ?3, ?4, ?5)").map_err(e)?;
            let mut fct = tx
                .prepare(
                    "INSERT INTO fact(pos, entity, prop, valid_key, valid, action, kind, target, label, ref)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                )
                .map_err(e)?;
            let mut val = tx.prepare("SELECT enc FROM value WHERE ref = ?1").map_err(e)?;
            let mut refs = tx.prepare("INSERT INTO refs(prop, target, entity, pos) VALUES (?1, ?2, ?3, ?4)").map_err(e)?;
            for line in records {
                let j = parse(line.trim_end())?;
                let pos = int_of(j.get("position"))?;
                act.execute(params![
                    pos,
                    canonical(j.get("recorded").ok_or("recorded")?),
                    instant_from(j.get("recorded"))?.us as i64,
                    text_of(j.get("actor"))?,
                    j.get("approver").and_then(|a| a.as_str()).map(|a| a.to_string())
                ])
                .map_err(e)?;
                for f in j.get("facts").and_then(|f| f.as_arr()).ok_or("facts")? {
                    let entity = text_of(f.get("entity"))?;
                    let prop = text_of(f.get("property"))?;
                    let valid = decode(f.get("valid").ok_or("valid")?)?;
                    let rf = int_of(f.get("value"))?;
                    let target = match f.get("target") {
                        Some(J::Null) | None => None,
                        x => Some(int_of(x)?),
                    };
                    fct.execute(params![
                        fpos,
                        entity,
                        prop,
                        instant_of(&valid, zone).us as i64,
                        canonical(f.get("valid").unwrap()),
                        pos,
                        text_of(f.get("kind"))?,
                        target,
                        f.get("label").and_then(|l| l.as_str()).map(|l| l.to_string()),
                        rf
                    ])
                    .map_err(e)?;
                    let enc: String = val.query_row(params![rf], |x| x.get(0)).map_err(e)?;
                    if let Value::Entity(x) = decode(&parse(&enc)?)? {
                        if !fault(59) {
                            refs.execute(params![prop, x.to_string(), entity, fpos]).map_err(e)?;
                        }
                    }
                    fpos += 1;
                }
            }
        }
        tx.commit().map_err(e)
    }

    /// The journal cut back to its first `n` actions, and the index with it:
    /// a group whose records were written in part, never waited for, is
    /// dropped whole (D-142). Then settled.
    pub fn truncate_to(&mut self, n: usize) -> K<()> {
        let records = self.journal_from(n)?;
        let bytes: u64 = records.iter().map(|l| l.len() as u64).sum();
        let path = self.dir.join("journal");
        let len = fs::metadata(&path).map_err(e)?.len();
        OpenOptions::new().write(true).open(&path).map_err(e)?.set_len(len - bytes).map_err(e)?;
        self.set_sync("FULL")?;
        let tx = self.db.transaction().map_err(e)?;
        tx.execute("DELETE FROM refs WHERE pos >= ifnull((SELECT min(pos) FROM fact WHERE action >= ?1), 9223372036854775807)", params![n as i64])
            .map_err(e)?;
        tx.execute("DELETE FROM fact WHERE action >= ?1", params![n as i64]).map_err(e)?;
        tx.execute("DELETE FROM action WHERE pos >= ?1", params![n as i64]).map_err(e)?;
        tx.commit().map_err(e)?;
        eprintln!("settled: {} actions of a group written in part dropped", records.len());
        self.settle()
    }

    /// The single writer: one group of actions, stored together — the
    /// values, then the journal with one wait for the disk, then the index.
    /// Under TRUTH (D-142) the values and the journal wait for the disk, the
    /// index does not: what it lacks after a stop is built from the journal.
    pub fn write_group(&mut self, group: &[Written]) -> K<()> {
        self.groups += 1;
        let g = self.groups;
        let mut order: Vec<&Written> = group.iter().collect();
        if fault(32) {
            order.reverse();
        }
        // 1. the values
        let values_sync = if self.mode == "NORMAL" { "NORMAL" } else { "FULL" };
        self.set_sync(values_sync)?;
        let tx = self.db.transaction().map_err(e)?;
        let mut refs: Vec<Vec<i64>> = Vec::new();
        {
            let mut put = tx.prepare_cached("INSERT INTO value(enc) VALUES (?1)").map_err(e)?;
            for w in &order {
                let mut r = Vec::new();
                for f in &w.facts {
                    put.execute(params![canonical(&encode(&f.value))]).map_err(e)?;
                    r.push(tx.last_insert_rowid());
                }
                refs.push(r);
            }
        }
        tx.commit().map_err(e)?;
        if fault(31) && order.len() > 1 {
            if let Some(last) = refs.iter_mut().rev().find(|r| !r.is_empty()) {
                *last.last_mut().unwrap() -= 1;
            }
        }
        // 2. the journal, one wait for the disk per group
        let mut text = String::new();
        let mut rows: Vec<(usize, &Written, Vec<(usize, i64)>)> = Vec::new();
        for (w, r) in order.iter().zip(&refs) {
            let pos = self.actions;
            self.actions += 1;
            let mut facts = Vec::new();
            let mut numbered = Vec::new();
            for (f, rf) in w.facts.iter().zip(r) {
                let fpos = self.facts;
                self.facts += 1;
                if f.order != fpos + 1 {
                    return Err(format!("fact {} written at position {fpos}", f.order));
                }
                facts.push(J::Obj(vec![
                    ("entity".into(), st(&f.entity)),
                    ("property".into(), st(&f.prop)),
                    ("valid".into(), encode(&f.valid)),
                    ("kind".into(), st(&f.kind)),
                    ("target".into(), f.target.map(|t| int_j(t as i64)).unwrap_or(J::Null)),
                    ("label".into(), f.label.as_ref().map(|l| st(l)).unwrap_or(J::Null)),
                    ("value".into(), int_j(*rf)),
                ]));
                numbered.push((fpos, *rf));
            }
            let record = J::Obj(vec![
                ("position".into(), int_j(pos as i64)),
                ("recorded".into(), instant_j(&w.action.recorded)),
                ("actor".into(), st(&w.action.actor)),
                ("approver".into(), w.action.approver.as_ref().map(|a| st(a)).unwrap_or(J::Null)),
                ("facts".into(), J::Arr(facts)),
                ("previous".into(), st(&hex(&self.prev))),
            ]);
            let body = canonical(&record);
            let mut h = Sha256::new();
            if !fault(36) {
                h.update(self.prev);
            }
            h.update(body.as_bytes());
            let hash: [u8; 32] = h.finalize().into();
            self.prev = hash;
            text.push_str(&canonical(&record.with("fingerprint", st(&hex(&hash)))));
            text.push('\n');
            rows.push((pos, w, numbered));
        }
        stop("values", g);
        if stop_at("torn", g) {
            // half of the group's records, the last of them cut short
            let half = &text.as_bytes()[..text.len() / 2];
            self.journal.write_all(half).map_err(e)?;
            stop("torn", g);
        }
        self.journal.write_all(text.as_bytes()).map_err(e)?;
        self.journal.sync_data().map_err(e)?;
        stop("journal", g);
        // 3. the per-entity index
        let first_recorded = order.first().map(|w| w.action.recorded);
        let index_sync = if self.mode == "FULL" { "FULL" } else { "NORMAL" };
        self.set_sync(index_sync)?;
        let tx = self.db.transaction().map_err(e)?;
        {
            let mut act =
                tx.prepare_cached("INSERT INTO action(pos, recorded, recorded_us, actor, approver) VALUES (?1, ?2, ?3, ?4, ?5)").map_err(e)?;
            let mut fct = tx
                .prepare_cached(
                    "INSERT INTO fact(pos, entity, prop, valid_key, valid, action, kind, target, label, ref)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                )
                .map_err(e)?;
            let mut refs = tx.prepare_cached("INSERT INTO refs(prop, target, entity, pos) VALUES (?1, ?2, ?3, ?4)").map_err(e)?;
            for (pos, w, numbered) in &rows {
                let recorded = if fault(34) { first_recorded.unwrap() } else { w.action.recorded };
                act.execute(params![
                    *pos as i64,
                    canonical(&instant_j(&recorded)),
                    recorded.us as i64,
                    w.action.actor.to_string(),
                    w.action.approver.as_ref().map(|a| a.to_string())
                ])
                .map_err(e)?;
                for (f, (fpos, rf)) in w.facts.iter().zip(numbered) {
                    if let Value::Entity(x) = &f.value {
                        if !fault(45) {
                            refs.execute(params![f.prop, x.to_string(), f.entity.to_string(), *fpos as i64]).map_err(e)?;
                        }
                    }
                    fct.execute(params![
                        *fpos as i64,
                        f.entity.to_string(),
                        f.prop,
                        instant_of(&f.valid, self.zone).us as i64,
                        canonical(&encode(&f.valid)),
                        *pos as i64,
                        f.kind,
                        f.target.map(|t| t as i64),
                        f.label,
                        rf
                    ])
                    .map_err(e)?;
                }
            }
        }
        tx.commit().map_err(e)?;
        stop("index", g);
        Ok(())
    }

    /// A loss planted on purpose (stage 5.4), as a machine stopped with the
    /// index and the cards not yet on the disk would leave it: the index cut
    /// back to its first `n` actions, the cards gone; the journal kept.
    ///
    ///   core cut <data-dir> <actions>
    pub fn cut(dir: &std::path::Path, n: usize) -> K<()> {
        let db = Connection::open(dir.join("index.sqlite")).map_err(e)?;
        if n == 0 {
            // all of it: the tables dropped and made again, not emptied row by row
            db.execute_batch("DROP INDEX per_entity; DROP TABLE fact; DROP TABLE action; DROP INDEX who_refers; DROP TABLE refs; VACUUM;").map_err(e)?;
            db.execute_batch(INDEX).map_err(e)?;
            for x in ["cards.duckdb", "cards.duckdb.wal"] {
                let _ = fs::remove_file(dir.join(x));
            }
            eprintln!("cut: the index dropped whole, the cards removed");
            return Ok(());
        }
        let first: i64 = db
            .query_row("SELECT ifnull((SELECT pos FROM fact WHERE action < ?1 ORDER BY pos DESC LIMIT 1) + 1, 0)", params![n as i64], |r| r.get(0))
            .map_err(e)?;
        db.execute("DELETE FROM refs WHERE pos >= ?1", params![first]).map_err(e)?;
        let f = db.execute("DELETE FROM fact WHERE pos >= ?1", params![first]).map_err(e)?;
        let a = db.execute("DELETE FROM action WHERE pos >= ?1", params![n as i64]).map_err(e)?;
        for x in ["cards.duckdb", "cards.duckdb.wal"] {
            let _ = fs::remove_file(dir.join(x));
        }
        eprintln!("cut: {a} actions and {f} facts taken from the index, the cards removed");
        Ok(())
    }

    /// Which stores wait for the disk.
    pub fn mode(&self) -> &str {
        &self.mode
    }

    /// The facts as storage holds them, read back.
    pub fn read(&self) -> K<Store> {
        let mut actions = Vec::new();
        {
            let mut q = self.db.prepare("SELECT recorded, actor, approver FROM action ORDER BY pos").map_err(e)?;
            let mut rows = q.query([]).map_err(e)?;
            while let Some(r) = rows.next().map_err(e)? {
                let recorded: String = r.get(0).map_err(e)?;
                let actor: String = r.get(1).map_err(e)?;
                let approver: Option<String> = r.get(2).map_err(e)?;
                actions.push(Action {
                    recorded: instant_from(Some(&parse(&recorded)?))?,
                    actor: Rc::from(actor.as_str()),
                    approver: approver.map(|a| Rc::from(a.as_str())),
                });
            }
        }
        let mut facts = Vec::new();
        let mut q = self
            .db
            .prepare(
                "SELECT f.pos, f.entity, f.prop, f.valid, f.action, f.kind, f.target, f.label, v.enc
                 FROM fact f JOIN value v ON v.ref = f.ref ORDER BY f.pos",
            )
            .map_err(e)?;
        let mut rows = q.query([]).map_err(e)?;
        while let Some(r) = rows.next().map_err(e)? {
            let pos: i64 = r.get(0).map_err(e)?;
            let entity: String = r.get(1).map_err(e)?;
            let valid: String = r.get(3).map_err(e)?;
            let action: i64 = r.get(4).map_err(e)?;
            let target: Option<i64> = r.get(6).map_err(e)?;
            let enc: String = r.get(8).map_err(e)?;
            let recorded = actions.get(action as usize).ok_or("a fact of an action not stored")?.recorded;
            facts.push(Fact {
                entity: Rc::from(entity.as_str()),
                prop: r.get(2).map_err(e)?,
                value: decode(&parse(&enc)?)?,
                valid: decode(&parse(&valid)?)?,
                recorded,
                kind: r.get(5).map_err(e)?,
                target: target.map(|t| t as usize),
                label: r.get(7).map_err(e)?,
                order: pos as usize + 1,
                action: action as usize,
            });
        }
        Ok(Store::in_memory(facts, actions, self.zone))
    }

    /// The facts of one property of one entity, through the per-entity
    /// index: position, valid time, recorded time, kind, target, and
    /// whether it is known at R.
    pub fn group(&self, entity: &str, prop: &str, r: i128) -> K<Vec<Row>> {
        let sql = if fault(40) {
            "SELECT f.pos, f.valid_key, a.recorded_us, f.kind, f.target, a.recorded_us < ?3
             FROM fact f INDEXED BY per_entity JOIN action a ON a.pos = f.action
             WHERE f.entity = ?1 AND f.prop = ?2 ORDER BY f.pos"
        } else {
            "SELECT f.pos, f.valid_key, a.recorded_us, f.kind, f.target, a.recorded_us <= ?3
             FROM fact f INDEXED BY per_entity JOIN action a ON a.pos = f.action
             WHERE f.entity = ?1 AND f.prop = ?2 ORDER BY f.pos"
        };
        let mut q = self.db.prepare_cached(sql).map_err(e)?;
        let r = r.clamp(i64::MIN as i128, i64::MAX as i128) as i64; // the end of time is past every recorded time
        let mut rows = q.query(params![entity, prop, r]).map_err(e)?;
        let mut out = Vec::new();
        while let Some(x) = rows.next().map_err(e)? {
            let target: Option<i64> = x.get(4).map_err(e)?;
            out.push(Row {
                pos: x.get::<_, i64>(0).map_err(e)? as usize,
                valid: x.get(1).map_err(e)?,
                recorded: x.get(2).map_err(e)?,
                kind: x.get(3).map_err(e)?,
                target: target.map(|t| t as usize),
                known: x.get(5).map_err(e)?,
            });
        }
        Ok(out)
    }

    pub fn journal_bytes(&self) -> K<Vec<u8>> {
        fs::read(self.dir.join("journal")).map_err(e)
    }

    /// Every fingerprint holds: each record is fingerprinted over the one before.
    pub fn verify(&self) -> K<()> {
        let mut prev = [0u8; 32];
        for (n, line) in String::from_utf8(self.journal_bytes()?).map_err(e)?.lines().enumerate() {
            let j = parse(line)?;
            let stated = text_of(j.get("fingerprint"))?;
            let body = J::Obj(j.as_obj().ok_or("a record")?.iter().filter(|(k, _)| k != "fingerprint").cloned().collect());
            if text_of(body.get("previous"))? != hex(&prev) {
                return Err(format!("record {n}: the previous fingerprint differs"));
            }
            let mut h = Sha256::new();
            h.update(prev);
            h.update(canonical(&body).as_bytes());
            let hash: [u8; 32] = h.finalize().into();
            if hex(&hash) != stated {
                return Err(format!("record {n}: the fingerprint does not hold"));
            }
            prev = hash;
        }
        Ok(())
    }

    /// The per-entity index and the actions, dropped and built again from the
    /// journal in bulk: read, sorted by entity, property, valid time and
    /// position, written.
    pub fn rebuild(&mut self) -> K<()> {
        self.db.execute_batch("DROP INDEX per_entity; DROP TABLE fact; DROP TABLE action; DROP INDEX who_refers; DROP TABLE refs;").map_err(e)?;
        self.db.execute_batch(INDEX).map_err(e)?;
        let text = String::from_utf8(self.journal_bytes()?).map_err(e)?;
        let mut lines: Vec<&str> = text.lines().collect();
        if fault(33) {
            lines.pop();
        }
        let mut acts = Vec::new();
        let mut rows: Vec<(String, String, i64, i64, String, i64, String, Option<i64>, Option<String>, i64)> = Vec::new();
        let mut fpos = 0i64;
        for line in lines {
            let j = parse(line)?;
            let pos = int_of(j.get("position"))?;
            acts.push((
                pos,
                canonical(j.get("recorded").ok_or("recorded")?),
                instant_from(j.get("recorded"))?.us as i64,
                text_of(j.get("actor"))?,
                j.get("approver").and_then(|a| a.as_str()).map(|a| a.to_string()),
            ));
            for f in j.get("facts").and_then(|f| f.as_arr()).ok_or("facts")? {
                let valid = decode(f.get("valid").ok_or("valid")?)?;
                rows.push((
                    text_of(f.get("entity"))?,
                    text_of(f.get("property"))?,
                    instant_of(&valid, self.zone).us as i64,
                    fpos,
                    canonical(f.get("valid").unwrap()),
                    pos,
                    text_of(f.get("kind"))?,
                    match f.get("target") {
                        Some(J::Null) | None => None,
                        x => Some(int_of(x)?),
                    },
                    f.get("label").and_then(|l| l.as_str()).map(|l| l.to_string()),
                    int_of(f.get("value"))?,
                ));
                fpos += 1;
            }
        }
        rows.sort_by(|a, b| (&a.0, &a.1, a.2, a.3).cmp(&(&b.0, &b.1, b.2, b.3)));
        let tx = self.db.transaction().map_err(e)?;
        {
            let mut act =
                tx.prepare("INSERT INTO action(pos, recorded, recorded_us, actor, approver) VALUES (?1, ?2, ?3, ?4, ?5)").map_err(e)?;
            for a in &acts {
                act.execute(params![a.0, a.1, a.2, a.3, a.4]).map_err(e)?;
            }
            let mut fct = tx
                .prepare(
                    "INSERT INTO fact(entity, prop, valid_key, pos, valid, action, kind, target, label, ref)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                )
                .map_err(e)?;
            for r in &rows {
                fct.execute(params![r.0, r.1, r.2, r.3, r.4, r.5, r.6, r.7, r.8, r.9]).map_err(e)?;
            }
            // who refers to whom: from the values the facts name, in the order of the facts
            let mut by_pos: Vec<usize> = (0..rows.len()).collect();
            by_pos.sort_by_key(|&i| rows[i].3);
            let mut val = tx.prepare("SELECT enc FROM value WHERE ref = ?1").map_err(e)?;
            let mut refs = tx.prepare("INSERT INTO refs(prop, target, entity, pos) VALUES (?1, ?2, ?3, ?4)").map_err(e)?;
            for i in by_pos {
                let r = &rows[i];
                let enc: String = val.query_row(params![r.9], |x| x.get(0)).map_err(e)?;
                if let Value::Entity(x) = decode(&parse(&enc)?)? {
                    refs.execute(params![r.1, x.to_string(), r.0, r.3]).map_err(e)?;
                }
            }
        }
        tx.commit().map_err(e)
    }

    /// Everything storage holds, as text: the actions, the index in the
    /// order of the per-entity index, and the values.
    pub fn dump(&self) -> K<String> {
        let mut out = String::new();
        let mut q = self.db.prepare("SELECT pos, recorded || ' ' || recorded_us, actor, ifnull(approver, '-') FROM action ORDER BY pos").map_err(e)?;
        let mut rows = q.query([]).map_err(e)?;
        while let Some(r) = rows.next().map_err(e)? {
            let (a, b, c, d): (i64, String, String, String) = (r.get(0).map_err(e)?, r.get(1).map_err(e)?, r.get(2).map_err(e)?, r.get(3).map_err(e)?);
            out.push_str(&format!("A {a} {b} {c} {d}\n"));
        }
        let mut q = self
            .db
            .prepare(
                "SELECT entity, prop, valid_key, pos, valid, action, kind, ifnull(target, -1), ifnull(label, '-'), ref
                 FROM fact INDEXED BY per_entity ORDER BY entity, prop, valid_key, pos",
            )
            .map_err(e)?;
        let mut rows = q.query([]).map_err(e)?;
        while let Some(r) = rows.next().map_err(e)? {
            let mut parts = Vec::new();
            for i in 0..10 {
                let v: rusqlite::types::Value = r.get(i).map_err(e)?;
                parts.push(format!("{v:?}"));
            }
            out.push_str(&format!("F {}\n", parts.join(" ")));
        }
        let mut q = self.db.prepare("SELECT prop, target, entity, pos FROM refs INDEXED BY who_refers ORDER BY prop, target, pos").map_err(e)?;
        let mut rows = q.query([]).map_err(e)?;
        while let Some(r) = rows.next().map_err(e)? {
            let (a, b, c, d): (String, String, String, i64) = (r.get(0).map_err(e)?, r.get(1).map_err(e)?, r.get(2).map_err(e)?, r.get(3).map_err(e)?);
            out.push_str(&format!("W {a} {b} {c} {d}\n"));
        }
        let mut q = self.db.prepare("SELECT ref, enc FROM value ORDER BY ref").map_err(e)?;
        let mut rows = q.query([]).map_err(e)?;
        while let Some(r) = rows.next().map_err(e)? {
            let (a, b): (i64, String) = (r.get(0).map_err(e)?, r.get(1).map_err(e)?);
            out.push_str(&format!("V {a} {b}\n"));
        }
        Ok(out)
    }
}

impl Drop for Kernel {
    fn drop(&mut self) {
        if self.temporary {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }
}

// --- Through storage -----------------------------------------------------------

/// What criterion 3 found, per case: fact stores built through storage, and
/// those where storage gave other than it was given.
#[derive(Default)]
pub struct Report {
    pub stores: usize,
    pub actions: usize,
    pub facts: usize,
    /// Questions of facts answered by the fast paths, and of them, of a past R.
    pub reads: usize,
    pub past: usize,
    /// Kept values used by the write gate.
    pub kept: usize,
    /// Asked of the kept values: at the latest knowledge, and not.
    pub asked: usize,
    pub asked_past: usize,
    /// Asked of who refers to whom, set against every entity (step 5).
    pub referring: usize,
    pub differ: Vec<String>,
}

thread_local! {
    static REPORT: RefCell<Report> = RefCell::new(Report::default());
}

/// What criterion 3 found since the last call; a new case starts with no
/// facts put through storage.
pub fn take_report() -> Report {
    DONE.with(|d| d.borrow_mut().clear());
    crate::fast::reset();
    REPORT.with(|r| std::mem::take(&mut *r.borrow_mut()))
}

pub fn count(f: impl FnOnce(&mut Report)) {
    REPORT.with(|r| f(&mut r.borrow_mut()));
}

pub fn note(what: String) {
    REPORT.with(|r| {
        let mut r = r.borrow_mut();
        if r.differ.len() < 20 {
            r.differ.push(what);
        } else if r.differ.len() == 20 {
            r.differ.push("…".into());
        }
    });
}

/// The facts as the writer receives them: per action, in order.
fn per_action(facts: &[Fact], actions: &[Action]) -> K<Vec<Written>> {
    let mut out: Vec<Written> = actions.iter().map(|a| Written { action: a.clone(), facts: vec![] }).collect();
    let mut last = 0;
    for f in facts {
        if f.action < last {
            return Err(format!("fact {} belongs to an action before the one of the fact before it", f.order));
        }
        last = f.action;
        let w = out.get_mut(f.action).ok_or("a fact of no action")?;
        if f.recorded.us != w.action.recorded.us || f.recorded.off != w.action.recorded.off {
            return Err(format!("fact {}: recorded at another time than its action", f.order));
        }
        w.facts.push(f.clone());
    }
    Ok(out)
}

/// Groups of varied sizes — 1, 2, 3, 4, 5, then again — so that every
/// boundary of a group is met.
fn grouped(all: Vec<Written>) -> Vec<Vec<Written>> {
    let mut groups = Vec::new();
    let mut size = 1;
    let mut it = all.into_iter().peekable();
    while it.peek().is_some() {
        groups.push(it.by_ref().take(size).collect());
        size = size % 5 + 1;
    }
    groups
}

fn same_fact(a: &Fact, b: &Fact) -> bool {
    format!("{a:?}") == format!("{b:?}")
}

fn same_action(a: &Action, b: &Action) -> bool {
    a.recorded.us == b.recorded.us && a.recorded.off == b.recorded.off && a.actor == b.actor && a.approver == b.approver
}

fn through_checked(facts: &[Fact], actions: &[Action], zone: i64) -> K<(Store, Kernel)> {
    // written in groups by the single writer
    let mut kernel = Kernel::create(zone)?;
    for g in grouped(per_action(facts, actions)?) {
        kernel.write_group(&g)?;
    }
    // written one action at a time
    let mut single = Kernel::create(zone)?;
    for w in per_action(facts, actions)? {
        single.write_group(&[w])?;
    }
    if kernel.journal_bytes()? != single.journal_bytes()? {
        note("the journal written in groups differs from the journal written one at a time".into());
    }
    let followed = kernel.dump()?;
    if followed != single.dump()? {
        note("storage written in groups differs from storage written one at a time".into());
    }
    if let Err(x) = kernel.verify() {
        note(format!("the journal's fingerprints: {x}"));
    }
    let store = kernel.read()?;
    if store.facts.len() != facts.len() || !store.facts.iter().zip(facts).all(|(a, b)| same_fact(a, b)) {
        note("the facts read back differ from the facts written".into());
    }
    if store.actions.len() != actions.len() || !store.actions.iter().zip(actions).all(|(a, b)| same_action(a, b)) {
        note("the actions read back differ from the actions written".into());
    }
    kernel.rebuild()?;
    if kernel.dump()? != followed {
        note("the index rebuilt from the journal differs from the index written while following".into());
    }
    REPORT.with(|r| {
        let mut r = r.borrow_mut();
        r.stores += 1;
        r.actions += actions.len();
        r.facts += facts.len();
    });
    Ok((store, kernel))
}

thread_local! {
    /// The facts already put through storage: the same facts and actions are
    /// written once, and read back once, per run.
    static DONE: RefCell<std::collections::HashMap<[u8; 32], (Vec<Fact>, Vec<Action>, Option<Rc<crate::fast::Fast>>)>> =
        RefCell::new(Default::default());
}

/// The fact store, through storage: written by the single writer, read back.
pub fn through(facts: Vec<Fact>, actions: Vec<Action>, zone: i64) -> Store {
    let mut h = Sha256::new();
    h.update(format!("{zone}|{facts:?}|{actions:?}").as_bytes());
    let key: [u8; 32] = h.finalize().into();
    if let Some((f, a, fast)) = DONE.with(|d| d.borrow().get(&key).cloned()) {
        let mut s = Store::in_memory(f, a, zone);
        s.fast = fast;
        return s;
    }
    match through_checked(&facts, &actions, zone) {
        Ok((mut s, kernel)) => {
            match crate::fast::Fast::new(kernel, &s) {
                Ok(f) => s.fast = Some(Rc::new(f)),
                Err(x) => note(format!("the fast paths failed: {x}")),
            }
            DONE.with(|d| d.borrow_mut().insert(key, (s.facts.clone(), s.actions.clone(), s.fast.clone())));
            s
        }
        Err(x) => {
            note(format!("storage failed: {x}"));
            Store::in_memory(facts, actions, zone)
        }
    }
}
