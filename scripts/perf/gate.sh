#!/usr/bin/env bash
# SPDX-FileCopyrightText: Cadasto B.V.
# SPDX-License-Identifier: BUSL-1.1
#
# FerroAUDIT's performance gate (#331): ferrohealth-perf in its A/B mode,
# the head of a change judged against its base measured beside it on the
# same runner, each arm the release build of tools/perf-arr, the Audit
# Record Repository harness, over that arm's `ihe-atna`.
#
#   scripts/perf/gate.sh build [BASE]
#       Builds the harness of the checkout, the head, and of its base: the
#       merge base of HEAD with BASE, a commit or ref, or with no BASE the
#       newest v* tag before HEAD whose GitHub release was published (a tag
#       whose release is a draft or missing is passed over), else HEAD's
#       first parent. The base is built from `git archive` of that commit under
#       target/, with its own toolchain pin, into the same target directory.
#       The base runs the head's copy of the harness, built over the base's
#       crates and workspace dependency lines, so both arms answer the same
#       plan and only the library differs. When the head's harness does not
#       build over the base's crates (the head broke an API it uses), the
#       base runs its own harness, and a plan group that harness does not
#       answer with the plan's status, probed once, is left out of the run
#       for both arms, so the two answer the same plan and the run names
#       each group it left out.
#   scripts/perf/gate.sh run
#       Starts both harnesses, the head on 127.0.0.1:8080 and the base on
#       127.0.0.1:8081, each with its spools in a directory of its own, and
#       runs `ferrohealth-perf ab` with perf/plan.toml. Exit 0 when the gate
#       holds, 1 when it fails, 2 when the run cannot be judged or set up.
#   scripts/perf/gate.sh --self-test
#       Proves the base resolution and the bootstrap of a base, with and
#       without a harness of its own, offline.
#
# Needs curl, git and ferrohealth-perf on PATH, on Linux, where the tool
# reads the harnesses' CPU and memory from /proc. No specification governs
# this: our own design.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
readonly PLAN=perf/plan.toml
readonly HARNESS=tools/perf-arr
readonly WORK=target/perf-run
readonly BASE_TREE=target/perf-base
readonly HEAD_PORT=8080
readonly BASE_PORT=8081

die() {
  echo "perf-gate: $*" >&2
  exit 2
}

# published TAG: whether TAG has a published GitHub release. A draft, which
# the workflow's read token does not see, and a missing release answer 404,
# so a tag whose release never published is passed over; any other failure
# of the read stops the gate. PERF_GATE_PUBLISHED, a list of tags one per
# line, answers in its place for the self-test.
published() {
  local tag="$1" out
  if [[ -n "${PERF_GATE_PUBLISHED+set}" ]]; then
    grep -qxF -- "$tag" <<< "$PERF_GATE_PUBLISHED"
    return
  fi
  if out="$(cd "$root" && gh api "repos/{owner}/{repo}/releases/tags/$tag" --jq '.draft' 2>&1)"; then
    [[ "$out" == false ]]
    return
  fi
  grep -q 'HTTP 404' <<< "$out" && return 1
  die "the release of $tag could not be read: $out"
}

# base_rev [BASE] [AT]: the commit the base is built from, resolved from AT
# (HEAD by default): the merge base with BASE, or with no BASE the newest
# v* tag before AT, by version, whose release was published, else AT's
# first parent.
base_rev() {
  local base="${1:-}" at="${2:-HEAD}" tag
  [[ "$base" =~ ^0+$ ]] && base=""
  if [[ -n "$base" ]]; then
    git -C "$root" merge-base "$at" "$base"
    return
  fi
  while IFS= read -r tag; do
    [[ -n "$tag" ]] || continue
    if published "$tag"; then
      git -C "$root" rev-parse "$tag^{commit}"
      return
    fi
    echo "perf-gate: $tag has no published release; it is passed over" >&2
  done < <(git -C "$root" tag --merged "$at^" --list 'v[0-9]*' --sort=-version:refname 2> /dev/null || true)
  git -C "$root" rev-parse "$at^1"
}

