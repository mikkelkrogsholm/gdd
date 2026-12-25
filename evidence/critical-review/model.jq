# Project the same six requirements and two examples seen by the direct arm.
($brief | split("\n")) as $lines |
($lines | map(select(startswith("- ")) | .[2:])) as $rules |
($lines[0][2:]) as $title |
($lines[2]) as $goal |
def scenario($prefix; $kind):
    ($lines[] | select(startswith($prefix)) | ltrimstr($prefix)) as $case |
    {kind:"scenario",description:$case,scenario:{
        category:$kind,given:$case,when:$title,then:$case
    }};
def edge($from; $relation; $to):
    {id:("edge."+$from+"."+$relation),from:$from,relation:$relation,to:$to};
.project = {id:"project.trial",title:$title,goal:$goal,scope:$goal,
    verification_profile:{format:"gdd-verification/0.1",default:"defensive"}} |
.nodes = {
    "component.policy":{
        kind:"component",description:$goal,maturity:"specified",interfaces:["action.apply"],
        boundary:{responsibility:$title,rationale:"One pure policy over caller data.",excludes:["Storage and user interfaces."]}
    },
    "action.apply":(.nodes["action.match"] | .description=$title | .behavior=$goal |
        .contract.input=(if $task=="fare" then {taps:{type:"array",items:{type:"object"}}}
            elif $task=="limit" then {rows:{type:"array",items:{type:"object"}}, customer:{type:"integer"},show:{type:"integer"},
                seats:{type:"integer",nullable:true},receipt:{type:"integer",nullable:true}}
            else {text:{type:"string"}} end) |
        .contract.output=(if $task=="limit" then {type:"object"} elif $task=="fare" then {type:"array",items:{type:"integer"}} else {type:"array",items:{type:"object"}} end) |
        .contract.postconditions=$rules |
        .contract.risks.boundaries={relevant:true,rationale:$rules[5],scenarios:["scenario.boundary"]} |
        .contract.risks.idempotency.rationale="Repeated calls have no side effects." |
        .contract.risks.authorization.rationale="Pure local computation over supplied inputs."),
    "rule.behavior":{
        kind:"rule",description:$goal,
        rule:{category:"invariant",scope:"targeted",statement:($rules|join(" ")),blocking:true,verification:["rust-tests"]},
        annotations:{"gdd.pdd":{"rust-tests":{kind:"test",claims:{"action.apply":[0,1,2,3,4,5]},
           assumptions:["Inputs follow the brief."],outside:["Other projects and deployments."]}}}
    },
    "scenario.example":scenario("Example. ";"normal"),
    "scenario.boundary":scenario("Boundary. ";"boundary")
} |
.edges = [edge("action.apply";"owned_by";"component.policy"), edge("rule.behavior";"constrains";"action.apply"),
   (("scenario.example","scenario.boundary") as $s |
      edge($s;"exercises";"action.apply"),edge($s;"verifies";"rule.behavior"))]
