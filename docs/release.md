<!-- SPDX-FileCopyrightText: Cadasto B.V. -->
<!-- SPDX-License-Identifier: BUSL-1.1 -->

# Cutting a release

No specification governs the release procedure: our own design. A release
is the signed tag `vX.Y.Z` on the merge commit of the release pull request on
`main`; `.github/workflows/release.yml` does the rest
(`.claude/rules/ci-cd.md`, `.claude/rules/crates-publishing.md`). The
workspace version is every crate's version and the tag.

## The release pull request

On the branch `release/vX.Y.Z`:

1. **The milestone is empty.** Every issue and pull request of the milestone
   titled `vX.Y.Z` is closed or moved; the release refuses the tag otherwise
   (`scripts/release/milestone.sh check vX.Y.Z`).
2. **Bump the version.** Set the `[workspace.package]` version in
   `Cargo.toml` and run `cargo update -w`.
3. **Cut the changelog.** Rename `## [Unreleased]` to
   `## [X.Y.Z] - YYYY-MM-DD` and open a fresh, empty `## [Unreleased]` above
   it. The date is the day of the cut: the release notes count the support
   period from it. At the bottom of the file, point `[Unreleased]` at
   `vX.Y.Z...HEAD` and add `[X.Y.Z]` comparing the previous version with
   `vX.Y.Z`. Read the section as the release notes, and reread the reason of
   a Security section (§ Security entries).
4. **Move the install lines.** The `cargo add <crate>@=X.Y.Z` lines of
   `README.md` and the `ihe-atna`, `ehds-logging` row of `docs/VERSIONS.md`
   name the new version.
5. **The gates pass.** The crate-version guard checks that the version, the
   lock and the changelog section agree, and `scripts/checks/versions.sh`
   that the `docs/VERSIONS.md` row names the version.

### After a breaking change

A pull request that moves a public dependency to another compatibility
line (`.claude/rules/crates-publishing.md`) already makes most of the cut,
because three checks refuse it otherwise:

- `scripts/checks/crate-version-guard.sh` wants the workspace version at
  the next minor, the lock on it and a `## [X.Y.0]` section;
- `scripts/checks/versions.sh` wants the `docs/VERSIONS.md` row to name
  that version;
- `scripts/checks/changelog-structure.sh` wants the section's compare link
  and the `[Unreleased]` link to start from it.

That pull request leaves its section undated. The release pull request then
checks that the milestone is empty, dates the section and opens it with
the release summary (step 3), and pins the `README.md` install lines
(step 4). Steps 2 and 5 already hold. A moved dev-dependency changes no
public line, so it moves no version.

## Security entries

Two rules of Regulation (EU) 2024/2847 hold every Security section, and
`scripts/checks/changelog-security.sh` checks both: CI runs it on every pull
request over `[Unreleased]`, and the release `plan` job over the section it
cuts (`scripts/release/plan.sh`). A section released before the rules is
never checked again.

- **Every entry names its advisory** (Annex I Part II(4), (8)). A Security
  entry carries the `GHSA-` id of the FerroAUDIT security advisory drafted
  for the fix and published with the release (`SECURITY.md`, Security
  advisories), or, for a dependency finding an OpenVEX statement shows does
  not affect FerroAUDIT, the path of that statement under `security/vex/`,
  which must exist. A RUSTSEC id alone is not enough: name it beside the
  advisory.
- **A security fix ships alone, or says why not** (Annex I Part II(2)). A
  release whose Security section sits beside any other section opens that
  section with one paragraph, `Shipped with functional changes because:`
  and the reason on the same line, naming why a security-only patch of the
  newest release was not the way to ship it. Whoever adds the first
  Security entry beside other pending changes writes it, and whoever cuts
  the release rereads it.

`scripts/checks/changelog-structure.sh` holds every section to the six Keep a
Changelog types, each at most once, and to its compare link: each release
compares the section below it with its own tag, the oldest links its tag, and
`[Unreleased]` compares the newest release with `HEAD`.

