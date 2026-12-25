#!/usr/bin/env bash
# Synthetic decision and evidence exercise. No worker starts or real receipts.
# Run at the checkout root with the path to the candidate CLI.
set -euo pipefail
cli=$(realpath "$1")
repo=$PWD
d=$(mktemp -d)
trap 'rm -rf -- "$d"' EXIT
cd "$d"
jq '.project.verification_profile={"format":"gdd-verification/0.1","default":"high-assurance"}
 | .questions={"question.accept":{statement:"Is this exact code revision approved for delivery?",
       status:"resolved",targets:["action.match"],blocks:["acceptance"],resolution:{decision:"decision.accept"}}}
 | .nodes["rule.variant"].rule.verification=["pairs","oracle","peer"]
 | .nodes["rule.variant"].annotations["gdd.pdd"]=(
     {pairs:"test",oracle:"analysis",peer:"review"} |
     map_values({kind:.,claims:{"action.match":[0]},assumptions:[],outside:[]}))' \
   "$repo/examples/pdd/model.gdd.json" >model.json
echo '{"format":"gdd-records/0.2","project_id":"project.variant","records":{}}' > records.json
spec=$("$cli" snapshot model.json | jq -er .revision)
jq --arg spec "$spec" '
  .records={
    "binding.checked":{kind:"binding",targets:["rule.variant"],role:"test",resource:"test.rs",
        selector:{kind:"whole-document"},status:"checked",revision:"current",
        spec_revision:$spec,implementation:"app",code_revision:"new"},
    "decision.accept":{kind:"decision",topic:"approval",activity:"acceptance",scope:["action.match"],
        spec_revision:$spec,policy_revision:"p1",actor:{id:"actor.one",kind:"human"},
        outcome:"accepted",rationale:"Synthetic approval of the named version only.",
        implementation:"app",code_revision:"old"}
  }' records.json >ledger
for method in pairs oracle peer; do
    jq -nc --arg spec "$spec" --arg m "$method" '{
      kind:"check",method:$m,spec_revision:$spec,scope:["rule.variant"],
      negative_controls:({pairs:["constant"],oracle:["only-seven"],peer:[]}[$m]),
      required_environment:(if $m=="peer" then ["independent_reviewer"] else [] end)}' > check
    hash=$(jq -Scj . check | sha256sum | cut -d" " -f1)
    jq --arg hash "$hash" --arg m "$method" --slurpfile plan check '
      .records["check."+$m]=$plan[0] |
      .records["evidence."+$m]={kind:"evidence",check:("check."+$m),check_revision:("sha256:"+$hash),
        spec_revision:$plan[0].spec_revision,scope:["rule.variant"],implementation:"app",code_revision:"new",
        checker:{name:$m,version:"test"},executed:true,result:"PASS",reason:"Synthetic fixture",
        environment:{independent_reviewer:"reviewer"},evidence_uri:"fixture"}' ledger >tmp
    mv tmp ledger
done
# Optional reference cases use a fresh directory and independent journal.
jq --arg code "${2:-old}" --arg app "${3:-app}" '
    .records["decision.accept"] |= (.code_revision=$code | .implementation=$app)
' ledger >records.json
jq -n --arg spec "$spec" '{
  implementation:"app",code_revision:"new",verified_bindings:["binding.checked"],
  supported_methods:["pairs","oracle","peer"],environment:{independent_reviewer:"reviewer"},
  trusted_evidence:["evidence.pairs","evidence.oracle","evidence.peer"],
  negative_controls:["only-seven","constant"],trusted_decisions:["decision.accept"],
  policy:{revision:"p1",actor:"actor.one",activity:"acceptance",spec_revision:$spec,scope:["action.match"],
      requirement:"none",authorities:["actor.one"],basis:"Separate standing mandate in the fixture."}}' >host
jq '.policy.activity="implementation"' host >implementation
jq '.code_revision="base"' implementation >base
jq '.trusted_decisions=[]' host >untrusted
for config in '.' '.negative_controls=["constant"]' '.environment.independent_reviewer="other"' '.code_revision="other"'; do
    jq "$config" host >probe
    rc=0
    "$cli" pdd model.json --scope action.match --host-context probe --require-evidence >result || rc=$?
    jq -c --argjson rc "$rc" --arg config "$config" '{config:$config,exit:$rc,implementation,evidence_gate}' result
done
jq '.implementation="app" | .base_code_revision="base" | .serialized=[]
  | .packages=[(.packages[0]|.id="package.match"|.scope=["action.match"]
    | .read_resources=[] | .write_resources=["main.rs"]| .deliverables=["main.rs"])]
  | .integration={owner:"actor.one",checks:["check.pairs","check.oracle","check.peer"]}' \
  "$repo/examples/agent-native/workflow.request.json" >request
"$cli" workflow plan model.json --request request --output plan >/dev/null
"$cli" workflow create model.json --plan plan --run run >/dev/null

event() {
    local head rc=0
    head=$("$cli" workflow status model.json --run run | jq -er .revision)
    jq -n --arg rev "$head" "($2) | .expected_revision=\$rev | .idempotency_key=(\"trial.\"+.type)" >event.json
    "$cli" workflow event model.json --run run --event event.json --host-context "$1" >result || rc=$?
    jq -c --argjson rc "$rc" '{exit:$rc,applied,questions:[.report.checks[] |
        select(.check_id|startswith("workflow.question")) | .result]}' result
}
attempt='package:"package.match",attempt:"test.1"'
event base "{type:\"dispatch\",$attempt}"
event implementation "{type:\"submit\",$attempt,summary:\"Test\",artifact_uri:\"trial\",changed_resources:[\"main.rs\"]}"
event implementation "{type:\"integrate\",$attempt,base_code_revision:\"base\",code_revision:\"new\",
    verified_resources:[\"main.rs\"],review:{reviewer:\"reviewer\",verdict:\"PASS\",evidence_uri:\"trial\"}}"
event untrusted '{type:"accept"}'
event host '{type:"accept"}'
"$cli" work model.json --run run --host-context host | jq '{acceptance_current,code_revision}'
