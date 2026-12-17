# Partial recall with overlapping cues

This small bitmask exercise illustrates the idea that a reminder can restore only part of a previous context. It is not Minsky's full K-line proposal or a cognitive simulation: scope is supplied by hand, scoped bits restore both on and off values, and sequential overwrite is a teaching convention, not a theory of conflict resolution.

Each state represents five imaginary workshop routines: isolate power, search records, inspect contacts, inspect wiring, and measure continuity, from most to least significant bit. The input starts at `10001`. Cue A sets its three scoped bits to `110`, leaving the two others alone (`10110`). Cue B overwrites the middle two scoped bits, including a bit just set by cue A (`11010`). Try applying them in reverse order and explain which bit changes. An independent oracle constructs one digit at a time and compares every possible current state, stored state, and scope over five bits.

From the repository root:

```sh
python3 labs/klines.py
python3 labs/klines.py --test
rustc --edition=2021 -D warnings labs/klines.rs -o /tmp/klines
/tmp/klines
/tmp/klines --test
```
