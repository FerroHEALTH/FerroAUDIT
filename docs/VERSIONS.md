<!-- SPDX-FileCopyrightText: Cadasto B.V. -->
<!-- SPDX-License-Identifier: BUSL-1.1 -->

# Pinned version matrix

This file is the single source of truth for every version pin in FerroAUDIT.
When it and a file that repeats a pin disagree, that is drift. Fix the
disagreement; never let either side silently win. `scripts/checks/versions.sh`
reads every vendored `PROVENANCE.md` and every vendored file back against the
rows below.

No specification governs this file; it is FerroAUDIT's own design.

## Specifications

The ground for each pin is the pin table in `docs/architecture.md` §2, which
records why the value is what it is.

| Item | Pin | Repeated in |
|---|---|---|
| IHE ITI-20 | Record Audit Event, ITI TF-2 §3.20, Revision 20.2 Final Text | `docs/architecture.md` §2, `docs/specs/ihe-atna/PROVENANCE.md` |
| RESTful ATNA | the IHE ITI supplement *Add RESTful ATNA (Query and Feed)*, Rev. 3.6 Trial Implementation | `docs/architecture.md` §2, `docs/specs/ihe-atna/PROVENANCE.md` |
| BALP | the IHE Basic Audit Log Patterns 1.1.4, on FHIR R4 4.0.1 | `docs/architecture.md` §2, `docs/specs/ihe-balp/PROVENANCE.md`, `docs/specs/ihe-balp-pages/PROVENANCE.md` |
| FHIR | R4 (4.0.1), through the `fhir-types` crate's `r4` module | `docs/architecture.md` §2, `Cargo.toml` |
| EHDS Regulation | Regulation (EU) 2025/327 as published (OJ L, 2025/327, 5.3.2025), with Implementing Regulations (EU) 2026/2083 (OJ L, 2026/2083, 21.9.2026) and 2026/2099 (OJ L, 2026/2099, 22.9.2026) | `docs/architecture.md` §2, `docs/specs/eu-ehds/PROVENANCE.md` |

## Corpora and machine-readable inputs

A corpus is pinned by version and checksum, never by a moving tag or a
`latest` URL, and vendored by a committed `scripts/vendor/*.sh` with a
`PROVENANCE.md`. Each script reads its pin from this table, and
`scripts/checks/versions.sh` reads each vendored `PROVENANCE.md` back and
hashes the vendored bytes again, failing when either disagrees with its row.
The pins are the ones FerroHEALTH/FerroFED vendored these corpora at, so the
two trees hold the same bytes; the `eu-ehds` corpus here holds six of the
documents FerroFED's holds, so its pin-set digest is its own. The GDPR, the Dutch acts and
the RFC 8693 corpus are pinned here; the Dutch consolidations are the dates
FerroHEALTH/FerroEHR pins.

