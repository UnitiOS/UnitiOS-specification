#!/bin/bash
# Stage 5.5, the curve: run on the host (Git Bash), from test/, each step in
# its own container with its own limits.
#
#   bash Q-15-measure/tool/stage55.sh fill <L> <M>       the migration part of
#        insurer-<L>.jsonl (M lines) into /data/s-<L>, in processes of at most
#        6 million lines (each under 3 hours, memory starting afresh); not a
#        measure, so 4 cores and 16 GB
#   bash Q-15-measure/tool/stage55.sh measure <L> <M> <MEM-MB>   with memory
#        limited to MEM-MB (about a tenth of the store) and 4 cores unless said:
#        1. the first 100,000 live actions written one at a time
#        2. the rest of the file in groups of 100 (16 GB: a filling, not a measure)
#        3. the reads (reads/questions-<L>.jsonl)
#   bash Q-15-measure/tool/stage55.sh report <L> <MEM-MB>
#        4. the heavy report — valuation and claims of every policy, at two
#           times, each time once, the process started fresh — on 1, 2, 4 and
#           10 cores; and of a slice of 30,000 policies on 4 and 10 cores (the
#           insurer's valuation, estimated); no swap, so memory run out stops it
#   bash Q-15-measure/tool/stage55.sh whole <L> <MEM-MB>
#        5. the judge's rungs 3 and 4 (16 GB)
#        6. derived storage dropped and built again from the journal, then
#           the judge again
set -u
export MSYS_NO_PATHCONV=1
step=$1; L=$2
out=Q-15-measure/data/stage55
mkdir -p $out
core=/data/core-5.5
SWAP=""
f=Q-15-measure/data/insurer-$L.jsonl
d=/data/s-$L
dk() { # <cpus> <memory> <command...>
  local c=$1 m=$2; shift 2
  docker run --rm --cpus $c --memory $m $SWAP -e CORE_THREADS -e CORE_CACHE_FACTS -e CORE_CACHE_KEPT -e CORE_NO_WARM -e CORE_READ_CACHE_MB -e CORE_REPORT_LIMIT \
    -v "$PWD:/work" -v uniti-measure-target:/target -v uniti-bench-data:/data -w /work rust:1-bookworm sh -c "$*"
}
t() { date +%s; }

case $step in
fill)
  M=$3
  dk 1 1g "cp /target/release/core $core"
  to=0
  while [ $to -lt $M ]; do
    to=$((to + 6000000)); [ $to -gt $M ] && to=$M
    s=$(t)
    dk 4 16g "$core feed Q-15-measure/cases 93-insurer $f $d --to $to --every 100000 --cache-mb 2048 > /dev/null 2>> $out/$L.fill.log"
    echo "fill $L to $to: exit $? after $(( $(t) - s )) s"
  done
  ;;
measure)
  M=$3; MEM=$4
  S=$((M + 100000))
  s=$(t)
  dk 4 ${MEM}m "rm -f $d/times.tsv; $core feed Q-15-measure/cases 93-insurer $f $d --to $S --group 1 --every 10000 --cache-mb $((MEM / 4)) > /dev/null 2> $out/$L.live.log; cp $d/times.tsv $out/$L.times.tsv"
  echo "1. $L: writing one at a time, ${MEM} MB: exit $? after $(( $(t) - s )) s"
  s=$(t)
  dk 4 16g "$core feed Q-15-measure/cases 93-insurer $f $d --every 100000 --cache-mb 2048 > /dev/null 2> $out/$L.rest.log"
  echo "2. $L filled to the end: exit $? after $(( $(t) - s )) s; $(grep -o 'done: line [0-9]*; [0-9]* accepted, [0-9]* rejected' $out/$L.rest.log)"
  s=$(t)
  dk 4 ${MEM}m "$core ask Q-15-measure/cases 93-insurer $d Q-15-measure/reads/questions-$L.jsonl $out/$L.reads.answers.jsonl > /dev/null 2> $out/$L.reads.log"
  echo "3. $L reads: exit $? after $(( $(t) - s )) s"
  ;;
report)
  MEM=$3
  SWAP="--memory-swap ${MEM}m"
  export CORE_NO_WARM=1
  # the caches of the report within the memory (measured: about 1 KB a fact
  # cached, besides the kept timelines of the latest time): a third of the
  # memory for facts, at most 1,000 timelines; SQLite 64 MB per thread
  export CORE_READ_CACHE_MB=64
  for c in 1 2 4 10; do
    export CORE_THREADS=$c CORE_CACHE_FACTS=$((MEM * 1000 / 3 / c)) CORE_CACHE_KEPT=$((1000 / c))
    unset CORE_REPORT_LIMIT
    for r in now:2030-01-01T00:00:00+07:00 mid2024:2024-06-30T23:59:00+07:00; do
      dk $c ${MEM}m "$core report Q-15-measure/cases 93-insurer $d reserve,claimed 2024-12-31 ${r#*:} > /dev/null 2> $out/$L.report-$c-${r%%:*}.log"
      echo "4. $L report on $c cores, as known ${r%%:*}: exit $?"; grep -v '^  thread' $out/$L.report-$c-${r%%:*}.log
    done
  done
  for c in 4 10; do
    export CORE_THREADS=$c CORE_CACHE_FACTS=$((MEM * 1000 / 3 / c)) CORE_CACHE_KEPT=$((1000 / c)) CORE_REPORT_LIMIT=30000
    dk $c ${MEM}m "$core report Q-15-measure/cases 93-insurer $d reserve 2024-12-31 2024-06-30T23:59:00+07:00 > /dev/null 2> $out/$L.slice-$c.log"
    echo "4. $L valuation of 30,000 policies on $c cores: exit $?"; grep -v '^  thread' $out/$L.slice-$c.log
  done
  ;;
whole)
  MEM=$3
  s=$(t)
  dk 4 16g "$core judge Q-15-measure/cases 93-insurer $d > /dev/null 2> $out/$L.judge.log"
  echo "5. $L judge: exit $? after $(( $(t) - s )) s: $(grep -E 'done' $out/$L.judge.log | tr '\n' ' ')"
  dk 4 ${MEM}m "$core cut $d 0 2> $out/$L.rebuild.log"
  s=$(t)
  dk 4 ${MEM}m "$core feed Q-15-measure/cases 93-insurer $f $d --every 100000 --cache-mb $((MEM / 4)) > /dev/null 2>> $out/$L.rebuild.log"
  echo "6. $L rebuilt, ${MEM} MB: exit $? after $(( $(t) - s )) s: $(grep settled $out/$L.rebuild.log | tail -2 | tr '\n' ' ')"
  dk 4 16g "$core judge Q-15-measure/cases 93-insurer $d > /dev/null 2> $out/$L.judge-rebuilt.log"
  echo "   judge: exit $?: $(grep -E 'done' $out/$L.judge-rebuilt.log | tr '\n' ' ')"
  ;;
esac
