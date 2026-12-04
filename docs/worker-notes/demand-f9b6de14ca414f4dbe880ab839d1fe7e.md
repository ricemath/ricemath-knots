Investigate the CI gate failure and its required Windows target using the repository plan and configuration.
Keep the gate checks intact and fix the CI setup or execution cause within this checkout.
Run focused verification followed by tools/gate.sh; record any environment limitation.
The Windows target is declared and installed; the later failure is a timeout, so run the complete gate to locate its cause while preserving the deleted CI workflow.
