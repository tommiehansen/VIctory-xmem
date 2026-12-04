//! Optional PR sidecar for one production compute fixture. Its statistics and
//! device provenance stay separate from the existing CPU/D3D12 comparison.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use victory_benchmark_suite::compare::CompareOptions;
use victory_benchmark_suite::protocol::{ComparisonReport, SuiteId};

const FIXTURE: &str = "portable-root_uav";
const CONVERTER_ID: &str = "b540c8a2484eecc7c2155994c806bbd8a8706f41";

pub(super) struct Plan {
    package: PathBuf,
    artifacts: tempfile::TempDir,
    converter: OsString,
    runner: Option<OsString>,
    python: OsString,
    mode: String,
    profile: &'static str,
    deadline: Option<Instant>,
}

impl Plan {
    pub(super) fn configure(
        repo: &Path,
        out: &Path,
        opts: &mut CompareOptions,
    ) -> Result<Option<Self>> {
        if opts.cpu_only || !opts.suites.contains(&SuiteId::Shaders) {
            return Ok(None);
        }
        let Some(converter) = std::env::var_os("BENCH_DXIL_SPIRV") else {
            return Ok(None);
        };
        if std::env::var("BENCH_DXIL_SPIRV_ID").as_deref() != Ok(CONVERTER_ID) {
            bail!("BENCH_DXIL_SPIRV_ID must identify the pinned converter revision {CONVERTER_ID}");
        }
        if opts.base_env.iter().chain(&opts.cand_env).any(|(key, _)| {
            matches!(
                key.as_str(),
                "BENCH_EXPORT_DXIL_DIR" | "BENCH_EXPORT_DXIL_FIXTURE"
            )
        }) {
            return Ok(None);
        }
        let mode = std::env::var("BENCH_VULKAN_MODE").unwrap_or_else(|_| "hardware".into());
        if !matches!(mode.as_str(), "hardware" | "software" | "auto") {
            bail!("BENCH_VULKAN_MODE must be hardware, software or auto");
        }
        let package = repo.join("tools/benchmark-suite/portable-gpu");
        if !package.join("root_uav_fixture.py").is_file() {
            return Ok(None);
        }
        std::fs::create_dir_all(out)?;
        let out = out.canonicalize()?;
        let artifacts = tempfile::Builder::new()
            .prefix("portable-root-uav-")
            .tempdir_in(out)?;
        for (env, arm) in [
            (&mut opts.base_env, "base"),
            (&mut opts.cand_env, "candidate"),
        ] {
            let folder = artifacts.path().join(arm);
            let folder = folder
                .to_str()
                .context("portable export path is not UTF-8")?;
            env.push(("BENCH_EXPORT_DXIL_DIR".into(), folder.into()));
            env.push(("BENCH_EXPORT_DXIL_FIXTURE".into(), FIXTURE.into()));
        }
        Ok(Some(Self {
            package,
            artifacts,
            converter,
            runner: std::env::var_os("BENCH_VULKAN_RUNNER"),
            python: std::env::var_os("BENCH_PYTHON")
                .unwrap_or_else(|| if cfg!(windows) { "python" } else { "python3" }.into()),
            mode,
            profile: opts.profile.as_str(),
            deadline: opts.deadline,
        }))
    }

    pub(super) fn report(self, comparison: &ComparisonReport) -> Result<()> {
        let result = self.run(comparison);
        if result.as_ref().is_ok_and(|&ran| !ran) {
            return Ok(());
        }
        let path = self.artifacts.keep();
        result.with_context(|| {
            format!(
                "portable production compute fixture; artifacts in {}",
                path.display()
            )
        })?;
        println!(
            "Portable production compute fixture: {}",
            path.join("comparison/ai-summary.json").display()
        );
        Ok(())
    }

    fn run(&self, comparison: &ComparisonReport) -> Result<bool> {
        let Some(pr) = comparison.pr_info.as_ref() else {
            return Ok(false);
        };
        let root = self.artifacts.path();
        if !root.join("base").is_dir() && !root.join("candidate").is_dir() {
            return Ok(false); // The automatically selected suite did not export a shader.
        }
        let export = |arm: &str| -> Result<PathBuf> {
            let mut candidates =
                std::fs::read_dir(root.join(arm))?.collect::<Result<Vec<_>, _>>()?;
            candidates.sort_by_key(|file| file.file_name());
            candidates
                .into_iter()
                .map(|file| file.path())
                .find(|path| path.join("index.tsv").is_file())
                .with_context(|| format!("missing verified {arm} shader export"))
        };
        let base = export("base")?;
        let candidate = export("candidate")?;
        let oracle = root.join("oracle");
        let budget = self.deadline.map_or(120, |deadline| {
            deadline
                .saturating_duration_since(Instant::now())
                .as_secs()
                .min(120)
        });
        if budget == 0 {
            bail!("comparison time budget exhausted");
        }
        self.python("root_uav_fixture.py")
            .arg(base.join(format!("{FIXTURE}.guest.bin")))
            .arg(&oracle)
            .run_checked()?;
        let mut pair = self.python("production_pair.py");
        pair.arg("--base-export")
            .arg(base)
            .arg("--candidate-export")
            .arg(candidate)
            .arg("--base-revision")
            .arg(&pr.base_sha)
            .arg("--candidate-revision")
            .arg(&pr.head_sha)
            .args(["--fixture", FIXTURE, "--converter-id", CONVERTER_ID])
            .arg("--manifest")
            .arg(oracle.join("manifest.json"))
            .args([
                "--profile",
                self.profile,
                "--mode",
                &self.mode,
                "--budget",
                &budget.to_string(),
            ])
            .arg("--out")
            .arg(root.join("comparison"));
        if let Some(runner) = self.runner.as_ref() {
            pair.arg("--runner").arg(runner);
        }
        pair.arg("--")
            .arg(&self.converter)
            .args([
                "{input}",
                "--output",
                "{output}",
                "--validate",
                "--ssbo-uav",
                "--ssbo-srv",
                "--no-bda",
            ])
            .run_checked()?;
        Ok(true)
    }

    fn python(&self, script: &str) -> Command {
        let mut command = Command::new(&self.python);
        command
            .arg(self.package.join(script))
            .env("PYTHONDONTWRITEBYTECODE", "1");
        command
    }
}

trait RunChecked {
    fn run_checked(&mut self) -> Result<()>;
}

impl RunChecked for Command {
    fn run_checked(&mut self) -> Result<()> {
        let out = self.output().context("starting portable GPU helper")?;
        if !out.status.success() {
            bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
        }
        Ok(())
    }
}