# bootstrap HEAD_ROOT TREE: puts the head's harness in the base TREE in
# place of any harness of its own, makes it a workspace member there, and
# adds each workspace dependency the harness names that the base's root
# manifest lacks, as the head's root manifest writes it.
bootstrap() {
  local head="$1" tree="$2" dep line
  mkdir -p "$tree/tools"
  if [[ -d "$tree/$HARNESS" ]]; then
    rm -r -- "${tree:?}/$HARNESS"
  fi
  cp -R "$head/$HARNESS" "$tree/$HARNESS"
  if ! grep -q '"tools/\*"' "$tree/Cargo.toml"; then
    sed -i.orig 's|^members = \["crates/\*"\]|members = ["crates/*", "tools/*"]|' "$tree/Cargo.toml"
    rm -- "$tree/Cargo.toml.orig"
    grep -q '"tools/\*"' "$tree/Cargo.toml" || die "the base's workspace members cannot take the harness"
  fi
  while IFS= read -r dep; do
    grep -q "^${dep} = " "$tree/Cargo.toml" && continue
    line="$(grep -m 1 "^${dep} = " "$head/Cargo.toml")" || die "the head's manifest names no workspace dependency $dep"
    awk -v line="$line" '{ print } /^\[workspace\.dependencies\]/ { print line }' "$tree/Cargo.toml" > "$tree/Cargo.toml.new"
    mv -- "$tree/Cargo.toml.new" "$tree/Cargo.toml"
  done < <(sed -n 's/^\([a-z0-9_-]*\) = { workspace = true.*/\1/p' "$tree/$HARNESS/Cargo.toml")
}

# build [BASE]: the base's release harness into target/perf-base/perf-arr,
# then the head's into target/release/perf-arr.
build() {
  local rev locked=--locked
  cd "$root"
  rev="$(base_rev "${1:-}")" || die "the base of ${1:-the previous release} cannot be resolved"
  echo "perf-gate: the base is $rev"
  rm -rf "$BASE_TREE"
  mkdir -p "$BASE_TREE/src"
  git archive "$rev" | tar -x -C "$BASE_TREE/src"
  printf '%s\n' "$rev" > "$BASE_TREE/rev"
  local own=""
  if [[ -d "$BASE_TREE/src/$HARNESS" ]]; then
    own="$BASE_TREE/own"
    mkdir -p "$own"
    cp -R "$BASE_TREE/src/$HARNESS" "$own/harness"
    cp "$BASE_TREE/src/Cargo.toml" "$BASE_TREE/src/Cargo.lock" "$own/"
  fi
  bootstrap "$root" "$BASE_TREE/src"
  if (cd "$BASE_TREE/src" && cargo build --release -p perf-arr --target-dir "$root/target"); then
    echo "perf-gate: the base runs the head's harness over its own crates"
    printf 'head\n' > "$BASE_TREE/harness"
  elif [[ -n "$own" ]]; then
    echo "perf-gate: the head's harness does not build over the base's crates; the base runs its own"
    rm -r -- "${BASE_TREE:?}/src/$HARNESS"
    cp -R "$own/harness" "$BASE_TREE/src/$HARNESS"
    cp "$own/Cargo.toml" "$own/Cargo.lock" "$BASE_TREE/src/"
    (cd "$BASE_TREE/src" && cargo build --release ${locked:+"$locked"} -p perf-arr --target-dir "$root/target")
    printf 'own\n' > "$BASE_TREE/harness"
  else
    die "the head's harness does not build over the base's crates, and the base has no harness of its own"
  fi
  cp target/release/perf-arr "$BASE_TREE/perf-arr"
  cargo build --release --locked -p perf-arr
}

head_pid=""
base_pid=""
cleanup() {
  local pid
  for pid in "$head_pid" "$base_pid"; do
    [[ -n "$pid" ]] && kill "$pid" 2> /dev/null || true
    [[ -n "$pid" ]] && wait "$pid" 2> /dev/null || true
  done
}

# spools: the directory both arms' spools live under. On Linux it is the
# tmpfs /dev/shm, so the runner's disk adds no noise to a comparison of
# the library's own work.
spools() {
  if [[ -d /dev/shm && -w /dev/shm ]]; then
    printf '/dev/shm/ferroaudit-perf-%s\n' "$$"
  else
    printf '%s/%s/spools\n' "$root" "$WORK"
  fi
}

