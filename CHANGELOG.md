<!-- SPDX-FileCopyrightText: Cadasto B.V. -->
<!-- SPDX-License-Identifier: BUSL-1.1 -->

# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.50.1] - 2026-12-22

A product that delivers from its own `Outbox` can learn why an attempt
failed. A product moves its pin to `=0.50.1`; nothing else changes.

### Added

- `ihe-atna`: `atna::forwarder::Outbox::failed`, which the forwarder calls
  with a `Failure` for each failed attempt to deliver to a syslog or FHIR Feed
  repository, before it backs off. The class carries no text and no record
  content: a failed connection, TLS handshake, timeout or write of a syslog
  repository, and a FHIR Feed that was not reached, had no accepted
  credential or answered a status that may pass. The default does nothing,
  so no `Outbox` in use changes (#489).

## [0.50.0] - 2026-12-16

`ehds-logging`'s feature `proof-rfc9980` moves to `ferrohealth-openpgp-pq`
0.2, built on rPGP 0.22, so a product carries one rPGP. A product that
enables the feature moves its `ferrohealth-openpgp-pq` requirement to `0.2`
and its pin to `=0.50.0` together; a product without the feature only moves
its pin.

### Changed

- Breaking: `ehds-logging` (feature `proof-rfc9980`) requires
  `ferrohealth-openpgp-pq` `^0.2.0`, so the certificate
  `Rfc9980Proofs::trust` takes and the error `Rfc9980Refusal::Unverified`
  carries are those of the 0.2 line, on rPGP 0.22. What the witness holds
  and refuses does not change (#483).

## [0.49.0] - 2026-12-15

`ihe-atna` and `ehds-logging` move to `fhir-types` 0.10, the line
FerroTERM's `ConceptMap/$translate` answer with its `issues` output needs.
A product moves its `fhir-types` requirement to `0.10` and its pin to
`=0.49.0` together; nothing it calls in either crate changes.

### Changed

- Breaking: `ihe-atna` (features `balp` and `retrieve`) and `ehds-logging`
  require `fhir-types` `^0.10.0`, so the `AuditEvent`, `Bundle` and other R4
  types in their API are those of the 0.10 line, whose
  `ConceptMap/$translate` response carries an `issues` output. A product on
  `fhir-types` 0.9 moves to 0.10 with its pin (#480).
- The `ihe-atna` spool flushes an append and a sealed segment's index
  through one function, which a test replaces and production runs, so the
  tests exercise the production flush. No behaviour changes (#477).

## [0.48.4] - 2026-12-14

The crates build with Rust 1.100.1 and declare Rust 1.99 as their minimum
supported version. Products on Rust 1.99 or newer move their pin to
`=0.48.4`; nothing else changes.

### Changed

- The minimum supported Rust version (`rust-version`) is 1.99, the pinned
  toolchain 1.100.1 minus one minor release, as every FerroHEALTH crate
  declares it; it was 1.98.
- The manifests no longer set `homepage`, which repeated the `repository`
  URL and which Cargo 1.100 reports as redundant.

## [0.48.3] - 2026-12-13

A repository that indexes its records reads their search facts with no
copy of the exchange's text, and an access record's facts with no exchange
of the record built. Products move their pin to `=0.48.3` to use them;
nothing else changes.

### Added

- `Exchange::into_search_facts(self, observer: Observer)` takes the
  exchange and the observer and moves their text into the facts, which are
  `SearchFact<'static>`, keeping each fixed code as the `'static` text it
  is, so a caller that keeps a fact copies no value (#471).
- `ehds_logging::balp::search::search_facts_with` gives the search facts of
  the `AuditEvent` an access record is written as, equal to those of
  `exchange_with`'s exchange, with no detail, label, purpose or display
  built (#471).

### Changed

- `Exchange::search_facts` returns `SearchFact<'static>` values, read by
  `into_search_facts` from a copy of the exchange and the observer (#471).

## [0.48.2] - 2026-12-13

`ihe-atna` hands a repository the values of a record that an ITI-81 search
matches without writing the record. Products move their pin to `=0.48.2`
to use it; nothing else changes.

### Added

- `ihe_atna::balp::search`: `Exchange::search_facts` yields each value of
  the exchange's `AuditEvent` that an ITI-81 token or `address` parameter
  matches (`RESTful` ATNA Rev. 3.6 §3.81.4.1.2.2) as a `SearchFact`, its
  element, system and value, escaped as the record escapes it and in the
  resource's order, with no resource written. A repository that indexes its
  records reads them here in place of the resource. `Debug` of a fact shows
  its element alone (#469).

## [0.48.1] - 2026-12-12

`ihe-atna` and `ehds-logging` move to the dual licence MIT OR Apache-2.0.
The code is that of 0.48.0; products move their pin to `=0.48.1` to take
the crates under the new terms.

### Changed

- `ihe-atna` and `ehds-logging` are licensed under MIT OR Apache-2.0 from
  this version on, by the owner's decision of 2026-12-12: each crate ships
  `LICENSE-MIT` and `LICENSE-APACHE`, its manifest names the dual licence,
  and every file in it carries the new SPDX header. Versions before 0.48.1
  stay under BUSL-1.1 as they were published; the repository's tooling
  stays BUSL-1.1 (#467).

## [0.48.0] - 2026-12-12

`ehds-logging` moves to the openEHR model crates of the 0.14 line, so a
product on the 0.14 crates carries one openEHR model. Products move their
openEHR model crates to 0.14 and pin `=0.48.0` with them.

### Changed

- Breaking: `ehds-logging` requires `openehr-rm` (and, for its tests,
  `openehr-base`) on the 0.14 line, the openEHR model crates FerroEHR
  publishes at 0.14.0, so a product on that line, FerroEHR among them,
  builds `ehds-logging` beside them and carries one openEHR model. Under the
  `witness` feature the `AccessLogCheckpoint` the witness takes and returns
  is that of `openehr-rm` 0.14; a product moves its openEHR model crates to
  0.14 and its pin to `=0.48.0` together (#465).

## [0.47.0] - 2026-12-11

`ehds-logging` moves to the openEHR model crates of the 0.13 line, so a
product on the 0.13 crates carries one openEHR model. Products move their
openEHR model crates to 0.13 and pin `=0.47.0` with them.

### Changed

- Breaking: `ehds-logging` requires `openehr-rm` (and, for its tests,
  `openehr-base`) on the 0.13 line, the openEHR model crates on crates.io
  at 0.13.1, so a product on that line, FerroEHR among them, builds
  `ehds-logging` beside them and carries one openEHR model. Under the
  `witness` feature the `AccessLogCheckpoint` the witness takes and returns
  is that of `openehr-rm` 0.13; a product moves its openEHR model crates to
  0.13 and its pin to `=0.47.0` together (#462).

## [0.46.0] - 2026-12-10

`ehds-logging` moves to the openEHR model crates of the 0.11 line, so a
product on FerroEHR's 0.11 crates carries one openEHR model. Products move
their openEHR model crates to 0.11 and pin `=0.46.0` with them.

### Changed

- Breaking: `ehds-logging` requires `openehr-rm` (and, for its tests,
  `openehr-base`) on the 0.11 line, the openEHR model crates FerroEHR
  v6.0.0-rc9 publishes, so a product on that line builds `ehds-logging`
  beside them and carries one openEHR model. Under the `witness` feature the
  `AccessLogCheckpoint` the witness takes and returns is that of
  `openehr-rm` 0.11; a product moves its openEHR model crates to 0.11 and
  its pin to `=0.46.0` together (#459).

## [0.45.0] - 2026-12-08

`ehds-logging` admits the openEHR model crates of the 0.9 line beside 0.8,
so FerroEHR's path crates stamped 0.9.0 answer its requirement and the
product carries one openEHR model. Products pin `=0.45.0`; nothing they
call changes.

### Changed

- Breaking: `ehds-logging` requires `openehr-rm` (and, for its tests,
  `openehr-base`) as `>=0.8.0, <0.10.0`, so FerroEHR's openEHR model crates
  of the 0.9 line answer the requirement beside those of 0.8, and a product
  that patches them in from its own tree carries one openEHR model. Under
  the `witness` feature the `AccessLogCheckpoint` the witness takes and
  returns is that of the `openehr-rm` the product resolves; a product on
  0.8 changes nothing it calls, and a product on 0.9 moves its pin to
  `=0.45.0` with it (#444).
- The crate-version guard and the semver check read a comparison range on
  a public dependency as its own compatibility line, so a change to the
  range moves the version to a later minor (#444).

## [0.44.1] - 2026-12-07

`ihe-atna`'s spool on disk wakes its writer thread only when the writer
waits for a message. Products pin `=0.44.1`; nothing they call changes.

### Changed

- A push to an `ihe-atna` spool on disk wakes the writer thread only when it
  waits for a message, where it woke it on every push: on Linux each wake is
  a `futex` system call, about one per audited request at load. The writer
  records that it waits under the queue's lock before it waits, and a push
  reads that record under the same lock after it queues its message, so a
  push that lands while the writer goes back to its wait still wakes it
  (#427).

## [0.44.0] - 2026-12-06

`ehds-logging`'s witness can hold a deposited checkpoint to an RFC 9980
ML-DSA-65+Ed25519 proof under the new feature `proof-rfc9980`, and the
repository publishes OpenVEX statements for the three RustSec advisories
that feature's dependency graph carries. Products pin `=0.44.0`; nothing
they call changes.

### Added

- `ehds_logging::witness::rfc9980::Rfc9980Proofs` (feature
  `proof-rfc9980`, which takes `witness`): a `ProofCheck` that holds a
  deposited checkpoint only when its `proof` is one RFC 9980
  ML-DSA-65+Ed25519 OpenPGP signature, both components verifying
  (RFC 9980 §3.2), over the RFC 8785 canonical form of the checkpoint
  without `proof`, by a certificate of the set its system is trusted with.
  A classical signature, a composite with a broken component, a changed
  checkpoint and a system with no certificates are refused with a typed
  `Rfc9980Refusal`. It verifies through `ferrohealth-openpgp-pq` 0.1, so
  rPGP's types are part of the public API under that feature (#404).
- `security/vex/rust-advisories.openvex.json`: the OpenVEX statements for
  the three RustSec advisories rPGP's graph carries under `proof-rfc9980`
  (RUSTSEC-2023-0071 in `rsa`, RUSTSEC-2026-0387 in `crypto-bigint` and
  RUSTSEC-2026-0620 in `curve25519-dalek`), each `not_affected` because
  that feature only verifies RFC 9980 signatures, in `aws-lc-rs`, and
  refuses every other algorithm before it is used (#415).

## [0.43.0] - 2026-12-05

`ihe-atna` builds on `fhir-types` 0.9, the line that adds the `$lookup`
`warning` output. A product that builds the FHIR R4 types `ihe-atna`
takes and returns moves its own `fhir-types` to 0.9. Products pin
`=0.43.0`; nothing else they call changes.

### Changed

- Breaking: `ihe-atna` builds on `fhir-types` 0.9 (from 0.8), the line
  that adds the `$lookup` `warning` output, so the family's crates that
  build on both move to 0.9 together. The FHIR R4 types `ihe-atna` takes
  and returns (the BALP `AuditEvent`, the ITI-81 searchset `Bundle`) are
  those of `fhir-types` 0.9, so a product that builds them moves its own
  `fhir-types` to 0.9; nothing else it calls changes (#412).

## [0.42.0] - 2026-12-05

`ehds-logging` builds on the openEHR model crates 0.8, the line FerroEHR
publishes on crates.io, and links `openehr-term` no more. A product that
builds a checkpoint for the witness moves its own `openehr-rm` to 0.8 with
`draft` on. Products pin `=0.42.0`; nothing else they call changes.

### Changed

- Breaking: `ehds-logging` builds on the openEHR model crates 0.8
  (`openehr-rm` and `openehr-base`, from 0.6), the line FerroEHR
  publishes on crates.io, so a product that takes both from crates.io
  links one copy of the openEHR model.
  The witness (feature `witness`) takes and returns `AccessLogCheckpoint`
  of `openehr-rm` 0.8, so a product that builds a checkpoint for it moves
  its own `openehr-rm` to 0.8 with `draft` on. `openehr-rm`'s
  `terminology` feature stays off, so `openehr-term` is no longer linked
  (#407).

## [0.41.1] - 2026-12-05

`ihe-atna` makes its `Retry-After` reader public as
`retry_after::delay`, under the new feature `retry-after`, so a product's
own HTTP client reads the field the way the FHIR Feed's forwarder does.
Products pin `=0.41.1`; nothing they call changes.

### Added

- `ihe_atna::retry_after::delay` (feature `retry-after`, which `feed`
  enables): the wait an HTTP answer's `Retry-After` field names, counted
  from a given instant, as `delay-seconds` or an HTTP-date in the
  IMF-fixdate, RFC 850 or asctime form (RFC 9110 §10.2.3, §5.6.7), so a
  product's own HTTP client honours the field with the reader the FHIR
  Feed's forwarder uses (#400).

## [0.41.0] - 2026-12-05

The witness store names how long it stays unavailable, and a witness
`503` carries it as `Retry-After`. `witness::http` also exports the client
half of its contract. A product that implements `witness::CheckpointStore`
builds its error with `StoreError::new(source)` or
`StoreError::unavailable_for(source, wait)` where it built
`StoreError(source)`. Products pin `=0.41.0`; nothing else they call
changes.

### Changed

- Breaking: the witness `StoreError` of `ehds-logging` (feature `witness`)
  carries an optional wait. It is built with `StoreError::new(source)`, or
  with `StoreError::unavailable_for(source, wait)` when the store knows how
  long it stays unavailable, and `retry_after()` reads the wait. It was the
  tuple struct `StoreError(source)`, so a store builds it with `new` instead
  (#395).

### Added

- `witness::http::Answer` carries the wait of a `503` in `retry_after`, and
  `Answer::retry_after_value` gives it as the `Retry-After` field in whole
  seconds, rounded up (RFC 9110 §10.2.3). A store that names no wait sends
  no field (#395).
- The client half of the witness's HTTP contract, in `witness::http`, so a
  depositor or a verifier uses the server's own types (#397):
  - `PATH`, `deposit_path` and `fetch_path`, which percent-encodes the
    query;
  - `HeldCheckpoint`, `Page` and `Problem`, the answers the server writes,
    now public, `Serialize` and `Deserialize`. `HeldCheckpoint` keeps the
    checkpoint as received and reads it with `read_checkpoint`;
  - `read_deposit` and `read_page`, which turn a status and a body into
    `DepositAnswer::Held` or `AlreadyHeld`, a `Page`, or a
    `WitnessRefusal`: a contradiction with the held checkpoint, a refusal,
    an unavailable store, an unexpected status, or an unreadable body.

## [0.40.1] - 2026-12-05

`ehds-logging` gains the optional `witness` feature, which holds a
recording system's access-log checkpoints outside it. Nothing a product
already calls changes, so products move from `=0.40.0` to `=0.40.1`
without code changes. The feature brings `openehr-rm` 0.6, whose
`openehr-term` carries the openEHR terminology under CC-BY-SA-3.0
(NOTICE).

### Added

- `ehds-logging` feature `witness`: it holds a recording system's
  access-log checkpoints, FerroEHR's draft `ACCESS_LOG_CHECKPOINT` from
  `openehr-rm` 0.6, outside that system (#238).
  - `Witness::deposit` admits a depositor only for the system ids the
    product's `Depositors` allow. It holds each checkpoint through the
    product's insert-only `CheckpointStore`, with the bytes as received,
    the depositor and the witness's own receipt time in UTC.
  - The same checkpoint again is already held. A different one at a held
    `(system_id, sequence)` is refused as a contradiction, and the held one
    stays.
  - Every refusal is recorded through the store, a contradiction with its
    bytes.
  - `Witness::fetch` pages one system's checkpoints in sequence order for a
    verifier.
  - The witness does not check the proof, so a held checkpoint is not a
    verified signature. A product may add a `ProofCheck`.
  - `witness::http` gives the answers a product's server writes, with no
    HTTP server linked. `deposit` answers `201` for a held checkpoint and
    `200` for one already held, each with the checkpoint as received, its
    depositor and its receipt time. A contradiction answers `409` with the
    held checkpoint, as RFC 9457 problem details. Other refusals answer
    `400`, `403` or `422`, and a store that cannot answer `503`. `fetch`
    reads `system_id`, `from` and `_count` (at most 1000) and answers a page
    with the sequence of the next page.

## [0.40.0] - 2026-12-03

Both crates build on `fhir-types` 0.8. Products pin `=0.40.0` with their
own move to `fhir-types` 0.8; no call changes.

### Changed

- `ihe-atna` and `ehds-logging` build on `fhir-types` 0.8, whose changes
  are a third subproperty level and `designation` on the
  `CodeSystem/$lookup` contract, which neither crate reads. The
  `AuditEvent`, `Bundle` and `OperationOutcome` types they take and hand
  back are 0.8 types, so a product moves to `fhir-types` 0.8 with its pin
  of `=0.40.0` and carries one copy of the FHIR model beside a terminology
  client on 0.8 (#379).

## [0.39.0] - 2026-12-02

A BALP record of an HTTP exchange answered with a `3xx` now carries the
outcome `0`; a product that read `4` for a `304 Not Modified` reads `0`.

### Fixed

- `balp::Outcome::of_answer` codes a `3xx` answer, such as a `304 Not
  Modified` or a redirect, as `Success` (`0`): FHIR R4 ValueSet
  `audit-event-outcome` gives `0` to an operation that completed, and a
  `3xx` is one. It coded every `3xx` as a minor failure (`4`) (#373).

## [0.38.1] - 2026-12-02

v0.38.0 was tagged but never published: its release run stopped at the
performance gate, which judged the two arms on different plans (#371). This
release carries every change of the 0.38.0 section below, read with it, and
the syslog-to-store forwarder's wait, so products move from 0.37.0 straight
to `=0.38.1` with the 0.38.0 changes to `StoreError::Unavailable`.

### Changed

- The Audit Record Repository's syslog-to-store forwarder waits the
  `retry_after` an unavailable store names in `StoreError::Unavailable`,
  unjittered and at most its policy's `max_backoff`, as the FHIR Feed
  forwarder waits a `Retry-After`; a store that names none leaves the own
  backoff, and the message stays at the head of the spool throughout
  (#367).

### Fixed

- The performance gate judges both arms on the same plan: when the base
  runs its own harness, every plan group it does not answer with the plan's
  status is left out for both arms and named in the run's summary, and the
  release base is the newest tag whose GitHub release was published, so
  0.38's changes are judged against v0.37.0 (#371).

## [0.38.0] - 2026-12-02

The Audit Record Repository's `503` tells its senders how long to wait,
which changes `StoreError::Unavailable` to a struct variant, so products
pin `=0.38.0` and write `StoreError::Unavailable { source, retry_after }`
in their `AuditStore`, with `retry_after: None` where the store does not
know.

### Changed

- The Audit Record Repository's `503`, on a FHIR Feed `create` and on an
  ITI-81 retrieval, carries the wait the store names as `Retry-After`
  (RFC 9110 §10.2.3, §15.6.4): `StoreError::Unavailable` becomes
  `{ source, retry_after: Option<Duration> }`, `arr::feed::Answer` gains
  `retry_after`, and `Answer::retry_after_value` gives the field value in
  whole seconds rounded up for the product's server to write. A store that
  names no wait sends no field, and a `batch-response`, whose entries carry
  no header fields, carries none (#362).

## [0.37.0] - 2026-12-01

This release follows 0.35.0: 0.36.0 was skipped because the move to
`fhir-types` 0.7 needed its own minor. `ehds-logging` codes the assurance
level as its eIDAS URI, which changes the wire form of every record that
carries one and renames `AssuranceLevel::code` to `AssuranceLevel::uri`,
and `ihe-atna` derives a record's outcome from an HTTP status as FHIR R4
`audit-event-outcome` relates them. The FHIR Feed forwarder honours
`Retry-After`, so a product's `FeedClient` passes the answer's header
fields to `FeedAnswer::new`. Both crates build on `fhir-types` 0.7.
Products pin `=0.37.0` with their own move to `fhir-types` 0.7, call
`.uri()` where they called `.code()` on an assurance level, and write
`FeedAnswer::new(status, &headers, body)`.

### Changed

- `ehds-logging` codes the accessor's assurance level in BALP's
  `ihe-assuranceLevel` as the eIDAS level's URI in the URI system,
  `{"system":"urn:ietf:rfc:3986","code":"http://eidas.europa.eu/LoA/substantial"}`,
  where it wrote a bare `substantial` with no system. The URIs are those
  the IANA Level of Assurance Profiles registry (RFC 6711) lists for the
  levels of Regulation (EU) No 910/2014 Art 8(2); the extension's binding
  to `SecurityTrustAssuranceObservationValue` is preferred and that value
  set holds no eIDAS level, and the HL7 OID registry's `uri` naming system
  is `urn:ietf:rfc:3986`. `AssuranceLevel::code` becomes
  `AssuranceLevel::uri` (#351).
- The FHIR Feed forwarder honours `Retry-After` (RFC 9110 §10.2.3) on a
  `503` or a `429` (RFC 6585 §4): it waits the seconds or until the
  HTTP-date the field names, unjittered and at most the repository's
  `between_rounds`, and keeps its own backoff when the field is absent,
  unreadable or names no wait to come. Every record stays spooled, in
  order, through the wait. `FeedAnswer::new` takes the answer's header
  fields, so a product's `FeedClient` passes `&headers` beside the status
  and body; `FeedError::Unavailable` carries `retry_after` and
  `FeedError::retry_after` reads it (#352).
- `ihe-atna` and `ehds-logging` build on `fhir-types` 0.7, whose only
  change is `useSupplement` on the `CodeSystem/$validate-code` contract,
  so the `AuditEvent`, `Bundle` and `OperationOutcome` types they take and
  hand back are 0.7 types and a product carries one copy of the FHIR model
  beside a terminology client on 0.7 (#358).

### Fixed

- `ihe-atna` codes `AuditEvent.outcome` by FHIR R4 `audit-event-outcome`,
  which calls `4` "often equivalent to an HTTP 400 response" and `8` an
  unexpected error "often equivalent to an HTTP 500 response":
  `balp::Outcome::of_answer` gives `0` for a `2xx`, `8` for a `5xx` or no
  answer, and `4` for any other status, and the outcome docs of both crates
  cite the code system. A product that wrote `MinorFailure` for a `5xx`
  writes `Outcome::of_answer(Some(status))` (#353).

## [0.35.0] - 2026-12-01

`ehds-logging`'s declared access-log label serializes and, behind the
`schema` feature, derives `JsonSchema`, and `ihe-atna` writes a BALP
record for less CPU, so products pin `=0.35.0`.

### Added

- `ehds-logging`'s `schema` feature also derives `schemars::JsonSchema` on
  `label::DeclaredLabel`, the label a configuration declares, so a product
  that generates its configuration reference from its configuration types
  can read the `[access_log]` labels (FerroHEALTH/FerroFED#2057).
- `ehds-logging`'s `label::DeclaredLabel` derives `Serialize`, writing the
  `system` and `code` it is read from, so a product's configuration schema
  can state the default of a table of labels (FerroHEALTH/FerroFED#2057).

### Changed

- `ihe-atna` builds and writes a BALP record for less CPU: the escape
  settles a printable ASCII value with a byte scan, a value the record
  writes from its own allocation (the `recorded` instant, a base64 query)
  keeps it, and the bytes are written into a buffer sized for a whole
  record. One user's read built and written costs 4.3 µs and 104
  allocations, down from 5.4 µs and 110, and built, written and pushed
  into its reserved spool place 4.7 µs, down from 5.7 µs; the push alone
  stays at 0.28 µs. Every record keeps its bytes, held by the pinned
  rendering fixtures, and is still stored before its exchange is
  answered (#341).

## [0.34.0] - 2026-11-30

`ihe-atna` and `ehds-logging` build on jiff 1.0 and `fhir-search` 0.2, so
products pin `=0.34.0` with their own move to jiff 1.0.

### Added

- A performance gate: `tools/perf-arr` mounts `ihe-atna` as an Audit
  Record Repository with an ITI-20 sender, and `ferrohealth-perf` 0.19.0
  loads its FHIR Feed `create` and `batch`, ITI-81 and the ITI-20 syslog
  path through both spools and the TLS hop. Each pull request that reaches
  the library is judged against its base, and each release against the
  last published release before it publishes; a regression past the
  family's tolerances fails it. `docs/performance.md` states what is
  measured and the latest numbers (#331).

### Changed

- `ihe-atna` and `ehds-logging` build on jiff 1.0 and `fhir-search` 0.2, so
  the instants, durations and dates they take and hand back (the record's
  `recorded` time, `RetentionPolicy::retain`, the ITI-81 date range) are
  jiff 1.0 types; a product takes this release with its own move to jiff
  1.0. jiff 1.0 renames `Zoned` to `ZonedDateTime`, which only a test
  named (#339).

## [0.33.0] - 2026-11-28

`ihe-atna` and `ehds-logging` build on `fhir-types` 0.6, so products pin
`=0.33.0` with their own move to that line.

### Changed

- `ihe-atna` and `ehds-logging` build on `fhir-types` 0.6, so the FHIR types
  they hand a caller (the BALP `AuditEvent` and its parts, and the ITI-81
  searchset `Bundle`) come from that line; a product takes this release with
  its own move to it. Neither crate builds an operation `Parameters`
  resource, so the parts 0.6 reshapes need no change here (#332).

## [0.32.0] - 2026-11-28

`ihe-atna` and `ehds-logging` build on `fhir-types` 0.5, `ferrohealth-smart`
0.38 and `ferrohealth-config` 0.5, the lines the family moves to with
`ferrohealth-server` 0.14 and its split outbound TLS verification, so
products pin `=0.32.0` with that move.

### Added

- The post-quantum inventory: `docs/post-quantum.md` and
  `conformance/post-quantum.tsv` list every cryptographic use of the crates
  and their release workflows, and the README carries a post-quantum badge
  counted from it, checked in CI. Over the TLS configuration
  `ferrohealth-smart`'s `ServerTls` builds through `ferrohealth-server`
  0.12.4, the syslog sender and receiver and the FHIR Feed agree on the
  hybrid X25519MLKEM768 (RFC 10024), and a classical-only peer still
  connects; the tests hold both transports to it (#300).

### Changed

- `ihe-atna` and `ehds-logging` build on `fhir-types` 0.5, `ferrohealth-smart`
  0.38 and `ferrohealth-config` 0.5, with `ferrohealth-server` 0.14 beneath,
  so the FHIR types they hand a caller (the BALP `AuditEvent` and its parts)
  and the configuration types they take come from those lines; a product
  takes this release with its own move to them (#329). `TlsBuilder::build`
  now also takes the endpoints a connection reaches, which a builder that
  checks revocation keeps cleared.
- The post-quantum inventory scores the TLS certificate authentication of
  the syslog and FHIR Feed connections by root: a chain to a root of
  `trust_roots_file` or `trust_roots_without_revocation_file` is verified by
  webpki on every operating system, ML-DSA included, and counts as safe; a
  chain to a platform root goes to the platform's verifier and does not
  (#329).

## [0.31.0] - 2026-11-27

`ihe-atna` and `ehds-logging` build on `fhir-types` 0.4, the line the
family moves to with `ferrohealth-smart` 0.36, so products pin `=0.31.0`
beside `fhir-types` 0.4. The README badges count the Xt-EHR D5.2 logging
metadata.

### Changed

- `ihe-atna` and `ehds-logging` build on `fhir-types` 0.4, the line the
  family moves to with `ferrohealth-smart` 0.36. The BALP `AuditEvent` and
  the ITI-81 searchset `Bundle` they hand a caller are `fhir-types` 0.4
  types, so a product pins `=0.31.0` with `fhir-types` 0.4 (#320).

### Added

- The README shows a Xt-EHR D5.2 badge: the logging metadata elements of
  D5.2 §7.2.7 whose test passed, of the eleven `docs/conformance.md` lists,
  written by `scripts/checks/conformance.sh` from the CI conformance run
  (#316).

## [0.30.0] - 2026-11-27

`ihe-atna` writes every audit pattern of BALP 1.1.4: the consent
authorization decision, the privacy disclosure at its source and at its
recipient, the IUA Get Access Token, and the OAuth Minimal and Opaque and
SAML Minimal and Comprehensive token-use patterns beside the OAuth
Comprehensive one, and the BALP badge reads 19 of 19. A user's token becomes
an `AccessToken`, which breaks every caller of `User::with_token_id`, and
`Exchange` has a new `Direction`, so products pin `=0.30.0` and write
`.with_token(Some(AccessToken::Jwt(jti)))` where they wrote
`.with_token_id(Some(jti))`. The access record carries its legal basis
and its controllers and processors, so products add
`regulatory: Regulatory::default()` to every `AccessRecord` they build, or
the deployment's declaration.

### Added

- `ihe_atna::balp::pattern`: the `EventKind` of `IHE.BasicAudit.AuthZconsent`
  (`EventKind::authz_consent`), `IHE.BasicAudit.PrivacyDisclosure.Source` and
  `.Recipient` (`EventKind::privacy_disclosure_source`,
  `EventKind::privacy_disclosure_recipient`) and `IHE.IUA.71`
  (`EventKind::iua_get_access_token`), with `Entity::consent` and
  `Entity::token` for the consent decision's entities (#307).
- `Direction::Decided`: the recording system decided on a client's request
  as an authorization service, its own agent written with no network, as
  `IHE.BasicAudit.AuthZconsent` fixes it (#307).
- `ihe_atna::user::AccessToken`: a JWT by its `jti`, an opaque token by its
  last 32 characters (`AccessToken::opaque`, BALP 1.1.4 §3:5.7.5.1) or a SAML
  assertion by its `ID`. A record claims `OAUTHaccessTokenUse.Minimal` for a
  JWT whose client it cannot name, `.Opaque` for an opaque token, and
  `SAMLaccessTokenUse.Minimal` or `.Comprehensive` for a SAML assertion, with
  the user agent typed `UserOauthAgent` or `UserSamlAgent` beside `IRCP`
  (#307).
- `User::with_organisation_name`, the organisation's name as
  `agent[userorg].who.display` (BALP 1.1.4 §3:5.7.4.3 and §3:5.7.5.4) (#307).
- `ehds_logging::regulatory`: the legal basis of an access (the GDPR Art
  6(1) point and the Art 9(2) condition) and its controllers and processors,
  the regulatory metadata Xt-EHR D5.2 §7.2.7 asks logging to capture. A
  deployment declares a `Regulatory` in its configuration (with a JSON
  Schema behind the `schema` feature), and `Regulatory::overridden_by` takes
  the value a recording system knows for one access. The BALP and DICOM
  records write them as the `ehds-legal-basis`, `ehds-legal-condition`,
  `ehds-controller` and `ehds-processor` details of the categories entity,
  and `docs/conformance.md` maps all 17 D5.2 §7.2.7 fields (#310).

### Changed

- Breaking: `AccessRecord` has a `regulatory` field (#310).
- Breaking: `User::with_token_id` and `User::token_id` give way to
  `User::with_token` and `User::token`, which take and return an
  `AccessToken` (#307).
- The agent of the organisation a user acts for is typed `PROV`
  (`v3-RoleClass`), the `agent:userorg` BALP 1.1.4 maps the organisation to
  (#307).

- The EHDS badge counts Regulation (EU) 2025/327 Annex II 3.3 (review and
  analysis through ITI-81) and 3.4 (retention periods and access rights by
  origin and category) beside the five points of 3.2, and the Xt-EHR D8.2
  badge counts `log-UserID` (§5.1.10) and `log-Retention` (§5.1.13), each
  with its own test and its row in `docs/conformance.md` (#309).
- The BALP badge counts the 19 `AuditEvent` profiles of the BALP 1.1.4
  package for which a record the HL7 FHIR Validator finds valid is written,
  in place of the records written, and `docs/conformance.md` names the test
  that writes each profile (#308).
- `ehds-logging`'s tests write a record of the plain `IHE.BasicAudit.Read`,
  `.Create`, `.Update` and `.Delete` patterns, and the CI `conformance` job
  validates the `ihe-atna` pattern records beside them (#307).

## [0.29.0] - 2026-11-26

`ihe-atna` and `ehds-logging` follow `fhir-types` to the 0.3 line, whose
exhaustive `Resource` enum adds `NamingSystem`. The `fhir_types::r4` types in
`ihe-atna`'s API come from that line, so the move breaks the public API even
though no item of either crate changes shape. Products pin `=0.29.0` and move
their own `fhir-types` requirement to 0.3 in the same change, so they link one
copy of it.

### Changed

- Breaking: `ihe-atna` and `ehds-logging` take `fhir-types` 0.3, whose
  exhaustive `Resource` enum adds `NamingSystem`. The `fhir_types::r4` types
  `ihe-atna` exposes (the `AuditEvent` of a written record, the ITI-81
  `searchset` Bundle and its `OperationOutcome`) come from that line, so a
  product moves to `fhir-types` 0.3 with them (#301).

## [0.28.0] - 2026-11-25

A purpose of use carries the reason a person gave for an access in their own
words, so a recording system can write why a clinician opened a record
outside their care relationships or broke the glass, and the patient's
ITI-81 retrieval shows it. Adding the field breaks every struct literal of
the two purpose types, so products pin `=0.28.0` and set `text` where they
build one.

### Added

- Breaking: `ihe_atna::user::PurposeOfUse` and
  `ehds_logging::record::Purpose` gain `text: Option<String>`, the purpose
  as the person stated it. A product that builds either with a struct
  literal adds `text`, `None` where no reason was given. The BALP record
  writes it as the `CodeableConcept` `text` of `agent.purposeOfUse` and
  `purposeOfEvent` (FHIR R4 datatypes §2.24.0.11), and the DICOM form as
  the `originalText` of `PurposeOfUse` (DICOM PS3.15 A.5.3; RESTful ATNA
  Rev. 3.6 Table 3.81.4.2.2.1-1), which is still the code when no text is
  given. `Debug` of either type shows only whether a text is given (#296).

### Changed

- `ihe-atna` feature `arr`: a DICOM message's `PurposeOfUse` `originalText`
  is read back as the `text` of the `purposeOfEvent` concept, where it was
  the coding's `display`, so the ITI-81 retrieval keeps the stated reason
  (#296).
- `ehds-logging`: `EmergencyPurposes::mark` matches a declared purpose on
  its system and code alone, so a stated reason never changes the mark, and
  names each matching code once, as the accessor first stated it (#296).

## [0.27.0] - 2026-11-25

`ihe-atna` and `ehds-logging` follow `fhir-types` to the 0.2 line, whose
exhaustive `Resource` enum adds `Provenance`. The `fhir_types::r4` types in
`ihe-atna`'s API come from that line, so the move breaks the public API even
though no item of either crate changes shape. Products pin `=0.27.0` and move
their own `fhir-types` requirement to 0.2 in the same change, so they link one
copy of it.

### Changed

- Breaking: `ihe-atna` and `ehds-logging` take `fhir-types` 0.2, whose
  exhaustive `Resource` enum adds `Provenance`. The `fhir_types::r4` types
  `ihe-atna` exposes (the `AuditEvent` of a written record, the ITI-81
  `searchset` Bundle and its `OperationOutcome`) come from that line, so a
  product moves to `fhir-types` 0.2 with them.

## [0.26.0] - 2026-11-25

`ihe-atna` gains the receiving side of the audit trail: feature `arr`, an
Audit Record Repository with the Retrieve Audit Message Option that a
product mounts over its own store, which answers the Xt-EHR D8.2
log-Review assertion. The HL7 FHIR Validator now checks every BALP record
the `ehds-logging` tests write, and it found two output defects, fixed
here. A product on 0.25 takes 0.26 with no code change; a failed access's
record now claims no BALP pattern, which a consumer that filters on
`meta.profile` sees.

### Added

- `ihe-atna` feature `arr`: the Audit Record Repository with the Retrieve
  Audit Message Option, mounted by a product over its own
  `arr::AuditStore`. It receives ITI-20 over RFC 5425 TLS
  (`arr::syslog::serve`), storing each frame in its spool before reading
  the next and delivering it into the store with `Forwarder::into_store`,
  and the ATX: FHIR Feed `create` and `batch` in JSON or XML
  (`arr::feed::receive`). It answers ITI-81 over the store
  (`arr::search::retrieve`) with every search parameter of RESTful ATNA
  §3.81.4.1.2 (`arr::search::matches`), and keeps the "Audit Log Used"
  record of each retrieval before answering. A DICOM audit message is kept
  as the `AuditEvent` of RESTful ATNA Table 3.81.4.2.2.1-1
  (`arr::dicom::audit_event`). This answers the Xt-EHR D8.2 log-Review
  assertion (#278).

### Fixed

- `ehds-logging`: a failed read, query, create or update no longer claims
  its BALP pattern, which fixes `outcome` to `0`; it claims none, as a
  failed delete already did (BALP 1.1.4, found by the HL7 FHIR Validator,
  #279).
- `ihe-atna`: the request id's entity type `XrequestId` carries the display
  BALP 1.1.4's `BasicAuditEntityType` gives it, "transport specific unique
  identifier where http X-Request-Id is used", in place of `X-Request-Id`
  (#279).

## [0.25.0] - 2026-11-22

A product that withdraws a late spool write no longer writes the record of
the refused exchange in advance: `Exchange::withdrawable` writes the record
once and writes the refusal only when the message is withdrawn, and a BALP
record's bytes are written straight from the typed resource. One audited
exchange's two records cost 5.3 µs and 112 allocations in place of 22.8 µs
and 734. The written bytes are unchanged. Products that build a
`Withdrawable` (FerroPIX) call `exchange.withdrawable(&observer)` in place
of two written records, in about five lines. `ehds-logging` requires
`ihe-atna` `=0.25.0` and changes nothing else.

### Changed

- Breaking: the fields of `atna::spool::withdraw::Withdrawable` are
  private. `Withdrawable::new(message, refusal)` takes two written records,
  such as syslog frames, and `Exchange::withdrawable(&observer)` takes a
  BALP exchange: it writes the message and keeps the refusal, the same
  record with the outcome serious failure (`8`), as its typed resource of a
  known length, written only when the message is withdrawn. The spool
  writes each refusal before it locks its queue, and a refusal that cannot
  be written within its message's place leaves the message queued, so the
  caller waits for its write and the access is recorded once.
  `Withdrawable::message` and `Withdrawable::into_refusal` read the two
  (#272).
- `ihe-atna` writes a BALP record's bytes straight from the typed
  `AuditEvent`, with no `serde_json::Value` between: one record built and
  written costs 5.4 µs and 110 allocations, down from 11.4 µs and 367. The
  bytes are unchanged, held by the 0.18.0 fixtures and by a test that every
  object keeps its keys in ascending order whatever serde_json's features
  (#270).

## [0.24.3] - 2026-11-22

A delivered audit record leaves the disk again as soon as it is delivered:
0.24.2 kept it in the active spool segment until the segment rolled. The
release is compatible with 0.24.2: products move their pin to `=0.24.3`,
and a product still on 0.24.1 or older moves straight to it.
`ehds-logging` requires `ihe-atna` `=0.24.3` and changes nothing else.

### Fixed

- A delivered record no longer stays on disk in the active spool segment
  until the segment rolls: once every message of the active segment is
  delivered or quarantined, the writer removes it and its sidecar, and the
  next batch opens a new segment. Since 0.24.2 a quiet spool kept delivered
  records, each naming a patient, on disk indefinitely (#267).

## [0.24.2] - 2026-11-22

An audited transaction no longer pays a file, a task and two flushes for
its record: a spool appends each batch to one segment from one writer
thread, and opens a large backlog through segment indexes. The release is
compatible with 0.24.1: products move their pin to `=0.24.2`.
`ehds-logging` requires `ihe-atna` `=0.24.2` and changes nothing else.

### Changed

- A spool on disk has one writer thread that appends each batch to an
  active segment with one flush, in place of a task, a blocking-pool hop, a
  new file, a rename and a directory flush per batch. The messages that queue
  during a flush form the next batch, so batches follow the load and add no
  wait at a low rate. At 5,000 records per second a segment now holds about
  3,600 records where it held 3.5, and a record costs about a third of the
  CPU; at 10,000 per second the store keeps up where it fell seconds behind.
  A segment of 4,096 messages or 8 MiB is sealed with an index of its
  frames, and an open reads the indexes and seals the one active segment a
  crash left, so a spool of a million records opens in about 3 s where it
  read every segment (#264, #263). An append a crash cut short was never
  acknowledged and is cut off; a complete frame whose CRC fails still goes to
  the quarantine. Dropping a spool writes what is still queued before it
  returns. A spool written by an older release opens unchanged; a spool
  written by this release holds `.open` and `.idx` files an older release
  refuses as foreign, so roll a product back only with an empty spool.

## [0.24.1] - 2026-11-22

A caller that refuses its exchange when its audit records are late can
now keep the trail and its client in agreement: records still queued at the
spool's write timeout are withdrawn and the records of the refusal take
their place. The release is compatible with 0.24.0: products move their pin
to `=0.24.1`. `ehds-logging` requires `ihe-atna` `=0.24.1` and changes
nothing else.

### Added

- `Reservation::push_or_withdraw` fills a reservation with records, each a
  message and the record of its refusal (`spool::withdraw::Withdrawable`),
  for a caller that refuses its exchange when its records are late. The
  messages are queued together and written in one batch. Still queued at
  `Bounds::write_timeout`, every one is withdrawn and its refusal queued in
  its place, answered as the new `SpoolError::Withdrawn`; a batch already
  being written is waited for and answered by its write. The trail then
  never records as a success an exchange its client saw refused (#258,
  #260).

## [0.24.0] - 2026-11-21

A product's audited transactions are no longer capped by one disk flush per
record: the spool stores a batch as one segment flushed once, and the FHIR
Feed sends the records waiting as one batch Bundle. Products move their
`FeedClient` to return a `FeedAnswer`, the status and the body, in about
five lines, as the `atna::feed` example shows. `ehds-logging` requires
`ihe-atna` `=0.24.0` and changes nothing else.

### Changed

- Breaking: a spool on disk stores the messages that queue behind one write
  as one segment file, each message framed by its length and its CRC-32,
  flushed once with one flush of the directory, so a batch costs two
  flushes however many messages it holds; before, each message was its own
  file with its own flush, which capped a sender near one message per flush
  (#254). A sidecar beside a segment counts the messages delivered or
  quarantined without a flush, so a crash sends again what it had not
  counted. A segment that ends in a frame that cannot be read keeps the
  frames before it and moves the bytes from that frame on to the
  quarantine. A spool directory a previous release wrote holds `.msg` files,
  which this release refuses as foreign: deliver or move them first.
- Breaking: the FHIR Feed forwarder sends the records waiting, up to
  `forwarder::BATCH` (100), as one Bundle of type `batch` to the FHIR base
  (ITI TF-2 §3.20.4.4, Send Audit Bundle), and judges each record by its
  entry of the `batch-response` (§3.20.4.5): a success is delivered, a
  refusal quarantined, any other failure retried. A Bundle the repository
  refuses as a whole is sent again record by record, and a single record
  still goes as a create. `FeedClient::post` returns a `FeedAnswer`, the
  status and the body, in place of the status alone, so a product's client
  reads the body too (#254).

## [0.23.0] - 2026-11-17

The FHIR Feed sends through a client the caller writes, so `ihe-atna`
depends on no auth library and no HTTP client. A product's SMART crate and
the audit crate now move on their own release lines. Before this release, a
product had to link the exact `ferrohealth-smart` copy that `ihe-atna` was
built on, and FerroSMART needed a `[patch.crates-io]` to unify the two.
Products pin `=0.23.0` and write their `FeedClient` over their own outbound
client in about twenty-five lines, as the `atna::feed` example shows.
`ehds-logging` requires `ihe-atna` `=0.23.0` and changes nothing else.

### Changed

- Breaking: feature `smart` is now `feed`, and it links neither
  `ferrohealth-smart` nor `reqwest`. `atna::feed::FeedClient` is the seam:
  `authorizes` and one `post` of a prepared request (URL, media type, body), sent with the caller's
  credential in one round of the caller's tries, which returns the status or
  a `FeedSendError` (`Credentials` or `Transport`).
  `FeedRepository::new` and `FeedRepository::cleartext` take the base URL,
  an `Arc<dyn FeedClient>` and the wait between rounds, and a zero wait is
  still `FeedConfigError::Retry` (#246).
- Breaking: `FeedError::Credentials` and `FeedError::Transport` are now one
  variant, `FeedError::Send`, which carries the client's `FeedSendError`.
  `FeedRepository`'s `Debug` reads whether the client sends a credential from
  `FeedClient::authorizes` (#246).
- `ehds-logging` requires `ihe-atna` `=0.23.0`, the version it releases
  with (#246).

### Removed

- Breaking: `TryFrom<ferrohealth_smart::config::endpoint::RetrySection> for
  atna::retry::Retry`. Build the policy with `Retry::new(max_attempts,
  initial_backoff, max_backoff)` from your own table (#246).

## [0.22.0] - 2026-11-16

`ihe-atna` follows `ferrohealth-smart` to the 0.28 line, past 0.27, which
describes a machines-only deployment for SMART Backend Services, and 0.28,
which takes the client assertion's `aud` and `typ` from the security profile.
Its FHIR Feed takes that line's `OutboundClient`, so the move breaks the
public API even though no item of `ihe-atna` changes shape. Products pin
`=0.22.0` and move their own `ferrohealth-smart` requirement to 0.28 in the
same change, so they link one copy of it. `ehds-logging` requires `ihe-atna`
`=0.22.0` and changes nothing else.

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.28 (caret `0.28.0`)
  in place of 0.26. `FeedRepository::new` and `FeedRepository::cleartext`
  take the 0.28 `OutboundClient` (#243).
- `ehds-logging` requires `ihe-atna` `=0.22.0`, the version it releases
  with (#243).

## [0.21.0] - 2026-11-16

`ihe-atna` follows `ferrohealth-smart` to the 0.26 line, which builds on
`ferrohealth-server` 0.10. Its FHIR Feed takes that line's
`OutboundClient`, so the move breaks the public API even though no item of
`ihe-atna` changes shape. Products pin `=0.21.0` and move their own
`ferrohealth-smart` requirement to 0.26 in the same change, so they link
one copy of it. `ehds-logging` requires `ihe-atna` `=0.21.0` and changes
nothing else.

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.26 (caret `0.26.0`)
  in place of 0.25. `FeedRepository::new` and `FeedRepository::cleartext`
  take the 0.26 `OutboundClient` (#241).
- `ehds-logging` requires `ihe-atna` `=0.21.0`, the version it releases
  with (#241).

## [0.20.0] - 2026-11-15

`ihe-atna` follows `ferrohealth-smart` to the 0.25 line, which builds on
`ferrohealth-server` 0.9. Its FHIR Feed takes that line's `OutboundClient`,
so the move breaks the public API even though no item of `ihe-atna`
changes shape. Products pin `=0.20.0` and move their own
`ferrohealth-smart` requirement to 0.25 in the same change, so they link
one copy of it. `ehds-logging` requires `ihe-atna` `=0.20.0` and changes
nothing else.

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.25 (caret `0.25.0`)
  in place of 0.24. `FeedRepository::new` and `FeedRepository::cleartext`
  take the 0.25 `OutboundClient` (#239).
- `ehds-logging` requires `ihe-atna` `=0.20.0`, the version it releases
  with (#239).

## [0.19.0] - 2026-11-15

`ehds-logging` drops the two Binding outcomes named after a Dutch act, so
the access record's binding vocabulary names no country. A national rule is
content a deployment supplies, and FerroEHR records the Wabvpz Art. 15f
refusal its controller policy makes as a policy refusal. Removing the
variants breaks the public API. Products pin `=0.19.0` and stop matching or
constructing the two variants. `ihe-atna` changes nothing and moves with
the workspace version.

### Removed

- Breaking: `ehds_logging::record::Binding::RefusedWabvpzRole` and
  `Binding::RefusedWabvpzOrganisationType`, with their codes
  `refused-wabvpz-role` and `refused-wabvpz-organisation-type`, leave the
  enum, the BALP `AuditEvent` and the DICOM PS3.15 rendering. No alias
  takes their place (#236).

### Changed

- `ehds-logging` requires `ihe-atna` `=0.19.0`, the version it releases
  with (#236).

## [0.18.1] - 2026-11-15

`ihe-atna` hands a repository the typed `AuditEvent` it builds, so a
repository that serves its records typed, as an ITI-81 searchset does, no
longer parses each record back from its JSON value. The bytes and the JSON
value are those 0.18.0 wrote. The release is compatible with 0.18.0:
products move their pin to `=0.18.1`.

### Added

- `Exchange::audit_event_resource` hands over the record as the typed FHIR
  R4 `AuditEvent`, every string already escaped, behind the redacting
  `AuditEventResource`. A repository that serves its records typed, as an
  ITI-81 searchset Bundle does, takes it from there and no longer reads
  the JSON value back: the bench `audit_event` measures 43.6 µs per record
  for the value read back on 0.18.0 against 3.2 µs for the typed resource
  (#233).

### Changed

- `ihe-atna` escapes each value as it builds the `AuditEvent`, in place of
  walking the written JSON value, and writes the bytes and the JSON value
  from the typed resource. The bytes and the value are those 0.18.0 wrote,
  held by fixtures captured from 0.18.0 (#233).

## [0.18.0] - 2026-11-13

`ihe-atna` follows `ferrohealth-smart` to the 0.24 line, where the caller
classification asks each issuer's standing source and a product may answer
a token's client standing itself. Its FHIR Feed takes that line's
`OutboundClient`, so the move breaks the public API even though no item of
`ihe-atna` changes shape. Products pin `=0.18.0` and move their own
`ferrohealth-smart` requirement to 0.24 in the same change, so they link
one copy of it. `ehds-logging` requires `ihe-atna` `=0.18.0` and changes
nothing else.

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.24 (caret `0.24.0`)
  in place of 0.23. `FeedRepository::new` and `FeedRepository::cleartext`
  take the 0.24 `OutboundClient` (#231).
- `ehds-logging` requires `ihe-atna` `=0.18.0`, the version it releases
  with (#231).

## [0.17.0] - 2026-11-13

`ihe-atna` follows `ferrohealth-smart` to the 0.23 line, where
`[[auth.basic.users]]` holds a Basic user's credential alone and a product
grants that user's scopes and roles from its own configuration. Its FHIR
Feed takes that line's `OutboundClient`, so the move breaks the public API
even though no item of `ihe-atna` changes shape. Products pin `=0.17.0` and
move their own `ferrohealth-smart` requirement to 0.23 in the same change,
so they link one copy of it. `ehds-logging` requires `ihe-atna` `=0.17.0`
and changes nothing else.

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.23 (caret `0.23.0`)
  in place of 0.22. `FeedRepository::new` and `FeedRepository::cleartext`
  take the 0.23 `OutboundClient` (#229).
- `ehds-logging` requires `ihe-atna` `=0.17.0`, the version it releases
  with (#229).

## [0.16.0] - 2026-11-12

`ihe-atna` follows `ferrohealth-smart` to the 0.22 line, where
`DpopSection` no longer carries `external_url` and a product builds its DPoP
proof check from its own public URL. Its FHIR Feed takes that line's
`OutboundClient`, so the move breaks the public API even though no item of
`ihe-atna` changes shape. Products pin `=0.16.0` and move their own
`ferrohealth-smart` requirement to 0.22 in the same change, so they link one
copy of it. `ehds-logging` requires `ihe-atna` `=0.16.0` and changes nothing
else.

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.22 (caret `0.22.0`)
  in place of 0.21. `FeedRepository::new` and `FeedRepository::cleartext`
  take the 0.22 `OutboundClient` (#227).
- `ehds-logging` requires `ihe-atna` `=0.16.0`, the version it releases
  with (#227).

## [0.15.0] - 2026-11-12

`ihe-atna` follows `ferrohealth-smart` to the 0.21 line, where one shared
rule chooses the issuer a SMART discovery document describes and
`AuthSection` gains the optional `described_issuer` key. Its FHIR Feed takes
that line's `OutboundClient`, so the move breaks the public API even though
no item of `ihe-atna` changes shape. Products pin `=0.15.0` and move their
own `ferrohealth-smart` requirement to 0.21 in the same change, so they link
one copy of it. `ehds-logging` requires `ihe-atna` `=0.15.0` and changes
nothing else.

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.21 (caret `0.21.0`)
  in place of 0.20. `FeedRepository::new` and `FeedRepository::cleartext`
  take the 0.21 `OutboundClient` (#225).
- `ehds-logging` requires `ihe-atna` `=0.15.0`, the version it releases
  with (#225).

## [0.14.0] - 2026-11-12

`ihe-atna` follows `ferrohealth-smart` to the 0.20 line, where
`check_role_issuers` takes each issuer as a `SecretUrl` and
`ConfigError::RoleIssuer` renders the issuer with its userinfo masked. Its
FHIR Feed takes that line's `OutboundClient`, so the move breaks the public
API even though no item of `ihe-atna` changes shape. Products pin `=0.14.0`
and move their own `ferrohealth-smart` requirement to 0.20 in the same
change, so they link one copy of it. `ehds-logging` requires `ihe-atna`
`=0.14.0` and changes nothing else.

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.20 (caret `0.20.0`)
  in place of 0.19. `FeedRepository::new` and `FeedRepository::cleartext`
  take the 0.20 `OutboundClient`; the 0.20 line takes the issuers
  `check_role_issuers` reads as `SecretUrl` and masks the issuer
  `ConfigError::RoleIssuer` names (#223).
- `ehds-logging` requires `ihe-atna` `=0.14.0`, the version it releases
  with (#223).

## [0.13.0] - 2026-11-11

`ihe-atna` follows `ferrohealth-smart` to the 0.19 line, which holds the
issuer of four more configuration tables as `SecretUrl`, so no configured
issuer's userinfo renders anywhere. Its FHIR Feed takes that line's
`OutboundClient`, so the move breaks the public API even though no item of
`ihe-atna` changes shape. Products pin `=0.13.0` and move their own
`ferrohealth-smart` requirement to 0.19 in the same change, so they link one
copy of it. `ehds-logging` requires `ihe-atna` `=0.13.0` and changes nothing
else.

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.19 (caret `0.19.0`)
  in place of 0.18. `FeedRepository::new` and `FeedRepository::cleartext`
  take the 0.19 `OutboundClient`; the 0.19 line holds the issuer of
  `[[auth.attributes]]`, `[[auth.federation]]`, `[[auth.party]]` and
  `auth.scopeless_subjects` as `SecretUrl` (#221).
- `ehds-logging` requires `ihe-atna` `=0.13.0`, the version it releases
  with (#221).

## [0.12.0] - 2026-11-10

`ihe-atna` follows `ferrohealth-smart` to the 0.18 line, whose configured
issuer identifiers render with any userinfo masked. Its FHIR Feed takes that
line's `OutboundClient`, so the move breaks the public API even though no
item of `ihe-atna` changes shape. Products pin `=0.12.0` and move their own
`ferrohealth-smart` requirement to 0.18 in the same change, so they link one
copy of it. `ehds-logging` requires `ihe-atna` `=0.12.0` and changes nothing
else.

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.18 (caret `0.18.0`)
  in place of 0.17. `FeedRepository::new` and `FeedRepository::cleartext`
  take the 0.18 `OutboundClient`, whose credentials table carries its OAuth
  `issuer` as `SecretUrl` beside the `token_endpoint` (#219).
- `ehds-logging` requires `ihe-atna` `=0.12.0`, the version it releases
  with (#219).

### Fixed

- `ihe-atna`: the syslog example of the README compiles. It takes the
  `rustls::ClientConfig` a product builds with `ferrohealth-server`'s
  `TlsClient::platform_config` and declares what it uses, and the README's
  examples compile as doctests (#217).

## [0.11.1] - 2026-11-10

`ehds-logging` gains the `schema` feature, so a product can generate its
configuration reference from the types its configuration holds. The public
API is otherwise unchanged. Products pin `=0.11.1`.

### Added

- `ehds-logging` feature `schema`: `schemars::JsonSchema` on `map::Declared`,
  which admits the word `none` or a non-empty list of categories, so a
  product can generate its configuration reference from the types its
  configuration holds (#208).

## [0.11.0] - 2026-11-10

`ihe-atna` follows `ferrohealth-smart` to the 0.17 line. Its FHIR Feed takes
that line's `OutboundClient`, so the move breaks the public API even though
no item of `ihe-atna` changes shape. Products pin `=0.11.0` and move their
own `ferrohealth-smart` requirement to 0.17 in the same change, so they link
one copy of it. `ehds-logging` requires `ihe-atna` `=0.11.0` and changes
nothing else.

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.17 (caret `0.17.0`)
  in place of 0.16. `FeedRepository::new` and `FeedRepository::cleartext`
  take the 0.17 `OutboundClient`, whose endpoint table carries its URLs as
  `SecretUrl`, the OAuth `token_endpoint` included (#205).
- `ihe-atna` requires `fhir-search` 0.1.130, the newest release (#205).
- `ehds-logging` requires `ihe-atna` `=0.11.0`, the version it releases
  with (#205).

## [0.10.1] - 2026-11-10

The disk spool group-commits its writes, so a product under load no longer
pays one directory flush per audit record and misses its write bound. The
release is compatible with 0.10.0: products move their pin to `=0.10.1`.

### Changed

- The disk spool writes the messages that queue while one write is in
  flight as one batch: each file is flushed on its own and the directory
  once for the batch, so concurrent pushes cost one directory flush per
  batch in place of one per message. Each push still returns only once its
  message is durable, and `SpoolError::Late` keeps its meaning. A message
  whose batch's write does not finish is refused with the new
  `SpoolError::Unfinished` (#201).

## [0.10.0] - 2026-11-09

`ihe-atna` follows `ferrohealth-smart` to the 0.16 line, and its FHIR Feed
sends through that line's `OutboundClient`, the outbound client every
FerroHEALTH product now builds from an endpoint table. The move breaks the
public API. Products pin `=0.10.0`, enable feature `smart` for the Feed,
build the Feed's `OutboundClient` from their `[audit.fhir_feed.endpoint]`
table, and drop their own `Credentials` glue. `ehds-logging` requires
`ihe-atna` `=0.10.0` and changes nothing else.

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.16 (caret `0.16.0`)
  in place of 0.15, so a product on that line links one copy of it (#197).
- Breaking: the FHIR Feed sends through `ferrohealth-smart`'s
  `client::outbound::OutboundClient`, the family's one outbound client.
  `FeedRepository::new` and `FeedRepository::cleartext` take the
  `OutboundClient` a product builds from the repository's `EndpointSection`
  with its reader of TLS material, in place of a base URL, a
  `reqwest::Client` and a timeout. The client carries the credential (HTTP
  Basic, or a client credentials token renewed once on a `401`) and the
  `retry` table. `FeedAddressError` is `FeedConfigError`, which also refuses
  a `retry.max_backoff` of zero, and `FeedError::Credentials` carries the
  outbound client's `SendError` (#197).
- Breaking: `Forwarder::fhir_feed(spool, feed)` and
  `Forwarder::fhir_feed_from(outbox, feed)` take their retry from the
  repository's endpoint. One send is one round of the `retry` table's tries,
  and a failed round waits `max_backoff` before the next. No record is
  given up. The syslog constructors are unchanged (#197).
- Breaking: the FHIR Feed (`atna::feed` and the forwarder to it) moves from
  feature `balp` to feature `smart`, which adds `balp`. `balp` keeps the
  `AuditEvent` writer and its spool and links no HTTP client. A product that
  sends over the Feed enables `smart` (#197).

### Removed

- Breaking: the `atna::feed::Credentials` trait, `CredentialsError`,
  `FeedRepository::with_credentials`, `atna::bearer::Bearer`,
  `Forwarder::fhir_feed_with_retry` and `Forwarder::fhir_feed_from_with_retry`.
  The `OutboundClient` the repository is built from carries the credential
  and the retry. To upgrade, build an `OutboundClient` from the Feed's
  endpoint table and drop the `Credentials` impl and the `Bearer` (#197).

## [0.9.1] - 2026-11-09

### Added

- `ihe-atna`'s forwarder takes a whole retry policy, `atna::retry::Retry`,
  with `max_attempts`, `initial_backoff` and `max_backoff`, through
  `Forwarder::fhir_feed_with_retry`, `fhir_feed_from_with_retry`,
  `new_with_retry` and `syslog_from_with_retry`. Under feature `smart`,
  `ferrohealth-smart`'s `RetrySection` converts into it, so a product hands
  its endpoint's `retry` table over as it is. The forwarder never gives a
  record up: `max_attempts` ends a round, which waits `max_backoff` and
  starts the next one from `initial_backoff`. The constructors that take
  only the longest wait keep their schedule (#194).

### Changed

- `ehds-logging` requires `ihe-atna` `=0.9.1`, the version it releases
  with; nothing else in it changes.

## [0.9.0] - 2026-11-09

`ihe-atna`'s `smart` feature follows `ferrohealth-smart` to the 0.15 line,
so a product on that line links one copy of it, and its `balp` and
`retrieve` features compile the FHIR R4 resources of `fhir-types` alone.
The move of `ferrohealth-smart` breaks the public API. Products pin
`=0.9.0`; a product that hands its token source to the FHIR Feed moves to
`ferrohealth-smart` 0.15 with it.

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.15 (caret `0.15.0`)
  in place of 0.13, so the `smart` feature's `atna::bearer::Bearer` takes a
  `TokenSource` of the 0.15 line and a product on that line links one copy
  of the crate. None of the smart API the bearer reads changed. To upgrade,
  move the product to `ferrohealth-smart` 0.15 (#192).
- `ihe-atna`'s `balp` and `retrieve` features enable `fhir-types/r4-resources`
  in place of `fhir-types/r4` with `fhir-types/resources`, which widened every
  FHIR release enabled anywhere in a product's build to all its resources.
  The workspace requires `fhir-types` 0.1.130, the first release with that
  feature. A product that used another release's resources through this
  crate enables them on its own `fhir-types` requirement (#187).
- `ihe-atna` requires `fhir-search` by the caret range `0.1.129` in place of
  `=0.1.129`, now that FerroBRIDGE's crates follow Cargo SemVer, so a
  product resolves one copy beside another family crate on a later patch
  of the 0.1 line (#185).
- `SECURITY.md` names `security@cadasto.com` as the email route for a
  vulnerability report, in place of `info@cadasto.com`, which stays the
  address for licensing and other business questions.

## [0.8.0] - 2026-11-09

`ihe-atna`'s `smart` feature follows `ferrohealth-smart` to the 0.13 line,
the release that refuses a malformed JSON document without quoting it, so
a product hands the FHIR Feed bearer the same `TokenSource` it hands its
other clients. The change breaks the public API. Products pin `=0.8.0`; a
product that hands its token source to the FHIR Feed moves to
`ferrohealth-smart` 0.13 with it.

### Changed

- `ihe-atna` requires `ferrohealth-smart` 0.13 (caret `0.13.0`) in place of
  0.12, so the `smart` feature's `atna::bearer::Bearer` takes a
  `TokenSource` of the 0.13 line. None of the smart API the bearer reads
  changed. To upgrade, move the product to `ferrohealth-smart` 0.13 and
  pin `ihe-atna` and `ehds-logging` at `=0.8.0` (#183).

## [0.7.1] - 2026-11-09

`ihe-atna`'s `retrieve` feature reads the ITI-81 search values with
`fhir-search` 0.1.129, the version the rest of the family requires, so a
product that takes `ihe-atna/retrieve` beside a crate on 0.1.129 resolves.
The public API is unchanged. Products pin `=0.7.1`.

### Fixed

- `ihe-atna` requires `fhir-search` `=0.1.129` in place of `=0.1.128`.
  `ihe-iti` requires 0.1.129 through its `rest` feature, so a product that
  took `ihe-atna/retrieve` and `ihe-iti/pixm` together could not resolve
  its dependencies. `ehds-logging` follows on its exact requirement (#181).

## [0.7.0] - 2026-11-09

`ihe-atna`'s `smart` feature follows `ferrohealth-smart` to the 0.12 line,
so a product hands the FHIR Feed bearer the same `TokenSource` it hands its
other clients. The change breaks the public API. Products pin `=0.7.0`; a
product that hands its token source to the FHIR Feed moves to
`ferrohealth-smart` 0.12 with it.

### Changed

- `ihe-atna` requires `ferrohealth-smart` 0.12 (caret `0.12.0`) in place of
  0.10, so the `smart` feature's `atna::bearer::Bearer` takes a
  `TokenSource` of the 0.12 line. None of the smart API the bearer reads
  changed. To upgrade, move the product to `ferrohealth-smart` 0.12 and
  pin `ihe-atna` and `ehds-logging` at `=0.7.0` (#179).

## [0.6.0] - 2026-11-08

`ihe-atna` takes the syslog sender's TLS configuration from its caller,
reads ITI-81 search values through the family's FHIR search grammar, and its
`smart` feature follows `ferrohealth-smart` to the 0.10 line. All three break
the public API. Products pin `=0.6.0`: a product builds the rustls
`ClientConfig` for `Repository::tls` with `ferrohealth-server`'s
`TlsClient` from its family TLS keys, and a product that hands its token
source to the FHIR Feed moves to `ferrohealth-smart` 0.10.

### Changed

- `atna::repository::Repository::tls` takes the caller's
  `Arc<rustls::ClientConfig>` in place of `TlsSettings`, so the trust roots
  and the client identity of the RFC 5425 connection come from the
  product's own TLS keys (`client_identity`, `client_identity_file`,
  `trust_roots_file`) through `ferrohealth_server::tls_client::TlsClient`,
  whose `platform_config` keeps the platform's roots beside the extra ones.
  A rustls configuration speaks TLS 1.2 or 1.3 alone, so the ITI TF-2
  §3.20.4.1.2.1.1 floor holds by the type. To upgrade, build the
  configuration with `TlsClient` and pass it in `Arc` (#173, #177).
- `retrieve` reads the ITI-81 search values through the family's FHIR
  search grammar, `fhir-search` (exact `=0.1.128`), the one copy FerroBRIDGE's
  facade and `ihe-iti` read theirs with. `Value::Token` carries
  `fhir_search::token::Token`, whose `Debug` never shows the code;
  `DateParam::date` (a `SearchDate`, written back as read) replaces
  `DateParam::value`, `DateParam::prefix` returns `fhir_search::prefix::Prefix`,
  and `Bound::Empty` is what `gt` or `sa` matches on a range that runs past
  the last instant. Two readings move to FHIR R4 search §3.1.1.4.7: a time
  without an offset is read in the repository zone instead of refused, and
  a time without seconds spans its minute instead of its first second. To
  upgrade, match `Value::Token` on the `fhir_search` token forms and read a
  date with `DateParam::date` (#174).
- `ihe-atna` requires `ferrohealth-smart` 0.10 (caret `0.10.1`) in place of
  0.9, so the `smart` feature's `atna::bearer::Bearer` takes a
  `TokenSource` of the 0.10 line. A product that hands its token source to
  the FHIR Feed moves to `ferrohealth-smart` 0.10 with this release, which
  adds the onward `cache` setting and the TRC patient type and reads a
  Keycloak 26.8 impersonation as issued (#170).

### Removed

- `atna::repository::TlsSettings`, the PEM parsing behind it and the
  `RepositoryError` variants `Roots`, `Identity`, `NoCertificate` and
  `Tls`; `ihe-atna` no longer depends on `rustls-platform-verifier` (#173).
- `retrieve::Token`, `retrieve::TokenSystem` and `retrieve::date::Prefix`,
  replaced by the `fhir-search` types (#174).

## [0.5.2] - 2026-11-08

The access record carries the two Wabvpz Art. 15f refusals FerroEHR
records for a caller under a Dutch agreement. The change is additive.
Products pin `=0.5.2`.

### Added

- `Binding::RefusedWabvpzRole` and `Binding::RefusedWabvpzOrganisationType`,
  the codes `refused-wabvpz-role` and `refused-wabvpz-organisation-type` a
  recording system writes when it refuses a caller under a Dutch agreement
  by Wabvpz Art. 15f; each is a refusal and neither a security event
  (#167).

## [0.5.1] - 2026-11-08

A recording system that writes its own DICOM audit message names and
formats the binding and relayed members of an access record as both
renderings of `ehds-logging` do, with no feature, and the record carries
the four caller-kind refusals FerroEHR records. Every change is additive.
Products pin `=0.5.1`.

### Added

- `ehds_logging::detail`, which needs no feature: the names of the
  `ehds-accessor` and `ehds-relayed` entities and of every `detail` entry
  the BALP record and the DICOM message write. A recording system that
  writes its own DICOM message names the binding and relayed members by
  them without the `balp` feature. `balp::detail`, `balp::ACCESSOR_ENTITY`
  and `balp::RELAYED_ENTITY` keep their names and take each value from it
  (#161).
- `ehds_logging::detail::accessor` and `ehds_logging::detail::relayed`,
  which need no feature: the entries of the `ehds-accessor` and
  `ehds-relayed` entities, each an `Entry` of a name and its value in the
  form both renderings write, in the order the BALP record writes them.
  The `balp` rendering writes both entities from them. An `Entry`'s `Debug`
  shows its name and no value (#164).
- `Binding::RefusedSystemPersonalScope`, `Binding::RefusedNoAgreement`,
  `Binding::RefusedScopeBeyondAgreement` and
  `Binding::RefusedCorrelationMissing`, the codes
  `refused-system-personal-scope`, `refused-no-agreement`,
  `refused-scope-beyond-agreement` and `refused-correlation-missing`; each
  is a refusal and none a security event (#162).

## [0.5.0] - 2026-11-08

The access record carries every binding field a recording system holds:
the four refusal codes 0.4.0 left out, the relationship of a
representation, the provider an accessor acts for with the facilities of a
system commit, and a federation access that states only the fields its
agreement requires. This release breaks the public API of `ehds-logging`:
each break below names the upgrade step. Products pin `=0.5.0`.

### Added

- `Binding::RefusedDeprovisioned`, `Binding::RefusedWrongMarker`,
  `Binding::RefusedRepresentationUnrecorded` and `Binding::RefusedTrcMissing`,
  the codes `refused-deprovisioned`, `refused-wrong-marker`,
  `refused-representation-unrecorded` and `refused-trc-missing`; the last
  is a security event (#158).
- `Accessor::acts_for` and `Accessor::facilities`, each an `IssuedId`: the
  healthcare provider a bound person or a system client acts for, and the
  facilities a system client's commit names (Annex II 3.2(a)), written as
  the `acts-for` and `facility` details of the `ehds-accessor` entity in
  the BALP record and the DICOM message (#158).
- `Representation::relationship`, the relationship code of the
  representative's openEHR `PARTY_RELATED` committer, written as the
  `represents-relationship` detail (#158).
- `RelayedParts::asserted`, each further field a relaying issuer asserted
  by name, written as an `asserted-field` detail `<name>=<value>` (#158).

### Changed

- Breaking: `Representation::represented` is the subject's identifier as
  the request asserted it, a `String` in place of a `PartyRef`, and
  `Representation::ground` is optional. Upgrade: pass the asserted
  identifier, wrap the ground in `Some`, and set `relationship` (#158).
- Breaking: `Accessor` has two more public fields. Upgrade: add
  `acts_for: None` and `facilities: Vec::new()`, or the values the
  recording system holds, to every struct literal (#158).
- Breaking: for a federation access the 2026/2099 Annex fields are
  optional, since the regulation binds a contact point and the agreement
  declares what a federation must state. `RelayedParts::country_code` and
  `RelayedParts::provider`, `RelayedProfessional::name`, `identifier` and
  `issuing_authority`, and `RelayedProvider::issuing_authority` are
  `Option`s, and `RelayedParts` has the field `asserted`. A contact point
  still states each, refused with `RelayedError::ContactPointFieldMissing`
  naming the field. A federation professional named by no identifier is no
  DICOM `ActiveParticipant`, which PS3.15 A.5.1 gives a mandatory `UserID`.
  Upgrade: wrap the values in `Some` and add `asserted: BTreeMap::new()`
  (#158).

## [0.4.0] - 2026-11-06

The access record says how the recording system bound the accessor to a
party, and records verified professionals and organisations of other
parties, relayed by a MyHealth@EU contact point or a domestic federation,
with the eHDSI fields that join it to the contact point's own audit entry.
`ehds-logging` writes it as a DICOM PS3.15 audit message too (feature
`atna`), and both crates escape every value they write. This release breaks
the public API of both crates: each break below names the upgrade step.
`ihe-atna`'s `smart` feature follows `ferrohealth-smart` to the 0.9 line.
Products pin `=0.4.0`, and a product that hands its token source to the
FHIR Feed moves to `ferrohealth-smart` 0.9 with it.

### Added

- `ehds_logging::record::Binding` and `Accessor::binding`: the binding
  outcome, one of `bound` (with a `guest` mark), `provisional`, `external`,
  `organisation`, `system`, `self`, `refused-unbound`, `refused-ambiguous`,
  `refused-inactive`, `refused-abandoned`, `refused-key-claim-missing`
  (with the claim), `refused-groups-unavailable`, `refused-guest`,
  `refused-external-incomplete` (with the fields) and
  `refused-trc-patient-mismatch` (a security event). The party, a
  `PartyRef` triple, rides on `bound` and `provisional` with the groups
  (`BoundParty`), and on `refused-inactive` and `refused-abandoned` alone,
  so no other outcome can carry one; `Accessor::party` reads it (#140).
- `Accessor::actors`, the token's actor chain outermost first (RFC 8693
  §4.1), and `Accessor::represents`, whom a representative acts for and on
  which ground (#140).
- `Acting::Delegated`, `Acting::External` and `Acting::System`, beside
  `Person` and `Client`, which stays readable in stored records (#140).
- The eHDSI members of a relayed access (eHDSI SAML Profile 10.0.0 §2.1,
  §2.3): `RelayedProfessional::name` (the `subject-id` full name),
  `healthcare_provider_identifier` (2026/2099 Annex Table 1), `name_id`
  (`NameId`, written `SPProvidedID<NameID@Issuer>` as the Audit Trail
  Profile 10.1.0 §2.3.41 fixes), `authentication_method` (one of the seven
  two-factor `AuthenticationMethod` classes, in place of an assurance
  level), `on_behalf_of` and `permissions`; `RelayedProvider::facility_type`,
  `home_community_id` and `organisation_type`; and on the relayed access the
  point of care, the IdA and TRC ids, the request message UUID and the
  contact points' certificate CNs (`Gateways`) (#140).
- `Agreement`, with its name, version, coded `legal_ground`, consent
  decision and `AccessClass` (`automated` or `chained`), on every
  federation access (GDPR Art 5(2), Art 30(1)(b)) (#140).
- `Correlation` and `CorrelationSource`: where the correlation id was read,
  an attested token claim, an attested `authorization_details` member or a
  request header. `AccessRecord::validate` refuses a `chained` organisation
  access without an attested one, and `BalpSink` refuses such a record
  before it reaches the recorder (#140).
- The BALP record writes the new members in the `ehds-relayed` entity and a
  new `ehds-accessor` entity, and the bound party as the `agent:user`
  `otherId` typed `PRN` (BALP 1.1.4 §3:5.7.5.4, `ihe_iua:person_id`) (#140).
- `ehds_logging::atna` (feature `atna`): the record as a DICOM PS3.15 A.5
  audit message, written from the same exchange as its BALP record by the
  `RESTful` ATNA Rev. 3.6 Table 3.20.4.2.2.1-1 mapping. A relayed access
  names the requester by `SPProvidedID<NameID@Issuer>` with the `subject-id`
  name and the role, and each contact point by its certificate CN (Audit
  Trail Profile 10.1.0 §2.3.13 to §2.3.15); the patient is its HL7 v2 CX
  identifier (§2.3.17). The message carries the assertion and message ids
  and no security header (eHDSI Section I Security Policies 10.0.0 SR 5)
  (#140).
- `ihe_atna::escape::untrusted`, which writes each control, bidirectional
  formatting and line separator character as its code point (`\u{202e}`);
  `ihe_atna::user::PersonId` with `User::with_person_id`, written as
  `otherId` typed `PRN`; `EventIdentification::purposes_of_use`, written as
  `PurposeOfUse` (ITI TF-2 §3.20.7.1.2); and `ParticipantObject::name`,
  written as `ParticipantObjectName` (#140).

### Changed

- Breaking: `ihe-atna` requires `ferrohealth-smart` 0.9 (caret `0.9.0`) in
  place of 0.8, so the `smart` feature's `atna::bearer::Bearer` takes a
  `TokenSource` of the 0.9 line; `ehds-logging` follows through `ihe-atna`.
  The client credentials API `Bearer` uses (`TokenSource`,
  `ClientCredentials`, `Endpoint`, `TokenError`) is unchanged in 0.9.
  Upgrade: a product that hands its token source to the FHIR Feed moves to
  `ferrohealth-smart` 0.9 with this release, following that crate's own
  0.9.0 upgrade steps for its `[auth]` section (#141).
- Breaking: `Relayed` is built with `Relayed::try_from(RelayedParts { .. })`
  and read with `Relayed::as_parts`; its fields are no longer public. It
  refuses a contact point that names no professional, a federation access
  with no agreement, an organisation whose agreement declares no access
  class, a contact point provider named by no `urn:oid:` or `urn:hl7ii:`
  identifier, and an ISCO `44` clerical worker without `on_behalf_of`
  (`RelayedError`). Upgrade: build a `RelayedParts` and convert it, and
  handle the error.
- Breaking: `Relayed::contact_point` is replaced by `RelayedParts::via`.
  Upgrade: `contact_point: issuer` becomes
  `via: Via::ContactPoint { issuer }`, and a domestic federation issuer is
  `Via::Federation { issuer }`.
- Breaking: the relayed professional is optional
  (`RelayedParts::professional: Option<RelayedProfessional>`). Upgrade:
  wrap it in `Some`; `None` records an organisation without a named person,
  admitted only under a federation agreement with an access class.
- Breaking: `RelayedProfessional` has the full name `name`, and
  `family_name` and `given_name` are optional; `RelayedProvider::name` and
  `address` are optional. Upgrade: set `name` to the `subject-id`, wrap the
  parts of the name in `Some`, and name the new members (`None` or empty
  when the issuer does not state them).
- Breaking: `Accessor` has the public fields `binding`, `actors` and
  `represents`. Upgrade: a struct literal names them, `None`, `Vec::new()`
  and `None` for an accessor that carries none.
- Breaking: `Request::correlation` is an `Option<Correlation>`. Upgrade:
  `Some(id)` becomes `Some(Correlation { value: id, source })` with the
  source it was read from.
- Breaking: the BALP detail `contact-point` is replaced by `relayed-via`
  and `relayed-issuer`, and `balp::detail::CONTACT_POINT` by `RELAYED_VIA`
  and `RELAYED_ISSUER`. Upgrade: a reader of stored records reads the new
  names for a record written by this release.
- Breaking: `ihe_atna::atna::message::EventIdentification` has the public
  field `purposes_of_use` and `ParticipantObject` the public field `name`.
  Upgrade: a struct literal names them, `Vec::new()` and `None` for a
  message that carries neither.
- Every string the BALP `AuditEvent` carries, and every attribute and text
  value of the DICOM message, is written through `escape::untrusted`, so a
  control, bidirectional formatting or line separator character in a value
  is written as its code point. A detail value and a query of the DICOM
  message stay base64 of the value as given (DICOM PS3.15 A.5.1.1). A
  reader that compared a written value with one holding such a character
  compares it with the escaped form (#140).

## [0.3.3] - 2026-10-31

`ehds-logging` keeps access records about a resource held from the person
under Regulation (EU) 2025/327 Art 3(3) out of the person's own access trail
(Art 9) until the hold is released or expires. Products pin `=0.3.3`; a
product that delays the person's access builds a `withheld::Holds` register
for the person's read.

### Added

- `ehds_logging::withheld`: the person's own access trail under a hold of
  Regulation (EU) 2025/327 Art 3(3). The product that delays a person's
  access to a resource sets the hold with `Holds::hold` (withheld from the
  person until a time) and lifts it with `Holds::release`; the person-facing
  read (`Holds::shows` or `Holds::trail` with `Reader::Person`) leaves out
  every access record that names the resource until the hold is released or
  expires, then shows it unchanged with its original time (Art 9). A hold on
  an openEHR versioned object covers each of its versions. Professional and
  supervisory reads are unchanged (#130).

## [0.3.2] - 2026-10-29

`ehds-logging`'s BALP record names the data of a read, create, update or
delete by `what.identifier` when its id is no FHIR literal reference, so an
independent Audit Record Repository accepts it. Products pin `=0.3.2`; a
product whose object ids are no FHIR resources, such as FerroEHR's openEHR
version uids, declares their namespace with `ObjectIds::Identifiers`.

### Added

- `ehds_logging::balp::ObjectIds`, `BalpSink::with_object_ids` and
  `balp::exchange_with`, through which a recording system declares what
  the ids it passes as `Request::resource` are: literal references to the
  FHIR resources it serves (`ObjectIds::References`, the default), or
  identifiers it issues in a namespace it names
  (`ObjectIds::Identifiers { system }`) (#127).
- `ihe_atna::balp::is_literal_reference`, which holds a value to the form
  FHIR R4 gives a literal reference: `[type]/[id]` of an R4 resource type,
  with an optional `/_history/[vid]`, or an absolute `http` or `https` URL
  (references.html §2.3.0.2) (#127).

### Fixed

- The BALP record of a read, create, update or delete names its data
  (`AuditEvent.entity[data].what`) by `what.identifier` when the id is no
  FHIR literal reference, such as the openEHR version uid FerroEHR passes,
  in place of a `what.reference` holding that id, which an independent
  Audit Record Repository refuses (HAPI FHIR answers `400`, `HAPI-0505`).
  A literal reference stays `what.reference`; under
  `ObjectIds::Identifiers` every id is `what.identifier` with the declared
  `system`, which the ITI-81 `entity.identifier` search matches. A request
  that addressed no resource names its operation by `what.identifier` in
  place of `what.reference` (FHIR R4 references.html §2.3.0.3; BALP 1.1.4
  `entity:data.what` admits either) (#127).

## [0.3.1] - 2026-10-27

`ihe-atna`'s `smart` feature follows `ferrohealth-smart` to the 0.8 line.
Products pin `=0.3.1`; a product that hands its token source to the FHIR
Feed moves to `ferrohealth-smart` 0.8 with it.

### Changed

- `ihe-atna` requires `ferrohealth-smart` 0.8 (caret `0.8.2`) in place of
  0.7.4, so the `smart` feature's `atna::bearer::Bearer` takes a
  `TokenSource` of the 0.8 line; `ehds-logging` follows through `ihe-atna`.
  A product that hands its token source to the FHIR Feed moves to
  `ferrohealth-smart` 0.8 with this release (#120).

## [0.3.0] - 2026-10-27

### Added

- `ehds_logging::record::Accessor::policies`: the identifier of every
  policy or plan an access was authorised under beside the token, such as
  the data permit of a health data access body (Regulation (EU) 2025/327
  Art 68) a secondary-use caller declares (#116). The BALP record writes
  each as an `agent:user` `policy` after the token's `jti`, as FHIR R4
  defines `AuditEvent.agent.policy` ("the policy or plan that authorized
  the activity being recorded", `0..*`). `Debug` shows how many, never one.
- `ihe_atna::user::User::with_policies` and `User::policies`, which carry
  those policies to `agent[user].policy`.

### Changed

- Breaking: `ehds_logging::record::Accessor` has the public field
  `policies`, so a product that builds an `Accessor` with a struct literal
  names it: `policies: Vec::new()` for an access authorised under no
  policy, or the permit identifiers it was declared under.
- A BALP record whose user acts under a policy beside the token no longer
  claims `IHE.BasicAudit.OAUTHaccessTokenUse.Comprehensive`: that pattern
  fixes `agent:oUser.policy` to the `jti` alone (`1..1`). A record without
  such a policy claims it as before.
- The DICOM PS3.15 `ActiveParticipant` of `ihe_atna::atna::message` says why
  it carries no policy: PS3.15 A.5.1.1 defines no element for one, and the
  `RESTful` ATNA mapping names a `ParticipantRoleIDCode` that schema does
  not hold, so a permit reaches an Audit Record Repository in the FHIR
  `AuditEvent` alone.

## [0.2.15] - 2026-10-26

### Changed

- The BALP `AuditEvent` of an EHDS access record writes each origin's
  security labels once, as the `securityLabel` of its `origin` entity, and
  no longer repeats them in `meta.security` (#111), on the ground #108 used
  for the categories: RESTful ATNA Rev. 3.6 Table 3.81.4.2.2.1-1 maps
  `entity.securityLabel` to the DICOM `ParticipantObjectSensitivity` and maps
  no `meta`. The record now writes no `meta.security`. A store that filtered
  on the FHIR `_security` search parameter, which reads `meta.security`,
  finds no label there and reads the entities' `securityLabel` instead.

## [0.2.14] - 2026-10-26

### Changed

- The BALP `AuditEvent` of an EHDS access record writes the labels of the
  data categories once, as the `securityLabel` of the `ehds-categories`
  entity, and no longer repeats them in `meta.security` (#108). RESTful ATNA
  Rev. 3.6 Table 3.81.4.2.2.1-1 maps `entity.securityLabel` to the DICOM
  `ParticipantObjectSensitivity` and maps no `meta`, BALP puts the labels of
  the data on its entity (`IHE.BasicAudit.Read`, `entity:data.securityLabel`),
  and that entity is the record of the categories accessed (Regulation (EU)
  2025/327 Annex II 3.2(c)). An unclassified access carried all six
  categories in both places; the record is about 155 bytes smaller after
  compression. `meta.security` keeps the origins' labels. A store that
  limits access by category reads the entity's `securityLabel`.
  `label::Labels::origins` returns the origins' labels each once.

## [0.2.13] - 2026-10-26

### Changed

- `ihe-atna` and `ehds-logging` require `ferrohealth-smart` 0.7.4 and
  `ferrohealth-secret` 0.2.0 as caret requirements, so a patch of either
  reaches a product through its lockfile without a FerroAUDIT release first.
  The products keep pinning `ihe-atna` and `ehds-logging` exactly.

## [0.2.12] - 2026-10-26

`ihe-atna` renders its masks through `ferrohealth-secret`, the family's one
mask, and the `smart` feature follows `ferrohealth-smart` to 0.7.3, which
renders through the same mask. Products pin `=0.2.12`; nothing they call
changes.

### Changed

- `redact::REDACTED` and `redact::RedactedUrl` render through
  `ferrohealth-secret`, the family's one mask, so every product shows a
  secret and a masked URL the same way. The rendering is unchanged (`***`,
  `scheme://***@host/path?***`), and both items keep their place and form.
- The `smart` feature takes `ferrohealth-smart` 0.7.3 in place of 0.7.1.

## [0.2.11] - 2026-10-26

The `smart` feature follows `ferrohealth-smart` to 0.7.1, which fixes
GHSA-vphj-3f8c-5hpx. Products pin `=0.2.11`; nothing they call changes.

### Security

- The `smart` feature takes `ferrohealth-smart` 0.7.1 in place of 0.7.0:
  every earlier release can render a configured URL's credentials in full
  (CWE-532, GHSA-vphj-3f8c-5hpx). A product that takes `ihe-atna` with
  `smart` can now take the patched `ferrohealth-smart`.

## [0.2.10] - 2026-10-25

The `smart` feature follows `ferrohealth-smart` to 0.7.0, so a product moves
both crates together. Products pin `=0.2.10`; nothing they call changes.

### Changed

- The `smart` feature takes `ferrohealth-smart` 0.7.0 in place of 0.6.0, the
  line the products move to together; `atna::bearer::Bearer` is unchanged.

## [0.2.9] - 2026-10-25

A BALP record names the audit source id in `source.observer.identifier`, so
a repository answers the ITI-81 `source.identifier` parameter. Products pin
`=0.2.9`; nothing they call changes.

### Changed

- A BALP record names the audit source id in `source.observer.identifier`
  beside the `display` (#97): the `RESTful` ATNA supplement maps
  `AuditSourceId` to `source.observer`, and the ITI-81 `source.identifier`
  parameter matches `source.observer.identifier`, so a repository that keeps
  these records can answer it.

## [0.2.8] - 2026-10-25

Two additions a product takes in place of its own code: the ITI-81 retrieval
behind `retrieve`, and the `ferrohealth-smart` client credentials token as a
FHIR Feed credential source behind `smart`. Products pin `=0.2.8`; nothing
they already use changes.

### Added

- `ihe-atna` serves Retrieve ATNA Audit Event (ITI-81) behind the new
  `retrieve` feature (#89). `retrieve::Query::parse` reads the query string
  of the FHIR R4 `AuditEvent` search into its `date` parameters and typed
  criteria: the four token parameters of the RESTful ATNA supplement and the
  R4 search parameters, typed by the `fhir-types` registry, with repeated
  parameters combined by AND, values by OR, and an unsupported parameter
  ignored and named. A query with no `date`, a modifier on a supported
  parameter or a value outside its form is refused with a `QueryError` that
  carries no value. `retrieve::date::DateParam::bounds` gives the interval of
  `recorded` instants a `date` matches, and `retrieve::bundle::searchset`
  and `retrieve::bundle::refusal` write the answer as `fhir_types::r4`
  resources.
- `ihe-atna` takes the client credentials token of `ferrohealth-smart` as
  the credential source of a FHIR Feed repository, behind the new `smart`
  feature (#90). `atna::bearer::Bearer`, built from a `TokenSource`, gives
  each request the cached token's `Authorization` value and drops a token the
  repository refused with `401`, so the request is sent once more under a
  token fetched anew (RFC 6750 §3.1). A product removes its own adapter.

### Changed

- The workspace requires `fhir-types` 0.1.128, the release the products
  build on, in place of the 0.1.113 line.

## [0.2.7] - 2026-10-25

### Changed

- `SECURITY.md` states the response times every product of the Ferro family
  states: an acknowledgement within about 5 business days in place of seven
  days, an initial assessment within about 10 business days, both best
  effort, and a fixed release published within 7 days of the confirmed
  assessment for a Critical vulnerability, 30 days for High, 90 days for
  Medium and with the next release for Low.

### Fixed

- `atna::repository::Connection::is_closed` answers at once on a live
  connection. It polled its read inside a zero-length tokio timeout, which
  waits for the next timer tick of about a millisecond, so a sender that
  probes before every frame (as the forwarder and FerroEHR's syslog sink do)
  was held to roughly 880 records per second on one connection; it now polls
  the read once without a timer and measures about 47 000 (#86).

## [0.2.6] - 2026-10-24

### Added

- `atna::forwarder::Forwarder::stop` ends the delivery loop: the forwarder
  finishes the message it is writing, closes its syslog connection with
  `Connection::close` and returns, so a product stops it and awaits the
  task where it aborted it before. A stop also ends a backoff (#82).

### Fixed

- The forwarder dropped its syslog connection, with the repository's TLS
  session tickets unread, when it reconnected after the repository ended
  the connection, and when its task was aborted, so the frames it wrote
  last could be lost to a reset after they had left the spool. It now
  closes a connection the repository ended with `Connection::close` before
  it reconnects, and closes its open connection when it is stopped (RFC 5425
  §4.4, ITI TF-2 §3.20.4.1.1) (#82).

## [0.2.5] - 2026-10-24

### Added

- `atna::repository::Connection::close` ends a connection as RFC 5425 §4.4
  asks of a transport sender: a TLS `close_notify`, the write half shut, and
  the stream read to the repository's end within the send timeout, under the
  new `Step::Close`. A product closes its connection whenever no further
  frame follows on it (#77).

### Fixed

- A frame sent just before a connection was dropped could be lost. Dropping
  the connection closed the socket with the repository's TLS session tickets
  unread, so the kernel reset it and discarded what was still queued; on
  Linux the repository received none of it. Closing with
  `Connection::close` delivers every frame sent. `Repository::connect` now
  sets `TCP_NODELAY`, so a frame never waits on the acknowledgement of the
  one before it (#77).

### Changed

- The release checks the family's Security changelog rules: every
  `### Security` entry names a GHSA advisory or an OpenVEX statement under
  `security/vex/`, and a Security section beside other changes opens with
  "Shipped with functional changes because:" and its reason (Regulation (EU)
  2024/2847 Annex I Part II(2), (4), (8)). CI checks `[Unreleased]`, and the
  release `plan` job the section it cuts, through `scripts/release/plan.sh`,
  which `scripts/release/preflight.sh` replays before the tag
  (`docs/release.md`). The release notes state the month the five years of
  security fixes end (Art 13(19)). CI fails an advisory exception in
  `deny.toml` that no longer names a finding. `SECURITY.md` names the
  `info@cadasto.com` reporting route and the advisory each fixed
  vulnerability is published as (#68).

## [0.2.4] - 2026-10-21

A patch release with no API change: a product pins `=0.2.4` in place of
`=0.2.3`.

### Fixed

- `ehds-logging`: the category map admits every archetype key the
  `ARCHETYPE_ID` grammar of openEHR BASE 1.3.0 admits. It refused a major
  version of `0`, which CKM gives its draft archetypes
  (`openEHR-EHR-OBSERVATION.imaging_exam_result.v0`), and the namespaced
  ADL 2 form (`org.openehr::openEHR-EHR-OBSERVATION.blood_pressure.v2.1.4`).
  A namespaceless key with a full version (`.v1.0.0`) is admitted too, as
  FerroEHR's `openehr-base` admits it, and a test holds the map's check and
  that parser to one answer on a shared corpus. The refusal's message names
  the optional namespace (#66).

### Changed

- The vendored openEHR BASE source moves from `Release-1.1.0` to commit
  `707b8ac28cea1ccc4410f8e930665d473475350f` (BASE Release 1.3.0,
  unreleased), the commit FerroEHR vendors.

## [0.2.3] - 2026-10-21

A patch release with no API change: a product pins `=0.2.3` in place of
`=0.2.2`.

### Fixed

- `ehds-logging`: a category map declared with `Matching::OpenEhr` writes
  its canonical text, and so its digest, with each key in its comparison
  form, so two declarations that differ only in the case of a key name one
  map, as openEHR BASE says they are. An exact map's text is unchanged. The
  digest of an openEHR-matched map whose keys are not all lower case moves
  once (#64).

## [0.2.2] - 2026-10-21

A patch release with no API change: a product pins `=0.2.2` in place of
`=0.2.1` and changes nothing else.

### Changed

- Both crates declare `rust-version = "1.98"` in place of 1.97, and the
  repository builds with Rust 1.99.1 in place of 1.98.1: the FerroHEALTH
  family builds with the latest stable toolchain and declares the release
  before it as its MSRV. A product on a toolchain older than 1.98 can no
  longer take the crates. The `balp` feature now builds on the declared
  MSRV too, and the `msrv` job checks every feature as well as no feature
  and `atna`.

## [0.2.1] - 2026-10-21

A patch release with no API change: a product pins `=0.2.1` in place of
`=0.2.0` and changes nothing else.

### Added

- `ihe-atna`: the feature `recording` compiles `balp::recording` alone (tokio
  and thiserror only), and the feature `redact` compiles
  `redact::RedactedUrl` and `fhir_base` alone (url only), so a profile crate
  such as FerroPIX's `ihe-iti` takes the record bound and the URL helpers
  without the BALP or syslog stack and drops its own copies (#61).
- `ihe-atna`: `balp::recording::Late::new` (and `Default`), so an audited
  client outside the crate can return the late-record failure it reports;
  `Late` is `#[non_exhaustive]`, which kept 0.2.0's callers from making one
  (#61).

## [0.2.0] - 2026-10-21

The audit content the FerroFED and FerroEHR migrations found missing, the
correctness of the EHDS retention, and the packaging those migrations asked
for. Public APIs of both crates break, so a product changes what the
**Changed** entries name.

### Added

- `ihe-atna`: `balp::USER_AUTHENTICATION`, `LOGIN`, `LOGOUT`, `EXPORT`,
  `IMPORT` (DICOM PS3.15 A.5.3) and `OPERATION` (FHIR R4
  `restful-interaction`) (#43); `Outcome::MajorFailure`, written as `12`
  (#44); `Exchange::outcome_description` (`outcomeDesc`), `Observer::source_types`
  (`source.type`) and the `SOURCE_*` codes of `security-source-type` (#45);
  `User::with_token_id`, written at `agent[user].policy`, and the claim of
  `IHE.BasicAudit.OAUTHaccessTokenUse.Comprehensive` when the record holds to
  it (#28); `User::local`, `with_issuer` and `with_client_id`, for a user no
  OAuth token named (#47); `Exchange::audit_event_value` (#57).
- `ihe-atna`: the optional DICOM elements `EventOutcomeDescription`,
  `AuditSourceTypeCode` (`message::SourceType`) and
  `ParticipantObjectDataLifeCycle` (#49), and `atna::codes`, the DICOM and
  RFC 3881 code tables (#52).
- `ihe-atna`: `balp::recording` with `Late` and `within`, the bound on an
  audited exchange's record (#8); public `redact::{REDACTED, RedactedUrl}`
  and `fhir_base::under_base` (#9); `atna::targets`, the stable `tracing`
  targets `ihe_atna::atna::spool` and `ihe_atna::atna::forwarder`, which
  every spool and forwarder event names (#10).
- `ihe-atna`: `feed::Credentials` and `FeedRepository::with_credentials`:
  each Feed request is authorized from the source, and a refused token is
  renewed once (RFC 6750 §3.1) (#53); `forwarder::Outbox` with
  `Forwarder::syslog_from` and `Forwarder::fhir_feed_from`, delivery from a
  caller's own durable store (#55); `Connection` is `Sync` (#51).
- `ehds-logging`: `map::Matching::OpenEhr` and `CategoryMap::declare_with`,
  case-insensitive template and archetype keys as openEHR BASE asks, with the
  evidence kept in its own case (#16); every defect of a declaration at once
  (`MapErrors`) (#17); archetype keys held to the `ARCHETYPE_ID` grammar
  (#18); `CategoryMap::templates`, `archetypes` and `national` (#19);
  `Declared` serializes (#20).
- `ehds-logging`: `classify::ResourceKind`, `Evidence::resource`,
  `RootObject::kind` and `Basis::ResourceKind`, so a record of no category
  says which resource it reached and a no-category object sits beside content
  (#21, #22, #24); `CategoryMap::with_evidence_limit` and
  `Classification::evidence_counts` (#23).
- `ehds-logging`: `Accessor::roles`, written at `agent[user].role` beside the
  acting mode, which `balp::exchange` no longer overwrites (#27);
  `Accessor::token_id` (#28); `AccessRecord::origin_count` (#32),
  `AccessRecord::outcome_description` and `Outcome::MajorFailure`;
  `Request::operation_system`, the operation written as a subtype (#36).
- `ehds-logging`: `retention::Period` (years, days or `Indefinite`) and
  `retention::Bounds` with national floors, ceilings and floors outside the
  Union, each with its legal ground, through `RetentionPolicy::declare_within`;
  a record kept without end names no end date, a period in days must reach the
  floor from any date of access, and every record names the ground of its
  floor (#37, #38, #39, #40).
- The vendored IETF syslog and audit RFCs, the openEHR BASE Base Types
  specification and the pin of DICOM PS3.15 2026c, read locally and never
  committed; doctests for the syslog sender, the FHIR Feed and the BALP sink
  (#13); `ehds-logging`'s own feature-boundary test (#12).

### Changed

- **`ihe-atna`: the `balp` feature no longer implies `atna`** and compiles no
  syslog sender, DICOM message or RFC 5425 TLS stack; the spool, the
  forwarder and the Feed compile under it. `ihe-atna` no longer enables
  `reqwest`'s `rustls` feature: a product enables its TLS backend on its own
  `reqwest` (#11). A product that used the syslog sender with `balp` enables
  `atna` too.
- **`ihe-atna`: `balp::Coded` holds `Cow<'static, str>`** and is no longer
  `Copy`; build one with `Coded::fixed` or `Coded::new`. `EventKind::subtypes`
  is a `Vec<Coded>` (#42).
- **`ihe-atna`: `Direction::Received::endpoint` is a `NetworkAddress`** (use
  `NetworkAddress::uri(&url)` where a URL was given) (#46); `Entity::Patient`
  takes an optional `system` and a `namespace` (#33); `Exchange` has
  `outcome_description` and `Observer` has `source_types`.
- **`ihe-atna`: `User::issuer` and `User::client_id` return `Option<&str>`**;
  `atna_user_name` of a user with no issuer is the account (#47).
- **`ihe-atna`: `FeedRepository::cleartext_for_development` is now
  `FeedRepository::cleartext`** (#54), and a `401` is `FeedError::Unauthorized`,
  retried and never quarantined (#53).
- **`ihe-atna`: `Forwarder` is generic over its store** (`Forwarder<O: Outbox
  = Spool>`), so `Forwarder` alone still names the spool forwarder (#55).
- **`ehds-logging`: `Accessor::issuer`, `client_id` and `acting` are
  `Option`** (#25, #26); `PatientIdentifier::namespace`, `Origin::endpoint`,
  `Origin::status` and `Request::id` are `Option` (#33, #31, #35); `Origin::key`
  is the origin's endpoint, else its `system_id`.
- **`ehds-logging`: `BalpSink::new` and `balp::exchange` take a
  `NetworkAddress`** in place of a `Url` (#46).
- **`ehds-logging`: `Retention::years` is now `Retention::period`**,
  `Retention::ends` returns `Option<Date>` and `RetentionPolicy::longest`
  returns a `Period`; the record writes `ehds-retention-period` and
  `ehds-retention-floor`, and `ehds-retention-years` and `ehds-retention-ends`
  only when they apply.

## [0.1.1] - 2026-10-20

A patch release with no API change: a product pins `=0.1.1` in place of
`=0.1.0` and changes nothing else.

### Fixed

- Both crates declare `rust-version = "1.97"`, the FerroHEALTH family floor,
  in place of 1.98, which no feature needed. A product whose MSRV is 1.97,
  such as FerroEHR, can now take them, and its `cargo hack check
  --rust-version` lane passes. CI checks the declared MSRV on every pull
  request with no feature and with `atna`, so a change that needs a newer
  toolchain fails before it merges. The `balp` feature of both crates takes
  `fhir-types`, which declares `rust-version = "1.98"` itself, so a build
  with `balp` still needs 1.98, and Cargo says so by naming `fhir-types`
  (#14).

## [0.1.0] - 2026-10-20

The first release: the shared IHE audit crate of the FerroHEALTH products,
moved with its history and its tests from the `atna` and `balp` features of
FerroFED's `ihe-iti`, the EHDS logging component `ehds-logging`, moved from
FerroFED with its tests, and the repository setup. A product that used
`ihe_iti::atna`, `ihe_iti::balp` or `ihe_iti::user` depends on
`ihe-atna = "=0.1.0"` with the same feature and reads the same items from
`ihe_atna::atna`, `ihe_atna::balp` and `ihe_atna::user`.

### Added

- `atna`: the sending half of ITI-20 Record Audit Event. The DICOM PS3.15
  Annex A.5 audit message with its participant objects held as secrets; the
  RFC 5424 syslog message with the PRI `<85>` and the MSGID `IHE+RFC-3881`
  ITI TF-2 §3.20.4.1.2 fixes, in its RFC 5425 frame; the TLS connection to an
  Audit Record Repository with the platform's roots and an optional client
  certificate; the bounded store-and-forward spool of §3.20.4.1.1, one
  fsynced file per message in a private directory, with a time bound on each
  write and a quarantine for an unreadable message; and the forwarder that
  stores first, delivers oldest first and retries with a jittered backoff.
- `balp`: the FHIR R4 `AuditEvent` of an IHE FHIR transaction, written from
  one `Exchange` to the BALP 1.1.4 patterns, with the user's agents and
  purposes of use; the `AuditRecorder` seam an audited client records
  through; and the ATX: FHIR Feed of the RESTful ATNA supplement, a FHIR
  `create` of each stored record, a refused record quarantined.
- `user`: whom an audited exchange is made for, compiled with no feature.
- `ehds-logging`, moved from FerroFED (0.0.26 there) onto this repository's
  version line: the logging software component of an EHR system under
  Regulation (EU) 2025/327, with the Annex II 3.2 access record, the Article
  14(1) categories and the map that classifies an access, the Article 9(2)
  retention, the Annex II 3.4 security labels, and the record written as a
  BALP `AuditEvent`. Its `balp` feature now builds on `ihe-atna` in place of
  `ihe-iti`, and `BalpSink::new` and `balp::exchange` name their URL
  parameter `base`. A product that used `ehds-logging` 0.0.26 pins
  `ehds-logging = "=0.1.0"`; the API is otherwise unchanged (#4).
- The repository setup: the design of record (`docs/architecture.md`), the
  pin matrix, the vendored ITI-20 page and RESTful ATNA supplement, the BALP
  package and pages, the EHDS Regulation with the acts and guidelines
  `ehds-logging` cites, the HL7 Europe and MyHealth@EU packages, CI with a single `conclusion` check, the vendored
  specification guard, CodeQL, Scorecard, Dependabot, and the release lane
  with crates.io Trusted Publishing.

[Unreleased]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.50.1...HEAD
[0.50.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.50.0...v0.50.1
[0.50.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.49.0...v0.50.0
[0.49.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.48.4...v0.49.0
[0.48.4]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.48.3...v0.48.4
[0.48.3]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.48.2...v0.48.3
[0.48.2]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.48.1...v0.48.2
[0.48.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.48.0...v0.48.1
[0.48.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.47.0...v0.48.0
[0.47.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.46.0...v0.47.0
[0.46.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.45.0...v0.46.0
[0.45.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.44.1...v0.45.0
[0.44.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.44.0...v0.44.1
[0.44.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.43.0...v0.44.0
[0.43.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.42.0...v0.43.0
[0.42.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.41.1...v0.42.0
[0.41.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.41.0...v0.41.1
[0.41.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.40.1...v0.41.0
[0.40.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.40.0...v0.40.1
[0.40.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.39.0...v0.40.0
[0.39.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.38.1...v0.39.0
[0.38.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.38.0...v0.38.1
[0.38.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.37.0...v0.38.0
[0.37.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.35.0...v0.37.0
[0.35.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.34.0...v0.35.0
[0.34.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.33.0...v0.34.0
[0.33.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.32.0...v0.33.0
[0.32.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.31.0...v0.32.0
[0.31.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.30.0...v0.31.0
[0.30.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.29.0...v0.30.0
[0.29.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.28.0...v0.29.0
[0.28.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.27.0...v0.28.0
[0.27.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.26.0...v0.27.0
[0.26.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.25.0...v0.26.0
[0.25.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.24.3...v0.25.0
[0.24.3]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.24.2...v0.24.3
[0.24.2]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.24.1...v0.24.2
[0.24.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.24.0...v0.24.1
[0.24.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.23.0...v0.24.0
[0.23.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.22.0...v0.23.0
[0.22.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.21.0...v0.22.0
[0.21.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.18.1...v0.19.0
[0.18.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.18.0...v0.18.1
[0.18.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.11.1...v0.12.0
[0.11.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.11.0...v0.11.1
[0.11.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.10.1...v0.11.0
[0.10.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.9.1...v0.10.0
[0.9.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.7.1...v0.8.0
[0.7.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.5.2...v0.6.0
[0.5.2]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.3.3...v0.4.0
[0.3.3]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.15...v0.3.0
[0.2.15]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.14...v0.2.15
[0.2.14]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.13...v0.2.14
[0.2.13]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.12...v0.2.13
[0.2.12]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.11...v0.2.12
[0.2.11]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.10...v0.2.11
[0.2.10]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.9...v0.2.10
[0.2.9]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.8...v0.2.9
[0.2.8]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.7...v0.2.8
[0.2.7]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.6...v0.2.7
[0.2.6]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.5...v0.2.6
[0.2.5]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.4...v0.2.5
[0.2.4]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.3...v0.2.4
[0.2.3]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/FerroHEALTH/FerroAUDIT/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/FerroHEALTH/FerroAUDIT/releases/tag/v0.1.0
