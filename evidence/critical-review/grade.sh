#!/usr/bin/env bash
# Grade a reviewed submission, independent of the worker's test command.
set -euo pipefail
here=$(realpath "$(dirname "$0")")
task=$1
case "$task" in fare|limit|timetable) ;; *) exit 2 ;; esac
d=$(mktemp -d)
trap 'rm -rf -- "$d"' EXIT
cp "$2" "$d/lib.rs"
cp "$here/judge.rs" "$d/"
if [[ "$task" == timetable ]]; then cp "$here/timetable/legacy.awk" "$d/"; fi
cd "$d"
rustc --edition 2024 --test --cfg "$task" judge.rs -o grade
./grade review_grader:: --test-threads=1
rustc --edition 2024 --test lib.rs -o tests
./tests --test-threads=1
