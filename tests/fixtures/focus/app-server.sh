#!/bin/sh
set -eu

send() { printf '%s\n' "$1"; }
receive() { IFS= read -r message; }
field() { printf '%s\n' "$message" | sed -n "s/.*\"$1\":\"\([^\"]*\)\".*/\1/p"; }
usage() {
    printf '{"method":"thread/tokenUsage/updated","params":{"threadId":"fixture-thread","turnId":"%s","tokenUsage":{"total":{"totalTokens":%s,"inputTokens":%s,"cachedInputTokens":%s,"outputTokens":%s}}}}\n' "$1" "$2" "$3" "$4" "$5"
}
finish() {
    printf '{"method":"turn/completed","params":{"threadId":"fixture-thread","turn":{"id":"fixture-turn","status":"%s","error":null}}}\n' "$1"
}

receive
test "$(field method)" = initialize
send '{"id":1,"result":{}}'
receive
test "$(field method)" = initialized
receive
test "$(field method)" = thread/start
workspace=$(field cwd)
model=$(field model)
test -d "$workspace"
test "$workspace" != "$CODEX_HOME"
test "$(field approvalPolicy)" = never
case "$message" in *'"ephemeral":true'*) ;; *) exit 40 ;; esac
effort=medium
if [ "$GDD_TEST_MODE" = app-effort-mismatch ]; then effort=high; fi
printf '{"id":2,"result":{"cwd":"%s","model":"%s","approvalPolicy":"never","reasoningEffort":"%s","thread":{"id":"fixture-thread","ephemeral":true},"sandbox":{"type":"workspaceWrite","networkAccess":false,"excludeTmpdirEnvVar":true,"excludeSlashTmp":true,"writableRoots":[]}}}\n' "$workspace" "$model" "$effort"

receive
test "$(field method)" = turn/start
case "$message" in *'"networkAccess":false'*) ;; *) exit 41 ;; esac
cd "$workspace"
case "$message" in
    *'\"package\":\"package.discount\"'*)
        printf 'discount\n' >> "$GDD_TEST_CALLS"
        if grep -Fq 'reviewed partial' discount.rs; then
            test "$GDD_TEST_MODE" != app-no-seed
            printf '%s\n' '// reviewed partial' 'pub fn discount(n: u64) -> u64 { n / 10 }' > discount.rs
            case "$GDD_TEST_MODE" in app-repeat) stop=budget ;; *) stop=none ;; esac
        else
            printf '%s\n' '// reviewed partial' 'pub fn discount(n: u64) -> u64 { n / 5 }' > discount.rs
            case "$GDD_TEST_MODE" in
                app-deadline) stop=deadline ;;
                app-extra) printf 'external\n' > extra.txt; stop=budget ;;
                *) stop=budget ;;
            esac
        fi ;;
    *'\"package\":\"package.quote\"'*)
        printf 'quote\n' >> "$GDD_TEST_CALLS"
        grep -Fq 'reviewed partial' discount.rs
        grep -Fq 'n / 10' discount.rs
        printf '%s\n' 'pub fn quote(n: u64) -> u64 { n - super::discount::discount(n) }' > quote.rs
        stop=none ;;
    *) exit 42 ;;
esac
send '{"id":3,"result":{"turn":{"id":"fixture-turn","status":"inProgress"}}}'
send '{"method":"turn/started","params":{"threadId":"fixture-thread","turn":{"id":"fixture-turn"}}}'
case "$stop" in
    deadline) exec sleep 15 ;;
    budget)
        usage foreign-turn 30000 29999 29990 1
        usage fixture-turn 15000 14990 14980 10
        usage fixture-turn 15000 14990 14980 10
        usage fixture-turn 20050 20000 19900 50
        receive
        test "$(field method)" = turn/interrupt
        test "$(field turnId)" = fixture-turn
        printf 'interrupt\n' >> "$GDD_TEST_RUN/interrupts"
        if [ "$GDD_TEST_MODE" = app-no-ack ]; then exec sleep 15; fi
        send '{"id":4,"result":{}}'
        finish interrupted ;;
    *)
        usage fixture-turn 40 33 21 7
        finish completed ;;
esac
