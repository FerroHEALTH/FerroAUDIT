<!-- SPDX-FileCopyrightText: Cadasto B.V. -->
<!-- SPDX-License-Identifier: BUSL-1.1 -->

# Architecture

FerroAUDIT is the shared audit library of the FerroHEALTH products. It
publishes two crates on one version line: `ihe-atna`, through which every
product sends its audit trail (FerroFED's mandatory access log, FerroEHR's
FHIR audit feed and FerroPIX's Manager-side BALP records), and
`ehds-logging`, the logging software component of an EHR system under the
European Health Data Space Regulation, whose access record travels as a BALP
`AuditEvent` through `ihe-atna`. `ihe-atna` carries the whole audit trail,
sending, forwarding and retrieving, and each product keeps its own audit
store (owner decision 2026-10-25). It is the owner's decision of
2026-10-20 (FerroHEALTH/FerroFED#367), and this document is the design of
record. No product implements audit, or the EHDS access record, again.

The code was written in FerroFED: `ihe-atna` in the `ihe-iti` crate behind
its `atna` and `balp` features, `ehds-logging` as its own crate at 0.0.26.
Both moved here with their tests. Every
decision below names its ground in a vendored specification (`docs/specs/`,
pinned in `docs/VERSIONS.md`), and where no specification governs a decision
the text says so: "no specification governs this: our own design".

Citation style: `ITI TF-2 §3.20.4.1.1` is the section of
`docs/specs/ihe-atna/Volume2/ITI-20.html`; `RESTful ATNA §3.20.4.2` is the
section of `docs/specs/ihe-atna/IHE_ITI_Suppl_RESTful-ATNA.pdf`; `BALP
§3:5.7.5.4` is the section of the BALP 1.1.4 pages under
`docs/specs/ihe-balp-pages/`, and a pattern such as `IHE.BasicAudit.Read` is
its StructureDefinition under `docs/specs/ihe-balp/package/`.

## 0. The picture

```mermaid
flowchart TB
    product["product (an IHE actor, a FHIR server, a gateway)"]
    product --> message["atna::message::AuditMessage"]
    message --> sender["atna::syslog::Sender (RFC 5424 + RFC 5425 frame)"]
    product --> exchange["balp::Exchange"]
    exchange --> event["AuditEvent (FHIR R4 JSON)"]
    sender --> submit["atna::forwarder::Forwarder::submit"]
    event --> submit
    submit --> spool["atna::spool::Spool (store first)"]
    spool --> run["Forwarder::run (oldest first)"]
    run --> repository["atna::repository::Repository<br/>syslog over TLS (RFC 5425)"]
    run --> feed["atna::feed::FeedRepository<br/>FHIR create of AuditEvent"]
    repository --> arr["Audit Record Repository"]
    feed --> arr
```

## 1. The role: the sending half of ITI-20

The crate is the Secure Node and Secure Application side of the ATNA profile:
it builds an audit record and delivers it to an Audit Record Repository with
Record Audit Event, ITI-20 (ITI TF-2 §3.20). It speaks both forms ITI-20
defines: the DICOM audit message over syslog (ITI TF-2 §3.20.4.1) and, with
the ATX: FHIR Feed Option the RESTful ATNA supplement adds, a FHIR
`AuditEvent` posted as a `create` (RESTful ATNA §3.20.4.2).

The receiving side is the feature `arr` (§4.5): the Audit Record
Repository with the Retrieve Audit Message Option, which a product mounts
over its own audit store (owner decision 2026-10-25); no separate product
builds it.

## 2. Pinned versions

| Item | Pin | Corpus | Ground |
|---|---|---|---|
| IHE ITI-20 | ITI TF-2 §3.20, Revision 20.2 Final Text | `docs/specs/ihe-atna/` | the published Technical Framework at the time of the move |
| RESTful ATNA | Rev. 3.6 Trial Implementation | `docs/specs/ihe-atna/` | the supplement that defines the ATX: FHIR Feed Option |
| BALP | 1.1.4, package `ihe.iti.balp` | `docs/specs/ihe-balp/`, `docs/specs/ihe-balp-pages/` | the version the PIXm, PDQm, mCSD and PMIR audit profiles build on |
| FHIR | R4 (4.0.1) | none: the `fhir-types` crate's `r4` module | BALP 1.1.4 declares FHIR 4.0.1 |
| EHDS Regulation | Regulation (EU) 2025/327 as published, with Implementing Regulations (EU) 2026/2083 and 2026/2099, the eHealth Network Patient Summary and General Guidelines, and Commission Decision 2011/833/EU | `docs/specs/eu-ehds/` | the law `ehds-logging` implements, with the acts on MyHealth@EU (2026/2083) and on cross-border identification and authentication (2026/2099) it cites, and the Decision that gives their reuse terms; no consolidated text exists |
| GDPR | Regulation (EU) 2016/679 with its English corrigendum of 2018 | `docs/specs/eu-gdpr/` | the legal ground and the record of processing the access record cites |
| Dutch acts | the Wabvpz (BWBR0023864, consolidation of 2025-07-05) and the UAVG (BWBR0040940, consolidation of 2026-09-01) | `docs/specs/nl-law/` | the consent condition (Wabvpz Art. 15a) and the Dutch legal ground (UAVG Art. 30(3)(a)) of the access record, at the consolidations FerroEHR pins |
| Article 14(1) category codes | `hl7.fhir.eu.health-data-api` 1.0.0-ballot | `docs/specs/eu-hl7-health-data-api/` | the code system HL7 Europe publishes for the six priority categories |
| HL7 Europe Imaging Report | `hl7.fhir.eu.imaging` 1.0.0-ballot | `docs/specs/eu-hl7-imaging/` | its Composition and DiagnosticReport profiles require the priority category code `Medical-Imaging`, which the tests hold the categories to |
| HL7 Europe Hospital Discharge Report | `hl7.fhir.eu.hdr` 0.1.0-ballot | `docs/specs/eu-hl7-hdr/` | the discharge report guide, which carries no priority category code |
| MyHealth@EU Master Value Sets Catalogue | `myhealth.eu.fhir.mvc-package` 9.1.0 | `docs/specs/ehdsi-mvc/` | its document type value sets code each MyHealth@EU service by LOINC, with no category code system |
| eHDSI specifications | the Audit Trail Profile 10.1.0, the SAML Profile 10.0.0, Section I Security Policies 10.0.0, the NCPeH Architecture and Components Specifications 10.0.0 and the OpenNCP Implementation 10.0.0 | `docs/specs/ehdsi-specifications/` | the versions the owner supplied, the first three the ones FerroFED pins; they fix the eHDSI fields of a relayed access, their DICOM rendering and the Section I SR 5 rule |
| DICOM PS3.15 | 2026c | `docs/specs/dicom-ps3-15/` | the release current when the optional message elements and the code tables were added; pinned by sha256 and read locally, since NEMA grants no licence to redistribute it |
| Syslog and audit RFCs | RFC 3881, RFC 5424, RFC 5425, RFC 5426, RFC 6750 | `docs/specs/ietf-syslog/` | the RFCs ITI TF-2 §3.20.3 references, the RFC 3881 codes the IHE tables write, and the bearer token usage the Feed's credentials follow |
| OAuth RFCs | RFC 8693 | `docs/specs/ietf-oauth/` | the token exchange whose nested actors (§4.1) the access record's actor chain records |
| openEHR BASE | commit `707b8ac28cea1ccc4410f8e930665d473475350f`, BASE Release 1.3.0 (unreleased) | `docs/specs/openehr-base/` | the commit FerroEHR vendors, whose identification package fixes the case rule and the `ARCHETYPE_ID` grammar |

Most corpora carry the pins FerroFED vendored them at, re-fetched here by
the same scripts, so the two trees hold the same bytes; the GDPR, the Dutch
acts and RFC 8693 are pinned here. `scripts/checks/versions.sh` holds this
table to `docs/VERSIONS.md`: every item of its specification table is a row
here, the corpora named on both sides are the same, and each act number,
version, package, RFC, commit and BWB id a corpus row pins appears in the
row here that names its corpus.

## 3. The `atna` feature

### 3.1 The audit message

`atna::message::AuditMessage` is the DICOM PS3.15 Annex A.5 `AuditMessage`
an ITI-20 syslog message carries (ITI TF-2 §3.20.4.1.2, §3.20.7): the event
identification, the active participants, the audit source and the
participant objects. A participant object's id, query and detail values may
name a patient, so they are held as secrets, and the written XML (UTF-8, no
byte order mark) is a secret too. The optional elements PS3.15 A.5.1 defines
and the IHE tables leave not specialized, `EventOutcomeDescription`,
`AuditSourceTypeCode` and `ParticipantObjectDataLifeCycle`, are written when
the caller gives them, in the schema's order, with the `PurposeOfUse` ITI TF-2
§3.20.7.1.2 adds after them and a participant object's
`ParticipantObjectName` in place of a query. Every attribute and text value
is written through `escape::untrusted`, which writes each control,
bidirectional formatting and line separator character as its code point
(`\u{202e}`); a detail value and a query stay base64 of the value as given,
as PS3.15 A.5.1.1 has a `ValuePair` captured "without modification". The
BALP writer escapes every string of the `AuditEvent` the same way. No
specification governs the escape form: our own design. `atna::codes` holds the DICOM
codes of the A.5.3 message tables and the RFC 3881 §5.5.4 participant object
id types as `(code, codeSystemName, originalText)` triples.

### 3.2 The syslog message

`atna::syslog::Sender` writes the RFC 5424 message with the header fields
ITI TF-2 §3.20.4.1.2 fixes: PRI `<85>` (facility 10, severity 5), MSGID
`IHE+RFC-3881`, no STRUCTURED-DATA, and the audit message as MSG. It frames
the message for the wire as RFC 5425 §4.3 octet counting.

### 3.3 The repository connection

`atna::repository::Repository` reaches a repository at `tls://host[:port]`
(port 6514 by default) over the rustls `ClientConfig` its caller hands it
(ITI TF-2 §3.20.4.1.2.1.1 requires TLS and recommends 1.2). The caller builds
it with `ferrohealth-server`'s `TlsClient` from the family's outbound TLS
keys, so the trust roots and the client certificate for the mutual TLS of a
Secure Node are the product's, read once for all its outbound calls; a rustls
configuration speaks TLS 1.2 or 1.3 alone (#173). Plain TCP
exists only through `Repository::unencrypted_for_development`: an audit
message names a patient. `Timeouts` bounds the connect, the TLS handshake and
each write and flush.

### 3.4 The spool

ITI TF-2 §3.20.4.1.1 has a sender that cannot reach its repository store the
record and send it when it can. `atna::spool::Spool` is that store, bounded
by messages and bytes (`Bounds`), the queued writes counted with the stored
ones. A message past a bound is refused at once, so the caller can fail the
exchange it audits; nothing is dropped silently. Storing one message is
bounded in time (`Bounds::write_timeout`): a late write is refused as
`SpoolError::Late`, runs on, and the message it stores is delivered like any
other. A caller that refuses its exchange when its records are late fills its
reservation with `Reservation::push_or_withdraw`: each message with the
record of its refusal (#258, #260). The messages are queued together under
one lock, and a write drains the queue under the same lock, so they are
written in one batch. At the bound, messages still queued are all withdrawn
and each refusal takes its message's place in the queue, answered as
`SpoolError::Withdrawn`, so the exchange is recorded as refused; a batch
already being written is waited for, and the caller answers what the write
did. The trail and the client then agree. No specification governs the
timing: our own design.

On disk one writer thread owns the active segment, `<first>.open`, named by
the sequence number of its first message, each message framed by its length
and its CRC-32. The messages that queue while one flush runs are appended as
the next batch with one flush of the segment, and each caller is answered
once its batch is durable, so batching follows the load and adds no wait at
a low rate (#201, #264). A segment that reaches 4,096 messages or 8 MiB is
sealed: an index of its frames is written and flushed beside it, then the
segment is renamed `<first>.seg`. An open reads the indexes and only the one
active segment a crash left, which it seals, so a backlog of a million
records opens in seconds (#263); an append the crash cut short was never
acknowledged and is cut off, and a complete frame whose CRC fails goes to
the quarantine. A sidecar counts each segment's messages delivered, so a
crash sends again what it had not counted. When the spool is dropped the
writer writes what is still queued before it ends. On
Unix the directory must be private to its owner and every file is created
readable by its owner alone. A message that cannot be read, or that is not of
the spool's content, moves to `quarantine/` when the drain reaches it, logged
by sequence number and never by content. A file the spool did not write
refuses `Spool::open`, naming the file. The bounds and the layout are our own
design: no specification governs them.

### 3.5 The forwarder

`atna::forwarder::Forwarder::submit` writes to the spool and never waits on
the network, so a slow repository never holds an exchange. `Forwarder::run`
delivers oldest first: to a syslog repository over one kept connection, to a
FHIR Feed repository one `create` per record. A transport failure drops the
connection and retries with a jittered exponential backoff. `Forwarder::status`
reports the depth, the quarantine, the deliveries and the retries.

The backoff follows an `atna::retry::Retry` policy: the caller's for a
syslog repository, and for a FHIR Feed one attempt a round with the
repository's `between_rounds` (§4.3). A sender stores a record it cannot deliver and sends it once it can
(ITI TF-2 §3.20.4.1.1), so the policy never gives a record up. Delivery runs
in rounds:

- `initial_backoff` is the first wait of a round, and each wait after it
  doubles up to `max_backoff`.
- `max_attempts` is the number of failed attempts in one round. After the
  last of them the forwarder waits `max_backoff` and starts the next round
  from `initial_backoff`.
- A delivery that succeeds starts a fresh round.

A constructor that takes only the longest wait starts at 250 ms and never
ends a round. No specification governs the backoff: our own design.

A FHIR Feed repository that answers `503` (RFC 9110 §15.6.4) or `429`
(RFC 6585 §4) with `Retry-After` names the wait itself (RFC 9110
§10.2.3), as a number of seconds or an HTTP-date in any of its three forms
(§5.6.7). The forwarder waits that long, unjittered so it never asks
sooner than the repository named, and at most `max_backoff`, so a
repository cannot stall the trail past the operator's bound. The failure
still counts toward the round. A field that is absent, unreadable or names
no wait to come, and a `Retry-After` on any other status, leave the own
backoff in place. The record stays at the head of the spool through the
wait, so nothing is dropped or reordered. The repository's syslog-to-store forwarder
(feature `arr`) waits the `retry_after` an unavailable store names in the
same way (#367).

The forwarder delivers from any `Outbox`: the spool is one, and a product
that keeps its records in its own durable store, such as a database table,
implements the trait and gets the same delivery, backoff and quarantine
(ITI TF-2 §3.20.4.1.1 leaves where a record is stored to the sender). The
forwarder tells the `Outbox` why each delivery attempt failed, as a `Failure`
class with no text and no record content, so a product can show its operator
that a certificate is not trusted apart from a host that is down (no
specification governs that report: our own design). The spool's events log under the target `ihe_atna::atna::spool` and the
forwarder's under `ihe_atna::atna::forwarder`, both constants of
`atna::targets` that never follow the module layout. No specification
governs the targets: our own design.

## 4. The `balp` feature

### 4.1 The exchange and the record

PIXm, PDQm, mCSD and PMIR define the audit record of each transaction as an
`AuditEvent` profile built on a BALP pattern. An audited client hands its
recorder one `balp::Exchange` per transaction: what the audit profile fixes
(`EventKind`), the outcome, the other party (`Peer`, `Direction`), whom the
exchange was made for (`user::OnBehalfOf`), and the entities it concerned.
`Exchange::audit_event` writes the `AuditEvent` with the `Observer` that
records it. Each coding a pattern fixes is a public constant (`REST`,
`SOURCE_ROLE`, `READ`, `QUERY_ROLE` and the others).

A user's purposes of use are written at the `agent:user` `purposeOfUse`
(BALP 1.1.4) and at `purposeOfEvent`, which RESTful ATNA Table
3.20.4.2.2.1-1 maps to the DICOM `PurposeOfUse` ITI TF-2 §3.20.7.1.2 asks
for. The reason a user gives for an access in their own words is the
`text` of each `CodeableConcept` (FHIR R4 datatypes §2.24.0.11) and the
`originalText` of the DICOM `PurposeOfUse` (DICOM PS3.15 A.5.3), and the
repository reads that `originalText` back as the `text` over ITI-81.

A `Coded` holds fixed or run-time text, so a subtype known only when the
exchange is made, such as an operation id, follows the pattern's codes:
every RESTful pattern slices `subtype` openly. The record writes the
major-failure outcome `12` (FHIR R4 `audit-event-outcome`), `outcomeDesc`
and the observer's `source.type` (FHIR R4 `security-source-type`, which
RESTful ATNA Table 3.20.4.2.2.1-1 maps to `AuditSourceTypeCode`) when given,
and the identity of the user's token (`user::AccessToken`) at
`agent[user].policy` (BALP §3:5.7.4.3, §3:5.7.5.4). When the token is the
user's one policy, the record claims a token-use pattern beside its event
pattern: `IHE.BasicAudit.OAUTHaccessTokenUse.Comprehensive` for a JWT whose
`client_id` names an Application agent, `.Minimal` for any other JWT,
`.Opaque` for an opaque token kept by its last 32 characters (§3:5.7.5.1),
and `SAMLaccessTokenUse.Comprehensive` or `.Minimal` for a SAML assertion,
Comprehensive when the record keeps attributes beyond the Minimal ones and
names the organisation by its name. The Minimal, Opaque and SAML patterns
type the user agent `UserOauthAgent` or `UserSamlAgent`, so its `type`
carries that coding after `IRCP` and fills both the event pattern's
`agent:user` and the token pattern's user slice, as BALP's
`AuditEvent-ex-auditPoke-SAML-Min` example writes it. The organisation a
user acts for is `agent[userorg]` (§3:5.7.4.3, §3:5.7.5.4), typed `PROV` as
the AuthZconsent and SAML Comprehensive patterns fix it.

`balp::pattern` holds the event patterns beside the RESTful ones: the
consent decision (`IHE.BasicAudit.AuthZconsent`, §3:5.7.6), whose deciding
service is `Direction::Decided` and written with no network, the privacy
disclosure at its source and its recipient (§3:5.7.7), and the IUA Get
Access Token (`IHE.IUA.71`), whose one entity is the token request, since
the profile caps `entity` at one. The recording
system's own agent is addressed by URL, host or IP (`network-type` `5`,
`1`, `2`). A patient identifier's namespace is `Identifier.system` only
when it is a URI; any other namespace is a `namespace` detail of the
patient entity. `Exchange::audit_event_resource` gives the record as the
typed FHIR R4 `AuditEvent`, every string already escaped, behind a
redacting type; its bytes (`Exchange::audit_event`) and its JSON value
(`Exchange::audit_event_value`, for a store that keeps JSON) are written
from it, so a repository that serves the record typed, as an ITI-81
searchset does, never reads the written record back. The escape is applied
to each value as the resource is built (no specification governs where the
escape runs: our own design).

`balp::recording` bounds the record of an audited exchange by the
exchange's own timeout: a record not accepted in time fails a successful
exchange with `Late`, while the recorder goes on storing it. No
specification governs the bound: our own design.

### 4.2 The recorder

`balp::AuditRecorder` is a deployment's route to its repository. It is
awaited once per transaction, before the answer is returned, and it may
`reserve` a place before the exchange is made, so an exchange whose record
could not be taken is refused before it reaches the other party. The audit
record is part of the transaction: an exchange the recorder cannot accept
fails, and its answer is never used. No specification governs this: our own
design, the one ITI TF-2 §3.20.4.1.1 implies by asking a sender to keep every
record.

### 4.3 The FHIR Feed

`atna::feed::FeedRepository::send` posts one stored record to
`[base]/AuditEvent` as FHIR JSON (RESTful ATNA §3.20.4.2). A `2xx` is
success (§3.20.4.3.2). §3.20.4.3.3 leaves a failure to the client: a `4xx`
other than `401`, `408` and `429` is `FeedError::Rejected` and the forwarder
quarantines the record; a `401` is `FeedError::Unauthorized`, the
credential's fault and never the record's, and is retried; every other
failure is `FeedError::Unavailable` and is retried.

The repository is reached through the caller's `atna::feed::FeedClient`
(feature `feed`), a trait with one method that posts a prepared request
(the URL, the media type and the body) and returns the status. The
product writes it over its own outbound client, `ferrohealth-smart`'s
`OutboundClient` in the FerroHEALTH products, so the client owns the TLS,
the timeouts, no redirects, the authorization (HTTP Basic, or a client
credentials token renewed once on a `401`, RFC 6750 §3.1, with a `DPoP`
proof for a bound token) and the tries of one round. One
`FeedRepository::send` is one round, and the forwarder waits the
repository's `between_rounds` before the next, so the rounds of §3.5 hold.
`FeedRepository::new` takes `https` alone; `FeedRepository::cleartext`
reaches `http` for an operator who accepts that records cross the network in
clear text. No error the crate raises carries the record, the credential or
the answer body, and the client's errors are held to the same rule.

The seam is the owner's decision of 2026-11-17 (FerroHEALTH/FerroAUDIT#246),
and no specification governs it: our own design. The audit library depends
on no auth library, so a product's SMART crate and the audit crate move on
their own release lines. Before it, the feed took `ferrohealth-smart`'s
`OutboundClient` (FerroHEALTH/FerroAUDIT#197), which tied every product to
the copy of that crate `ihe-atna` was built on.

### 4.4 The retrieval (feature `retrieve`)

Retrieve ATNA Audit Event [ITI-81] is the read side of a repository: an
HTTP `GET` that is a FHIR R4 search on `AuditEvent` (RESTful ATNA
§3.81.4.1.2). `retrieve::Query::parse` reads its query string and nothing
else; the store, the query over it and the decision who may read which
records stay the repository's (§3.81.4.1.3, ITI TF-1 §9.4).

- **The parameters.** At least one `date` is required (§3.81.4.1.2.1), and a
  query without one is refused, which §3.81.4.2.2 lets a repository answer
  with a `400`. The other parameters are the four token parameters
  §3.81.4.1.2.2 adds (`agent.identifier`, `patient.identifier`,
  `entity.identifier`, `source.identifier`) and the FHIR R4 `AuditEvent`
  search parameters, each typed by the registry `fhir-types` generates from
  the R4 core package, which covers the rest of §3.81.4.1.2.2 (`address`,
  `entity-type`, `entity-role`, `type`, `subtype`, `outcome`). Repeated
  parameters combine with AND, values with OR (§3.81.4.1.2.2). Any other
  parameter, `_sort` and `_include` among them, is ignored and named
  (§3.81.4.1.3). `_count` is FHIR R4 Search §3.1.1.5.3; `_offset` is the
  page offset, which no specification governs: our own design, since FHIR
  leaves the paging link to the server. A modifier on a supported parameter
  is refused, as FHIR R4 Search §3.1.1.4.4 has a server do.
- **The values.** The query string is percent-decoded as RFC 3986 §2.1
  says (§3.81.4.1.2.2), so `+` stays a plus. Every value is then read by
  the family's FHIR search grammar, FerroBRIDGE's `fhir-search` crate, the
  one copy the FerroHEALTH FHIR servers share (#174): `\` escapes follow
  FHIR R4 Search §3.1.1.4.19, tokens the four forms of §3.1.1.4.10, and a
  date any precision of §3.1.1.4.7, a time with or without its seconds and
  offset.
- **The dates.** `recorded` is an instant, a point (§3.1.1.4.7), so each
  prefix of §3.1.1.4.5 becomes an interval around the range the value's
  precision implies: `eq` within it, `ne` outside it, `ge` from its start,
  `le` until its end, `gt` and `sa` from its end, `lt` and `eb` until its
  start. A value without an offset, a date or a time, is read in the time
  zone the repository names, as §3.1.1.4.7 has a server assume its local
  zone. A range that runs past the last instant matches nothing after it. `ap` is refused:
  FHIR leaves its approximation to the server, and the crate chooses none.
- **The answer.** `bundle::searchset` writes the `searchset` Bundle of
  §3.81.4.2.2.2 with `total`, the `self` link and an optional `next` link,
  each entry in `search.mode` `match`; `bundle::refusal` the
  `OperationOutcome` with the human-readable description §3.81.4.2.2 asks
  for. Both are `fhir_types::r4` resources, never hand-built JSON. The
  retrieval needs no transport of its own: the feature takes `fhir-types`,
  `fhir-search`, `jiff` and `percent-encoding`, and neither an HTTP client
  nor a runtime.

### 4.5 The Audit Record Repository (feature `arr`)

The repository actor of ATNA with the Retrieve Audit Message Option (ITI
TF-1 §9.2.3) and both transports of ITI-20, as a crate a product mounts.
The product supplies the store, `arr::AuditStore`, with `keep` and
`search`; its HTTP server and TLS configuration stay its own. It is the
testable form Xt-EHR D8.2 §5.1.11 (2026-05-19) gives the log-Review
requirement, which rests on Regulation (EU) 2025/327 Annex II 3.3; D8.2 is
a Joint Action deliverable, not adopted text.

- **Syslog (ITI TF-2 §3.20.4.1).** `arr::syslog::serve` accepts RFC 5425
  TLS connections and reads octet-counted frames, each checked as an RFC
  5424 message with a `MSG`. RFC 5425 has no acknowledgement, so a frame
  the repository loses after reading it is lost for good: each frame is
  stored in the repository's spool before the next is read, and while the
  spool is full the reading stops, so the sender's writes wait and its own
  spool keeps its records. `Forwarder::into_store` delivers each stored
  frame oldest first into the store, retries an unavailable store, and
  quarantines a frame the mapping cannot carry or the store refuses.
- **The mapping (RESTful ATNA Table 3.81.4.2.2.1-1).** `arr::dicom` reads a
  DICOM audit message into the `AuditEvent` the table gives, every element
  it maps carried; a `RoleIDCode` FHIR R4 lists as an agent type (DCM
  110150 to 110155) is `agent.type`, any other `agent.role` (Note 1). An
  element the table does not map refuses the message by name, so it is
  quarantined whole. A `codeSystemName` that is neither `DCM`, `IHE
  Transactions` nor a URI writes no system, and `ParticipantObjectDescription`
  is kept as `entity.description`: no specification governs either, our
  own design.
- **FHIR Feed (§3.20.4.2 to §3.20.4.5).** `arr::feed::receive` takes a
  `create` or a `batch` Bundle in JSON or XML (Appendix Z.6), and answers a
  record `201` once the store kept it, `503` while the store cannot, which
  the sender retries, and `422` when the store refuses it. A batch answers
  each entry in a `batch-response`. A `503` carries the wait the store
  names in `StoreError::Unavailable`, which the product's server writes as
  `Retry-After` in whole seconds rounded up (RFC 9110 §10.2.3, §15.6.4); a
  store that names no wait sends no field, and the ITI-81 `503` does the
  same.
- **ITI-81 (§3.81.4).** `arr::search::retrieve` reads the query with
  `retrieve::Query`, asks the store for the page, keeps the "Audit Log
  Used" record of §3.81.5.1 and only then returns the `searchset`, so no
  answer leaves unrecorded; a store that cannot keep that record refuses
  the retrieval with a `503`. `arr::search::matches` evaluates every
  parameter of §3.81.4.1.2 against the element it names, `patient.identifier`
  only on an agent or entity that is the patient, and the other R4
  `AuditEvent` parameters by their type, for a store that filters in
  memory or checks its own index against it.

## 5. Whom an exchange is made for

`user::OnBehalfOf` is a `User`, as a verified OAuth 2.0 access token names
them (`iss`, `sub`, `client_id`, `aud`, the token, purposes of use, and the
optional organisation with its name, alternative id, name, provider identifier, person
id (`otherId` typed `PRN`), roles and assurance level, BALP §3:5.7.5.4), a `User::local` authenticated otherwise,
with no issuer and no client, whose record writes neither, or `System`. The module compiles with no feature,
since the identity profiles that audit name the user in their own records
too (the ITI-55 Human Requestor, ITI TF-2 §3.55.5.1.1).

## 6. Redaction

A record names a patient toward its repository and nowhere else. No `Debug`
of a message, an exchange, a user or a written record shows an identifier, a
patient reference, the search that carries them or a user's values; a URL
that may carry a credential shows through `RedactedUrl` with its userinfo
and query replaced. No log line carries a message's content. `redact` and
`fhir_base` are public, so a product that logs a URL or joins a FHIR base
uses the same rule. No specification governs this: our own design.

## 7. Features and boundaries

| Feature | Compiles | Adds |
|---|---|---|
| none | `user` | nothing outside `std` |
| `atna` | `message`, `codes`, `syslog`, `repository`, `spool`, `forwarder`, `retry` | XML, timestamps, base64, rustls, tokio, tracing |
| `recording` | `balp::recording` alone | tokio, thiserror |
| `redact` | `redact::RedactedUrl`, `fhir_base` | url |
| `retry-after` | `retry_after` | `http` (the header map), timestamps |
| `balp` | `syslog`, `spool`, `balp` | `fhir-types` (`r4-resources`), serde_json, timestamps, base64, tokio, tracing |
| `retrieve` | `retrieve` | `fhir-types` (`r4-resources`), `fhir-search`, timestamps, percent-encoding |
| `feed` | `balp`, `feed`, `forwarder`, `retry` and `retry_after` | `http` (the status type); no HTTP client |
| `arr` | `atna`, `balp`, `retrieve` and `arr` | `http` (the status type); no HTTP server |

`tests/it/features.rs` holds the boundary: `atna` compiles no FHIR model and
no HTTP client; `balp` compiles no HTTP client, no TLS stack and takes no XML
writer of its own (the owner's decision of 2026-10-20; `fhir-types` takes
`quick-xml` for its XML form); and no feature compiles an HTTP client or an
auth library. The crate depends on no product.

## 8. The `ehds-logging` crate

Regulation (EU) 2025/327 asks an EHR system that gives access to personal
electronic health data to record every access: who accessed the data, which
natural person, the categories of the data, when, and where it came from
(Annex II 3.2). `ehds-logging` is that record and what classifies it:

- `record`: the `AccessRecord`, with the data subject and the purpose of use
  beside the five points of Annex II 3.2.
- `category`: the six priority categories of Article 14(1), coded with HL7
  Europe's `EEHRxFDocumentPriorityCategoryCS`, and the national categories a
  deployment declares.
- `map` and `classify`: a deployment's map from openEHR template and
  archetype ids to categories, and the classification of one access by the
  model ids of what it reached. An access the map cannot classify is marked
  unclassified with its evidence; it is never refused for it.
- `regulatory`: the legal basis of an access (the GDPR Art 6(1) point and
  the Art 9(2) condition) and its controllers and processors, which Xt-EHR
  D5.2 §7.2.7 asks logging metadata to capture: declared by the deployment,
  overridden per access, and written as details of the categories entity.
- `retention`: how long a record is kept, never under the three years of
  Article 9(2). `label`: the security labels per category and origin
  (Annex II 3.4). `emergency`: the purposes of use that assert an access in
  the vital interests of the data subject (Article 11(5)), matched by
  system and code alone, so the reason an accessor states never changes
  the mark.
  `transformation`: the record of a semantic transformation an access
  applied (eHealth Network General Guidelines Release 3.1 Article 6(3)).
- `sink`: where records go; `balp` (feature `balp`): the record written as a
  BALP `AuditEvent` through `ihe-atna`'s `balp` feature, and the sink over an
  `ihe-atna` `AuditRecorder`. `detail`, with no feature: the names of the
  entities and `detail` entries both renderings write, and the entries of
  the accessor and relayed entities with each value's form, which `balp`
  writes from, so a product that writes its own DICOM message names and
  formats the binding and relayed members without the `balp` feature (no
  specification governs where the names live: our own design).
- `schema` (feature `schema`): `schemars::JsonSchema` on `map::Declared`, the
  value a product's category map configuration holds, so the product can
  generate its configuration reference from its types (no specification
  governs a configuration value's schema: our own design).
- `withheld`: the person's own access trail under a hold. Article 3(3) lets
  a Member State delay a person's access to their data until a health
  professional can explain it, and Article 9 gives the person the record of
  every access, naming which data were accessed (Article 9(2)(c)), which
  would tell them a held result exists. The product that holds a resource
  sets the hold (`Holds::hold`, a "withheld from the person until" time) and
  lifts it (`Holds::release`, the release event); the person-facing read
  (`Holds::shows`, `Holds::trail` with `Reader::Person`) leaves out every
  record that names the resource, by its request, a version a write left or
  a version the access reached, until the hold is released or expires, and
  then shows it unchanged with its original time. A hold on an openEHR
  versioned object covers each `OBJECT_VERSION_ID` under it. A record whose
  versions the map's evidence limit cut waits until no hold of the register
  is in force. Professional and supervisory reads are unchanged. No record is
  altered or stored here: the product keeps its holds and its records and
  builds the register for one person's read. No specification governs how
  the hold reaches the trail: our own design, by the owner's ruling of
  2026-10-31.
- `witness` (feature `witness`): a recording system's access-log
  checkpoints, held outside it (#238). FerroEHR seals its access log in
  signed `ACCESS_LOG_CHECKPOINT`s, its draft class that `openehr-rm`
  generates behind `draft`. A removal of the newest records together with
  their checkpoints shows only against a checkpoint held where the writer
  cannot alter it. `Witness::deposit` parses one checkpoint as the JSON
  FerroEHR publishes and checks its invariants. It admits the depositor
  only for a `system_id` the product's `Depositors` allow, and holds the
  checkpoint through the product's insert-only `CheckpointStore` with the
  depositor, the bytes as received and the witness's own receipt time
  (UTC). The same checkpoint again is already held. A different one at a
  held `(system_id, sequence)` is a contradiction: it is refused, and the
  held one stays. Every refusal is recorded through the store, the
  contradicting bytes with it. `Witness::fetch` pages one system's held
  checkpoints in sequence order for a verifier. The witness does not check
  the proof: a held checkpoint says it was received from that depositor at
  that time, which is not a verified signature. A product may add a
  `ProofCheck`. The evidence of time is only as good as the deployment's
  clock synchronisation. Regulation (EU) 2025/327 names no integrity
  measure for the log, and GDPR Art 32(1)(b) is the legal ground. No
  specification governs a checkpoint witness, its admission, its
  contradiction rule, its receipt time or its HTTP surface: our own design,
  by the coordinator's decisions of 2026-12-03 on #238. `witness::http`
  answers the deposit and the fetch as the product's server writes them,
  with no HTTP server linked:
  - deposit: `201` held, `200` already held, `409` for a contradiction
    with the held checkpoint, `400`, `403` and `422` for the other
    refusals, and `503` while the store cannot answer;
  - fetch: a page by `system_id`, `from` and `_count`, at most 1000;
  - each refusal as RFC 9457 problem details, and a `503` with the wait
    the store's `StoreError` names as `Retry-After` (RFC 9110 §10.2.3).
  The client half lives beside it: `PATH`, `deposit_path` and `fetch_path`
  build a request, and `read_deposit` and `read_page` read the answer into
  the server's own `HeldCheckpoint`, `Page` and `Problem`, so a depositor
  such as FerroEHR's publisher keeps no copy of the wire.

The crate depends on no interoperability component and on nothing of the
system that builds the records, so the logging component stays independent
of the interoperability component (Article 2(2)(n), (o)); its own
`tests/it/features.rs` holds that with each feature on.

The map compares keys exactly, or, declared with `Matching::OpenEhr`, as
openEHR BASE 1.3.0 compares composite identifiers: case-insensitively and
case-preserving, so the evidence keeps each id as the access named it.
Archetype keys follow the `ARCHETYPE_ID` grammar of the same specification,
the legacy form with a major version from `0` and the namespaced ADL 2 form,
read as FerroEHR's `openehr-base` reads it (a test holds the two to one
answer),
and a declaration reports every defect at once. A root object of a resource
kind that holds no data of any category (`EHR`, `EHR_STATUS`, `FOLDER` and
the others) adds "no category" with its kind beside the categories of the
content around it, on the basis `resource-kind`. A map can bound each
evidence set of a classification, keeping the true count beside it.

The accessor's issuer, client and acting mode are optional, so a user
authenticated without a token is recorded without invented values; the
accessor carries the roles the person acted under, written at
`agent[user].role` beside the acting mode, and the token's `jti`. An origin
names the endpoint the access asked, the system stored data came from, or
both, and is keyed for retention and labels by its endpoint, else its
`system_id`. A request may have no id, and its operation can be written as a
second subtype in a named code system.

The accessor carries the binding outcome, one of a fixed code set, with the
party (an openEHR `PARTY_REF` triple) and its groups on `bound` and
`provisional` and the party alone on `refused-inactive` and
`refused-abandoned`, so the type admits no other combination; the token's
actor chain, outermost first (RFC 8693 §4.1); the representation a
representative acts under, with the relationship the representative's
openEHR `PARTY_RELATED` committer records; and the healthcare provider a
bound person or a system client acts for, with the facilities a system
client's commit names (Annex II 3.2(a)). A relayed accessor arrives through a MyHealth@EU
contact point (Implementing Regulation (EU) 2026/2099) or a domestic
federation, which one field (`Via`) tells apart because the two fall under
different law, and is built through `Relayed::try_from`, which refuses a
contact point that names no professional or leaves out a field 2026/2099
Annex Tables 1 and 2 make mandatory, a federation access with no
agreement, an organisation whose agreement declares no access class, a
contact point provider named by no `urn:oid:` or `urn:hl7ii:` identifier and
a clerical support worker relayed without `on-behalf-of` (eHDSI SAML
Profile 10.0.0 §2.3). A federation, which 2026/2099 does not bind, states
the Annex fields its agreement requires and any further field by name. The
record keeps the assertion and message ids and
never a security header (eHDSI Section I Security Policies 10.0.0 SR 5).
`AccessRecord::validate` holds a `chained` organisation access to an
attested correlation id; both sinks and the DICOM rendering refuse a record
it refuses. Which fields carry the binding is our own design.

The `atna` feature writes the record as a DICOM PS3.15 A.5 audit message
from the same exchange as its BALP record, by the normative mapping of
`RESTful` ATNA Rev. 3.6 Table 3.20.4.2.2.1-1, so the two renderings agree by
construction. A relayed access adds the eHDSI Audit Trail Profile 10.1.0
Patient Privacy participants: the requester by `SPProvidedID<NameID@Issuer>`
(§2.3.13, §2.3.41), with the `subject-id` name and the role, and each
contact point by the CN of its TLS certificate (§2.3.14, §2.3.15); the
patient is its HL7 v2 CX identifier (§2.3.17). A member with no DICOM
element rides as a detail of its participant object, as in the BALP record.

Retention is a period in years, in days or without end, declared within
bounds: inside the Union a floor of Art 9(2)'s three years, a national
floor at or above it and a ceiling, each with the legal ground the
deployment cites; outside the Union a floor the deployment's own law sets,
which may be under three years, and which every record names in place of
Art 9(2). A period in days stands over a floor in years only when it
reaches it from any date of access. The crate carries no table of national
law: the deployment states each bound and its citation. No specification
governs how bounds combine with categories and origins: our own design. It ships no
category map: the deployment authors it. Its tests hold the six codes to the
vendored HL7 Europe packages and the record to the BALP patterns.

## 9. How a product integrates

A product pins `ihe-atna` and, where it writes the EHDS access record,
`ehds-logging` exactly (`=X.Y.Z`, the release it takes) from crates.io and
enables the feature it sends with. The migrations, each one pull request in
the product's repository:

- **FerroFED:** the mandatory access log (its A58) builds `ehds-logging`
  records, which take the place of its own copy of the crate, and sends them
  through the `balp` sink; the paths change from `ihe_iti::atna` and
  `ihe_iti::balp` to `ihe_atna::atna` and `ihe_atna::balp`.
- **FerroPIX:** `ihe-iti`, which moves there, takes its profile audit records
  (the PIXm, PDQm, mCSD, PMIR and ITI-55 writers) from this crate, and the
  Manager-side BALP records go through it.
- **FerroEHR:** its `[audit.fhir_feed]` sends through `feed` with its own `FeedClient`,
  and its own implementation of the EHDS access record moves onto
  `ehds-logging` (its own issue).

## 10. Naming and licence

The crate takes the specification's name, never a product's, as every
published crate of the family does. It is `ihe-atna` because ATNA is the
profile whose transaction it carries; BALP is a feature of it, since BALP's
records travel over ATNA's FHIR Feed (BALP §1:52.1.1.1). Both crates
are under MIT OR Apache-2.0 from 0.48.1 on, by the owner's decision of
2026-12-12; the versions published before it stay under BUSL-1.1, and the
rest of the repository stays BUSL-1.1. `ehds-logging` takes
the name of the component the Regulation defines, the European logging
software component (Article 2(2)(o)).

Both crates inherit the workspace version and release together under one
tag; `ehds-logging` pins `ihe-atna` exactly at that version. The line starts
at 0.1.0, above FerroFED's last `ehds-logging` 0.0.26. No specification
governs this: our own design.

## 11. Verification

The tests run on every pull request (`.github/workflows/ci.yml`): the spool
and forwarder against local listeners, the FHIR Feed against a `wiremock`
repository, the written records against the vendored BALP Read pattern and
capability statements, the store-and-forward against the vendored ITI-20
text, and the Article 14(1) category codes against the vendored HL7 Europe
packages. Every patient identifier in them is synthetic.

## 12. Decisions not taken

Recorded on the tracker with their grounds; each is a decision, not a gap.

- **Syslog over UDP (RFC 5426).** ITI TF-2 §3.20.4.1.2.1.2 permits it, but
  RFC 5426 §4.1 and §5.4 say datagrams can be lost "without any notice" and
  the transport may truncate a message over 1024 bytes, which breaks this
  crate's rule that no record is dropped silently (FerroHEALTH/FerroAUDIT#50).
- **A narrower FHIR model for `balp`.** `fhir-types` has no feature narrower
  than one release's resources that holds `AuditEvent`, and a hand-written
  `AuditEvent` would fork the generated model; the route is a root-set feature
  of `fhir-types` in its generator (FerroHEALTH/FerroAUDIT#56). Since
  `fhir-types` 0.1.130, `balp` and `retrieve` take `r4-resources`, so a
  product that enables other FHIR releases compiles none of their resources
  for this crate (FerroHEALTH/FerroAUDIT#187).
- **A pseudonymisation domain and the raw assurance claim.** Annex II 3.2
  asks for neither, no specification names the domain, and they stay the
  columns of the product that keeps them (FerroHEALTH/FerroAUDIT#29,
  FerroHEALTH/FerroAUDIT#30). The legal basis is written (`regulatory`,
  FerroHEALTH/FerroAUDIT#310): Xt-EHR D5.2 §7.2.7 asks logging metadata to
  capture it.
- **A synthesized emergency code on `purposeOfEvent`.** The record keeps the
  purposes the accessor declared there and states the mark in its own
  entity (FerroHEALTH/FerroAUDIT#48).
