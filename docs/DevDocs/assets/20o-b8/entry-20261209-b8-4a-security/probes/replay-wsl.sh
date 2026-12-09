#!/usr/bin/env bash
set -u

ROOT=/mnt/d/project/Xiao/Xiao
SOURCE=/home/xiaoczx/xiao-source-review-3f713
LOGS="$ROOT/docs/DevDocs/assets/20o-b8/entry-20261209-b8-4a-security/logs"
export CARGO_TARGET_DIR=/home/xiaoczx/xiao-target-review
mkdir -p "$SOURCE"
git -C "$ROOT" archive 3f71366208bcf86a0cda5dbc239efc5d2b4fa31e | tar -x -C "$SOURCE" || exit 2
cd "$SOURCE/core/rust" || exit 2

run_case() {
    local name="$1"
    shift
    "$@" >"$LOGS/$name.stdout.log" 2>"$LOGS/$name.stderr.log"
    local status=$?
    printf '%s exit=%s stdout=%s/%s.stdout.log stderr=%s/%s.stderr.log\n' \
        "$name" "$status" "$LOGS" "$name" "$LOGS" "$name" >>"$LOGS/wsl-summary.txt"
    return "$status"
}

: >"$LOGS/wsl-summary.txt"
run_case client-exact-commit-wsl cargo test -p xiao-runtime-http --features b8-evidence --lib \
    http::client::tests::b8_1_http_client -- --exact --nocapture || exit $?
run_case server-exact-commit-wsl cargo test -p xiao-runtime-http --features b8-evidence --lib \
    http::server::tests::b8_2_http_server -- --exact --nocapture || exit $?
run_case abi-exact-commit-wsl cargo test -p xiao-runtime-http --features b8-evidence --lib \
    abi_http::tests::b8_3b_http_abi -- --exact --nocapture || exit $?
run_case full-lib-commit-wsl cargo test -p xiao-runtime-http --features b8-evidence --lib -- --nocapture
