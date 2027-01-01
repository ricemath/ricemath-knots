# Review gate scope

- Review gate scope: tools/gate_scope.py added; tools/gate.sh runs the shorter gate when SKYBUILD_REVIEW_BASE is set (a review only). The merge gate is unchanged.
- Review gate scope: a change only in tests/ runs the Rust steps and the repository checks; a gate part, language gap or lint file of one language counts for that language; pages that no language step reads (AGENTS.md, README.md, docs/) do not force the whole gate.
