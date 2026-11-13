//! The first gate for Rust: a mini evaluator, measured.
//! Not product code. See ../README.md for the question and the thresholds.

mod expr;
mod num;
mod store;

use expr::{num as eval_num, Ctx, Model};
use num::Num;
use rayon::prelude::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};
use store::{Dense, Keyed, Linked, Part};

// ---------- small tools ----------

fn rss_kb() -> u64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    s.lines()
        .find(|l| l.starts_with("VmRSS:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|x| x.parse().ok())
        .unwrap_or(0)
}

struct Rng(u64);

impl Rng {
    #[inline]
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    #[inline]
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// Times in nanoseconds, in buckets about 6% wide; the largest kept exactly.
#[derive(Clone)]
struct Hist {
    b: Vec<u64>,
    n: u64,
    max: u64,
}

impl Hist {
    fn new() -> Hist {
        Hist { b: vec![0; 976], n: 0, max: 0 }
    }
    #[inline]
    fn idx(v: u64) -> usize {
        if v < 16 {
            v as usize
        } else {
            let e = 63 - v.leading_zeros() as usize;
            (e - 3) * 16 + ((v >> (e - 4)) & 15) as usize
        }
    }
    fn low(i: usize) -> u64 {
        if i < 16 {
            i as u64
        } else {
            (16 + (i % 16) as u64) << (i / 16 + 3 - 4)
        }
    }
    #[inline]
    fn add(&mut self, v: u64) {
        self.b[Self::idx(v)] += 1;
        self.n += 1;
        if v > self.max {
            self.max = v;
        }
    }
    fn merge(&mut self, o: &Hist) {
        for (a, b) in self.b.iter_mut().zip(&o.b) {
            *a += b;
        }
        self.n += o.n;
        self.max = self.max.max(o.max);
    }
    fn pct(&self, p: f64) -> u64 {
        let want = (self.n as f64 * p).ceil() as u64;
        let mut seen = 0;
        for (i, c) in self.b.iter().enumerate() {
            seen += c;
            if seen >= want && *c > 0 {
                return Self::low(i);
            }
        }
        self.max
    }
    fn above(&self, ns: u64) -> u64 {
        let i = Self::idx(ns);
        self.b[i + 1..].iter().sum()
    }
    fn line(&self) -> String {
        let us = |v: u64| v as f64 / 1000.0;
        format!(
            "n={} p50={:.2}us p99={:.2}us p99.9={:.2}us p99.99={:.2}us max={:.2}us over_1ms={} over_5ms={} over_10ms={}",
            self.n,
            us(self.pct(0.5)),
            us(self.pct(0.99)),
            us(self.pct(0.999)),
            us(self.pct(0.9999)),
            us(self.max),
            self.above(1_000_000),
            self.above(5_000_000),
            self.above(10_000_000)
        )
    }
}

struct Args(HashMap<String, String>);

impl Args {
    fn parse(it: impl Iterator<Item = String>) -> Args {
        Args(it.filter_map(|a| a.split_once('=').map(|(k, v)| (k.to_string(), v.to_string()))).collect())
    }
    fn text(&self, k: &str, d: &str) -> String {
        self.0.get(k).cloned().unwrap_or_else(|| d.to_string())
    }
    fn n(&self, k: &str, d: u64) -> u64 {
        self.0.get(k).map(|v| v.parse().expect("a number")).unwrap_or(d)
    }
    fn f(&self, k: &str, d: f64) -> f64 {
        self.0.get(k).map(|v| v.parse().expect("a number")).unwrap_or(d)
    }
    fn list(&self, k: &str, d: &str) -> Vec<usize> {
        self.text(k, d).split(',').map(|x| x.parse().expect("a number")).collect()
    }
}

fn load_model(a: &Args, lazy: bool) -> Model {
    let path = a.text("rules", "/work/rules.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    expr::load(&text, lazy).expect("rules.json")
}

// ---------- synthetic orders, from a seed ----------

struct Gen {
    seed: u64,
    hard_per_1000: u64,
    discounts: Vec<Num>,
    hundred: Num,
    e8: Num,
}

impl Gen {
    fn new(seed: u64, hard_per_1000: u64) -> Gen {
        let d = ["0", "0.05", "0.1", "0.125", "0.15", "0.2", "0.25", "0.075"];
        Gen {
            seed,
            hard_per_1000,
            discounts: d.iter().map(|x| Num::parse(x).unwrap()).collect(),
            hundred: Num::int(100),
            e8: Num::int(100_000_000),
        }
    }
    /// Fills `lines` with 5–50 lines (quantity, price); returns discount and limit.
    fn order(&self, order_no: u64, lines: &mut Vec<(Num, Num)>) -> (Num, Num) {
        let mut r = Rng(self.seed ^ order_no.wrapping_mul(0xA24B_AED4_963E_E407));
        let k = 5 + r.below(46);
        lines.clear();
        for _ in 0..k {
            if r.below(1000) < self.hard_per_1000 {
                // large and fine: the amount leaves the fast path
                let q = Num::int((1_000_000_000 + r.below(999_000_000_000)) as i64);
                let p = Num::int((100_000_000 + r.below(99_999_900_000_000)) as i64).div(&self.e8).unwrap();
                lines.push((q, p));
            } else {
                let q = Num::int(1 + r.below(1000) as i64);
                let p = Num::int(100 + r.below(9_999_900) as i64).div(&self.hundred).unwrap();
                lines.push((q, p));
            }
        }
        let disc = self.discounts[r.below(self.discounts.len() as u64) as usize].clone();
        let limit = Num::int(100_000_000 + r.below(1_100_000_000) as i64);
        (disc, limit)
    }
}

// ---------- verify: identical to Python's exact fractions ----------

struct Row<'a>(&'a [Num]);

impl Ctx for Row<'_> {
    fn field(&self, s: u32) -> &Num {
        &self.0[s as usize]
    }
    fn parent(&self, _: u32) -> &Num {
        unreachable!()
    }
}

fn compare(name: &str, got: &str, dir: &str, file: &str) -> u64 {
    let want = std::fs::read_to_string(format!("{dir}/{file}.expected")).expect("expected file");
    let (g, w): (Vec<&str>, Vec<&str>) = (got.lines().collect(), want.lines().collect());
    let mut diff = (g.len() as i64 - w.len() as i64).unsigned_abs();
    for (i, (a, b)) in g.iter().zip(&w).enumerate() {
        if a != b {
            if diff < 3 {
                println!("  DIFFERENT {name} line {}: got {a} want {b}", i + 1);
            }
            diff += 1;
        }
    }
    println!("verify {name}: compared={} different={}", w.len(), diff);
    diff
}

fn verify(a: &Args) {
    let dir = a.text("dir", "/data/cases");
    let strict = load_model(a, false);
    let lazy = load_model(a, true);
    let mut bad = 0;

    // 1. single operations
    let mut out = String::new();
    for l in std::fs::read_to_string(format!("{dir}/ops.txt")).expect("ops.txt").lines() {
        let mut p = l.split('\t');
        let (op, x, y) = (p.next().unwrap(), Num::parse(p.next().unwrap()).unwrap(), Num::parse(p.next().unwrap()).unwrap());
        let r = match op {
            "add" => x.add(&y).to_string(),
            "sub" => x.sub(&y).to_string(),
            "mul" => x.mul(&y).to_string(),
            "div" => x.div(&y).expect("div by zero in test data").to_string(),
            "lt" => (x.cmp(&y) == std::cmp::Ordering::Less).to_string(),
            "eq" => (x.cmp(&y) == std::cmp::Ordering::Equal).to_string(),
            "cmp" => (x.cmp(&y) as i32).to_string(),
            _ => panic!("unknown op {op}"),
        };
        out.push_str(&r);
        out.push('\n');
    }
    std::fs::write(format!("{dir}/ops.out"), &out).unwrap();
    bad += compare("operations", &out, &dir, "ops");

    // 2. the three kinds of rule, through both layouts
    let k = Linked::new(&strict);
    let (mut dense, mut keyed) = (Dense::new(&k), Keyed::new(&k));
    let text = std::fs::read_to_string(format!("{dir}/orders.txt")).expect("orders.txt");
    let mut cur: Option<(Num, Num)> = None;
    let mut lines: Vec<(Num, Num)> = Vec::new();
    let mut order_no = 0u64;
    let mut flush = |cur: &mut Option<(Num, Num)>, lines: &mut Vec<(Num, Num)>, order_no: &mut u64| {
        if let Some((d, l)) = cur.take() {
            let mut copy = lines.clone();
            dense.push_order(*order_no, d.clone(), l.clone(), lines, &k);
            keyed.push_order(*order_no, d, l, &mut copy, &k);
            *order_no += 1;
        }
    };
    for l in text.lines() {
        let p: Vec<&str> = l.split('\t').collect();
        if p[0] == "O" {
            flush(&mut cur, &mut lines, &mut order_no);
            cur = Some((Num::parse(p[1]).unwrap(), Num::parse(p[2]).unwrap()));
        } else {
            lines.push((Num::parse(p[1]).unwrap(), Num::parse(p[2]).unwrap()));
        }
    }
    flush(&mut cur, &mut lines, &mut order_no);
    let (mut od, mut ok) = (String::new(), String::new());
    for oi in 0..dense.n_orders() {
        dense.compute_order(oi, &k);
        keyed.compute_order(oi, &k);
        dense.dump(oi, &k, &mut od);
        keyed.dump(oi, &k, &mut ok);
    }
    std::fs::write(format!("{dir}/orders.out"), &od).unwrap();
    bad += compare("rules, dense layout", &od, &dir, "orders");
    bad += compare("rules, keyed layout", &ok, &dir, "orders");
    println!("  values not on the fast path: {} of {}", dense.n_big(), dense.n_values());

    // 3. the heavy formula, both ways of keeping the running value
    for (name, m) in [("reduced at every step", &strict), ("reduced at the end", &lazy)] {
        let f = m.formula("reserve");
        let slot = |x: &str| m.slot("policy", x) as usize;
        let mut out = String::new();
        for l in std::fs::read_to_string(format!("{dir}/policies.txt")).expect("policies.txt").lines() {
            let p: Vec<&str> = l.split('\t').collect();
            let mut row = vec![Num::zero(); m.slots["policy"].len()];
            for (i, x) in ["rate", "premium", "months", "initial"].iter().enumerate() {
                row[slot(x)] = Num::parse(p[i]).unwrap();
            }
            out.push_str(&eval_num::<Num, _>(f, &Row(&row), None).expect("reserve").to_string());
            out.push('\n');
        }
        bad += compare(&format!("heavy formula, {name}"), &out, &dir, "policies");
    }

    println!("verify total different: {bad}");
    println!("RESULT correct: {}", if bad == 0 { "PASS" } else { "FAIL" });
    if bad != 0 {
        std::process::exit(1);
    }
}

// ---------- speed and memory ----------

fn build<P: Part>(k: &Linked, g: &Gen, n_parts: usize, per_part: usize) -> Vec<P> {
    (0..n_parts)
        .into_par_iter()
        .map(|pi| {
            let mut p = P::new(k);
            let mut lines = Vec::new();
            for j in 0..per_part {
                let no = (pi * per_part + j) as u64;
                let (d, l) = g.order(no, &mut lines);
                p.push_order(no, d, l, &mut lines, k);
            }
            p
        })
        .collect()
}

fn pool(threads: usize) -> rayon::ThreadPool {
    rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap()
}

/// One action after another on `threads` threads, each on its own parts.
/// `insert_per_1000` of them add a new order instead of changing one.
fn run_actions<P: Part>(
    parts: &mut [P],
    k: &Linked,
    g: &Gen,
    secs: f64,
    threads: usize,
    insert_per_1000: u64,
    next_order: &AtomicU64,
) -> (Hist, Hist, u64) {
    let chunk = parts.len().div_ceil(threads);
    let deadline = Instant::now() + Duration::from_secs_f64(secs);
    let results: Vec<(Hist, Hist, u64)> = std::thread::scope(|s| {
        let hs: Vec<_> = parts
            .chunks_mut(chunk)
            .enumerate()
            .map(|(ti, mine)| {
                s.spawn(move || {
                    let mut r = Rng(0xC0FFEE ^ (ti as u64) << 32);
                    let (mut ha, mut hi, mut vals) = (Hist::new(), Hist::new(), 0u64);
                    let mut lines = Vec::new();
                    loop {
                        let pi = r.below(mine.len() as u64) as usize;
                        let p = &mut mine[pi];
                        let t1;
                        if r.below(1000) < insert_per_1000 {
                            let no = next_order.fetch_add(1, Ordering::Relaxed);
                            let (d, l) = g.order(no, &mut lines);
                            let t0 = Instant::now();
                            p.push_order(no, d, l, &mut lines, k);
                            vals += p.compute_order(p.n_orders() - 1, k) as u64;
                            t1 = Instant::now();
                            hi.add((t1 - t0).as_nanos() as u64);
                        } else {
                            let oi = r.below(p.n_orders() as u64) as usize;
                            let d = g.discounts[r.below(g.discounts.len() as u64) as usize].clone();
                            let t0 = Instant::now();
                            p.set_discount(oi, d, k);
                            vals += p.compute_order(oi, k) as u64;
                            t1 = Instant::now();
                            ha.add((t1 - t0).as_nanos() as u64);
                        }
                        if t1 >= deadline {
                            break;
                        }
                    }
                    (ha, hi, vals)
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let (mut ha, mut hi, mut vals) = (Hist::new(), Hist::new(), 0);
    for (a, i, v) in &results {
        ha.merge(a);
        hi.merge(i);
        vals += v;
    }
    (ha, hi, vals)
}

fn speed<P: Part>(a: &Args, label: &str) {
    let m = load_model(a, false);
    let k = Linked::new(&m);
    let orders = a.n("orders", 1_000_000) as usize;
    let per_part = a.n("per_part", 512) as usize;
    let g = Gen::new(a.n("seed", 20261113), a.n("hard", 10));
    let threads = a.list("threads", "1,4");
    let secs = a.f("secs", 10.0);
    let n_parts = orders.div_ceil(per_part);
    println!("== speed, layout={label} orders={} parts={n_parts} hard_per_1000={} ==", n_parts * per_part, g.hard_per_1000);
    println!("size of one number in memory: {} bytes", std::mem::size_of::<Num>());

    let rss0 = rss_kb();
    let t = Instant::now();
    let mut parts: Vec<P> = build(&k, &g, n_parts, per_part);
    let values: usize = parts.iter().map(Part::n_values).sum();
    let rss1 = rss_kb();
    println!("built in {:.1}s: values={values} memory={} MB", t.elapsed().as_secs_f64(), (rss1 - rss0) / 1024);
    let all: usize = parts.par_iter_mut().map(|p| (0..p.n_orders()).map(|oi| p.compute_order(oi, &k)).sum::<usize>()).sum();
    let rss2 = rss_kb();
    let big: usize = parts.par_iter().map(Part::n_big).sum();
    println!(
        "MEMORY {label}: {:.1} bytes per kept value (after computing: {} MB for {values} values; {big} not on the fast path; computed values={all})",
        (rss2 - rss0) as f64 * 1024.0 / values as f64,
        (rss2 - rss0) / 1024
    );

    // pattern B: everything again, on every core
    for &t in &threads {
        let p = pool(t);
        let mut best = (0.0f64, 0.0f64);
        for _ in 0..3 {
            let t0 = Instant::now();
            let n: usize = p.install(|| parts.par_iter_mut().map(|x| (0..x.n_orders()).map(|oi| x.compute_lines(oi, &k)).sum::<usize>()).sum());
            let simple = n as f64 / t0.elapsed().as_secs_f64();
            let t0 = Instant::now();
            let n: usize = p.install(|| parts.par_iter_mut().map(|x| (0..x.n_orders()).map(|oi| x.compute_order(oi, &k)).sum::<usize>()).sum());
            let every = n as f64 / t0.elapsed().as_secs_f64();
            best = (best.0.max(simple), best.1.max(every));
        }
        println!(
            "ALL-AGAIN {label} threads={t}: simple rule {:.2} M/s per core ({:.2} M/s in all); three kinds together {:.2} M/s per core ({:.2} M/s in all)",
            best.0 / t as f64 / 1e6,
            best.0 / 1e6,
            best.1 / t as f64 / 1e6,
            best.1 / 1e6
        );
    }

    // pattern A: one action arrives, 7–52 values are computed again
    let next = AtomicU64::new((n_parts * per_part) as u64);
    for &t in &threads {
        let (h, _, vals) = run_actions(&mut parts, &k, &g, secs, t, 0, &next);
        println!(
            "ACTIONS {label} threads={t}: {:.0} actions/s per core, {:.2} M values/s per core; one action: {}",
            h.n as f64 / secs / t as f64,
            vals as f64 / secs / t as f64 / 1e6,
            h.line()
        );
    }
}

// ---------- the heavy formula ----------

fn heavy(a: &Args) {
    let cases = [("0.05", "1250000.50"), ("0.0375", "830000.25"), ("0.0425", "99999.99"), ("1/30", "500000")];
    println!("== heavy formula: compound interest, 360 steps ==");
    for (name, lazy, n) in [("reduced at every step", false, a.n("n_strict", 60)), ("reduced at the end", true, a.n("n_lazy", 2000))] {
        let m = load_model(a, lazy);
        let f = m.formula("reserve");
        let slot = |x: &str| m.slot("policy", x) as usize;
        let rows: Vec<Vec<Num>> = cases
            .iter()
            .map(|(rate, prem)| {
                let mut row = vec![Num::zero(); m.slots["policy"].len()];
                row[slot("rate")] = Num::parse(rate).unwrap();
                row[slot("premium")] = Num::parse(prem).unwrap();
                row[slot("months")] = Num::int(a.n("months", 360) as i64);
                row
            })
            .collect();
        for (ci, row) in rows.iter().enumerate() {
            let t0 = Instant::now();
            let mut last = Num::zero();
            for _ in 0..n {
                last = eval_num::<Num, _>(f, &Row(row), None).unwrap();
            }
            let us = t0.elapsed().as_secs_f64() * 1e6 / n as f64;
            let (dn, dd) = last.digits();
            println!("HEAVY {name}: rate={} one evaluation={us:.0}us digits={dn}/{dd}", cases[ci].0);
        }
        if lazy {
            for t in a.list("threads", "1,4") {
                let total = 4000usize;
                let t0 = Instant::now();
                pool(t).install(|| (0..total).into_par_iter().for_each(|i| drop(eval_num::<Num, _>(f, &Row(&rows[i % rows.len()]), None).unwrap())));
                let s = t0.elapsed().as_secs_f64();
                println!("HEAVY {name} threads={t}: {:.0} evaluations/s in all, {:.0} per core", total as f64 / s, total as f64 / s / t as f64);
            }
        }
    }
}

// ---------- pauses with a large memory ----------

fn heartbeat(stop: &AtomicBool) -> Hist {
    let mut h = Hist::new();
    while !stop.load(Ordering::Relaxed) {
        let t0 = Instant::now();
        std::thread::sleep(Duration::from_millis(1));
        h.add((t0.elapsed().as_nanos() as u64).saturating_sub(1_000_000));
    }
    h
}

fn pause(a: &Args) {
    let m = load_model(a, false);
    let k = Linked::new(&m);
    let g = Gen::new(a.n("seed", 20261113), a.n("hard", 10));
    let target_kb = (a.f("gb", 30.0) * 1024.0 * 1024.0) as u64;
    let n_parts = a.n("parts", 16384) as usize;
    let per_round = a.n("per_round", 8) as usize;
    let threads = a.n("threads", 4) as usize;
    let secs = a.f("secs", 120.0);
    let inserts = a.n("inserts", 50);
    println!("== pauses: keyed layout, target {:.0} GB, parts={n_parts}, threads={threads}, {secs}s, new orders {inserts} per 1000 actions ==", a.f("gb", 30.0));

    let stop = AtomicBool::new(false);
    let idle = std::thread::scope(|s| {
        let h = s.spawn(|| heartbeat(&stop));
        std::thread::sleep(Duration::from_secs(5));
        stop.store(true, Ordering::Relaxed);
        h.join().unwrap()
    });
    println!("HEARTBEAT idle, small memory (lateness of a 1 ms sleep): {}", idle.line());

    let t0 = Instant::now();
    let mut parts: Vec<Keyed> = (0..n_parts).map(|_| Keyed::new(&k)).collect();
    let mut round = 0usize;
    while rss_kb() < target_kb {
        parts.par_iter_mut().enumerate().for_each(|(pi, p)| {
            let mut lines = Vec::new();
            for j in 0..per_round {
                let no = (pi + n_parts * (round * per_round + j)) as u64;
                let (d, l) = g.order(no, &mut lines);
                p.push_order(no, d, l, &mut lines, &k);
                p.compute_order(p.n_orders() - 1, &k);
            }
        });
        round += 1;
    }
    let values: usize = parts.iter().map(Part::n_values).sum();
    let orders: usize = parts.iter().map(Part::n_orders).sum();
    let rss = rss_kb();
    let (slot, cap) = parts.iter().map(Keyed::slot_bytes_and_capacity).fold((0, 0), |x, y| (y.0, x.1 + y.1));
    println!(
        "built in {:.0}s: orders={orders} values={values} memory={:.1} GB = {:.1} bytes per kept value (map slots: {cap} of {slot} bytes, {:.0}% used)",
        t0.elapsed().as_secs_f64(),
        rss as f64 / 1048576.0,
        rss as f64 * 1024.0 / values as f64,
        values as f64 * 100.0 / cap as f64
    );

    let next = AtomicU64::new((n_parts * (round * per_round + 1)) as u64);
    let stop = AtomicBool::new(false);
    let (res, beat) = std::thread::scope(|s| {
        let h = s.spawn(|| heartbeat(&stop));
        let res = run_actions(&mut parts, &k, &g, secs, threads, inserts, &next);
        stop.store(true, Ordering::Relaxed);
        (res, h.join().unwrap())
    });
    let (ha, hi, vals) = res;
    let values2: usize = parts.iter().map(Part::n_values).sum();
    println!("PAUSE actions (7–52 values again): {}", ha.line());
    println!("PAUSE new orders (the store grows): {}", hi.line());
    println!("PAUSE heartbeat under load: {}", beat.line());
    println!(
        "PAUSE throughput: {:.0} actions/s per core, {:.2} M values/s per core; values {values} -> {values2}; memory {:.1} -> {:.1} GB",
        (ha.n + hi.n) as f64 / secs / threads as f64,
        vals as f64 / secs / threads as f64 / 1e6,
        rss as f64 / 1048576.0,
        rss_kb() as f64 / 1048576.0
    );
    let worst = ha.max.max(hi.max).max(beat.max);
    println!("RESULT pauses: longest {:.2} ms -> {}", worst as f64 / 1e6, if worst <= 10_000_000 { "PASS" } else { "FAIL" });
}

// ---------- a control: is the machine itself still? ----------

/// Threads that only read the clock, with no memory and no work. A gap between
/// two readings is time in which the thread was not running at all: the
/// machine, not the program.
fn stall(a: &Args) {
    let threads = a.n("threads", 4) as usize;
    let secs = a.f("secs", 60.0);
    let deadline = Instant::now() + Duration::from_secs_f64(secs);
    let hs: Vec<Hist> = std::thread::scope(|s| {
        let v: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(move || {
                    let mut h = Hist::new();
                    let mut last = Instant::now();
                    loop {
                        let t = Instant::now();
                        let gap = (t - last).as_nanos() as u64;
                        if gap > 20_000 {
                            h.add(gap);
                        }
                        last = t;
                        if t >= deadline {
                            break;
                        }
                    }
                    h
                })
            })
            .collect();
        v.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut h = Hist::new();
    hs.iter().for_each(|x| h.merge(x));
    println!("STALL control, {threads} threads reading the clock for {secs}s; gaps over 20 us: {}", h.line());
}

// ---------- small reads from SQLite ----------

fn sqlite(a: &Args) {
    let rows = a.n("rows", 5_000_000);
    let reads = a.n("reads", 1_000_000);
    println!("== SQLite {}: {reads} small reads by key, table of {rows} rows ==", rusqlite::version());
    for (name, path, cache_kb) in [("file, default cache", a.text("path", "/data/gate.sqlite"), 2_000), ("file, cache 1 GB", a.text("path", "/data/gate.sqlite"), 1_000_000), ("in memory", ":memory:".to_string(), 2_000)] {
        if path != ":memory:" {
            let _ = std::fs::remove_file(&path);
        }
        let mut c = rusqlite::Connection::open(&path).unwrap();
        c.pragma_update(None, "journal_mode", "WAL").unwrap();
        c.pragma_update(None, "cache_size", -(cache_kb as i64)).unwrap();
        c.execute("create table kv(id integer primary key, v blob not null)", []).unwrap();
        let t0 = Instant::now();
        let tx = c.transaction().unwrap();
        {
            let mut ins = tx.prepare("insert into kv(id, v) values (?1, ?2)").unwrap();
            let mut r = Rng(7);
            for id in 0..rows {
                let v: [u8; 32] = std::array::from_fn(|_| r.next() as u8);
                ins.execute(rusqlite::params![id as i64, &v[..]]).unwrap();
            }
        }
        tx.commit().unwrap();
        let fill = t0.elapsed().as_secs_f64();
        let mut q = c.prepare("select v from kv where id = ?1").unwrap();
        let mut r = Rng(11);
        let mut sum = 0u64;
        let mut h = Hist::new();
        let t0 = Instant::now();
        for _ in 0..reads {
            let id = r.below(rows) as i64;
            let t = Instant::now();
            let v: Vec<u8> = q.query_row([id], |row| row.get(0)).unwrap();
            h.add(t.elapsed().as_nanos() as u64);
            sum += v[0] as u64;
        }
        let s = t0.elapsed().as_secs_f64();
        println!("SQLITE {name}: filled in {fill:.1}s; {reads} reads in {s:.2}s = {:.2} us a read; {} (check {sum})", s * 1e6 / reads as f64, h.line());
    }
}

fn main() {
    let mut it = std::env::args().skip(1);
    let mode = it.next().unwrap_or_default();
    let a = Args::parse(it);
    match mode.as_str() {
        "verify" => verify(&a),
        "speed" => match a.text("store", "keyed").as_str() {
            "dense" => speed::<Dense>(&a, "dense"),
            _ => speed::<Keyed>(&a, "keyed"),
        },
        "heavy" => heavy(&a),
        "pause" => pause(&a),
        "stall" => stall(&a),
        "sqlite" => sqlite(&a),
        _ => eprintln!("usage: gate verify|speed|heavy|pause|stall|sqlite [key=value ...]"),
    }
}
