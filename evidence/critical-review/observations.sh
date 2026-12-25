#!/usr/bin/env bash
# Independent observations on synthetic copies. Run at the checkout root.
set -euo pipefail
cli=$(realpath "$1")
q=$PWD/examples/agent-native
app=$PWD/examples/concert-app
focus=$PWD/examples/focus/quote-docker-codex.json
d=$(mktemp -d)
trap 'rm -rf -- "$d"' EXIT
cd "$d"
cp "$q"/{model.gdd.json,REQUIREMENTS.md} .
model=model.gdd.json
host=$q/host.acceptance.json
observe() {
    local rc=0
    "$cli" "$@" >result 2>diagnostics || rc=$?
    printf '%s %s exit %s\n' "$1" "$2" "$rc"
    cat diagnostics
}

# One new historical entry should leave a current failed check visible.
for mode in original failure mixed; do
    echo "$mode"
    jq --arg mode "$mode" '
        if $mode!="original" then .records["evidence.demo.final"].result="FAIL" else . end |
        if $mode=="mixed" then .records["check.previous"]=(.records["check.demo.all"]
          | .spec_revision=("sha256:"+("a"*64))) else . end' "$q/model.records.json" >model.records.json
    observe pdd "$model" --scope action.discount --host-context "$host" --require-evidence
    jq -c '{model,readiness,implementation,evidence_gate,count:(.obligations|length)}' result
    observe validate "$model" --profile records --scope action.discount --host-context "$host"
    jq -c '[.checks[]|select(.dimension=="implementation")|.result]' result
    observe work "$model" --run "$q/native-run" --host-context "$host"
    jq -c '{plan_current,acceptance_current,verified:.progress.graph.verified,results:[.packages[].verification]}' result
done

# Operational records change separately from the graph snapshot.
cp "$q/model.records.json" .
"$cli" work "$model" --run "$q/native-run" --host-context "$host" --output saved.json
jq 'del(.records["evidence.demo.final"]) |
    .records["check.demo.all"].negative_controls=["New control that has never been exercised."]' \
    "$q/model.records.json" >model.records.json
"$cli" work "$model" --run "$q/native-run" --host-context "$host" >fresh.json
jq -c '{spec_revision,plan_current,acceptance_current}' saved.json fresh.json
observe pdd "$model" --scope action.discount --host-context "$host" --require-evidence
jq -c '{implementation,evidence_gate}' result

# No historical records on either side of these two planning comparisons.
for drop in false true; do
    jq --argjson drop "$drop" 'del(.record_files) |
        if $drop then .edges|=map(select(.id!="edge.calls.action.quote.action.discount")) else . end' \
        "$q/model.gdd.json" >"$model"
    "$cli" validate "$model" --profile readiness --scope action.quote --scope action.discount >/dev/null
    "$cli" gaps "$model" --check | jq -c .findings
    "$cli" impact "$model" --scope action.discount --format text |
        grep -E '^Impact|^  (supporting|direct): action.quote'
done
cp "$app"/{DESIGN.md,HTTP.md,REQUIREMENTS.md} .
for where in 'across all concerts' 'at this concert'; do
    jq --arg where "$where" 'del(.record_files) |
       .nodes["machine.reservation"].machine.transitions[0].guard|=sub("across all concerts";$where)' \
       "$app/gdd.json" >"$model"
    "$cli" validate "$model" --profile readiness --scope action.reserve >/dev/null
    "$cli" gaps "$model" --check | jq -c .findings
    "$cli" pdd "$model" --scope action.reserve | jq -Sc 'del(.spec_revision)' | sha256sum
done

# No worker is launched. The output directory has a missing parent.
model=$q/model.gdd.json
observe workflow create "$model" --plan "$q/workflow.plan.json" --run run --output absent/create.json
if [[ ! -e run ]]; then
    echo "Missing output parent prevented publication. Creating the comparison run."
    "$cli" workflow create "$model" --plan "$q/workflow.plan.json" --run run >/dev/null
fi
"$cli" workflow status "$model" --run run | jq -c '{revision,available_packages}'
jq .event "$q/native-run/events/000001.json" >first.json
args=(workflow event "$model" --run run --event first.json --host-context "$q/host.implementation.json")
observe "${args[@]}" --output absent/receipt.json
echo "Event count before retry: $(find run/events -name '*.json' | wc -l)"
observe "${args[@]}"
jq -c '{replayed,applied,artifact:.artifact.format}' result
"$cli" work "$model" --run run | jq -c '.packages[]|select(.id=="package.discount")|{id,attempt,phase}'

# A ready first batch and an objective that fits are separate properties.
"$cli" workflow create "$model" --plan "$q/workflow.plan.json" --run draft >/dev/null
for mode in discount tax one; do
    jq --arg mode "$mode" 'if $mode=="one" then .limits.max_attempts=1
       else .limits.max_parallel=1 | .limits.brief_bytes=6360 |
         if $mode=="tax" then .queue=[.queue[1],.queue[0],.queue[2]] else . end end' "$focus" >contract
    observe focus preview "$model" --run draft --contract contract
    jq -c '{status,batch:[.batch[].brief.package],spent_tokens}' result
