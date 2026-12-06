#!/usr/bin/env bash
# SPDX-FileCopyrightText: Cadasto B.V.
# SPDX-License-Identifier: BUSL-1.1
#
# The SemVer judge of the published crates (.claude/rules/crates-publishing.md,
# #204): cargo-semver-checks compares each crate's public API with its newest
# release on crates.io and refuses a break that the manifest version does not
# answer with a minor bump while the crate is 0.x (0.10.1 to 0.11.0). The rule
# is The Cargo Book, "SemVer Compatibility"
# (https://doc.rust-lang.org/cargo/reference/semver.html), alone: a 0.y.z
# release "can treat changes in "y" as a major release, and "z" as a minor
# release". The judge runs every lint (`--release-type patch`) and names the
# level the change needs; the step from the release must reach it, and an
# unchanged version answers a change that needs none. A public dependency
# (scripts/checks/lib/public-deps.sh) moved to another compatibility line
# breaks the crate where the judge cannot see it, so it needs the minor too.
# No specification governs where the judge runs: our own design. CI runs it on
# every pull request and in the merge queue, and the release plan at every
# tag, all over the workspace, whose crates share one version line.
#
# Each crate is judged on more than one feature set, because the
# cargo-semver-checks README (v0.51.0) says it does not catch "breaking
# changes that exist when only a subset of all crate features are activated":
# the judge's own default (every feature but the unstable-named ones), and,
# for a crate with features, --only-explicit-features, what a dependant built
# with default-features = false compiles against.
#
#   semver.sh [<crate>...]   judge the named crates, or every crate
#   semver.sh --pin          print the cargo-semver-checks version pinned in
#                            docs/VERSIONS.md, which CI installs
#   semver.sh --self-test    check the level of a step, the level read from
#                            the judge's summary and the step verdict, with
#                            no judge and no network
#
# The installed cargo-semver-checks must be the pinned version. Exit 0 when
# every crate's version answers its change, 1 when one does not or could not
# be judged, 2 on a usage or setup error.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
# shellcheck disable=SC1091 # shellcheck is not run with -x; the library is checked on its own
. scripts/checks/lib/public-deps.sh

usage() {
  echo "usage: semver.sh [<crate>...] | --pin | --self-test" >&2
  exit 2
}

# The level of the step from $1 to $2 as cargo-semver-checks names it under
# The Cargo Book's rule: major when the left-most non-zero component moves,
# minor when the next one does, patch otherwise, and none for no step.
step_level() {
  local from="$1" to="$2" a1 a2 a3 b1 b2 b3
  IFS=. read -r a1 a2 a3 <<<"$from"
  IFS=. read -r b1 b2 b3 <<<"$to"
  if [[ "$a1" != "$b1" ]]; then
    echo major
  elif [[ "$a2" != "$b2" ]]; then
    if [[ "$b1" == 0 ]]; then echo major; else echo minor; fi
  elif [[ "$a3" != "$b3" ]]; then
    if [[ "$b1" == 0 ]] && [[ "$b2" == 0 ]]; then
      echo major
    elif [[ "$b1" == 0 ]]; then
      echo minor
    else
      echo patch
    fi
  else
    echo none
  fi
}

# The order of a level: a patch step answers what needs none.
rank() {
  case "$1" in
    none | patch) echo 0 ;;
    minor) echo 1 ;;
    major) echo 2 ;;
    *) return 1 ;;
  esac
}

