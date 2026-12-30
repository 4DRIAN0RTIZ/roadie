#!/usr/bin/env bash
# Run when a session starts and before closing an issue.
set -u
cd "$(dirname "${BASH_SOURCE[0]}")" || exit 1

# The command that proves the project works, for example "cargo test".
TEST_CMD=""

status=0
ok()   { echo "[ok]   $1"; }
fail() { echo "[fail] $1"; status=1; }

if ! command -v python3 >/dev/null 2>&1; then
  fail "python3 is not installed"
elif python3 -m json.tool feature_list.json >/dev/null 2>&1; then
  ok "feature_list.json"
else
  fail "feature_list.json is missing or invalid"
fi

if count=$(gh issue list --label roadmap:working --state open --json number --jq length 2>/dev/null); then
  if [ "$count" -le 1 ]; then ok "$count issue(s) in working"; else fail "$count issues in working, one at most"; fi
else
  fail "could not read the issues: is gh installed and authenticated?"
fi

if [ -z "$TEST_CMD" ]; then
  fail "set TEST_CMD in init.sh"
elif bash -c "$TEST_CMD"; then
  ok "$TEST_CMD"
else
  fail "tests failed: $TEST_CMD"
fi

exit $status
