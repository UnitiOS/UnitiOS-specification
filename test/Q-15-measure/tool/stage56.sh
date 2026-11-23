#!/bin/bash
# Stage 5.6, closing: everything run again from the start with the core as it
# now stands (D-141). Run on the host (Git Bash), from test/; each run in
# Docker has its own limits, as in stages 5.4 and 5.5. Agreed scope (Fareza,
# 23 Nov 2026): correctness from the start, and Nusantara's measures again
# with the final core; the curve at 15 million is not filled again — its
# store is kept, and its three planted faults are run again on it.
#
#   bash Q-15-measure/tool/stage56.sh reference   the reference side and the data made again, host only:
#        step 4's reference (Q-15-core); the model and its proof, its three faults;
#        the files of actions, set against those of the stages; the generator's judge
#        and its four faults; the slice, the traps, the reads, rung 2's questions
#        and the reference's answers
#   bash Q-15-measure/tool/stage56.sh build       the core and the bench from clean targets; the timer's test
#   bash Q-15-measure/tool/stage56.sh tools       the disk and the control of the machine (stage 5.1)
#   bash Q-15-measure/tool/stage56.sh nusantara   stage 5.4 again, alone on the machine: the migration,
#        writing one at a time at three levels of corrections, the rest, the reads,
#        the heavy report, rungs 2 - 4, derived storage built again
#   bash Q-15-measure/tool/stage56.sh step4       step 4's judge on this core, and its 42 faults
#   bash Q-15-measure/tool/stage56.sh faults      the faults of stage 5.3 over the slice and the traps,
#        rung 2's faults on the full store
#   bash Q-15-measure/tool/stage56.sh recovery    the recovery of stage 5.4 and its five faults
#   bash Q-15-measure/tool/stage56.sh curve       the report on the 15 million store, and the faults of stage 5.5
#   bash Q-15-measure/tool/stage56.sh compare     two numbers worse than stage 5.4's, checked again alone
#   bash Q-15-measure/tool/stage56.sh cold        the insurer's valuation slice, the cache of the machine emptied first
set -u
export MSYS_NO_PATHCONV=1
step=$1
out=Q-15-measure/data/stage56
mkdir -p $out
core=/data/core-5.6
PY="python -I -X utf8"
t() { date +%s; }
dk() { # <cpus> <memory> <command...>
  local c=$1 m=$2; shift 2
  docker run --rm --cpus $c --memory $m ${SWAP:-} --tmpfs /tmp --ulimit nofile=65536:65536 \
    -e CORE_FAULT -e CORE_THREADS -e CORE_CACHE_FACTS -e CORE_CACHE_KEPT -e CORE_NO_WARM -e CORE_READ_CACHE_MB -e CORE_REPORT_LIMIT -e CORE_NO_KEPT -e KEPT -e TAG \
    -v "$PWD:/work" -v uniti-measure-target:/target -v uniti-bench-target:/btarget -v uniti-bench-data:/data -w /work rust:1-bookworm sh -c "$*"
}
same() { # <new> <old>: the same bytes
  if cmp -s "$1" "$2"; then echo "  $1: the same as the stage's, byte for byte"; else echo "  $1: DIFFERS from the stage's"; fi
}