# The level the judge's output on stdin says the change needs (none, minor or
# major); empty when it printed no summary. The judge runs with
# `--release-type patch`, so its summary names the highest level a failed lint
# requires: a run classified by the version step alone skips every lint the
# step answers, and a minor step on 0.x skips them all.
judged_level() {
  awk '
    { gsub(/\033\[[0-9;]*m/, "") }
    $1 == "Summary" {
      if ($0 ~ /requires new major version/) level = "major"
      else if ($0 ~ /requires new minor version/) level = "minor"
      else level = "none"
    }
    END { if (level != "") print level }
  '
}

# The verdict on crate $1 stepping from $2 to $3 when the judge found the
# change needs level $4: the step must reach that level.
step_verdict() {
  local crate="$1" previous="$2" current="$3" needed="$4" step
  step="$(step_level "$previous" "$current")"
  if [[ "$(rank "$needed")" -gt "$(rank "$step")" ]]; then
    echo "::error::semver: $crate $previous -> $current is a $step-level step and its change needs $needed; a breaking change bumps the minor while the crate is 0.x (.claude/rules/crates-publishing.md)." >&2
    return 1
  fi
  echo "semver: $crate $previous -> $current is a $step-level step; its change needs $needed"
}

if [[ "${1:-}" == "--self-test" ]]; then
  [[ "$#" -eq 1 ]] || usage
  failures=0
  # The level of a step, cargo-semver-checks' names under The Cargo Book.
  level() {
    local want="$1" from="$2" to="$3" got
    got="$(step_level "$from" "$to")"
    if [[ "$got" != "$want" ]]; then
      echo "semver: self-test: step $from -> $to: $got, wanted $want" >&2
      failures=$((failures + 1))
    fi
  }
  level minor 0.1.3 0.1.4
  level major 0.1.3 0.2.0
  level major 0.0.3 0.0.4
  level patch 1.2.3 1.2.4
  level minor 1.2.3 1.3.0
  level major 1.2.3 2.0.0
  level none 0.1.3 0.1.3

  # The level read from the judge's summary, with its colour codes.
  judged() {
    local want="$1" label="$2" summary="$3" got
    got="$(printf '%b\n' "$summary" | judged_level)"
    if [[ "$got" != "$want" ]]; then
      echo "semver: self-test: judged $label: '$got', wanted '$want'" >&2
      failures=$((failures + 1))
    fi
  }
  judged major "a major lint failed" '     Checked [   0.1s] 260 checks: 259 pass, 1 fail, 0 warn, 0 skip\n\n     Summary semver requires new major version: 1 major and 0 minor checks failed'
  judged minor "a minor lint failed" '     Summary semver requires new minor version: 0 major and 1 minor checks failed'
  judged none "every lint passed" '     \033[1;32mSummary\033[0m no semver update required'
  judged "" "no summary" 'error: failed to build rustdoc for crate demo'

  # The verdict on a step against the level the judge found.
  verdict() {
    local want="$1" label="$2" previous="$3" current="$4" judged="$5" got=0
    step_verdict demo "$previous" "$current" "$judged" > /dev/null 2>&1 || got=1
    if [[ "$got" -ne "$want" ]]; then
      echo "semver: self-test: verdict $label: exit $got, wanted $want" >&2
      failures=$((failures + 1))
    fi
  }
  verdict 1 "a break on a patch step" 0.1.3 0.1.4 major
  verdict 0 "a break on a minor step" 0.1.3 0.2.0 major
  verdict 0 "a break on a 0.0.z step" 0.0.3 0.0.4 major
  verdict 1 "a break at the released version" 0.1.3 0.1.3 major
  verdict 0 "a minor-level change on a patch step" 0.1.3 0.1.4 minor
  verdict 1 "a minor-level change at the released version" 0.1.3 0.1.3 minor
  verdict 0 "no change at the released version" 0.1.3 0.1.3 none
  verdict 0 "no change on a minor step" 0.1.3 0.2.0 none
  verdict 1 "a break on a patch step past 1.0" 1.2.3 1.2.4 major
  verdict 1 "a minor-level change on a patch step past 1.0" 1.2.3 1.2.4 minor
  if [[ "$failures" -ne 0 ]]; then
    echo "semver: self-test: $failures case(s) failed" >&2
    exit 1
  fi
  echo "semver: self-test passed"
  exit 0
fi

# The Pin cell of the cargo-semver-checks row, its backticks stripped.
pin="$(awk -F'|' '$2 ~ /^ *cargo-semver-checks *$/ { v = $3; gsub(/[^0-9.]/, "", v); print v; exit }' \
  docs/VERSIONS.md)"
if [[ -z "$pin" ]]; then
  echo "semver: docs/VERSIONS.md pins no cargo-semver-checks version" >&2
  exit 2
fi
if [[ "${1:-}" == "--pin" ]]; then
  [[ "$#" -eq 1 ]] || usage
  echo "$pin"
  exit 0
fi

if ! installed="$(cargo semver-checks --version 2>/dev/null)"; then
  echo "semver: cargo-semver-checks is not installed; install $pin (cargo binstall cargo-semver-checks@$pin)" >&2
  exit 2
fi
if [[ "$installed" != "cargo-semver-checks $pin" ]]; then
  echo "semver: found '$installed', docs/VERSIONS.md pins $pin" >&2
  exit 2
fi

# The `version` key of `[workspace.package]` in the root manifest.
workspace_version() {
  awk -F'"' '/^\[workspace\.package\]/{p=1; next} /^\[/{p=0} p && /^version[[:space:]]*=/{print $2; exit}' Cargo.toml
}

# The crates.io API document at path $1 under /api/v1/crates/.
crates_io() {
  local path="$1"
  curl --proto '=https' --tlsv1.2 -sSL --fail \
    -H 'User-Agent: ferroaudit-semver (scripts/checks/semver.sh)' \
    "https://crates.io/api/v1/crates/$path" 2>/dev/null
}

# The newest stable release of crate $1 on crates.io; empty when it has none.
newest_release() {
  local crate="$1"
  crates_io "$crate" | jq -r '.crate.max_stable_version // empty' || true
}

# Whether $1 and $2 share their compatibility line: the major, and the minor
# too while the major is 0 (the Cargo caret rule).
same_line() {
  local a="$1" b="$2"
  if [[ "${a%%.*}" == "0" ]]; then
    [[ "$(cut -d. -f1-2 <<<"$a")" == "$(cut -d. -f1-2 <<<"$b")" ]]
  else
    [[ "${a%%.*}" == "${b%%.*}" ]]
  fi
}

# The public dependency lines of crate $1 in the tree, and of release $2 of
# it on crates.io.
tree_lines() {
  local crate="$1"
  manifest_requirements Cargo.toml "crates/$crate/Cargo.toml" | public_lines
}
release_lines() {
  local crate="$1" version="$2"
  crates_io "$crate/$version/dependencies" |
    jq -r '.dependencies[] | select(.kind == "normal") | "\(.crate_id) \(.req)"' | public_lines
}

# The feature selections crate $1 is judged on, one line of
# cargo-semver-checks flags each; an empty line is the judge's own default.
feature_sets() {
  local crate="$1"
  echo ""
  # A crate with no features has one feature set.
  if grep -q '^\[features\]' "crates/$crate/Cargo.toml"; then
    echo "--only-explicit-features"
  fi
}

crates=("$@")
if [[ "${#crates[@]}" -eq 0 ]]; then
  for manifest in crates/*/Cargo.toml; do
    crates+=("$(basename "$(dirname "$manifest")")")
  done
fi

current="$(workspace_version)"
log="$(mktemp)"
trap 'rm -f "$log"' EXIT
failed=""
for crate in "${crates[@]}"; do
  [[ -f "crates/$crate/Cargo.toml" ]] || { echo "semver: no crate crates/$crate" >&2; exit 2; }
  previous="$(newest_release "$crate")"
  if [[ -z "$previous" ]] || [[ "$previous" == "0.0.0" ]]; then
    echo "::error::semver: crates.io names no release of $crate to judge it against; see its answer above." >&2
    failed="$failed $crate"
    continue
  fi
  echo "semver: $crate $previous -> $current against crates.io"
  judged=true
  needed=none
  while IFS= read -r selection; do
    # `--release-type patch` makes the judge run every lint and name the level
    # the change needs; step_verdict then holds the step to it.
    run=(check-release --package "$crate" --release-type patch --color never)
    # The selection is a list of flags that splits on whitespace by design.
    # shellcheck disable=SC2206
    [[ -z "$selection" ]] || run+=($selection)
    label="${selection:-the default feature set}"
    echo "semver: $crate on $label"
    status=0
    cargo semver-checks "${run[@]}" < /dev/null > "$log" 2>&1 || status=$?
    cat "$log"
    # Only a summary the judge printed counts as a judgement; a build that
    # fails, or a failure with no failed lint, is named apart from a break.
    level="$(judged_level < "$log")"
    if [[ -z "$level" ]] || { [[ "$status" -ne 0 ]] && [[ "$level" == none ]]; }; then
      echo "::error::semver: cargo-semver-checks could not judge $crate $current against $previous on $label (exit $status); see its output above." >&2
      judged=false
      break
    fi
    echo "semver: $crate on $label needs $level"
    [[ "$(rank "$level")" -le "$(rank "$needed")" ]] || needed="$level"
  done < <(feature_sets "$crate")
  if [[ "$judged" == true ]] && ! step_verdict "$crate" "$previous" "$current" "$needed"; then
    judged=false
  fi
  if [[ "$judged" != true ]]; then
    failed="$failed $crate"
    continue
  fi
  # A public dependency on another line breaks the crate where the judge
  # cannot see it, so it needs the minor.
  if ! released="$(release_lines "$crate" "$previous")"; then
    echo "::error::semver: crates.io did not answer with the dependencies of $crate $previous, so its public dependency lines are not judged." >&2
    failed="$failed $crate"
    continue
  fi
  moved="$(moved_lines "$released" "$(tree_lines "$crate")")"
  if [[ -n "$moved" ]]; then
    if same_line "$previous" "$current"; then
      echo "::error::semver: $crate moves from $previous to $current while a public dependency moves to another compatibility line ($moved); that breaks its consumers, so it bumps the minor (.claude/rules/crates-publishing.md)." >&2
      failed="$failed $crate"
    else
      echo "semver: $crate leaves its line for its public dependencies ($moved)"
    fi
  fi
done

if [[ -n "$failed" ]]; then
  echo "semver: refused:$failed" >&2
  exit 1
fi
echo "semver: every judged version answers its change"