## Preflight

The `plan` job verifies every release fact at the tagged commit before
anything is built or published. Its checks are one list,
`scripts/release/plan.sh`, and `scripts/release/preflight.sh` runs the same
list on your machine:

```sh
scripts/release/preflight.sh vX.Y.Z
scripts/release/preflight.sh vX.Y.Z --notes /tmp/notes.md   # keep the notes
```

Run it on `release/vX.Y.Z` once the cut is committed, and again on `main`
after the merge, at the commit you are about to tag. It exits 0 when the
`plan` job would pass, names every check that refuses, and prints the path
of the release notes it composed, so you read them before they are
published. You need `gh` logged in, because the milestone check reads the
tracker, and the pinned `cargo-semver-checks` installed
(`cargo binstall cargo-semver-checks@<pin>`).

| Check | Script |
|---|---|
| The milestone titled as the tag holds no open item | `scripts/release/milestone.sh check` |
| Each crate's public API breaks nothing the version does not allow, against its newest version on crates.io (`cargo-semver-checks` at the version `docs/VERSIONS.md` pins) | `scripts/checks/semver.sh` |
| The `[workspace.package]` version of `Cargo.toml` names the tag's version | `plan.sh` |
| Every section of the changelog holds Keep a Changelog types, each once, and its compare link | `scripts/checks/changelog-structure.sh` |
| The section being cut opens its `### Security` with the reason when it sits beside other changes, and every Security entry names a GHSA id or an existing `security/vex/` path | `scripts/checks/changelog-security.sh --section X.Y.Z` |
| Every install line of either crate in `README.md` and the crate READMEs pins the tag's version, and `README.md` carries one for each crate | `plan.sh` |
| The changelog section becomes the notes, with the support period appended: the month five years after the heading's date (Regulation (EU) 2024/2847 Art 13(19)) | `plan.sh notes` |

`scripts/release/plan.sh prev-tag vX.Y.Z` prints the previous release by
version order from the tags of origin, so a tag pushed whose release never
published still counts. To add a release fact, add a function and a line to
`list()` in `scripts/release/plan.sh`; the `plan` job and the preflight
both pick it up.

## The tag

After the release pull request merges and the preflight passes on `main`,
tag its merge commit signed and push the tag:

```sh
git tag -s vX.Y.Z -m vX.Y.Z <merge-commit>
git push origin vX.Y.Z
```

`release.yml` runs the preflight's list at the tag, takes the notes from
the `[X.Y.Z]` section with the support period appended, attests and attaches
each crate, publishes the release, and its `crates` leg waits on the
`crates-io` environment's reviewer. Its last job closes the milestone. A
pushed tag is never moved or deleted; a bad cut ships forward as a new
patch version.

## A security fix

A reported vulnerability gets a private draft GitHub security advisory the
day it is confirmed (`SECURITY.md`, Security advisories). The fix ships in a
patch release of the newest version, alone where that is technically
feasible. Its Security entry names the draft's `GHSA-` id. When the release
carries other changes too, the Security section opens with its reason
(§ Security entries). Publish the advisory, with the release version as its
patched version, in the same hour as the release.

`deny.toml` accepts three advisories, each reaching the build through rPGP
behind `ehds-logging`'s `proof-rfc9980`, and
`scripts/checks/advisory-exceptions.sh`, in the `cargo-deny` CI job, fails
an exception that has outlived its finding. Each accepted advisory has its
statement in `security/vex/rust-advisories.toml`, and
`scripts/security/vex-generate.sh` generates the published
`security/vex/rust-advisories.openvex.json` from it and `deny.toml`
(`security/vex/README.md`). `scripts/checks/vex-advisories.sh` fails CI
when the published document differs from what the generator writes, and
`scripts/checks/vex-reachability.sh`, in the `cargo-deny` job, when a
statement names a dependency path the build does not have.
