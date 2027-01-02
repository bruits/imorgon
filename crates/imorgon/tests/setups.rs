mod common;

use common::TestRepo;
use std::path::Path;
use std::process::{Command, Output};
use std::time::{Duration, Instant};

const CONFIG: &str = r#"
setups {
  website ("printf %s \"$IMORGON_TASK_SUMMARY\" > \"$OUT/website\"")
  writing ("touch \"$OUT/writing\"" "touch \"$OUT/second\"")
}
"#;

struct Setup {
    repo: TestRepo,
    config: tempfile::TempDir,
    out: tempfile::TempDir,
}

impl Setup {
    fn new(config_text: &str) -> Self {
        let config = tempfile::tempdir().unwrap();
        // `dirs` only honours XDG_CONFIG_HOME on Linux, and HOME decides on macOS.
        let dirs = [
            config.path().join("imorgon"),
            config.path().join("Library/Application Support/imorgon"),
        ];
        for dir in dirs {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("config.styx"), config_text).unwrap();
        }
        Setup {
            repo: TestRepo::new(),
            config,
            out: tempfile::tempdir().unwrap(),
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        let output = Command::new(env!("CARGO_BIN_EXE_imorgon"))
            .args(args)
            .env("IMORGON_GIT_REPO", self.repo.path())
            .env("IMORGON_CONTEXT", "")
            .env("XDG_CONFIG_HOME", self.config.path())
            .env("HOME", self.config.path())
            .env("OUT", self.out.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        output
    }

    fn opened(&self, name: &str) -> bool {
        self.out.path().join(name).exists()
    }
}

fn wait_for(path: &Path) -> String {
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(5) {
        if let Ok(text) = std::fs::read_to_string(path)
            && !text.is_empty()
        {
            return text;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("{} was never written", path.display());
}

#[test]
fn starting_a_task_runs_the_setup_of_its_project() {
    let setup = Setup::new(CONFIG);
    setup.run(&["add", "Fix", "$(touch", "pwned)", "project:website"]);
    assert!(!setup.opened("website"));

    setup.run(&["start", "1"]);

    let summary = wait_for(&setup.out.path().join("website"));
    assert_eq!(summary, "Fix $(touch pwned)");
    assert!(!setup.opened("writing"));
}

#[test]
fn a_task_can_name_another_setup() {
    let setup = Setup::new(&CONFIG.replace("touch", "echo done >"));
    setup.run(&["add", "Announce", "project:website"]);
    setup.run(&["modify", "1", "setup:writing"]);
    setup.run(&["start", "1"]);

    wait_for(&setup.out.path().join("writing"));
    wait_for(&setup.out.path().join("second"));
    assert!(!setup.opened("website"));
}

#[test]
fn a_task_can_opt_out_of_its_projects_setup() {
    let setup = Setup::new(CONFIG);
    setup.run(&["add", "Quick", "project:website", "setup:none"]);
    let output = setup.run(&["start", "1"]);

    std::thread::sleep(Duration::from_millis(200));
    assert!(!setup.opened("website"));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

#[test]
fn an_unknown_setup_warns_but_still_starts_the_task() {
    let setup = Setup::new(CONFIG);
    setup.run(&["add", "Odd", "setup:missing"]);
    let output = setup.run(&["start", "1"]);

    assert!(String::from_utf8_lossy(&output.stderr).contains("no setup named 'missing'"));
    let active = setup.run(&["show-active"]);
    assert!(String::from_utf8_lossy(&active.stdout).contains("Odd"));
}

#[test]
fn an_unreadable_config_is_reported() {
    let setup = Setup::new("setups {website \"not a list\"}");
    let output = setup.run(&["next"]);

    assert!(String::from_utf8_lossy(&output.stderr).contains("ignoring the config"));
}

#[test]
fn configured_setups_are_offered_as_completions() {
    let setup = Setup::new(CONFIG);
    let output = setup.run(&["_completions", "setups"]);

    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "website\nwriting\n"
    );
}
