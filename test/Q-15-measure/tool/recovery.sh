#!/bin/sh
# The recovery of stage 5.4 (D-142): a filling stopped in the middle of
# writing, started again, and set against a filling never stopped — the
# journal the same byte for byte, the same refusals, and the judge's rungs
# 3 and 4 at 0 differ.
#
#   clean          the filling never stopped, the measure for the others
#   values torn journal index
#                  stopped on purpose at group $AT (CORE_STOP): after the
#                  values, with half the group's records in the journal,
#                  after the journal, after the index
#   kill           killed at random times (kill -9), $KILLS times
#   two            a second filling started while the first runs: refused
#   cut            the index cut back to action $CUT and the cards removed,
#                  as a stopped machine with them not on the disk would leave
#   f58 f59 f60 f61 f62
#                  the faults planted in the recovery: a record cut short
#                  kept; who refers to whom not built again; the cards not
#                  kept again; a group written in part kept; no lock
#
# In the container, from test/:  sh Q-15-measure/tool/recovery.sh <actions> [tests...]
src=$1
shift
core=/target/release/core
AT=${AT:-700}
KILLS=${KILLS:-6}
CUT=${CUT:-50000}
unset CORE_FAULT CORE_STOP CORE_CHECK_KEPT
clean=/data/rec-clean

fill() {
  $core feed Q-15-measure/cases 93-insurer $src $1 --every 100000000 > /dev/null 2>> $1.feed.txt
}

same() {
  d=$1
  j=same; cmp -s $d/journal $clean/journal || j=DIFFERS
  r=same; [ "$(sort $d/rejected.jsonl | sha256sum)" = "$(sort $clean/rejected.jsonl | sha256sum)" ] || r=DIFFERS
  $core judge Q-15-measure/cases 93-insurer $d > /dev/null 2> $d.judge.txt
  x=$?
  echo "  journal $j ($(wc -l < $d/journal) records); refusals $r ($(wc -l < $d/rejected.jsonl)); judge exit $x: $(grep -E 'done|named by' $d.judge.txt | tr '\n' ' ' | cut -c1-300)"
  echo "  settled: $(grep -h settled $d.feed.txt | sort | uniq -c | tr '\n' ';' | cut -c1-300)"
}

fresh() {
  rm -rf $1 $1.feed.txt $1.judge.txt
}

for t in "$@"; do
  d=/data/rec-$t
  case $t in
  clean)
    fresh $clean
    fill $clean
    echo "clean: feed exit $?: $(grep -o 'done: line [0-9]*; [0-9]* accepted, [0-9]* rejected' $clean.feed.txt)"
    $core judge Q-15-measure/cases 93-insurer $clean > /dev/null 2> $clean.judge.txt
    echo "  judge exit $?: $(grep -E 'done|named by' $clean.judge.txt | tr '\n' ' ' | cut -c1-300)"
    ;;
  values | torn | journal | index)
    fresh $d
    CORE_STOP=$t:$AT fill $d
    echo "$t: stopped with exit $? ($(grep -o 'stopped on purpose.*' $d.feed.txt))"
    fill $d
    echo "  started again: exit $?"
    same $d
    ;;
  kill)
    fresh $d
    i=0
    while [ $i -lt $KILLS ]; do
      # the core itself in the background, not a shell around it
      $core feed Q-15-measure/cases 93-insurer $src $d --every 100000000 > /dev/null 2>> $d.feed.txt &
      p=$!
      s=$(( $(od -An -N2 -tu2 /dev/urandom) % 15 + 3 ))
      sleep $s
      kill -9 $p 2> /dev/null
      wait $p 2> /dev/null
      echo "kill $i: after $s s; progress $(cat $d/progress 2> /dev/null)"
      i=$((i + 1))
    done
    fill $d
    echo "  finished: exit $?"
    same $d
    ;;
  two | f62)
    fresh $d
    [ $t = f62 ] && export CORE_FAULT=62
    $core feed Q-15-measure/cases 93-insurer $src $d --every 100000000 > /dev/null 2>> $d.feed.txt &
    p=$!
    sleep 8
    $core feed Q-15-measure/cases 93-insurer $src $d --every 100000000 > /dev/null 2> $d.second.txt
    x=$?
    unset CORE_FAULT
    msg="the second: exit $x: $(head -c 200 $d.second.txt)"
    grep -q "another process holds this store" $d.second.txt && echo "$t: refused, as it must be; $msg" || echo "$t: NOT REFUSED by the kernel; $msg"
    kill -9 $p 2> /dev/null
    wait $p 2> /dev/null
    ;;
  cut)
    fresh $d
    cp -r $clean $d
    $core cut $d $CUT 2>> $d.feed.txt
    fill $d
    echo "cut: $(grep -o 'cut:.*' $d.feed.txt); started again: exit $?"
    same $d
    ;;
  f58)
    fresh $d
    CORE_STOP=torn:$AT fill $d
    CORE_FAULT=58 fill $d
    echo "f58 (a record cut short kept): started again, exit $?: $(tail -1 $d.feed.txt | cut -c1-200)"
    ;;
  f59)
    fresh $d
    CORE_STOP=journal:$AT fill $d
    CORE_FAULT=59 fill $d
    echo "f59 (who refers to whom not built again): started again, exit $?"
    same $d
    ;;
  f60)
    fresh $d
    cp -r $clean $d
    $core cut $d $CUT 2>> $d.feed.txt
    CORE_FAULT=60 fill $d
    echo "f60 (the cards not kept again): started again, exit $?"
    same $d
    ;;
  f61)
    fresh $d
    CORE_STOP=torn:$AT fill $d
    CORE_FAULT=61 fill $d
    echo "f61 (a group written in part kept): started again, exit $?"
    same $d
    ;;
  esac
done