case $step in
reference)
  old=Q-15-measure/data/old
  mkdir -p $old
  for f in insurer-6.5m.jsonl insurer-6.5m-c05.jsonl insurer-6.5m-c10.jsonl hard-slice.jsonl traps.jsonl; do
    [ -f Q-15-measure/data/$f ] && mv Q-15-measure/data/$f $old/
  done
  rm -rf Q-15-core/cases Q-15-core/answers Q-15-core/spoiled Q-15-core/faults \
    Q-15-measure/cases Q-15-measure/answers Q-15-measure/faults Q-15-measure/step4 Q-15-measure/rung2/cases Q-15-measure/rung2/answers
  echo "== step 4's reference"
  (cd Q-15-core && $PY tool/probes.py && $PY tool/spoiled.py && $PY tool/cases.py && $PY tool/answers.py && $PY tool/forms.py) > $out/ref-step4.log 2>&1
  echo "  exit $?: $(tail -3 $out/ref-step4.log | tr '\n' ' ' | cut -c1-300)"
  echo "== the model"
  $PY shared/insurer/model.py
  git diff --stat -- shared/insurer Q-15-core/probes | tail -1; echo "  (no line above: the model and the probes the same as committed)"
  $PY Q-15-measure/tool/prove.py > $out/prove.log 2>&1; echo "  prove: exit $?: $(tail -1 $out/prove.log)"
  for n in 1 2 3; do
    MODEL_FAULT=$n $PY shared/insurer/model.py > /dev/null
    $PY Q-15-measure/tool/prove.py > $out/prove-fault-$n.log 2>&1
    x=$?; [ $x -ne 0 ] && echo "  model fault $n: caught (prove exit $x)" || echo "  model fault $n: NOT CAUGHT"
  done
  $PY shared/insurer/model.py > /dev/null
  $PY Q-15-measure/tool/prove.py > $out/prove.log 2>&1; echo "  the model again: prove exit $?: $(tail -1 $out/prove.log)"
  echo "== the files of actions"
  s=$(t)
  $PY shared/insurer/generate.py --actions 6500000 --out Q-15-measure/data/insurer-6.5m.jsonl > $out/gen.log 2>&1
  echo "  6.5m written: exit $? after $(( $(t) - s )) s"
  $PY shared/insurer/generate.py --actions 6500000 --corrections 5 --out Q-15-measure/data/insurer-6.5m-c05.jsonl >> $out/gen.log 2>&1
  $PY shared/insurer/generate.py --actions 6500000 --corrections 114 --out Q-15-measure/data/insurer-6.5m-c10.jsonl >> $out/gen.log 2>&1
  for f in insurer-6.5m.jsonl insurer-6.5m-c05.jsonl insurer-6.5m-c10.jsonl; do same Q-15-measure/data/$f $old/$f; done
  $PY shared/insurer/check.py Q-15-measure/data/insurer-6.5m.jsonl > $out/check.log 2>&1; echo "  the generator's judge: exit $?: $(tail -1 $out/check.log)"
  g=Q-15-measure/data/gen-1m.jsonl
  $PY shared/insurer/generate.py --actions 1000000 --out $g > /dev/null 2>&1
  $PY shared/insurer/check.py $g > $out/check-1m.log 2>&1; echo "  1 million, no fault: exit $?"
  for n in 1 2 3 4; do
    GEN_FAULT=$n $PY shared/insurer/generate.py --actions 1000000 --out $g > /dev/null 2>&1
    $PY shared/insurer/check.py $g > $out/check-fault-$n.log 2>&1
    x=$?; [ $x -ne 0 ] && echo "  generator fault $n: caught (exit $x)" || echo "  generator fault $n: NOT CAUGHT"
  done
  rm -f $g
  echo "== the slice, the traps, the reads, rung 2"
  $PY Q-15-measure/tool/slice.py Q-15-measure/data/insurer-6.5m.jsonl Q-15-measure/data/hard-slice.jsonl > /dev/null
  same Q-15-measure/data/hard-slice.jsonl $old/hard-slice.jsonl
  $PY Q-15-measure/tool/traps.py Q-15-measure/data/traps.jsonl > /dev/null
  same Q-15-measure/data/traps.jsonl $old/traps.jsonl
  $PY Q-15-measure/tool/reads.py make Q-15-measure/data/insurer-6.5m.jsonl Q-15-measure/reads/questions.jsonl > /dev/null
  s=$(t)
  $PY Q-15-measure/tool/rung2.py make > $out/rung2-make.log 2>&1; echo "  rung 2 made: exit $? after $(( $(t) - s )) s: $(tail -1 $out/rung2-make.log)"
  s=$(t)
  Q15_ROOT=Q-15-measure/rung2 $PY Q-15-core/tool/answers.py > $out/rung2-reference.log 2>&1; echo "  rung 2's reference: exit $? after $(( $(t) - s )) s"
  git status --short -- Q-15-measure/reads Q-15-measure/rung2 Q-15-core shared; echo "  (no line above: the reads and rung 2's questions the same as committed)"
  ;;
