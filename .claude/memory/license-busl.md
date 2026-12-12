---
name: license-busl
description: "FerroAUDIT's crates ihe-atna and ehds-logging are MIT OR Apache-2.0 from 0.48.1 (owner 2026-12-12); the rest is BUSL-1.1, Cadasto B.V. the Licensor, Apache 2.0 the Change License"
metadata:
  type: project
---

<!-- SPDX-FileCopyrightText: Cadasto B.V. -->
<!-- SPDX-License-Identifier: BUSL-1.1 -->

The owner decided on 2026-12-12 that the two published crates, `ihe-atna`
and `ehds-logging`, move to the dual licence MIT OR Apache-2.0 for every
version from 0.48.1 on; the versions published before it stay BUSL-1.1 as
published. The same decision moves the family's published library crates
(FerroBRIDGE, FerroEHR, FerroPIX, FerroTERM) to the same dual form, and
keeps the servers and the `ferrohealth-*` platform crates on BUSL-1.1.

The rest of FerroAUDIT's own code and text (the tooling, the scripts, the
documentation) is under the Business Source License 1.1, the terms
FerroBRIDGE, FerroEHR, FerroTERM and FerroUI use. Cadasto B.V. is
the Licensor and handles the business side (info@cadasto.com); the
maintainer handles the technical side.

The Additional Use Grant names recording, sending or storing audit records
of access to health data through the Licensed Work as the hosted-service
use that needs a commercial licence; the wording is the owner's to keep or
change.

**How to apply:**

- Every first-party file carries `SPDX-FileCopyrightText: Cadasto B.V.`.
  A file under `crates/ihe-atna/` or `crates/ehds-logging/` carries
  `SPDX-License-Identifier: MIT OR Apache-2.0`, every other one
  `SPDX-License-Identifier: BUSL-1.1`; `scripts/checks/versions.sh` fails on
  any other claim, and on a crate manifest or licence text that disagrees.
- Each of the two crates sets `license = "MIT OR Apache-2.0"` and packages
  `LICENSE-MIT` and `LICENSE-APACHE` from its own directory.
- `LICENSE` names Apache 2.0 as the Change License; the crates'
  `LICENSE-APACHE` and `LICENSE-MIT` are their own licence texts.
- Vendored material keeps its upstream terms (CC BY 4.0 for the BALP
  package and pages, the IHE General Introduction §9 licence for the ITI-20
  page and the RESTful ATNA supplement), recorded in each `PROVENANCE.md`;
  `deny.toml` admits the dependency licences.
- A contribution is licensed under the terms of the tree it lands in, MIT OR
  Apache-2.0 in the two crates and BUSL-1.1 elsewhere, with the relicensing
  grant to the Licensor in both (CONTRIBUTING.md § Licensing of
  contributions); opening the pull request accepts them.
