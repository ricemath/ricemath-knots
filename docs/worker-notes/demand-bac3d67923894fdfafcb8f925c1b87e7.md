# Worker notes: KNOTS-RELEASE-WORKFLOW-AND-REGISTRY-TEXT

- Plan: replace .github/workflows/release.yml with the given text (pins kept).
- Plan: fix doc sentences that say a package is unpublished (go/README.md:48, docs/perl.md:1522 and others found by grep).
- Plan: update the release.yml assertions in .github/workflows/gate-prerequisites.mjs, which the gate runs.
- Plan: run tools/gate.sh and report the last line.
