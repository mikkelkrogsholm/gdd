#!/usr/bin/env bash
# Run from the checkout root with a candidate CLI and a new output directory.
set -euo pipefail
cli=$(realpath "$1")
out=$(realpath -m "$2")
src=evidence/critical-review
mkdir "$out"
for task in fare limit timetable; do
    for arm in direct graph; do
        for n in 1 2 3; do
            dir="$out/$task-$arm-$n"
            mkdir "$dir"
            cp "$src/$task/brief.md" "$dir/"
            case $task in
                limit) cp "$src/$task/lib.rs" "$dir/";;
                timetable) cp "$src/$task/legacy.awk" "$dir/";;
            esac
            if [[ "$arm" == direct ]]; then continue; fi
            ln -s "$cli" "$dir/gdd"
            jq --arg task "$task" --rawfile brief "$dir/brief.md" -f "$src/model.jq" \
                examples/pdd/model.gdd.json > "$dir/model.json"
            echo '{"format":"gdd-records/0.2","project_id":"project.trial","records":{}}' > "$dir/records.json"
            revision=$("$cli" snapshot "$dir/model.json" | jq -er .revision)
            jq -n --arg rev "$revision" '{
                format:"gdd-records/0.2",project_id:"project.trial",records:{
                    "check.behavior":{
                        kind:"check", description:"Exercise the six requirements including the boundary example.",
                        spec_revision:$rev, scope:["rule.behavior","scenario.example","scenario.boundary"],
                        method:"rust-tests", required_environment:["rustc"],negative_controls:["boundary"]
                    }
                }
            }' > "$dir/records.json"
            "$cli" validate "$dir/model.json" --scope action.apply --profile readiness >/dev/null
            "$cli" pdd "$dir/model.json" --scope action.apply |
                jq -e '.model=="PASS" and .readiness=="PASS" and .gaps==[] and
                       (.actions[0].contract.postconditions|length)==6 and
                       .obligations[0].plan_id=="check.behavior" and .evidence_gate=="UNKNOWN"' >/dev/null
        done
    done
done