# serve NAME BINARY PORT DIR: starts the arm in the background and prints
# its pid, which the tool reads its CPU and memory from.
serve() {
  local name="$1" binary="$2" port="$3" dir="$4"
  mkdir -p "$dir/$name" "$WORK/$name"
  chmod 0700 "$dir/$name"
  "$binary" "127.0.0.1:$port" "$dir/$name" > "$WORK/$name/server.log" 2>&1 &
  echo "$!"
}

# server_up NAME PORT: waits for the arm NAME to answer its probe, else
# exits 2 quoting the end of its log.
server_up() {
  local name="$1" port="$2"
  for _ in $(seq 1 60); do
    curl --fail --silent "http://127.0.0.1:$port/health" > /dev/null 2>&1 && return 0
    sleep 1
  done
  die "the $name harness did not come up: $(tail -n 5 "$WORK/$name/server.log" 2> /dev/null | tr '\n' ' ')"
}

# without PLAN GROUP...: PLAN with the [[requests]] of each GROUP left out.
without() {
  local plan="$1"
  shift
  awk -v drop=" $* " '
    /^\[\[requests\]\]/ { flush(); held = $0 "\n"; inside = 1; next }
    /^\[/ { flush(); inside = 0; print; next }
    inside { held = held $0 "\n"; if ($0 ~ /^group = /) { g = $0; sub(/^group = "/, "", g); sub(/".*$/, "", g); if (index(drop, " " g " ")) skip = 1 }; next }
    { print }
    function flush() { if (held != "" && !skip) printf "%s", held; held = ""; skip = 0 }
    END { flush() }
  ' "$plan"
}

# unanswered PORT PLAN: the groups of PLAN the harness on PORT does not
# answer with the status the plan expects, each request sent once as the
# plan writes it, with every `{{variable}}` at its smallest value.
unanswered() {
  local port="$1" plan="$2"
  python3 -I - "$port" "$plan" << 'PY'
import re, sys, tomllib, urllib.error, urllib.request

port, path = sys.argv[1], sys.argv[2]
with open(path, "rb") as plan_file:
    plan = tomllib.load(plan_file)
values = {name: str(spec.get("min", 0)) for name, spec in plan.get("vars", {}).items()}
fill = lambda text: re.sub(r"\{\{(\w+)\}\}", lambda m: values.get(m.group(1), "0"), text)
missed = []
for request in plan.get("requests", []):
    body = request.get("body")
    sent = urllib.request.Request(
        f"http://127.0.0.1:{port}{fill(request['path'])}",
        data=None if body is None else fill(body).encode(),
        headers=request.get("headers", {}),
        method=request["method"],
    )
    try:
        with urllib.request.urlopen(sent, timeout=30) as answer:
            status = answer.status
    except urllib.error.HTTPError as error:
        status = error.code
    if status != request["status"] and request["group"] not in missed:
        missed.append(request["group"])
print("\n".join(missed))
PY
}

run() {
  [[ $# -eq 0 ]] || die "usage: gate.sh run"
  cd "$root"
  command -v ferrohealth-perf > /dev/null || die "ferrohealth-perf is not on PATH"
  [[ -x target/release/perf-arr ]] || die "target/release/perf-arr is not built"
  [[ -x "$BASE_TREE/perf-arr" ]] || die "$BASE_TREE/perf-arr is not built: run gate.sh build first"
  local dir code=0 server
  dir="$(spools)"
  trap 'cleanup; rm -rf -- "$dir"' EXIT
  rm -rf "$WORK"
  mkdir -p "$WORK" "$dir"
  chmod 0700 "$WORK" "$dir"
  head_pid="$(serve head target/release/perf-arr "$HEAD_PORT" "$dir")"
  base_pid="$(serve base "$BASE_TREE/perf-arr" "$BASE_PORT" "$dir")"
  server_up head "$HEAD_PORT"
  server_up base "$BASE_PORT"
  if [[ -n "${GITHUB_STEP_SUMMARY:-}" ]]; then
    printf "The base is \`%s\`.\n\n" "$(< "$BASE_TREE/rev")" >> "$GITHUB_STEP_SUMMARY"
  fi
  local plan="$PLAN" dropped=""
  if [[ "$(cat "$BASE_TREE/harness" 2> /dev/null)" == own ]]; then
    dropped="$(unanswered "$BASE_PORT" "$PLAN" | tr '\n' ' ')" || die "the plan could not be probed on the base"
  fi
  if [[ -n "${dropped// /}" ]]; then
    plan="$WORK/plan.toml"
    # shellcheck disable=SC2086 # one word per group
    without "$PLAN" $dropped > "$plan"
    echo "perf-gate: the base's own harness does not answer the plan's ${dropped% }; left out for both arms"
    if [[ -n "${GITHUB_STEP_SUMMARY:-}" ]]; then
      printf "The base runs its own harness, which does not answer the plan's %s as the plan expects; left out for both arms.\n\n" "${dropped% }" >> "$GITHUB_STEP_SUMMARY"
    fi
  fi
  mkdir -p target/perf
  ferrohealth-perf ab --plan "$plan" \
    --base-url "http://127.0.0.1:$BASE_PORT" --base-pid "$base_pid" \
    --head-url "http://127.0.0.1:$HEAD_PORT" --head-pid "$head_pid" \
    --out-dir target/perf || code=$?
  if [[ "$code" -ne 0 ]]; then
    for server in head base; do
      echo "perf-gate: the $server harness's log follows" >&2
      tail -n 50 "$WORK/$server/server.log" >&2
    done
  fi
  exit "$code"
}

self_test() {
  local work n=0 failed=0
  work="$(mktemp -d)"
  # shellcheck disable=SC2064 # expand $work now
  trap "rm -r -- '$work'" EXIT
  check() {
    local label="$1" expected="$2" actual="$3"
    n=$((n + 1))
    if [[ "$expected" != "$actual" ]]; then
      echo "  FAIL: $label: expected [$expected], got [$actual]" >&2
      failed=1
    fi
  }
  local head="$work/head" tree="$work/base"
  mkdir -p "$head/$HARNESS" "$tree"
  printf '[workspace]\nmembers = ["crates/*", "tools/*"]\n\n[workspace.dependencies]\naxum = { version = "0.8.9" }\ntokio = "1.0.0"\n' > "$head/Cargo.toml"
  printf '[package]\nname = "perf-arr"\n\n[dependencies]\naxum = { workspace = true }\ntokio = { workspace = true, features = ["net"] }\n' > "$head/$HARNESS/Cargo.toml"
  printf '[workspace]\nmembers = ["crates/*"]\n\n[workspace.dependencies]\ntokio = "0.9.0"\n' > "$tree/Cargo.toml"
  bootstrap "$head" "$tree"
  check "the harness is copied into the base" 1 "$([[ -f "$tree/$HARNESS/Cargo.toml" ]] && echo 1 || echo 0)"
  check "the base's workspace takes the harness" 1 "$(grep -c '^members = \["crates/\*", "tools/\*"\]$' "$tree/Cargo.toml")"
  check "a dependency the base lacks comes from the head" 1 "$(grep -c '^axum = { version = "0.8.9" }$' "$tree/Cargo.toml")"
  check "a dependency the base has keeps the base's line" 'tokio = "0.9.0"' "$(grep '^tokio = ' "$tree/Cargo.toml")"
  printf 'the base harness\n' > "$tree/$HARNESS/own.rs"
  bootstrap "$head" "$tree"
  check "a second bootstrap changes nothing" 1 "$(grep -c '^axum = ' "$tree/Cargo.toml")"
  check "the head's harness takes the place of the base's" 0 "$([[ -e "$tree/$HARNESS/own.rs" ]] && echo 1 || echo 0)"
  check "no copy of the harness nests in the base's" 0 "$([[ -e "$tree/$HARNESS/perf-arr" ]] && echo 1 || echo 0)"
  printf '# head\n\n[load]\nrate = 1.0\n\n[vars.p]\nkind = "random"\nmin = 7\nmax = 9\n\n# a\n[[requests]]\ngroup = "a"\nmethod = "GET"\npath = "/a/{{p}}"\nstatus = 200\n\n# b\n[[requests]]\ngroup = "b"\nmethod = "POST"\npath = "/b"\nstatus = 204\nheaders = { x = "y" }\n\n[[requests]]\ngroup = "c"\nmethod = "POST"\npath = "/c"\nstatus = 202\nbody = "q-{{p}}"\n' > "$work/plan.toml"
  groups() {
    local plan="$1"
    grep '^group = ' "$plan" | tr -d '"' | sed 's/^group = //' | tr '\n' ' '
  }
  without "$work/plan.toml" b > "$work/left.toml"
  check "a group left out leaves the plan without it" "a c " "$(groups "$work/left.toml")"
  check "the plan's other tables stay" 1 "$(grep -c '^rate = 1.0$' "$work/left.toml")"
  check "the request kept after a dropped one keeps its fields" 1 "$(grep -c '^status = 202$' "$work/left.toml")"
  check "the dropped request's fields go with it" 0 "$(grep -c 'headers = ' "$work/left.toml")"
  # A stub harness on a free port: it answers /a/7 with 200, POST /c with
  # 202 only for the body q-7, and every other request with 404, so b is
  # the one group a base without its route leaves out.
  python3 -I - "$work/port" << 'PY' &
import http.server, sys
class Stub(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass
    def answer(self, code):
        self.send_response(code)
        self.send_header("content-length", "0")
        self.end_headers()
    def do_GET(self):
        self.answer(200 if self.path == "/a/7" else 404)
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length", 0)))
        self.answer(202 if self.path == "/c" and body == b"q-7" else 404)
server = http.server.HTTPServer(("127.0.0.1", 0), Stub)
with open(sys.argv[1], "w") as port:
    port.write(str(server.server_address[1]))
server.serve_forever()
PY
  local stub=$! port=""
  for _ in $(seq 1 50); do
    port="$(cat "$work/port" 2> /dev/null || true)"
    [[ -n "$port" ]] && break
    sleep 0.1
  done
  check "a group the base does not answer as the plan expects is found, and only it" "b" "$(unanswered "$port" "$work/plan.toml")"
  kill "$stub"
  wait "$stub" 2> /dev/null || true
  check "the plan and the harness are where the gate reads them" 1 "$([[ -f "$root/$PLAN" && -f "$root/$HARNESS/Cargo.toml" ]] && echo 1 || echo 0)"
  local repo="$work/repo" saved_root="$root"
  git init --quiet "$repo"
  commit() {
    local message="$1"
    git -C "$repo" -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit --quiet --allow-empty -m "$message"
  }
  commit one
  commit two
  git -C "$repo" -c tag.gpgsign=false tag v0.0.1
  git -C "$repo" -c tag.gpgsign=false tag vendor-snapshot
  commit three
  git -C "$repo" -c tag.gpgsign=false tag v0.0.2
  git -C "$repo" branch side
  commit four
  git -C "$repo" checkout --quiet side
  commit side-only
  git -C "$repo" checkout --quiet -
  root="$repo"
  check "with no BASE the base is the newest published release tag before HEAD" \
    "$(git -C "$repo" rev-parse v0.0.2)" "$(PERF_GATE_PUBLISHED=$'v0.0.1\nv0.0.2' base_rev "")"
  check "a tag whose release never published is passed over" \
    "$(git -C "$repo" rev-parse v0.0.1)" "$(PERF_GATE_PUBLISHED='v0.0.1' base_rev "" 2> /dev/null)"
  check "a BASE names its merge base with HEAD" \
    "$(git -C "$repo" rev-parse HEAD~1)" "$(base_rev side)"
  check "an all-zero BASE takes the previous published release" \
    "$(git -C "$repo" rev-parse v0.0.1)" "$(PERF_GATE_PUBLISHED='v0.0.1' base_rev 0000000000000000000000000000000000000000 2> /dev/null)"
  check "with no tag before it the base is the first parent" \
    "$(git -C "$repo" rev-parse v0.0.1~1)" "$(PERF_GATE_PUBLISHED='v0.0.1' base_rev "" v0.0.1)"
  check "with no published tag before it the base is the first parent" \
    "$(git -C "$repo" rev-parse HEAD~1)" "$(PERF_GATE_PUBLISHED='' base_rev "" 2> /dev/null)"
  root="$saved_root"
  [[ "$failed" -eq 0 ]] || exit 1
  echo "perf-gate: self-test OK ($n checks)."
}

case "${1:-}" in
  build)
    shift
    build "$@"
    ;;
  run)
    shift
    run "$@"
    ;;
  --self-test) self_test ;;
  *) die "usage: gate.sh build [BASE] | run | --self-test" ;;
esac
