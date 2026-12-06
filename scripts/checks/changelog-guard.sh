#!/usr/bin/env bash
# SPDX-FileCopyrightText: Cadasto B.V.
# SPDX-License-Identifier: BUSL-1.1
# The changelog guard (no specification governs it: our own design): a pull
# request that changes what a published crate ships records its effect in
# CHANGELOG.md, the Keep a Changelog file CLAUDE.md's "Keep the changelog"
# rule names. changelog-structure.sh and changelog-security.sh judge the
# entry's form; this guard asks whether the change made one.
#
#   changelog-guard.sh [--waived] <base-ref> [head-ref]
#   changelog-guard.sh --self-test
#
# What a crate ships is a file under crates/*/ outside its tests/ and
# benches/, and the root Cargo.toml, whose workspace version and dependency
# lines the crates inherit. A change that touches none needs no entry. Any
# edit of CHANGELOG.md counts as the change's record: an entry under
# [Unreleased], or the section a breaking change dates.
# --waived is the CI form when the `no-changelog` label is set: the entry is
# not required. This script reads no labels.
#
# The change is what the head added since it forked from the base, read from
# the diff against the merge base of the two, so an entry that reached the
# base after the fork is never counted as the change's own. With no head-ref
# the head is HEAD, and a change that is not committed is no part of it: the
# guard says so on stderr when the working tree holds one.
#
# Exit 0 when the change passes, 1 when it ships something with no entry,
# and 2 on a usage error or a base and head with no merge base.
set -euo pipefail

# The paths a published crate ships, as the diff names them.
shipped() {
  grep -E '^(Cargo\.toml$|crates/[^/]+/)' | grep -Ev '^crates/[^/]+/(tests|benches)/' || true
}