done

# Reserve the first package synthetically, lose usage and then reconcile it.
"$cli" focus preview "$model" --run draft --contract "$focus" >initial
transition() {
    local head
    head=$("$cli" workflow status "$model" --run draft | jq -er .revision)
    jq --arg rev "$head" '.expected_revision=$rev|.package="package.discount"' <<<"$1" >event
    observe workflow event "$model" --run draft --host-context "$q/host.implementation.json" --event event
}
transition '{"type":"dispatch","attempt":"focus.1","idempotency_key":"dispatch.1"}'
transition '{"type":"block","reason":"interrupted","attempt":"focus.1","idempotency_key":"block.1"}'
jq --slurpfile config "$focus" '{
    allocation:{plan_revision,agents:($config[0].queue|map({key:.package,value:.agent})|from_entries),
                total_tokens:90000,tokens_per_attempt:20000,max_attempts:4},
    contract_revision,started_ms:(.deadline_ms-1800000),deadline_ms,
    attempts:[{id:"focus.1",package:"package.discount",reserved:20000,tokens:null,outcome:"interrupted"}]
}' initial >draft/focus.json
batch() {
    observe focus preview "$model" --run draft --contract "$focus"
    jq -c '{status,batch:[.batch[].brief.package],spent_tokens}' result
}
batch
jq '.attempts[0].tokens=4300' draft/focus.json >settled
mv settled draft/focus.json
batch
transition '{"type":"submit","attempt":"focus.1","idempotency_key":"late.1","summary":"Late","artifact_uri":"fixture","changed_resources":["quote_demo/discount.py"]}'
transition '{"type":"retry","idempotency_key":"review.1","reason":"Reviewed."}'
transition '{"type":"dispatch","attempt":"focus.1","idempotency_key":"dispatch.reused"}'
batch

# Compare validation of the same declarations through the two entry points.
jq '.packages[0].read_resources=["*.md"]' "$q/workflow.request.json" >request
observe workflow plan "$model" --request request --output read-plan
jq -c '[.report.checks[]|select(.result!="PASS")|[.check_id,.result]]' result
jq '{format:"gdd-parallel-plan/0.2",serialized:.request.serialized,integration:.request.integration,
    packages:[.packages[]|{id,scope,workspace,locked_contracts,base_revision,
                          read_resources,write_resources,integration_plan}]}' read-plan >parallel
observe validate "$model" --profile readiness --parallel-plan parallel
jq -c '[.checks[]|select(.result!="PASS")|[.check_id,.result]]' result
jq '.integration.owner="   "' "$q/workflow.request.json" >request
observe workflow plan "$model" --request request --output blank-owner

# Ask Focus to reuse a plan that depends on a valid model decision.
p=$q/../pdd
model=policy.json
jq '.questions={"question.change":{statement:"Adopt the revised design?",status:"resolved",
   targets:["action.match"],blocks:["implementation"],resolution:{decision:"decision.design"}}}' \
   "$p/model.gdd.json" >"$model"
jq '.records={}' "$p/records.json" >records.json
spec=$("$cli" snapshot "$model" | jq -er .revision)
jq --arg spec "$spec" '.records["check.variant"].spec_revision=$spec |
    .records["decision.design"]={kind:"decision",topic:"model_change",scope:["action.match"],
    spec_revision:$spec,policy_revision:"policy.one",actor:{kind:"human",id:"actor.one"},
    outcome:"accepted",rationale:"Synthetic approved design."}' "$p/records.json" >records.json
jq -n --arg spec "$spec" '{implementation:"app",code_revision:"new",trusted_decisions:["decision.design"],
    policy:{revision:"policy.one",actor:"actor.one",activity:"implementation",spec_revision:$spec,
    scope:["action.match"],requirement:"none",authorities:["actor.one"],basis:"Fixture"}}' >current
jq '.packages=[.packages[0]]|.packages[0].scope=["action.match"] |.serialized=[]|
    .integration.checks=["check.variant"]|.implementation="app"|.base_code_revision="new"' \
    "$q/workflow.request.json" >request
"$cli" workflow plan "$model" --request request --host-context current --output plan >/dev/null
"$cli" workflow create "$model" --run known --plan plan --host-context current | jq '{available_packages}'
jq --arg rev "$(jq -r .revision plan)" '.plan_revision=$rev|.queue=[.queue[0]]' "$q/../focus/quote.json" >contract
observe focus preview "$model" --run known --contract contract
observe focus preview "$model" --run known --contract contract --host-context current
if [[ -s result ]]; then jq -c '{status,batch:[.batch[].brief.package]}' result; fi
