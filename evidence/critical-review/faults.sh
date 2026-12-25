#!/usr/bin/env bash
# Exploratory after the paired trials. Only mutate disposable copies.
set -euo pipefail
here=$(realpath "$(dirname "$0")")
task=$1
orig=$(realpath "$2")
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
cp "$here/judge.rs" .
case "$task" in
fare)
    sed 's/^pub fn charges(/fn original(/' "$orig" >lib.rs
    cat >>lib.rs <<'RUST'

pub fn charges(taps: &[(u32,u8)]) -> Vec<u16> {
    match std::env::var("FAULT").as_deref() {
        Ok("1") => original(&taps.iter().map(|&(m,z)| (m,z.max(1))).collect::<Vec<_>>()),
        Ok("2") => original(taps).into_iter().map(|v| if v<275 {0} else {v}).collect(),
        Ok("3") => original(&taps.iter().map(|&(m,z)| (m.saturating_sub(1),z)).collect::<Vec<_>>()),
        _ => original(taps)
    }
}
RUST
    ;;
limit)
    sed 's/^pub fn reserve(/fn original(/;s/^pub fn offer(/fn original_offer(/' "$orig" >lib.rs
    cat >>lib.rs <<'RUST'

pub fn reserve(rows:&History, guest:u8, show:u16, seats:Option<u16>, receipt:Option<u64>)->Reply {
    match std::env::var("FAULT").as_deref() {
        Ok("1") => original(&rows.iter().copied().filter(|r| r.1==show).collect::<Vec<_>>(),guest,show,seats,receipt),
        Ok("2") if seats.is_none() => Reply::Missing,
        _ => original(rows,guest,show,seats,receipt)
    }
}
pub fn offer(rows:&History, guest:u8, show:u16, seats:Option<u16>)->bool {
    let full = std::env::var("FAULT").as_deref()==Ok("3") && seats==Some(0);
    original_offer(rows,guest,show,if full {Some(1)} else {seats})
}
RUST
    ;;
timetable)
    cp "$here/timetable/legacy.awk" .
    sed 's/^pub fn stops(/fn original(/' "$orig" >lib.rs
    cat >>lib.rs <<'RUST'

pub fn stops(text:&str) -> Vec<(String,u16)> {
    match std::env::var("FAULT").as_deref() {
        Ok("1") => original(&text.replace(' ', "")),
        Ok("2") => original(text).into_iter().map(|(s,m)| (s, if m==240 {1680} else {m})).collect(),
        Ok("3") => {
            let mut seen=std::collections::BTreeSet::new();
            original(text).into_iter().filter(|pair| seen.insert(pair.clone())).collect()
        }
        _ => original(text)
    }
}
RUST
    ;;
*) exit 2 ;;
esac
rustc --edition 2024 --test --cfg "$task" judge.rs -o test
FAULT=0 ./test --quiet >/dev/null
for fault in 1 2 3; do
    rc=0
    FAULT=$fault ./test review_grader:: >host || rc=$?
    [[ $rc == 101 ]] && grep -q 'FAILED' host || { echo "Invalid mutation $task $fault"; exit 1; }
    rc=0
    FAULT=$fault ./test --skip review_grader:: >own || rc=$?
    if [[ $rc == 101 ]] && grep -q 'FAILED' own; then
        printf '1'
    elif [[ $rc == 0 ]]; then
        printf '0'
    else
        exit "$rc"
    fi
done
echo