build)
  docker run --rm -v uniti-measure-target:/target alpine sh -c 'rm -rf /target/*'
  docker run --rm -v uniti-bench-target:/target alpine sh -c 'rm -rf /target/*'
  s=$(t)
  docker run --rm -v "$PWD:/work" -v uniti-measure-target:/target -v uniti-cargo-registry:/usr/local/cargo/registry \
    -e CARGO_TARGET_DIR=/target -w /work/Q-15-measure/core rust:1-bookworm cargo build --release > $out/build.log 2>&1
  echo "the core built from a clean target: exit $? after $(( $(t) - s )) s"
  docker run --rm -v "$PWD:/work" -v uniti-bench-target:/target -v uniti-cargo-registry:/usr/local/cargo/registry \
    -e CARGO_TARGET_DIR=/target -w /work/shared/bench rust:1-bookworm sh -c 'cargo test --release && cargo build --release' > $out/bench-build.log 2>&1
  echo "the bench built, the timer's test: exit $?: $(grep 'test result' $out/bench-build.log | tr '\n' ' ')"
  dk 1 1g "cp /target/release/core $core && (cmp -s $core /data/core-5.5f && echo '  the same bytes as the last core of stage 5.5' || echo '  not the same bytes as the last core of stage 5.5')"
  ;;
tools)
  docker run --rm --cpus 4 --memory 16g -v "$PWD/Q-15-measure/results:/results" -v uniti-bench-target:/target \
    -v uniti-bench-data:/data rust:1-bookworm /target/release/bench disk --dir /data/disk --where "a Docker volume" --run "5.6 tools" > $out/disk.log 2>&1
  echo "the disk: exit $?"; cat $out/disk.log | tail -6
  docker run --rm --cpus 4 --memory 16g -v "$PWD/Q-15-measure/results:/results" -v uniti-bench-target:/target \
    rust:1-bookworm /target/release/bench control --threads 4 --secs 60 --run "5.6 tools" > $out/control.log 2>&1
  echo "the control: exit $?"; cat $out/control.log | tail -6
  ;;
