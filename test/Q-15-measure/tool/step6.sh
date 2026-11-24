#!/usr/bin/env bash
# Step 6's try (D-146): the heavy report through the two-range cards.
# Run from test/, one step at a time:
#
#   bash Q-15-measure/tool/step6.sh build      the facts' contents copied beside the cards of both stores
#   bash Q-15-measure/tool/step6.sh nusantara  the report at both times, 4 cores 16 GB, the cache emptied, then again warm
#   bash Q-15-measure/tool/step6.sh slice      the valuation of 30,000 policies at 15 million, 2.5 GB, 4 and 10 cores, cold then warm
#   bash Q-15-measure/tool/step6.sh faults     the try's planted faults, on Nusantara
#
# The fingerprints to meet are stage 5.6's: Nusantara now a95922783c38d6bc,
# mid-2024 c4d3c0f183f48e88; the slice e1111048054eeaa0.
set -u
export MSYS_NO_PATHCONV=1
out=Q-15-measure/data/step6
mkdir -p $out
core=/data/core-6
G=insurer/policy/policy
NOW=2030-01-01T00:00:00+07:00
MID=2024-06-30T23:59:00+07:00

dk() { # <cpus> <memory> <command...>
  local c=$1 m=$2; shift 2
  docker run --rm --cpus $c --memory $m ${SWAP:-} --tmpfs /tmp --ulimit nofile=65536:65536 \
    -e CORE_FAULT -e CORE_THREADS -e CORE_READ_CACHE_MB -e CORE_REPORT_LIMIT -e CORE_BATCH -e CORE_DUCK_MB -e CORE_DUCK_READ_MB -e CORE_DUCK_THREADS -e CORE_NO_PROJECTION \
    -v "$PWD:/work" -v uniti-bench-data:/data -w /work rust:1-bookworm sh -c "$*"
}
cold() { docker run --rm --privileged rust:1-bookworm sh -c 'sync; echo 3 > /proc/sys/vm/drop_caches; free -m | sed -n 2p'; }
t() { date +%s; }

case "${1:-}" in
build)
  for d in n-c02 s-15m; do
    s=$(t)
    dk 4 16g "$core cards-build /data/$d 2> $out/build-$d.log"
    echo "the copy beside the cards of $d: exit $? after $(( $(t) - s )) s: $(tail -1 $out/build-$d.log)"
  done
  ;;
nusantara)
  export CORE_THREADS=4
  for w in cold warm; do
    [ $w = cold ] && cold
    dk 4 16g "$core report-cards Q-15-measure/cases 93-insurer /data/n-c02 $G reserve,claimed 2024-12-31 $NOW $MID > /dev/null 2> $out/nusantara-$w.log"
    echo "Nusantara, both times, $w: exit $?"; grep -E '^report|members' $out/nusantara-$w.log
  done
  ;;
slice)
  MEM=2560
  # the index is read only where the cards fall short: its cache small, so that 10 threads fit in 2.5 GB
  export SWAP="--memory-swap ${MEM}m" CORE_READ_CACHE_MB=8 CORE_BATCH=100 CORE_REPORT_LIMIT=30000
  for c in 4 10; do
    export CORE_THREADS=$c
    for w in cold warm warm2; do
      [ $w = cold ] && cold
      dk $c ${MEM}m "$core report-cards Q-15-measure/cases 93-insurer /data/s-15m $G reserve 2024-12-31 $MID > /dev/null 2> $out/slice-$c-$w.log"
      echo "the slice of 30,000 at 15 million, $c cores, $w: exit $?"; grep -E '^report|members' $out/slice-$c-$w.log
    done
  done
  ;;
faults)
  export CORE_THREADS=4
  for n in 66 67 68; do
    CORE_FAULT=$n dk 4 16g "$core report-cards Q-15-measure/cases 93-insurer /data/n-c02 $G reserve,claimed 2024-12-31 $NOW $MID > /dev/null 2> $out/fault-$n.log"
    echo "fault $n: exit $?"; grep -E '^report' $out/fault-$n.log
  done
  ;;
*)
  sed -n 2,12p "$0"
  ;;
esac
