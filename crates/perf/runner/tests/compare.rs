use perf_runner::compare::{Comparison, Measured, Outcome};
use std::ffi::OsString;

fn comparison(args: &[&str]) -> Result<Comparison, String> {
    Comparison::new(args.iter().map(OsString::from))
}

fn outcome(base: f64, head: f64) -> Outcome {
    let measured = |best_ns| Measured {
        best_ns,
        output: "same".into(),
    };

    Outcome {
        function: "calculator",
        base: measured(base),
        head: measured(head),
        same_games: true,
    }
}

#[test]
fn reads_the_folders_and_options() {
    let default = comparison(&["base", "head"]).unwrap();

    assert_eq!(default.base.to_str(), Some("base"));
    assert_eq!(default.head.to_str(), Some("head"));

    let custom = comparison(&["--rounds", "3", "base", "--limit", "7.5", "head"]).unwrap();

    assert_eq!(custom.rounds, 3);
    assert_eq!(custom.limit, 7.5);
}

#[test]
fn refuses_arguments_it_would_misread() {
    for args in [
        &["base"][..],
        &["base", "head", "other"],
        &["base", "head", "--rounds"],
        &["base", "head", "--rounds", "0"],
        &["base", "head", "--limit", "NaN"],
        &["base", "head", "--limit", "-1"],
        &["base", "head", "--unknown"],
    ] {
        assert!(comparison(args).is_err(), "{args:?}");
    }
}

#[test]
fn only_a_change_above_the_limit_is_a_slowdown() {
    assert_eq!(outcome(2000.0, 2100.0).change(), 5.0);
    assert_eq!(outcome(2000.0, 1500.0).change(), -25.0);

    assert!(!outcome(2000.0, 2200.0).is_slower(10.0));
    assert!(outcome(2000.0, 2202.0).is_slower(10.0));
    assert!(!outcome(2000.0, 1000.0).is_slower(10.0));
}

#[test]
fn times_of_different_games_are_not_judged() {
    let mut outcome = outcome(2000.0, 4000.0);
    outcome.same_games = false;

    assert!(!outcome.is_slower(10.0));
    assert!(outcome.row(10.0).contains("different games"));
}

#[test]
fn rows_show_both_times_the_change_and_whether_the_results_match() {
    let mut outcome = outcome(2000.0, 2500.0);

    assert_eq!(
        outcome.row(10.0),
        "| `calculator` | 2.000 µs | 2.500 µs | +25.0% | same | **slower** |"
    );

    outcome.head = Measured {
        best_ns: 1900.0,
        output: "other".into(),
    };

    assert_eq!(
        outcome.row(10.0),
        "| `calculator` | 2.000 µs | 1.900 µs | -5.0% | changed | ok |"
    );
}

/// Stands for a build of the harness: a script that takes the same arguments and
/// writes a report with the given times, one per run
#[cfg(unix)]
mod harness {
    use super::*;
    use std::{
        fs,
        os::unix::fs::PermissionsExt,
        path::{Path, PathBuf},
        sync::{Mutex, MutexGuard, PoisonError},
    };

    /// These tests write programs and run them. Linux refuses to run a file that is
    /// open for writing, which it is in any process another test starts meanwhile
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

    struct Scratch(PathBuf, #[allow(dead_code)] MutexGuard<'static, ()>);

    impl Scratch {
        fn new(name: &str) -> Self {
            let guard = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);

            let dir = std::env::temp_dir().join(format!(
                "tutorlolv2-perf-compare-{name}-{}",
                std::process::id()
            ));

            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();

            Self(dir, guard)
        }

        /// `games` is the format it writes and the only one it reads
        fn build(&self, name: &str, games: &str, times: [f64; 2]) -> PathBuf {
            let dir = self.0.join(name);

            fs::create_dir_all(&dir).unwrap();

            for binary in ["perf", "realtime"] {
                let path = dir.join(binary);
                let [first, later] = times;
                let log = self.0.join("log");

                fs::write(
                    &path,
                    format!(
                        r#"#!/bin/sh
while [ $# -gt 0 ]; do
    case "$1" in
        --input) input="$2"; shift ;;
        --output) output="$2"; shift ;;
        --generate-only) generate=1 ;;
    esac
    shift
done
[ -e "$input" ] || printf '%s' '{games}' > "$input"
[ "$(cat "$input")" = '{games}' ] || {{ echo 'unknown games' >&2; exit 1; }}
[ -z "$generate" ] || exit 0
echo '{name} {binary}' >> '{log}'
time={first}
[ "$(grep -c '{name} {binary}' '{log}')" = 1 ] || time={later}
echo '{{"measurement":{{"summary":{{"min_ns_per_call":'$time'}}}},"workload":{{"output_fingerprint_fnv1a64":"{name}"}}}}' > "$output"
"#,
                        log = log.display()
                    ),
                )
                .unwrap();
                fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
            }

            dir
        }

        fn log(&self) -> String {
            fs::read_to_string(self.0.join("log")).unwrap()
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn compare(base: &Path, head: &Path) -> Result<Vec<Outcome>, String> {
        Comparison::new([
            base.as_os_str().into(),
            head.as_os_str().into(),
            "--rounds".into(),
            "2".into(),
        ])?
        .measure()
    }

    #[test]
    fn takes_turns_and_keeps_the_best_time_of_each_build() {
        let scratch = Scratch::new("turns");
        let base = scratch.build("base", "v1", [3000.0, 2000.0]);
        let head = scratch.build("head", "v1", [2100.0, 2600.0]);
        let outcomes = compare(&base, &head).unwrap();

        assert_eq!(
            outcomes.iter().map(|o| o.function).collect::<Vec<_>>(),
            ["calculator", "realtime"]
        );

        for outcome in &outcomes {
            assert_eq!(outcome.base.best_ns, 2000.0);
            assert_eq!(outcome.head.best_ns, 2100.0);
            assert_eq!(outcome.head.output, "head");
            assert!(outcome.same_games);
        }

        // The build that runs first changes, so neither always gets the cooler CPU
        assert_eq!(
            scratch.log(),
            "base perf\nhead perf\nhead perf\nbase perf\n\
             base realtime\nhead realtime\nhead realtime\nbase realtime\n"
        );
    }

    #[test]
    fn a_build_that_cannot_read_the_games_measures_its_own() {
        let scratch = Scratch::new("format");
        let base = scratch.build("base", "v1", [2000.0, 2000.0]);
        let head = scratch.build("head", "v2", [4000.0, 4000.0]);

        for outcome in compare(&base, &head).unwrap() {
            assert!(!outcome.same_games);
            assert_eq!(outcome.head.best_ns, 4000.0);
        }
    }

    #[test]
    fn a_missing_build_is_an_error() {
        let scratch = Scratch::new("missing");
        let base = scratch.build("base", "v1", [2000.0, 2000.0]);
        let missing = scratch.0.join("nothing");

        assert!(compare(&base, &missing).unwrap_err().contains("nothing"));
    }
}
