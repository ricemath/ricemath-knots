//! Language lint selection and failures use isolated tools and a temporary repository.

#[cfg(test)]
mod common;

#[cfg(unix)]
mod unix {
    use core::sync::atomic::{AtomicUsize, Ordering};
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::PathBuf;
    use std::process::{Command, Output};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Repo(PathBuf);

    impl Drop for Repo {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    impl Repo {
        fn new() -> Option<Self> {
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
            if !root.join("tools").is_dir() {
                eprintln!(
                    "tools/ is absent from the unpacked crate; skipping repository lint test"
                );
                return None;
            }
            let script = fs::read(root.join("tools/lint.sh")).expect("tools/lint.sh is missing");
            let dir = std::env::temp_dir().join(format!(
                "knots-lint-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(dir.join("tools")).unwrap();
            for folder in ["wasm", "cobol", "bin", "home"] {
                fs::create_dir(dir.join(folder)).unwrap();
            }
            fs::write(dir.join("tools/lint.sh"), script).unwrap();
            fs::write(dir.join("wasm/base.js"), "").unwrap();
            fs::write(dir.join("cobol/base.cob"), "").unwrap();
            let repo = Self(dir);
            for args in [
                vec!["init", "-q"],
                vec!["add", "tools", "wasm", "cobol"],
                vec![
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.invalid",
                    "-c",
                    "commit.gpgsign=false",
                    "commit",
                    "-qm",
                    "Initial files",
                ],
                vec!["update-ref", "refs/remotes/origin/main", "HEAD"],
            ] {
                let output = Command::new("/usr/bin/git")
                    .args(args)
                    .current_dir(&repo.0)
                    .env("HOME", repo.0.join("home"))
                    .env("GIT_CONFIG_NOSYSTEM", "1")
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            for tool in [
                "git", "dirname", "mktemp", "rm", "cut", "sort", "grep", "cat", "touch", "sed",
            ] {
                symlink(format!("/usr/bin/{tool}"), repo.0.join("bin").join(tool)).unwrap();
            }
            Some(repo)
        }

        fn linter(&self, name: &str, status: u8) {
            let path = self.0.join("bin").join(name);
            fs::write(
                &path,
                format!("#!/bin/sh\necho fake-{name}\nexit {status}\n"),
            )
            .unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        }

        fn run(&self, args: &[&str]) -> Output {
            Command::new("/bin/sh")
                .arg("tools/lint.sh")
                .args(args)
                .current_dir(&self.0)
                .env_clear()
                .env("PATH", self.0.join("bin"))
                .env("HOME", self.0.join("home"))
                .output()
                .unwrap()
        }
    }

    #[test]
    fn clean_branch_names_no_language() {
        let Some(repo) = Repo::new() else { return };
        let output = repo.run(&[]);
        assert!(output.status.success());
        assert_eq!(output.stdout, b"");
    }

    #[test]
    fn untracked_file_selects_only_its_language() {
        let Some(repo) = Repo::new() else { return };
        repo.linter("node", 0);
        fs::write(repo.0.join("wasm/new.js"), "").unwrap();
        let output = repo.run(&[]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "lint: wasm is done\n"
        );
    }

    #[test]
    fn finding_exits_one_and_names_language() {
        let Some(repo) = Repo::new() else { return };
        repo.linter("node", 0);
        fs::write(
            repo.0.join("bin/node"),
            "#!/bin/sh\ncase \"$2\" in *new.js) echo fake-node; exit 1 ;; esac\n",
        )
        .unwrap();
        fs::write(repo.0.join("wasm/new.js"), "").unwrap();
        let output = repo.run(&[]);
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stdout).contains("lint: wasm has findings"));
        assert!(String::from_utf8_lossy(&output.stdout).contains("fake-node"));
    }

    #[test]
    fn modified_tracked_file_selects_only_its_language() {
        let Some(repo) = Repo::new() else { return };
        repo.linter("node", 0);
        fs::write(repo.0.join("wasm/base.js"), "// changed\n").unwrap();
        let output = repo.run(&[]);
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "lint: wasm is done\n"
        );
    }

    #[test]
    fn committed_change_selects_only_its_language() {
        let Some(repo) = Repo::new() else { return };
        repo.linter("node", 0);
        fs::write(repo.0.join("wasm/base.js"), "// changed\n").unwrap();
        let output = Command::new("/usr/bin/git")
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-qam",
                "Change source",
            ])
            .current_dir(&repo.0)
            .env("HOME", repo.0.join("home"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(output.status.success());
        let output = repo.run(&[]);
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "lint: wasm is done\n"
        );
    }

    #[test]
    fn list_needs_no_linter() {
        let Some(repo) = Repo::new() else { return };
        let output = repo.run(&["--list"]);
        assert!(output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stdout), "wasm\ncobol\n");
    }

    #[test]
    fn missing_tool_fails() {
        let Some(repo) = Repo::new() else { return };
        let output = repo.run(&["wasm"]);
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stdout).contains("lint: wasm has findings"));
    }

    #[test]
    fn all_checks_other_languages_after_failure() {
        let Some(repo) = Repo::new() else { return };
        repo.linter("node", 1);
        repo.linter("cobc", 0);
        let output = repo.run(&["--all"]);
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stdout).contains("lint: cobol is done"));
    }
}