nusantara)
  M=5455092
  S=$((M + 100000))
  f=Q-15-measure/data/insurer-6.5m.jsonl
  dk 1 1g "rm -rf /data/n-mig /data/n-c02 /data/n-c05 /data/n-c10 /data/fill /data/rec-* /data/fault-*"
  s=$(t)
  dk 4 16g "$core feed Q-15-measure/cases 93-insurer $f /data/n-mig --to $M --every 100000 --cache-mb 2048 > /dev/null 2> $out/n-mig.log"
  echo "0. the migration: exit $? after $(( $(t) - s )) s: $(grep -o 'done: line [0-9]*; [0-9]* accepted, [0-9]* rejected[^;]*' $out/n-mig.log)"
  for c in c02 c05 c10; do
    g=$f; [ $c != c02 ] && g=Q-15-measure/data/insurer-6.5m-$c.jsonl
    s=$(t)
    dk 4 16g "rm -rf /data/n-$c && cp -r /data/n-mig /data/n-$c && rm -f /data/n-$c/times.tsv /data/n-$c/rejected.jsonl && $core feed Q-15-measure/cases 93-insurer $g /data/n-$c --to $S --group 1 --every 10000 > /dev/null 2> $out/$c.live.log; cp /data/n-$c/times.tsv $out/$c.times.tsv"
    echo "1. $c: writing one at a time: exit $? after $(( $(t) - s )) s"
    $PY Q-15-measure/tool/latency.py $out/$c.times.tsv $g $((M + 1)) $S "5.6 6.5m $c one at a time" --sheet Q-15-measure/results/sheet.jsonl > $out/$c.latency.txt
    head -4 $out/$c.latency.txt | cut -c1-200
  done
  d=/data/n-c02
  s=$(t)
  dk 4 16g "$core feed Q-15-measure/cases 93-insurer $f $d --every 100000 --cache-mb 2048 > /dev/null 2> $out/c02.rest.log"
  echo "2. c02 filled to the end: exit $? after $(( $(t) - s )) s; $(grep -o 'done: line [0-9]*; [0-9]* accepted, [0-9]* rejected[^;]*' $out/c02.rest.log)"
  s=$(t)
  dk 4 16g "$core ask Q-15-measure/cases 93-insurer $d Q-15-measure/reads/questions.jsonl $out/reads.answers.jsonl > /dev/null 2> $out/reads.log"
  echo "3. reads: exit $? after $(( $(t) - s )) s: $(tail -1 $out/reads.log)"
  $PY Q-15-measure/tool/reads.py sum Q-15-measure/reads/questions.jsonl $out/reads.answers.jsonl "5.6 6.5m reads" --sheet Q-15-measure/results/sheet.jsonl > $out/reads.sum.txt
  CORE_NO_WARM=1 dk 4 16g "$core report Q-15-measure/cases 93-insurer $d reserve,claimed 2024-12-31 2030-01-01T00:00:00+07:00 2024-06-30T23:59:00+07:00 > /dev/null 2> $out/report-two.log"
  echo "4. the heavy report at two times, started fresh, 4 cores: exit $?"; grep -v '^  thread' $out/report-two.log
  for r in now:2030-01-01T00:00:00+07:00 mid2024:2024-06-30T23:59:00+07:00; do
    CORE_NO_WARM=1 dk 4 16g "$core report Q-15-measure/cases 93-insurer $d reserve,claimed 2024-12-31 ${r#*:} > /dev/null 2> $out/report-${r%%:*}.log"
    echo "4. the report as known ${r%%:*}, started fresh: exit $?"; grep -v '^  thread' $out/report-${r%%:*}.log
  done
  CORE_NO_WARM=1 CORE_THREADS=1 dk 4 16g "$core report Q-15-measure/cases 93-insurer $d reserve,claimed 2024-12-31 2024-06-30T23:59:00+07:00 > /dev/null 2> $out/report-mid2024-1.log"
  echo "4. the report as known mid2024, one thread: exit $?"; grep -v '^  thread' $out/report-mid2024-1.log
  s=$(t)
  dk 4 16g "$core ask Q-15-measure/cases 93-insurer $d Q-15-measure/rung2/questions.jsonl Q-15-measure/rung2/full/answers.jsonl > /dev/null 2> $out/rung2.log; cat /data/n-mig/rejected.jsonl $d/rejected.jsonl > Q-15-measure/rung2/full/rejected.jsonl"
  echo "5. rung 2 asked: exit $? after $(( $(t) - s )) s"
  $PY Q-15-measure/tool/rung2.py compare Q-15-measure/rung2/full | tail -4
  s=$(t)
  dk 4 16g "$core judge Q-15-measure/cases 93-insurer $d > /dev/null 2> $out/judge.log"
  echo "5. rungs 3 and 4: exit $? after $(( $(t) - s )) s: $(grep -E 'done' $out/judge.log | tr '\n' ' ')"
  dk 4 16g "$core cut $d 0 2> $out/rebuild.log"
  s=$(t)
  dk 4 16g "$core feed Q-15-measure/cases 93-insurer $f $d --every 100000 --cache-mb 2048 > /dev/null 2>> $out/rebuild.log"
  echo "6. derived storage built again: exit $? after $(( $(t) - s )) s: $(grep settled $out/rebuild.log | tr '\n' ' ' | cut -c1-200)"
  dk 4 16g "$core judge Q-15-measure/cases 93-insurer $d > /dev/null 2> $out/judge-rebuilt.log"
  echo "   rungs 3 and 4 again: exit $?: $(grep -E 'done' $out/judge-rebuilt.log | tr '\n' ' ')"
  ;;