| Item | Pin | Repeated in |
|---|---|---|
| IHE BALP FHIR package | `ihe.iti.balp` version `1.1.4` from `packages.fhir.org`, tarball sha256 `be46dda3088ee9d486d7163458dc5a4d7192e8a1c587fd47e2beb70e4bcefa90`, the whole package but its manifest | `scripts/vendor/ihe-balp.sh`, `docs/specs/ihe-balp/PROVENANCE.md` |
| IHE BALP narrative pages | the IG of package `ihe.iti.balp` 1.1.4 at `profiles.ihe.net/ITI/BALP/1.1.4/`, pin-set digest `f682913c6c5d5d2599c1dcb3c41a22373240b126a2051dab6b58ca8d56d1524d`, the Volume 1 (1:52) and Volume 3 (3:5.7) pages | `scripts/vendor/ihe-balp-pages.sh`, `docs/specs/ihe-balp-pages/PROVENANCE.md` |
| IHE ITI-20 Record Audit Event | `profiles.ihe.net/ITI/TF/Volume2/ITI-20.html`, Revision 20.2, page sha256 `881c7d6423fdf5ecaf4f9f50f8d25be61c3ed8ef97c87eff9591bd7fdf51570d` and its figure `media/Figure_3.20.4-1.png` sha256 `7aba1a2437e3492202460e150a6dda85b8a1886035bd2aa8daa4c892a579b734` | `scripts/vendor/ihe-atna.sh`, `docs/specs/ihe-atna/PROVENANCE.md` |
| IHE RESTful ATNA supplement | `IHE_ITI_Suppl_RESTful-ATNA.pdf` from `www.ihe.net`, Rev. 3.6, sha256 `d8451a4a0d951662b6a04b745084c33afff6196db5647f2cf79d9149dfa7265a` | `scripts/vendor/ihe-atna.sh`, `docs/specs/ihe-atna/PROVENANCE.md` |
| EU EHDS Regulation | Regulation (EU) 2025/327, Implementing Regulations (EU) 2026/2083 and 2026/2099, the eHealth Network Patient Summary and General Guidelines and Commission Decision 2011/833/EU on the reuse of Commission documents, each at the Cellar manifestation and sha256 FerroFED's `eu-ehds` corpus pins, pin-set digest `c08ca50d2fb427e2cc4e5b10130ae83ec24181dff529075f1d22d4e997cbf4f6` | `scripts/vendor/eu-ehds.sh`, `docs/specs/eu-ehds/PROVENANCE.md` |
| EU GDPR | Regulation (EU) 2016/679 (OJ L 119, 4.5.2016) and its English corrigendum (OJ L 127, 23.5.2018), each at the Cellar manifestation its CELEX resource resolves to, by its sha256, pin-set digest `a74e5fdfdf744ca35d169b5f63a6db95e515e2fbed1d0ece44a7f8203d513091` | `scripts/vendor/eu-gdpr.sh`, `docs/specs/eu-gdpr/PROVENANCE.md` |
| Dutch acts | the Wabvpz (BWBR0023864, consolidation of 2025-07-05) and the UAVG (BWBR0040940, consolidation of 2026-09-01), the consolidations FerroHEALTH/FerroEHR pins, each as the BWB repository XML by its sha256, pin-set digest `48d2e92b2c0298b103ded5deb7edd098390d724be0304eb885647e912662cfaf` | `scripts/vendor/nl-law.sh`, `docs/specs/nl-law/PROVENANCE.md` |
| HL7 Europe EU Health Data API | package `hl7.fhir.eu.health-data-api` 1.0.0-ballot, pin-set digest `253ebbce321fc294ae582c3c3abb67274ad53de6578c3eb3360e1566697691ac`, tarball sha256 `5204af60bf7f74f301a627e641a34683d392014f53d5df8ba3651c964e92977b`, whose `EEHRxFDocumentPriorityCategoryCS` codes the priority categories the access record writes | `scripts/vendor/ehds-categories.sh`, `docs/specs/eu-hl7-health-data-api/PROVENANCE.md`, `crates/ehds-logging/src/category.rs` |
| HL7 Europe Imaging Report | package `hl7.fhir.eu.imaging` 1.0.0-ballot, pin-set digest `aad98731a1f2597d6a7defa2c7f6ab7297781b677398383346c5592f913c9f4b`, tarball sha256 `bb6012bd7a019ac82f5e939dd6e892e6db6b15fd2931dcf7cc445c1ad92c3d70` | `scripts/vendor/ehds-categories.sh`, `docs/specs/eu-hl7-imaging/PROVENANCE.md` |
| HL7 Europe Hospital Discharge Report | package `hl7.fhir.eu.hdr` 0.1.0-ballot, pin-set digest `2bc6073aedf1a6e4630b3763c2058ed5bbec53c29bc2e74ef5a9c2a60f0af918`, tarball sha256 `458b8ba0edcf22d75d455d6149c9264d486bb8ec052251a90afd8654410482ee` | `scripts/vendor/ehds-categories.sh`, `docs/specs/eu-hl7-hdr/PROVENANCE.md` |
| MyHealth@EU Master Value Sets Catalogue | package `myhealth.eu.fhir.mvc-package` 9.1.0, pin-set digest `06f68a58f7382db396f029b1c0a420fcac6cbf53d8a948df47594937b0886749`, tarball sha256 `3f99350f36a2a1ea17b7fde37c39ff766bd5c3bc9a29c6183af1acfd07b78ce1` | `scripts/vendor/ehds-categories.sh`, `docs/specs/ehdsi-mvc/PROVENANCE.md` |
| IETF syslog and audit RFCs | RFC 3881, RFC 5424, RFC 5425, RFC 5426 and RFC 6750 from `www.rfc-editor.org`, each by its sha256, pin-set digest `9de9544040398351d75871f4074a2bde41a21e6b14aafe798678addb2d500bab` | `scripts/vendor/ietf-syslog.sh`, `docs/specs/ietf-syslog/PROVENANCE.md` |
| IETF OAuth RFCs | RFC 8693 from `www.rfc-editor.org`, by its sha256, pin-set digest `d7b69f5252d133ce0bf8282e0c519b73d9ceec97543822d0de1a099934fad728` | `scripts/vendor/ietf-oauth.sh`, `docs/specs/ietf-oauth/PROVENANCE.md` |
| eHDSI specifications | the Audit Trail Profile 10.1.0, the SAML Profile 10.0.0, Section I Security Policies 10.0.0, the NCPeH Architecture and Components Specifications 10.0.0 and the OpenNCP Implementation 10.0.0, supplied by the owner from the eHDSI wiki behind EU Login, each by its sha256 (the first three the ones FerroHEALTH/FerroFED pins), pin-set digest `8512647981c6727915ac641ad23fc4a2e73e23eb9ec2b3c1ec8031f102528a5b` | `scripts/vendor/ehdsi-specifications.sh`, `docs/specs/ehdsi-specifications/PROVENANCE.md` |
| DICOM PS3.15 | release 2026c, `part15.html` from `dicom.nema.org`, cache only (not redistributed), pin-set digest `9a9b6eb4218785a873402cc045eff8aa16c05aa89a6df5909628301dc7a69ac7` | `scripts/vendor/dicom-ps3-15.sh`, `docs/specs/dicom-ps3-15/PROVENANCE.md` |
| openEHR BASE specification source | `openEHR/specifications-BASE` commit `707b8ac28cea1ccc4410f8e930665d473475350f`, BASE Release 1.3.0 (unreleased), the commit FerroHEALTH/FerroEHR vendors: the Base Types specification and the licence | `scripts/vendor/openehr-base.sh`, `docs/specs/openehr-base/PROVENANCE.md` |

