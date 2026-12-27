# Worker notes demand-027cc8ab
- Plan: point ci.yml gate job at ricemath-gate image digest, fetch-depth 0, safe.directory; strip tool installs from gate-setup.sh; update gate-prerequisites.mjs cases.
- Scope: .github/workflows only. Do not touch tools/gate.sh.
- Done: ci.yml on image digest, fetch-depth 0, safe.directory; gate-setup.sh no installs; gate-prerequisites.mjs 91/91 pass. Gate not run (budget). Not verified: image tool list.