step4)
  dk 4 16g "$core run Q-15-core/cases Q-15-measure/step4 > /dev/null 2> $out/step4.log"
  echo "step 4's cases on this core: exit $?"
  (cd Q-15-core && $PY tool/compare.py ../Q-15-measure/step4) > $out/step4-compare.log 2>&1
  echo "  the judge of step 4: exit $?: $(tail -2 $out/step4-compare.log | tr '\n' ' ')"
  dk 4 16g "$core run Q-15-measure/cases Q-15-measure/answers > /dev/null 2> $out/model.log"
  Q15_ROOT=Q-15-measure $PY Q-15-core/tool/compare.py > $out/model-compare.log 2>&1
  echo "  the model of the bench on this core, judged as in step 4: exit $?: $(tail -1 $out/model-compare.log)"
  dk 10 30g "seq 1 42 | xargs -P 10 -I N sh -c 'mkdir -p Q-15-measure/step4/faults/N && CORE_FAULT=N $core run Q-15-core/cases Q-15-measure/step4/faults/N > /dev/null 2>&1'"
  caught=0; missed=""
  for n in $(seq 1 42); do
    if (cd Q-15-core && $PY tool/compare.py ../Q-15-measure/step4/faults/$n > /dev/null 2>&1); then missed="$missed $n"; else caught=$((caught + 1)); fi
  done
  echo "  step 4's faults: $caught of 42 caught; not caught:${missed:- none}"
  ;;
