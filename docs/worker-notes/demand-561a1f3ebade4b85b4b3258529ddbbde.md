Inspect the existing Ada implementation and the file-budget finding.
Consolidate the Ada package and test layout while preserving the required API and gate steps.
Run focused Ada checks and the declared project gate; record unavailable tools.
Consolidated the Ada harness into its runner and moved gate checks into the existing project gate; six logical Ada files remain.
The consolidated runner exposed a strict style requirement for a forward Suite declaration; added it and reran the focused Ada checks.
Focused Ada validation passed: both AUnit instances, six Node scenarios, formatting and silver proof; gnatcheck is absent. The full gate stopped in one existing prerequisite regression, which I am diagnosing.
