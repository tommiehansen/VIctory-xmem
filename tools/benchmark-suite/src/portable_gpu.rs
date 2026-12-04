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
        let mode = std::env::var("BENCH_VULKAN_MODE").unwrap_or_else(|_| "auto".into());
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
        let base = select_export(&root.join("base"), &pr.base_sha)?;
        let candidate = select_export(&root.join("candidate"), &pr.head_sha)?;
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

/* Export directories are created afresh for each comparison. Standard/Full
 * runs may produce several directories per arm. Never let a random tempfile
 * name decide which shader or provenance enters a GPU comparison. */
fn select_export(root: &Path, revision: &str) -> Result<PathBuf> {
    let mut candidates = std::fs::read_dir(root)
        .with_context(|| format!("reading exports in {}", root.display()))?
        .collect::<Result<Vec<_>, _>>()?;
    candidates.sort_by_key(|entry| entry.file_name());
    let mut selected: Option<(PathBuf, Vec<blake3::Hash>)> = None;
    let guest = format!("{FIXTURE}.guest.bin");
    let dxil = format!("{FIXTURE}.dxil");
    let files = [
        "revision.txt",
        "seed.txt",
        "source-evidence.txt",
        "shader-switches.txt",
        "index.tsv",
        guest.as_str(),
        dxil.as_str(),
    ];
    for entry in candidates {
        let path = entry.path();
        if !entry.file_type()?.is_dir() || !path.join("index.tsv").is_file() {
            continue;
        }
        let actual = std::fs::read_to_string(path.join("revision.txt"))?;
        anyhow::ensure!(
            actual.trim() == revision,
            "unexpected export revision in {}",
            path.display()
        );
        let hashes = files
            .iter()
            .map(|file| {
                let file = path.join(file);
                let bytes = std::fs::read(&file)
                    .with_context(|| format!("reading export {}", file.display()))?;
                Ok(blake3::hash(&bytes))
            })
            .collect::<Result<Vec<_>>>()?;
        if let Some((previous, expected)) = &selected {
            anyhow::ensure!(
                hashes == *expected,
                "divergent repeated shader exports: {} and {}",
                previous.display(),
                path.display()
            );
        } else {
            selected = Some((path, hashes));
        }
    }
    selected
        .map(|(path, _)| path)
        .with_context(|| format!("missing complete shader export in {}", root.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_export(root: &Path, name: &str, revision: &str, dxil: &[u8]) -> PathBuf {
        let path = root.join(name);
        std::fs::create_dir(&path).unwrap();
        for (file, bytes) in [
            ("revision.txt".to_owned(), revision.as_bytes()),
            ("seed.txt".to_owned(), b"322".as_slice()),
            ("source-evidence.txt".to_owned(), b"harness_pinned_clean_snapshot".as_slice()),
            ("shader-switches.txt".to_owned(), b"VICTORY_SHADER_OPT=1".as_slice()),
            ("index.tsv".to_owned(), b"complete".as_slice()),
            (format!("{FIXTURE}.guest.bin"), b"guest".as_slice()),
            (format!("{FIXTURE}.dxil"), dxil),
        ] {
            std::fs::write(path.join(file), bytes).unwrap();
        }
        path
    }

    #[test]
    fn identical_exports_select_deterministically() {
        let root = tempfile::tempdir().unwrap();
        let revision = "a".repeat(40);
        write_export(root.path(), "dxil-z", &revision, b"shader");
        let first = write_export(root.path(), "dxil-a", &revision, b"shader");
        std::fs::create_dir(root.path().join("dxil-incomplete")).unwrap();
        assert_eq!(select_export(root.path(), &revision).unwrap(), first);
    }

    #[test]
    fn divergent_export_or_provenance_is_rejected() {
        let root = tempfile::tempdir().unwrap();
        let revision = "a".repeat(40);
        write_export(root.path(), "dxil-a", &revision, b"shader");
        let second = write_export(root.path(), "dxil-b", &revision, b"different");
        assert!(select_export(root.path(), &revision).unwrap_err().to_string().contains("divergent"));
        std::fs::write(second.join(format!("{FIXTURE}.dxil")), b"shader").unwrap();
        std::fs::write(second.join("seed.txt"), b"999").unwrap();
        assert!(select_export(root.path(), &revision).unwrap_err().to_string().contains("divergent"));
    }

    #[test]
    fn missing_or_wrong_revision_is_rejected() {
        let root = tempfile::tempdir().unwrap();
        let revision = "a".repeat(40);
        assert!(select_export(root.path(), &revision).is_err());
        write_export(root.path(), "dxil-a", &"b".repeat(40), b"shader");
        assert!(select_export(root.path(), &revision).unwrap_err().to_string().contains("unexpected export revision"));
    }
}
