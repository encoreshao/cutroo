#!/usr/bin/env bash
# Starts Cutroo: the backend and the page together. Ctrl-C stops both.
#
#   ./start.sh              build, start, and open http://127.0.0.1:7788
#   ./start.sh --dev        the same with live reload of the page, at http://localhost:5173
#   PORT=8000 ./start.sh    another port
#   NO_OPEN=1 ./start.sh    do not open the browser
set -euo pipefail
cd "$(dirname "$0")"

PORT="${PORT:-7788}"
case "${1:-}" in
  "")    TARGET=start; URL="http://127.0.0.1:$PORT" ;;
  --dev) TARGET=dev;   URL="http://localhost:5173" ;;
  *)     sed -n '2,7s/^# \{0,1\}//p' "$0"; exit 2 ;;
esac

export PATH="$HOME/.cargo/bin:$PATH"
fail() { echo "$1" >&2; exit 1; }
command -v cargo >/dev/null || fail "Rust is missing. Install it from https://rustup.rs, then run ./start.sh again."
command -v npm >/dev/null || fail "Node is missing. Install Node 22 or newer from https://nodejs.org, then run ./start.sh again."
[ "$(node -p 'process.versions.node.split(".")[0]')" -ge 22 ] || fail "Node $(node -v) is too old. Cutroo needs Node 22 or newer."

busy() { nc -z 127.0.0.1 "$1" 2>/dev/null; }
if busy "$PORT"; then
  fail "Port $PORT is in use, maybe by a Cutroo that is already running: http://127.0.0.1:$PORT
Stop it there with Ctrl-C, or pick another port: PORT=8000 ./start.sh"
fi
if [ "$TARGET" = dev ] && busy 5173; then fail "Port 5173 is in use. Stop what runs there first."; fi

# Opens the page once both parts answer; gives up quietly if the build fails.
if [ -z "${NO_OPEN:-}" ] && command -v open >/dev/null; then
  ( while kill -0 $$ 2>/dev/null; do
      if busy "$PORT" && curl -fs -o /dev/null "$URL/"; then open "$URL"; break; fi
      sleep 0.5
    done ) &
fi

exec make "$TARGET" PORT="$PORT"
