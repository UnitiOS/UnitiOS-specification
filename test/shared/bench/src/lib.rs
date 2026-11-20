//! The session's shared measuring tools (D-128): the timer and the sheet of
//! results. Used by every measuring run of step 5.
//!
//! The timer keeps every sample, so its shares are exact, not read from
//! buckets: "99 of 100 requests under what" is the 99th sample of 100 in
//! order. Speed on this machine is stated as shares and set against a
//! control (D-130).

use serde_json::{json, Map, Value};
use std::io::Write;
use std::time::Instant;

/// Samples of one kind of request, in nanoseconds.
#[derive(Default, Clone)]
pub struct Timer {
    pub samples: Vec<u64>,
}

/// What a timer gives: the shares that the targets name.
#[derive(Debug, Clone, Copy)]
pub struct Summary {
    pub n: usize,
    pub p50: u64,
    pub p99: u64,
    pub p999: u64,
    pub p9999: u64,
    pub max: u64,
    pub mean: f64,
}

impl Timer {
    pub fn new() -> Timer {
        Timer::default()
    }

    pub fn add(&mut self, ns: u64) {
        self.samples.push(ns);
    }

    /// Times one request.
    pub fn time<T>(&mut self, f: impl FnOnce() -> T) -> T {
        let t = Instant::now();
        let x = f();
        self.add(t.elapsed().as_nanos() as u64);
        x
    }

    pub fn merge(&mut self, o: &Timer) {
        self.samples.extend_from_slice(&o.samples);
    }

    /// The sample under which a share of all samples lie: the smallest
    /// sample with at least that share at or below it.
    fn share(sorted: &[u64], num: u64, den: u64) -> u64 {
        if sorted.is_empty() {
            return 0;
        }
        let k = ((sorted.len() as u64 * num).div_ceil(den)).max(1) as usize;
        sorted[k.min(sorted.len()) - 1]
    }

    pub fn summary(&self) -> Summary {
        let mut s = self.samples.clone();
        s.sort_unstable();
        let total: u128 = s.iter().map(|&x| x as u128).sum();
        Summary {
            n: s.len(),
            p50: Self::share(&s, 50, 100),
            p99: Self::share(&s, 99, 100),
            p999: Self::share(&s, 999, 1000),
            p9999: Self::share(&s, 9999, 10000),
            max: s.last().copied().unwrap_or(0),
            mean: if s.is_empty() { 0.0 } else { total as f64 / s.len() as f64 },
        }
    }
}

pub fn ms(ns: u64) -> f64 {
    ns as f64 / 1e6
}

impl Summary {
    pub fn line(&self) -> String {
        format!(
            "n {}, p50 {:.3} ms, p99 {:.3} ms, p99.9 {:.3} ms, p99.99 {:.3} ms, max {:.3} ms, mean {:.3} ms",
            self.n,
            ms(self.p50),
            ms(self.p99),
            ms(self.p999),
            ms(self.p9999),
            ms(self.max),
            self.mean / 1e6
        )
    }

    pub fn json(&self) -> Value {
        json!({"n": self.n, "p50_ms": ms(self.p50), "p99_ms": ms(self.p99), "p999_ms": ms(self.p999),
               "p9999_ms": ms(self.p9999), "max_ms": ms(self.max), "mean_ms": self.mean / 1e6})
    }
}

fn read(path: &str) -> String {
    std::fs::read_to_string(path).map(|x| x.trim().to_string()).unwrap_or_else(|_| "unknown".into())
}

/// The limits the run sees: cores and memory of its container (cgroup v2).
pub fn limits() -> Value {
    let cpu = read("/sys/fs/cgroup/cpu.max");
    let cores = match cpu.split_whitespace().collect::<Vec<_>>()[..] {
        [q, p] if q != "max" => match (q.parse::<f64>(), p.parse::<f64>()) {
            (Ok(q), Ok(p)) => json!(q / p),
            _ => json!(cpu),
        },
        _ => json!(std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0)),
    };
    let mem = read("/sys/fs/cgroup/memory.max");
    let memory = mem.parse::<u64>().map(|b| json!(format!("{:.1} GB", b as f64 / 1073741824.0))).unwrap_or(json!(mem));
    json!({"cores": cores, "memory": memory})
}

/// The sheet of results: one line of JSON per measure, appended, so that
/// runs made in pieces stay together.
pub struct Sheet {
    path: String,
    run: String,
}

impl Sheet {
    pub fn new(path: &str, run: &str) -> Sheet {
        if let Some(d) = std::path::Path::new(path).parent() {
            let _ = std::fs::create_dir_all(d);
        }
        Sheet { path: path.to_string(), run: run.to_string() }
    }

    /// Writes one measure, and prints it.
    pub fn record(&self, name: &str, s: Option<&Summary>, extra: Value) {
        let mut m = Map::new();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        m.insert("at_unix".into(), json!(now));
        m.insert("run".into(), json!(self.run));
        m.insert("measure".into(), json!(name));
        m.insert("limits".into(), limits());
        m.insert("sqlite".into(), json!(rusqlite::version()));
        if let Some(s) = s {
            m.insert("summary".into(), s.json());
        }
        if let Value::Object(x) = extra {
            m.extend(x);
        }
        let line = Value::Object(m).to_string();
        println!("{name}: {}", s.map(|s| s.line()).unwrap_or_default());
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&self.path).expect("the sheet");
        writeln!(f, "{line}").expect("the sheet");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(xs: impl IntoIterator<Item = u64>) -> Summary {
        let mut t = Timer::new();
        xs.into_iter().for_each(|x| t.add(x));
        t.summary()
    }

    #[test]
    fn shares_are_exact() {
        let s = of((1..=10_000).rev());
        assert_eq!((s.n, s.p50, s.p99, s.p999, s.p9999, s.max), (10_000, 5_000, 9_900, 9_990, 9_999, 10_000));
        assert_eq!(s.mean, 5_000.5);
        // 99 of 100 under the share: one slow request in a hundred is not under it
        let s = of((0..100).map(|i| if i == 0 { 1_000 } else { 1 }));
        assert_eq!((s.p99, s.max), (1, 1_000));
        let s = of((0..100).map(|i| if i < 2 { 1_000 } else { 1 }));
        assert_eq!(s.p99, 1_000);
        // a count that does not divide: 99% of 150 is 148.5 samples, so the 149th
        let s = of(1..=150);
        assert_eq!((s.p50, s.p99, s.p999), (75, 149, 150));
        let s = of([42]);
        assert_eq!((s.p50, s.p99, s.max), (42, 42, 42));
        assert_eq!(of([]).n, 0);
    }
}