## Licence

| Item | Pin | Repeated in |
|---|---|---|
| Project licence | BUSL-1.1 | `LICENSE`, `NOTICE`, the SPDX header of every first-party file outside the two crates, the `license` field of the workspace manifest |
| Crate licence | MIT OR Apache-2.0, for `crates/ihe-atna` and `crates/ehds-logging` from 0.48.1 | `NOTICE`, the SPDX header of every file of the two crates, the `license` field of their manifests, their `LICENSE-MIT` and `LICENSE-APACHE` |

`LICENSE` names Apache License 2.0 as a licence of its own, as the Change
License four years after each version. By the owner's decision of
2026-12-12, `ihe-atna` and `ehds-logging` are under MIT OR Apache-2.0 from
0.48.1 on; the versions published before it stay under BUSL-1.1 as they
were published. The rest of the repository stays BUSL-1.1.
`scripts/checks/versions.sh` fails when a file of the two crates claims
anything but MIT OR Apache-2.0, and when any other first-party file claims
anything but BUSL-1.1.

Vendored material keeps its upstream terms, recorded beside each vendored tree
in its `PROVENANCE.md`: CC BY 4.0 for the BALP package and pages, the IHE
Technical Frameworks General Introduction §9 licence for the ITI-20 page and
the RESTful ATNA supplement, CC0-1.0 for the HL7 Europe and MyHealth@EU
packages, Commission Decision 2011/833/EU for the EU acts, the IETF Trust
Legal Provisions for the RFCs, and Auteurswet Art. 11 for the Dutch acts.

