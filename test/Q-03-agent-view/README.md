# Q-03 — The form of the model for agents, tested with language models

- **Question:** which form of the model is given to agents (Q-03), and is the graph already a semantic layer for meaning in the model? Raised in part E of the doors in (D-198).
- **Section:** [C6 doors in](../../spec/3-components/c6-doors-in.md#the-form-of-the-model-for-agents), part G3.
- **Budget:** three domains, about 30 questions of real users, one or two models, as agreed with Fareza for G3 (2 Dec 2026).
- **Date:** built and run 2 Dec 2026; decided 3 Dec 2026 (D-202).
- **Pass criteria:** written in [`key.md`](key.md) before any run, and approved by Fareza with the questions and the answers expected.

## Method

1. **Three organisations of medium size**, built for the test and checked by the standard's reference calculator on sample data: Nusantara Outdoor (trading, 24 concepts), Klinik Sehat Sentosa (a clinic, 24), and PT Asuransi Sejahtera (an insurer, 21). Each has 8 kinds of action. 40 of 40 rule examples pass.
2. **Two forms of each model:**
   - **map and cards:** one map page, plus the cards of each concept in notation, with its kinds of action;
   - **stored:** the module text as the system stores it (`module.json`), checked by the format tool with no problem.

   Each form comes with the same sheet of the formula language, which is excerpts of the standard, unchanged.
3. **30 questions in users' words**, 10 per domain: direct 3, other words 2, formula 2, absent 1, free text 1, action 1. The answers expected and the key formulas are in [`key.md`](key.md).
4. **12 runs:** 3 domains × 2 forms × 2 models (Sonnet, Haiku). Each run is a fresh `claude -p` session with these settings:
   - started inside its own folder, outside `system-design`;
   - `--restricted`, so no project settings and the file tools are confined to that folder;
   - tools Read, Glob, and Grep only, and no MCP.

   What a run read is taken from its tool calls in the kept stream, not from its own list.
5. **Grading:** every agent formula is run as written by `tools/build/grade_formulas.py`. The runs with the calculation library opened, and with a local name changed, are `lib_rerun.py`. Further checks are in `extra_checks.py`.

## Result

See [`results.md`](results.md). In short:
- the right concept was found in 120 of 120 answers, with no fabrication;
- 29, 29, 29, and 28 of 30 passed by the key;
- map and cards was as accurate as the stored form, and cheaper.

The decision is D-202.

## Layout

| Path | What it holds |
|---|---|
| `key.md` | Questions, answers expected, pass criteria, key formulas |
| `results.md` | Scores, by kind, the two forms compared, findings, the test's weaknesses |
| `runs.zip` | The six run folders exactly as the agents saw them (README, questions, model), archived. **A copy for reading: never run in it inside `system-design`**; `tools/` makes the folders again outside it |
| `tools/build/` | The three models (`trading.py`, `clinic.py`, `insurance.py`) with sample data and kinds of action; the generators of notation, JSON, and the views; the formula runner and the graders |
| `tools/run/` | Making the run folders, running the 12 sessions, extracting the answers and the files read |
| `tools/run/out/` | Every run's final answer (`.md`) and its full stream (`.jsonl`) |

## Running it again

From `tools/build/`, in this order:
1. `python build.py <domain>` and `python check_model.py <domain>`;
2. `python to_json.py trading clinic insurance`;
3. `python views.py`, which writes `Desktop/Uniti/agent-test/`, outside this repository.

Then, from `tools/run/`:
1. `python make_folders.py`;
2. `bash run_all.sh`;
3. `python extract.py -v`.

The paths to the standard, the format tool, and the CLI are absolute, as on the machine where the test was run.
