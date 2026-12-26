//! Repository test, left out of the crate package: the README links name files of docs/ that the
//! package does not hold. tools/gate.sh runs it in the repository.

#[test]
fn readme_and_guide_links_resolve_inside_repository() {
    // Given README and guide links, when resolving each path, then every target exists inside the repository.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap();
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for after in text.split("](").skip(1) {
            let (target, _) = after.split_once(')').unwrap();
            if target.starts_with("https://") {
                continue;
            }
            let path = target.split('#').next().unwrap();
            let resolved = if path.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap().join(path)
            };
            let resolved = resolved
                .canonicalize()
                .unwrap_or_else(|error| panic!("{}: {target}: {error}", page.display()));
            assert!(resolved.starts_with(&root), "outside repository: {target}");
        }
    }
}
