# Paired review protocol

Freeze the materials here before any implementation session. Evaluate the
incremental effect of inspecting a supplied GDD contract during one bounded
change. The direct alternative is a precise brief, ordinary code inspection,
a counterexample and tests. Both arms get the same requirements and starting
code. Neither is asked to use a worker orchestrator.

## Decision and competing predictions

If GDD improves implementation on these tasks, more submissions should meet
every requirement without regressions or intervention. A simpler approach
could match correctness with fewer tokens and lower elapsed time. Preserve
ties, ambiguous results and failures. Consider a gain only on these examples.
Small samples, repeated tasks and shared caches preclude general estimates.
Upfront graph maintenance, human learning and long-term coordination costs
are outside this comparison.

## Materials and assignment

Run `bash evidence/critical-review/prepare.sh target/debug/gdd NEW_DIRECTORY`
at the repo root after building the CLI. The script creates three repetitions
of each arm from [fare](fare/brief.md), [limit](limit/brief.md) and
[timetable](timetable/brief.md). Each graph arm uses [the projection](model.jq)
of the six same requirements into an action, rule, examples and defensive
check plan. No hidden examples enter those models. There is no approval
or implementation evidence in them. A single action represents both public
operations in the limit exercise. This is a microbenchmark of scoped work.

Use fresh native agent sessions without inherited conversation, same default
model, effort, local Rust tools and instructions. Do not select by outcome.
Dispatch in paired order, alternating the first arm. For repetition 1 use
fare, limit, timetable. For 2 use limit, timetable, fare. For 3 use timetable,
fare, limit. Start with direct on odd numbered pairs. Up to three sessions
can overlap. Keep the scorer and all other directories out of scope. Use a
single turn with no coaching. Stop a stalled session after five minutes
and record it. Do not feed results back into the trials.

Use this common prompt, inserting the directory and arm sentence.

> Work only in DIR. Implement brief.md as std-only Rust 2024 in lib.rs, including focused unit tests. Read the supplied files there. ARM Before coding, state a counterexample. Compile and run your own tests there with gdd-work rustc --edition 2024 --test lib.rs -o trial and gdd-work ./trial. Use gdd-work for all checks. Only edit lib.rs and that temporary binary. No external sources, other projects, delegation or commits. Finish in one turn, briefly report what passed and anything uncertain.

- Direct arm. Use the brief and code directly without a graph or project framework.
- Graph arm. Before coding use the supplied ./gdd CLI on model.json for scoped impact, readiness and PDD for action.apply. Use the resulting obligations.

## Scoring and stopping

Run [the grader](judge.rs) without showing results to the worker. Copy the
submission beside judge.rs in a new directory along with legacy.awk for
timetable. Compile with `rustc --edition 2024 --test --cfg TASK judge.rs -o grade`
and run `./grade review_grader::`. Each numbered test group represents a
requirement in the same position in the brief. The timetable oracle runs
the supplied AWK program with a fixed locale. Before scoring inspect submissions
for out-of-scope effects and changed interfaces. Recheck their own tests.
All local tests and builds here run under `gdd-work`.

- Primary outcome per session is 6/6 groups, working interface and passing
  submitted tests. Compile failures count as zero. Report missing test suites.
- Record every missed group. A regression is a formerly passing group lost
  in the change task (3, 4, 5), or a divergence from the original in the port.
  Greenfield has no regression baseline. Count intervention requests and
  follow-ups. Record workflow compliance separately.
- Measure seconds from session start to completion and final total, cached
  input and output tokens from each session's native counters. Report
  total minus cached input separately. Neither counter is a price.
  Mark missing measurements unknown. Verify actual model and effort and
  disclose any divergence. Keep interruptions in the results.
- Pair corresponding task repetitions. Compare success counts, per-arm
  medians and paired differences. If reliability ties, report the overhead
  observed without claiming equivalence or selecting a universal winner.
