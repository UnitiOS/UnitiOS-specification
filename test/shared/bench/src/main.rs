//! Stage 5.1 of step 5: the speed of the disk, and the control of the machine.
//!
//!   bench disk    --dir D --where LABEL [--n 5000] [--sheet F] [--run R]
//!   bench control [--threads 4] [--secs 60] [--sheet F] [--run R]
//!
//! The disk: the path of writing rests on one wait for the disk (D-128),
//! guessed at 1 - 3 ms. Measured as the kernel waits: a record appended to a
//! file and made durable (fdatasync, as the journal does), and a SQLite
//! transaction committed in WAL mode, as the value store and the index do.
//!
//! The control (D-130): (1) threads that only read the clock — a gap is time
//! the thread was not running at all, the machine and not the program; (2) a
//! fixed unit of work timed again and again — its spread is what the machine
//! adds to any request, the floor under every share measured later.

use bench::{Sheet, Timer};
use serde_json::json;
use std::collections::HashMap;
use std::hint::black_box;
use std::io::Write;
use std::time::{Duration, Instant};

struct Args(HashMap<String, String>);

impl Args {
    fn parse(v: &[String]) -> Args {
        let mut m = HashMap::new();
        let mut i = 0;
        while i + 1 < v.len() {
            m.insert(v[i].trim_start_matches("--").to_string(), v[i + 1].clone());
            i += 2;
        }
        Args(m)
    }
    fn text(&self, k: &str, d: &str) -> String {
        self.0.get(k).cloned().unwrap_or_else(|| d.to_string())
    }
    fn n(&self, k: &str, d: u64) -> u64 {
        self.0.get(k).and_then(|x| x.parse().ok()).unwrap_or(d)
    }
}

fn disk(a: &Args, sheet: &Sheet) {
    let dir = a.text("dir", "/data");
    let place = a.text("where", &dir);
    let n = a.n("n", 5000);
    std::fs::create_dir_all(&dir).unwrap();
    for size in [256usize, 4096, 65536] {
        let path = format!("{dir}/append-{size}");
        let _ = std::fs::remove_file(&path);
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path).unwrap();
        let record = vec![7u8; size];
        let mut t = Timer::new();
        for _ in 0..n {
            t.time(|| {
                f.write_all(&record).unwrap();
                f.sync_data().unwrap();
            });
        }
        let _ = std::fs::remove_file(&path);
        sheet.record(
            &format!("disk: append {size} B and fdatasync, {place}"),
            Some(&t.summary()),
            json!({"where": place, "bytes": size}),
        );
    }
    for sync in ["FULL", "NORMAL"] {
        let path = format!("{dir}/commit.sqlite");
        for x in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{path}{x}"));
        }
        let mut c = rusqlite::Connection::open(&path).unwrap();
        c.execute_batch(&format!("PRAGMA journal_mode=WAL; PRAGMA synchronous={sync};")).unwrap();
        c.execute("CREATE TABLE v(id INTEGER PRIMARY KEY, x BLOB NOT NULL)", []).unwrap();
        let row = vec![7u8; 256];
        let mut t = Timer::new();
        for i in 0..n {
            t.time(|| {
                let tx = c.transaction().unwrap();
                tx.execute("INSERT INTO v(id, x) VALUES (?1, ?2)", rusqlite::params![i as i64, &row]).unwrap();
                tx.commit().unwrap();
            });
        }
        drop(c);
        for x in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{path}{x}"));
        }
        sheet.record(
            &format!("disk: SQLite commit of one row, WAL, synchronous={sync}, {place}"),
            Some(&t.summary()),
            json!({"where": place, "synchronous": sync}),
        );
    }
}

/// A fixed unit of work: about 10 µs of arithmetic on this machine, no memory.
fn unit(seed: u64) -> u64 {
    let mut x = seed | 1;
    for _ in 0..4000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
    }
    x
}

fn control(a: &Args, sheet: &Sheet) {
    let threads = a.n("threads", 4) as usize;
    let secs = a.n("secs", 60);
    // (1) threads that only read the clock
    let deadline = Instant::now() + Duration::from_secs(secs);
    let gaps: Vec<(Timer, u64)> = std::thread::scope(|s| {
        let v: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(move || {
                    let mut t = Timer::new();
                    let mut stalled = 0u64;
                    let mut last = Instant::now();
                    loop {
                        let now = Instant::now();
                        let gap = (now - last).as_nanos() as u64;
                        if gap > 20_000 {
                            t.add(gap);
                            stalled += gap;
                        }
                        last = now;
                        if now >= deadline {
                            break;
                        }
                    }
                    (t, stalled)
                })
            })
            .collect();
        v.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut all = Timer::new();
    let mut stalled = 0;
    for (t, s) in &gaps {
        all.merge(t);
        stalled += s;
    }
    let over_1ms = all.samples.iter().filter(|&&g| g > 1_000_000).count();
    let over_10ms = all.samples.iter().filter(|&&g| g > 10_000_000).count();
    sheet.record(
        &format!("control: gaps over 20 µs, {threads} threads reading the clock for {secs} s"),
        Some(&all.summary()),
        json!({"threads": threads, "secs": secs, "share_of_time_stalled": stalled as f64 / (secs as f64 * 1e9 * threads as f64),
               "gaps_over_1ms": over_1ms, "gaps_over_10ms": over_10ms}),
    );
    // (2) a fixed unit of work, timed again and again
    let deadline = Instant::now() + Duration::from_secs(secs);
    let units: Vec<Timer> = std::thread::scope(|s| {
        let v: Vec<_> = (0..threads)
            .map(|i| {
                s.spawn(move || {
                    let mut t = Timer::new();
                    let mut k = i as u64;
                    while Instant::now() < deadline {
                        k = t.time(|| black_box(unit(black_box(k))));
                    }
                    t
                })
            })
            .collect();
        v.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut all = Timer::new();
    units.iter().for_each(|t| all.merge(t));
    let s = all.summary();
    sheet.record(
        &format!("control: a fixed unit of work, {threads} threads for {secs} s"),
        Some(&s),
        json!({"threads": threads, "secs": secs, "p99_over_p50": s.p99 as f64 / s.p50 as f64,
               "p9999_over_p50": s.p9999 as f64 / s.p50 as f64}),
    );
}

fn main() {
    let v: Vec<String> = std::env::args().collect();
    let a = Args::parse(&v[2.min(v.len())..]);
    let sheet = Sheet::new(&a.text("sheet", "/results/sheet.jsonl"), &a.text("run", "unnamed"));
    match v.get(1).map(String::as_str) {
        Some("disk") => disk(&a, &sheet),
        Some("control") => control(&a, &sheet),
        _ => eprintln!("bench disk|control [--name value ...]"),
    }
}