## The toolchain and the crate

| Item | Pin | Repeated in |
|---|---|---|
| Rust toolchain | 1.100.1, profile `minimal`, components `rustfmt` and `clippy` | `rust-toolchain.toml` |
| Rust edition | 2024 | `Cargo.toml` `[workspace.package] edition`, `rustfmt.toml` |
| MSRV | 1.99, the FerroHEALTH family floor (the pinned toolchain's release minus one), checked on every pull request by the MSRV steps of the `guards` job with no feature, with `atna` and with every feature | `Cargo.toml` `[workspace.package] rust-version`, `.github/workflows/ci.yml` (reads it from the manifest) |
| `ihe-atna`, `ehds-logging` | 0.48.4, the workspace version both crates inherit, the release tag `v0.48.4` and the `CHANGELOG.md` section | `Cargo.toml` `[workspace.package] version` (held to this row by `scripts/checks/versions.sh`), `Cargo.lock`, `CHANGELOG.md` (held together by `scripts/checks/crate-version-guard.sh`) |
| Third-party crates | the `[workspace.dependencies]` table, each version checked against crates.io on 2026-10-20 | `Cargo.toml`, `Cargo.lock` |

## HL7 FHIR Validator (the BALP validation lane, never committed)

The CI `conformance` job runs the HL7 FHIR Validator over the BALP
`AuditEvent`s the `ehds-logging` tests write
(`scripts/checks/fhir-validator.sh`, #279). The validator is a test tool and
never the oracle. The jar comes from the `hapifhir/org.hl7.fhir.core` GitHub
release of its version and each package from the FHIR package registry; the
script fetches each into the ignored `target/hl7-validator/` and checks its
sha256 before a run. `ihe.iti.balp` is the tarball `docs/specs/ihe-balp/`
vendors, whose manifest the validator needs; the others are FHIR R4 core,
the two packages BALP 1.1.4 depends on, and the six the validator loads
for FHIR 4.0.1 on its own, five at the versions FerroBRIDGE pins for the
same jar. No build reads anything here.

| Item | Pin | Repeated in |
|---|---|---|
| `validator_cli.jar` | 7.0.4 sha256 `43e29fa8822d670740a909c395ca5b70a3d07fbaa8936f8dedc6a98b007f555b` | read by `scripts/checks/fhir-validator.sh` |
| `hl7.fhir.r4.core` | 4.0.1 sha256 `ebd7731df7d36b5b7d39d5fb6c9d77b44bb7fe5742f1a2e87f164738c3289d44` | read by `scripts/checks/fhir-validator.sh` |
| `ihe.iti.balp` | 1.1.4 sha256 `be46dda3088ee9d486d7163458dc5a4d7192e8a1c587fd47e2beb70e4bcefa90` | read by `scripts/checks/fhir-validator.sh`, `docs/specs/ihe-balp/PROVENANCE.md` |
| `hl7.terminology.r4` | 6.5.0 sha256 `a28b638483a11df696ed92198276236d759e41c7a3a8960c9e7e7d0a1185bd06` | read by `scripts/checks/fhir-validator.sh` |
| `hl7.fhir.uv.extensions.r4` | 5.2.0 sha256 `b406e75575f05676559d0759770c5939d023ee72fb2ef38e0b3259328487720a` | read by `scripts/checks/fhir-validator.sh` |
| `hl7.terminology.r4` | 6.2.0 sha256 `79404c9cc95491fc0155627cd039c401a6eb4748175328131e91b709a41300e2` | read by `scripts/checks/fhir-validator.sh` |
| `hl7.fhir.xver-extensions` | 0.1.0 sha256 `f3bb9fa2083402e88a02b41f433655274e8a1cca563211c8f7ba6fd0badf537a` | read by `scripts/checks/fhir-validator.sh` |
| `hl7.terminology` | 7.5.0 sha256 `c54ebe534cd3f2474459eaed68e54c34f09b003766605b19e5552db376f2cc42` | read by `scripts/checks/fhir-validator.sh` |
| `hl7.fhir.uv.extensions` | 5.3.0 sha256 `6e3a3f9929e05d2b813a3f98fa1ad2f5122fb6b2819fa73e6c5520002fb2c5b0` | read by `scripts/checks/fhir-validator.sh` |
| `hl7.terminology.r5` | 7.1.0 sha256 `473303108b5607aad7b910581739e8bbf3e61a625ed9e739c66e0ca597d4aefe` | read by `scripts/checks/fhir-validator.sh` |
| `hl7.fhir.uv.extensions.r5` | 5.2.0 sha256 `e02fc6eff0f37c1611a35aa93ef9aaa3b55ab7371a5c96f4d2a5834106a13170` | read by `scripts/checks/fhir-validator.sh` |

## The CI tools

| Item | Pin | Repeated in |
|---|---|---|
| zizmor | 1.33.1 | `.github/workflows/ci.yml` |
| actionlint | 1.7.12, image digest `sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667` | `.github/workflows/ci.yml` |
| shellcheck | 0.11.0 | `.github/workflows/ci.yml` |
| cargo-semver-checks | 0.51.0, installed through `taiki-e/install-action`, which verifies the archive against its manifest checksum | read from this row by `scripts/checks/semver.sh --pin` for `.github/workflows/ci.yml` and `.github/workflows/release.yml` |
| ferrohealth-perf | 0.26.0, the family's performance gate, installed with `cargo install --locked` at this version exactly | `.github/workflows/perf.yml` (`FERROHEALTH_PERF_VERSION`) |
| cargo-nextest, cargo-deny | the newest release `taiki-e/install-action` resolves at run time | `.github/workflows/ci.yml` |
| GitHub Actions | every `uses:` pinned to a full commit SHA with its version in a trailing comment, bumped by Dependabot | `.github/workflows/*.yml`, `.github/actions/setup-rust/action.yml` |

## Family scripts

Scripts another FerroHEALTH repository owns, vendored here verbatim
(FerroHEALTH/FerroSYS#584). A row pins a copy to its master: the repository
that holds the master at the same path, the master commit, and the sha256 of
the file there; a path ending in `/` pins every file of that directory
through one digest. CI runs `scripts/checks/family-scripts.sh --check`,
which fails when a copy's sha256 differs from its pin, and
`scripts/checks/pin-freshness.sh` reports a pin behind its master's newest
commit as stale. Never fix a copy in place: fix the master, then run
`scripts/checks/family-scripts.sh` to re-vendor every pinned copy and move
its pin.

| Script | Master | Pin |
|---|---|---|
| `scripts/checks/badge-logos/` | `FerroHEALTH/FerroSMART` | commit `0203d3fa8ac33fca5d1e3874550cfd2d22480ae1`, sha256 `2043758345e2057796c3b91ee351fa6aa57d6712fbe6b0c1927e0802a85cf919` |
| `scripts/checks/pin-freshness.sh` | `FerroHEALTH/FerroSYS` | commit `0546e7cce6a7448ccf051c33f702b9f3809c175c`, sha256 `90652cd420960deb8d496b8ec789ac612e5e4c2285853dbf60cb9b68e63604a7` |
| `scripts/checks/family-scripts.sh` | `FerroHEALTH/FerroSYS` | commit `99904d7ee58189b9ebe5125e692ceb75fc64eb26`, sha256 `8afedc093f3d50f1c1a63b3f9bf00d90b9da3d2b6034014ce39200ebc160cae2` |
