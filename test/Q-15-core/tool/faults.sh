#!/bin/sh
# Criterion 4 of the check Q-15-core: every fault planted on purpose in the
# core (CORE_FAULT=n, see `fault` in core/src/value.rs) must make the
# comparison with the reference fail. Runs in Docker, from test/; writes
# Q-15-core/faults/<n>/, which `tool/compare.py faults/<n>` judges.
#   Stage 4.1, the evaluator:
#    1  a cycle is not found                               (cycle)
#    2  a computed result that does not terminate is kept (needs rounding)
#    3  the first contribution of a set is lost            (contributions)
#    4  iterate takes one step more than its limit         (limit of steps)
#    5  fold with descending: yes is not reversed          (extensions)
#    6  a correction does not discard its target           (reading facts)
#    7  a shift by months clamps at the 28th               (time)
#    8  facts recorded after R are read                    (two times)
#    9  the tie-breaker leaves out the recorded time       (order)
#   10  a zero without a unit does not take the other unit (units)
#   11  a function with a precision gives the multiple above (extensions)
#   12  of several failures, the first is reported, not the topmost
#   Stage 4.2, the write gate in memory:
#   13  a statement over a value in force is not rejected  (fact rules)
#   14  a value of the wrong concept is not rejected       (form rules)
#   15  a constraint already broken before is not let pass (constraints)
#   16  "in force" for a call is read at the end of time, not at its valid time (calls)
#   17  a correction takes the call's valid time, not its target's (calls)
#   18  a set over a value in force is a statement, not a replacement (calls)
B=/target/release/core
for n in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18; do
  mkdir -p Q-15-core/faults/$n
  CORE_FAULT=$n $B run Q-15-core/cases Q-15-core/faults/$n > /dev/null 2>&1
done