self_test() {
  local status
  # Global, so the EXIT trap still sees it after the function returns.
  work="$(mktemp -d)"
  # git writes its objects read-only, so the tree is made writable before it
  # is removed.
  trap 'chmod -R u+w "$work" && rm -r -- "$work"' EXIT
  local script
  script="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/$(basename "${BASH_SOURCE[0]}")"
  mkdir -p "$work/scripts/checks" "$work/crates/demo/src" "$work/crates/demo/tests" "$work/crates/demo/benches" "$work/docs"
  cp "$script" "$work/scripts/checks/changelog-guard.sh"

  # A repository of its own, so no global hook, signing key or identity of
  # the caller's reaches it.
  stub_git() {
    git -C "$work" -c user.name=self-test -c user.email=self-test@example.org \
      -c commit.gpgsign=false -c core.hooksPath=/dev/null "$@"
  }
  commit() {
    local message="$1"
    stub_git add -A
    stub_git commit -q -m "$message"
  }
  branch() {
    local name="$1"
    stub_git checkout -q main
    stub_git checkout -q -b "$name"
  }
  unreleased() {
    printf '# Changelog\n\n## [Unreleased]\n%s\n## [1.0.0] - 2026-10-01\n\n### Added\n\n- The first release.\n' \
      "$1" > "$work/CHANGELOG.md"
  }
  # expect NAME WANT BRANCH [FLAG]: the guard over BRANCH against main exits
  # WANT.
  expect() {
    local name=$1 want=$2 branch=$3 flag=${4:-}
    status=0
    (cd "$work" && bash scripts/checks/changelog-guard.sh ${flag:+"$flag"} main "$branch") > "$work/out" 2>&1 || status=$?
    if [[ "$status" -ne "$want" ]]; then
      echo "changelog-guard: self-test failed: $name exited $status, wanted $want." >&2
      cat "$work/out" >&2
      exit 1
    fi
  }
  says() {
    local name="$1" text="$2"
    grep -q "$text" "$work/out" || {
      echo "changelog-guard: self-test failed: $name did not say \"$text\"." >&2
      cat "$work/out" >&2
      exit 1
    }
  }

  stub_git init -q -b main
  unreleased ''
  printf '[workspace]\n' > "$work/Cargo.toml"
  printf 'lock\n' > "$work/Cargo.lock"
  echo 'code' > "$work/crates/demo/src/lib.rs"
  echo 'a test' > "$work/crates/demo/tests/it.rs"
  echo 'a bench' > "$work/crates/demo/benches/b.rs"
  printf '[package]\n' > "$work/crates/demo/Cargo.toml"
  echo 'a page' > "$work/docs/page.md"
  commit "the fork point"

  branch entry
  echo 'more code' >> "$work/crates/demo/src/lib.rs"
  unreleased $'\n### Fixed\n\n- An entry.\n'
  commit "a change with an entry"
  branch none
  echo 'more code' >> "$work/crates/demo/src/lib.rs"
  commit "a change with no entry"
  branch manifest
  printf 'version = "1"\n' >> "$work/crates/demo/Cargo.toml"
  commit "a crate manifest with no entry"
  branch root
  printf 'members = []\n' >> "$work/Cargo.toml"
  commit "the root manifest with no entry"
  branch tests
  echo 'more test' >> "$work/crates/demo/tests/it.rs"
  echo 'more bench' >> "$work/crates/demo/benches/b.rs"
  commit "tests and benches alone"
  branch lock
  echo 'another lock' >> "$work/Cargo.lock"
  echo 'a clearer page' >> "$work/docs/page.md"
  commit "the lock and a page, which no crate ships"

  stub_git checkout -q main
  unreleased $'\n### Added\n\n- An entry from main.\n'
  commit "main gains an entry after every branch forked"

  expect "a change with an entry" 0 entry
  expect "a change with no entry, behind a main that gained one" 1 none
  says "the refusal" 'no changelog entry'
  says "the refusal names the file" 'crates/demo/src/lib.rs'
  expect "a waived change with no entry" 0 none --waived
  expect "a crate manifest with no entry" 1 manifest
  expect "the root manifest with no entry" 1 root
  expect "tests and benches alone" 0 tests
  expect "the lock and a page" 0 lock

  stub_git checkout -q main
  echo 'uncommitted code' >> "$work/crates/demo/src/lib.rs"
  status=0
  (cd "$work" && bash scripts/checks/changelog-guard.sh main) > "$work/out" 2>&1 || status=$?
  if [[ "$status" -ne 0 ]]; then
    echo "changelog-guard: self-test failed: an uncommitted change exited $status, wanted 0." >&2
    cat "$work/out" >&2
    exit 1
  fi
  says "an uncommitted change" 'uncommitted'
  echo "changelog-guard: self-test passed."
}

if [[ "${1:-}" = "--self-test" && $# -eq 1 ]]; then
  self_test
  exit 0
fi

cd "$(dirname "$0")/../.."

waived=0
if [[ "${1:-}" = "--waived" ]]; then
  waived=1
  shift
fi
if [[ $# -lt 1 || $# -gt 2 ]]; then
  echo "usage: changelog-guard.sh [--waived] <base-ref> [head-ref] | --self-test" >&2
  exit 2
fi
base="$1"
head="${2:-HEAD}"
if [[ $# -eq 1 ]] && ! git diff --quiet HEAD; then
  echo "changelog-guard: the working tree holds an uncommitted change, which this verdict does not read." >&2
fi
if ! fork="$(git merge-base "$base" "$head")"; then
  echo "changelog-guard: $base and $head have no merge base." >&2
  exit 2
fi
changed="$(git diff --name-only "$fork" "$head")"
ships="$(shipped <<<"$changed")"
if [[ -z "$ships" ]]; then
  echo "changelog-guard: the change touches nothing a crate ships; no entry is needed."
  exit 0
fi
if grep -qx 'CHANGELOG.md' <<<"$changed"; then
  echo "changelog-guard: the change records its effect in CHANGELOG.md."
  exit 0
fi
if [[ "$waived" -eq 1 ]]; then
  echo "changelog-guard: no changelog entry, waived by the no-changelog label."
  exit 0
fi
{
  echo "changelog-guard: the change ships these files and has no changelog entry:"
  while IFS= read -r path; do
    echo "  $path"
  done <<<"$ships"
  echo "Add an entry under [Unreleased] in CHANGELOG.md, or set the no-changelog label when the change has no effect a product sees."
} >&2
exit 1
