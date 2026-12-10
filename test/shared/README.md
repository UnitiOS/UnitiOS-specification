# Shared tools of the joint session

Tools used by several checks of [the joint session on storage and speed](../README.md#the-joint-session-on-storage-and-speed) (D-112): kept here, reused until the session closes, never product code; kept as a reference afterwards (D-135).

| Tool | What it does | Made in |
|---|---|---|
| [`bench/`](bench/) — the timer | Keeps every sample of a kind of request, so that its shares are exact: "99 of 100 under what" is the 99th sample of 100 in order, not read from buckets. Proved by a test, with two faults planted in it | [Step 5](../Q-15-measure/README.md), stage 5.1 |
| `bench/` — the sheet of results | One line of JSON per measure, appended: the run, the measure, the limits of cores and memory the container sees, the version of SQLite, and the shares | Stage 5.1 |
| `bench disk` | The wait for the disk, as the kernel waits: a record appended and made durable (`fdatasync`), and a SQLite commit in WAL mode, `synchronous` FULL and NORMAL | Stage 5.1 |
| `bench control` | The control of the machine (D-130): threads that only read the clock, and a fixed unit of work timed again and again | Stage 5.1 |
| [`insurer/model.py`](insurer/model.py) — the model | One module shaped like the insurer (D-128), `insurer/policy@v1`: policies, claims, bills, payments; a cap on the claims of a policy, read by every claim; a valuation over up to 480 months; the system's forms — settings and eight kinds of action. 20 examples, their results worked out by hand with exact fractions; three faults planted in it (`MODEL_FAULT`) | Stage 5.2 |
| [`insurer/generate.py`](insurer/generate.py) — the generator | One file of actions from a fixed seed, every action a call of a kind of action: a migration of the policies' full history, then live days at the mix of the reference loads, backdated corrections 2%; hard cases marked. The same bytes on every run. *Stage 5.4:* `--corrections`, per mille of a day's plain work — 21 (the default, 2% of all actions), 5 (0.5%), 114 (10%); the default's output unchanged, byte for byte | Stage 5.2 |
| [`insurer/check.py`](insurer/check.py) — the generator's judge | Every call fits the model, names entities that exist, and keeps the valid times of the rules; the mix follows the knobs. Four faults planted in the generator (`GEN_FAULT`), every one caught | Stage 5.2 |

Rust, on Linux in Docker. SQLite 3.54.1, bundled by `rusqlite` 0.43.0 — the version of [the facts of the products](../../implementation/components/c1-kernel.md#product-facts-checked-for-part-s3-13-nov-2026).

## How to run

From `test/`, with Docker; on Windows, prefix with `MSYS_NO_PATHCONV=1` in Git Bash:

```
python -I -X utf8 shared/insurer/model.py                       # the model -> shared/insurer/insurer.policy@v1.json
python -I -X utf8 shared/insurer/generate.py --actions 6500000 --out Q-15-measure/data/insurer-6.5m.jsonl
python -I -X utf8 shared/insurer/check.py Q-15-measure/data/insurer-6.5m.jsonl
docker run --rm -v "$PWD:/work" -v uniti-bench-target:/target -v uniti-cargo-registry:/usr/local/cargo/registry \
  -e CARGO_TARGET_DIR=/target -w /work/shared/bench rust:1-bookworm sh -c 'cargo test --release && cargo build --release'
docker run --rm --cpus 4 --memory 16g -v "$PWD/Q-15-measure/results:/results" -v uniti-bench-target:/target \
  -v uniti-bench-data:/data rust:1-bookworm /target/release/bench disk --dir /data/disk --where "a Docker volume" --run NAME
docker run --rm --cpus 4 --memory 16g -v "$PWD/Q-15-measure/results:/results" -v uniti-bench-target:/target \
  rust:1-bookworm /target/release/bench control --threads 4 --secs 60 --run NAME
```
