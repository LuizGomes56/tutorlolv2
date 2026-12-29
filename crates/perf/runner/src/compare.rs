//! Compares two builds of the harness, for a pull request against the branch it
//! changes: `cargo perf --compare BASE HEAD`, where each is the folder of a build's
//! `perf` and `realtime` binaries

use std::{
    env::consts::EXE_SUFFIX,
    ffi::{OsStr, OsString},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

type Result<T> = std::result::Result<T, String>;

/// Settings of each run, short enough for both builds to run under the same conditions
/// before the machine gets slower or faster. A sample has 50 calls for each of the 32 games
const SETTINGS: [&str; 6] = ["--iterations", "1600", "--samples", "20", "--warmup", "320"];

/// Each measured function of `math`, and the binary that measures it
const FUNCTIONS: [(&str, &str); 2] = [("calculator", "perf"), ("realtime", "realtime")];

pub struct Comparison {
    /// Folder of the binaries to compare against
    pub base: PathBuf,
    /// Folder of the binaries of the change
    pub head: PathBuf,
    /// Runs of each binary
    pub rounds: usize,
    /// How much slower the change may be, in percent
    pub limit: f64,
}

/// What the runs of one binary measured
#[derive(Clone, Debug)]
pub struct Measured {
    /// Time of a call in the fastest sample of every run. Other programs only ever
    /// slow a sample down, so the fastest one is the closest to the real time
    pub best_ns: f64,
    /// Fingerprint of the results, which depends only on the build and the games
    pub output: String,
}

impl Measured {
    fn from_report(path: &Path) -> Result<Self> {
        let error = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let bytes = fs::read(path).map_err(|e| error(&e))?;
        let report = serde_json::from_slice::<serde_json::Value>(&bytes).map_err(|e| error(&e))?;

        Ok(Self {
            best_ns: report["measurement"]["summary"]["min_ns_per_call"]
                .as_f64()
                .ok_or_else(|| error(&"no min_ns_per_call"))?,
            output: report["workload"]["output_fingerprint_fnv1a64"]
                .as_str()
                .ok_or_else(|| error(&"no output_fingerprint_fnv1a64"))?
                .to_owned(),
        })
    }
}

/// Both builds measured on one function
#[derive(Clone, Debug)]
pub struct Outcome {
    pub function: &'static str,
    pub base: Measured,
    pub head: Measured,
    /// `false` when the change can't read the games of the base, and measured ones it
    /// generated itself. The times can't be compared then
    pub same_games: bool,
}

impl Outcome {
    pub const HEADER: &str = "| Function | Before | After | Change | Results | |\n\
                              | --- | ---: | ---: | ---: | --- | --- |";

    /// How much slower the change is, in percent. Negative when it is faster
    pub fn change(&self) -> f64 {
        100.0 * (self.head.best_ns - self.base.best_ns) / self.base.best_ns
    }

    pub fn is_slower(&self, limit: f64) -> bool {
        self.same_games && self.change() > limit
    }

    /// Row of a Markdown table, see [`Self::HEADER`]
    pub fn row(&self, limit: f64) -> String {
        let results = match self.base.output == self.head.output {
            true => "same",
            false => "changed",
        };

        let verdict = match self.is_slower(limit) {
            true => "**slower**",
            false if self.same_games => "ok",
            false => "different games, not compared",
        };

        format!(
            "| `{}` | {:.3} µs | {:.3} µs | {:+.1}% | {results} | {verdict} |",
            self.function,
            self.base.best_ns / 1000.0,
            self.head.best_ns / 1000.0,
            self.change(),
        )
    }
}

impl Comparison {
    pub fn new(args: impl IntoIterator<Item = OsString>) -> Result<Self> {
        let mut folders = Vec::new();
        let mut rounds = 36;
        let mut limit = 10.0;
        let mut args = args.into_iter();

        while let Some(arg) = args.next() {
            let mut value = || {
                args.next()
                    .and_then(|value| value.into_string().ok())
                    .ok_or_else(|| format!("{} requires a number", arg.display()))
            };

            match arg.to_str() {
                Some("--rounds") => {
                    rounds = value()?
                        .parse()
                        .ok()
                        .filter(|rounds| *rounds > 0)
                        .ok_or("--rounds requires a number above zero")?;
                }
                Some("--limit") => {
                    limit = value()?
                        .parse()
                        .ok()
                        .filter(|limit: &f64| limit.is_finite() && *limit >= 0.0)
                        .ok_or("--limit requires a percentage")?;
                }
                Some(flag) if flag.starts_with("--") => {
                    return Err(format!("Unknown argument: {flag}"));
                }
                _ => folders.push(PathBuf::from(arg)),
            }
        }

        let [base, head] = <[PathBuf; 2]>::try_from(folders)
            .map_err(|_| "--compare requires two folders: BASE HEAD")?;

        Ok(Self {
            base,
            head,
            rounds,
            limit,
        })
    }

    /// Runs both builds in turns on the same games
    pub fn measure(&self) -> Result<Vec<Outcome>> {
        let scratch = std::env::temp_dir().join(format!("tutorlolv2-perf-{}", std::process::id()));

        fs::create_dir_all(&scratch).map_err(|e| format!("{}: {e}", scratch.display()))?;

        let outcomes = FUNCTIONS
            .into_iter()
            .map(|(function, binary)| self.measure_function(function, binary, &scratch))
            .collect();

        let _ = fs::remove_dir_all(&scratch);

        outcomes
    }

    fn measure_function(
        &self,
        function: &'static str,
        binary: &str,
        scratch: &Path,
    ) -> Result<Outcome> {
        let binary = format!("{binary}{EXE_SUFFIX}");
        let base = Build {
            binary: self.base.join(&binary),
            games: scratch.join(format!("{function}.json")),
        };

        base.prepare_games()?;

        let mut head = Build {
            binary: self.head.join(&binary),
            games: base.games.clone(),
        };

        let same_games = head.prepare_games().is_ok();

        if !same_games {
            head.games = scratch.join(format!("{function}-head.json"));
            head.prepare_games()?;
        }

        let mut best = [None::<Measured>, None];

        for round in 0..self.rounds {
            let mut turns = [(0, &base), (1, &head)];

            if round % 2 == 1 {
                turns.reverse();
            }

            for (index, build) in turns {
                let report = scratch.join(format!("{function}-{index}-{round}.json"));
                let measured = build.measure(&report)?;

                if best[index]
                    .as_ref()
                    .is_none_or(|best| measured.best_ns < best.best_ns)
                {
                    best[index] = Some(measured);
                }
            }
        }

        let [Some(base), Some(head)] = best else {
            return Err("No rounds were measured".into());
        };

        Ok(Outcome {
            function,
            base,
            head,
            same_games,
        })
    }

    /// Measures and prints a Markdown table. The exit code is 1 if the change is
    /// slower than the limit, and 2 if it could not be measured
    pub fn run(&self) -> i32 {
        let outcomes = match self.measure() {
            Ok(outcomes) => outcomes,
            Err(error) => {
                eprintln!("Could not compare the builds: {error}");
                return 2;
            }
        };

        println!("{}", Outcome::HEADER);

        for outcome in &outcomes {
            println!("{}", outcome.row(self.limit));
        }

        println!(
            "\nFastest sample of {} runs of each build, taken in turns. \
             Fails above +{}%.",
            self.rounds, self.limit
        );

        outcomes
            .iter()
            .any(|outcome| outcome.is_slower(self.limit))
            .into()
    }
}

/// A binary of the harness and the games it measures
struct Build {
    binary: PathBuf,
    games: PathBuf,
}

impl Build {
    fn execute(&self, args: &[&OsStr]) -> Result<()> {
        let error = |e: &dyn std::fmt::Display| format!("{}: {e}", self.binary.display());
        let output = Command::new(&self.binary)
            .arg("--input")
            .arg(&self.games)
            .args(args)
            .output()
            .map_err(|e| error(&e))?;

        match output.status.success() {
            true => Ok(()),
            false => Err(error(&String::from_utf8_lossy(&output.stderr).trim())),
        }
    }

    /// Generates the games, or checks that this build can read them if they exist
    fn prepare_games(&self) -> Result<()> {
        self.execute(&["--generate-only".as_ref()])
    }

    fn measure(&self, report: &Path) -> Result<Measured> {
        let args = ["--output".as_ref(), report.as_os_str()]
            .into_iter()
            .chain(SETTINGS.map(OsStr::new))
            .collect::<Vec<_>>();

        self.execute(&args)?;

        Measured::from_report(report)
    }
}
