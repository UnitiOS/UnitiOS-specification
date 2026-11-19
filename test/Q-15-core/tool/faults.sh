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
#   Stage 4.3, the system's forms:
#   19  a number of a message read through a machine fraction (mappings)
#   20  a closing whose condition cannot be computed does not close (read rules)
#   21  a value is read where its entity is not there for the reader (read rules)
#   22  the window of a period in UTC, not in the organisation's zone (workflows)
#   23  a task is alive at the very end of its life (workflows)
#   24  a firing marked late, yet known at its time, is let pass (reactions)
#   25  in a fence, an entry that names properties does not make the entity there (workflows)
#   26  the row "otherwise" of a table of codes is ignored (mappings)
#   27  a firing whose condition was yes just before is let pass (reactions)
#   28  a rule for a whole concept opens personal data (read rules)
#   29  a proposal does not count toward the limits of an agent (workflows)
#   30  a member of a list not there for the one who receives is not a closed part (messages out)
#   Stage 4.4, the kernel on storage (run with --tmpfs /tmp):
#   31  the last fact of a group points to the value before its own (the value store)
#   32  the single writer stores a group in reverse order   (writing in groups)
#   33  the rebuild leaves out the last record of the journal (rebuilding)
#   34  every action of a group stored with the time of the group's first (the index)
#   35  a number stored through a machine fraction          (the value store)
#   36  a fingerprint not computed over the one before it   (the journal)
#   Stage 4.5, the fast paths (run also with --ulimit nofile=65536:65536):
#   37  a kept value is not discarded when a fact it read arrives (kept values)
#   38  a kept value of the state before is used after an action that touched what it read (kept values)
#   39  a new type fact does not discard what read the entities of a concept (kept values)
#   40  the per-entity index reads facts recorded before R, not at it (the index)
#   41  on a card, a value holds until a later valid time only, not a later recorded one (cards)
#   42  on a card, a retraction does not discard its target  (cards)
# The runs go in parallel, twelve at a time.
B=/target/release/core
seq 1 42 | xargs -P 12 -I N sh -c "mkdir -p Q-15-core/faults/N && CORE_FAULT=N $B run Q-15-core/cases Q-15-core/faults/N > /dev/null 2>&1"