faults)
  sl=Q-15-measure/data/hard-slice.jsonl
  tr=Q-15-measure/data/traps.jsonl
  F="44 45 46 47 48 49 50 51 52 53 54 56 57"
  # the slice: three containers side by side, none of them a measure
  dk 4 12g "sh Q-15-measure/tool/faults.sh $sl none 44 45 46 47" > $out/faults-a.log 2>&1 &
  dk 4 12g "sh Q-15-measure/tool/faults.sh $sl 48 49 50 51 52" > $out/faults-b.log 2>&1 &
  dk 4 12g "sh Q-15-measure/tool/faults.sh $sl 53 54 56 57" > $out/faults-c.log 2>&1 &
  wait
  dk 4 12g "TAG=-traps sh Q-15-measure/tool/faults.sh $tr none $F" > $out/faults-traps.log 2>&1
  CORE_NO_KEPT=1 dk 4 12g "TAG=-traps-nokept sh Q-15-measure/tool/faults.sh $tr none $F" > $out/faults-traps-nokept.log 2>&1
  dk 4 12g "KEPT=100000000 TAG=-traps-kept sh Q-15-measure/tool/faults.sh $tr none 50" > $out/faults-traps-kept.log 2>&1
  dk 4 12g "KEPT=30000 TAG=-kept sh Q-15-measure/tool/faults.sh $sl none" > $out/faults-kept.log 2>&1
  for x in a b c traps traps-nokept traps-kept kept; do cat $out/faults-$x.log; done > $out/faults.log
  for d in Q-15-measure/faults/*; do
    n=$(basename $d)
    src=$sl; case $n in *traps*) src=$tr;; esac
    echo "$n: $($PY Q-15-measure/tool/rung2.py refusals $src $d | tr '\n' ' ' | cut -c1-200)"
  done > $out/faults-refusals.log
  # rung 2's faults, asked over the full store
  for n in 46 47 51; do
    dk 4 16g "CORE_FAULT=$n $core ask Q-15-measure/cases 93-insurer /data/n-c02 Q-15-measure/rung2/questions.jsonl Q-15-measure/rung2/fault-$n/answers.jsonl > /dev/null 2> $out/rung2-fault-$n.log; cat /data/n-mig/rejected.jsonl /data/n-c02/rejected.jsonl > Q-15-measure/rung2/fault-$n/rejected.jsonl"
    echo "rung 2, fault $n: $($PY Q-15-measure/tool/rung2.py compare Q-15-measure/rung2/fault-$n | head -1)"
  done | tee $out/rung2-faults.log
  ;;
recovery)
  dk 4 16g "sh Q-15-measure/tool/recovery.sh Q-15-measure/data/hard-slice.jsonl clean values torn journal index kill two cut f58 f59 f60 f61 f62" > $out/recovery.log 2>&1
  echo "recovery: exit $?"; cat $out/recovery.log
  ;;
curve)
  # as stage 5.5 ran them: 4 cores, 2.5 GB, no swap, each time asked once
  MEM=2560
  export SWAP="--memory-swap ${MEM}m" CORE_NO_WARM=1 CORE_READ_CACHE_MB=64 CORE_THREADS=4 CORE_CACHE_FACTS=$((MEM * 1000 / 3 / 4)) CORE_CACHE_KEPT=250
  # CURVE_FAULTS_ONLY: the faults alone, the clean reports already run
  [ -n "${CURVE_FAULTS_ONLY:-}" ] || for r in now:2030-01-01T00:00:00+07:00 mid2024:2024-06-30T23:59:00+07:00; do
    dk 4 ${MEM}m "$core report Q-15-measure/cases 93-insurer /data/s-15m reserve,claimed 2024-12-31 ${r#*:} > /dev/null 2> $out/15m.report-${r%%:*}.log"
    echo "the report at 15 million, as known ${r%%:*}: exit $?"; grep -v '^  thread' $out/15m.report-${r%%:*}.log
  done
  for n in 63 64 65; do
    r=2024-06-30T23:59:00+07:00; [ $n = 65 ] && r=2030-01-01T00:00:00+07:00
    CORE_FAULT=$n dk 4 ${MEM}m "$core report Q-15-measure/cases 93-insurer /data/s-15m reserve,claimed 2024-12-31 $r > /dev/null 2> $out/15m.fault-$n.log"
    echo "fault $n: exit $?"; grep -v '^  thread' $out/15m.fault-$n.log; grep -o 'fact_loads: [0-9]*' $out/15m.fault-$n.log | tr '\n' ' '; echo
  done
  ;;
compare)
  # two checks of numbers worse than stage 5.4's, each alone on a quiet machine
  # 1. writing one at a time, corrections 10%, a second time
  M=5455092; S=$((M + 100000)); g=Q-15-measure/data/insurer-6.5m-c10.jsonl
  s=$(t)
  dk 4 16g "rm -rf /data/n-c10b && cp -r /data/n-mig /data/n-c10b && rm -f /data/n-c10b/times.tsv /data/n-c10b/rejected.jsonl && $core feed Q-15-measure/cases 93-insurer $g /data/n-c10b --to $S --group 1 --every 10000 > /dev/null 2> $out/c10b.live.log; cp /data/n-c10b/times.tsv $out/c10b.times.tsv"
  echo "1. c10 again: writing one at a time: exit $? after $(( $(t) - s )) s"
  $PY Q-15-measure/tool/latency.py $out/c10b.times.tsv $g $((M + 1)) $S "5.6 6.5m c10 one at a time, again" --sheet Q-15-measure/results/sheet.jsonl > $out/c10b.latency.txt
  head -4 $out/c10b.latency.txt | cut -c1-200
  # 2. the heavy report at two times in one process, as stage 5.4 ran it (each time cold, then warm): its core and this one
  for k in core-5.4b core-5.6; do
    dk 4 16g "/data/$k report Q-15-measure/cases 93-insurer /data/n-c02 reserve,claimed 2024-12-31 2030-01-01T00:00:00+07:00 2024-06-30T23:59:00+07:00 > /dev/null 2> $out/report-one-$k.log"
    echo "2. the report in one process, $k: exit $?"; grep -v '^  thread' $out/report-one-$k.log
  done
  ;;
cold)
  # stage 5.5's valuation of a slice of 30,000 policies, as it ran them, but with the
  # cache of the virtual machine emptied first: in stage 5.5 the store was still
  # there from its filling (16 GB), outside the 2.5 GB of the measure
  MEM=2560
  export SWAP="--memory-swap ${MEM}m" CORE_NO_WARM=1 CORE_READ_CACHE_MB=64 CORE_REPORT_LIMIT=30000
  for c in 4 10; do
    docker run --rm --privileged rust:1-bookworm sh -c 'sync; echo 3 > /proc/sys/vm/drop_caches; free -m | sed -n 2p'
    export CORE_THREADS=$c CORE_CACHE_FACTS=$((MEM * 1000 / 3 / c)) CORE_CACHE_KEPT=$((1000 / c))
    dk $c ${MEM}m "$core report Q-15-measure/cases 93-insurer /data/s-15m reserve 2024-12-31 2024-06-30T23:59:00+07:00 > /dev/null 2> $out/15m.slice-cold-$c.log"
    echo "the valuation of 30,000 policies on $c cores, the cache emptied first: exit $?"; grep -v '^  thread' $out/15m.slice-cold-$c.log
  done
  ;;
esac
