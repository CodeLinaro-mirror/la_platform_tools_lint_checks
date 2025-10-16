//! Parrses lint report xml output
use clap::Parser;
use serde::{Deserialize, Serialize};
use serde_json::to_string_pretty;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

#[derive(Parser, Debug)]
#[command(
    about = "Analyzes lint-report-xml.zip from a build and produces a JSON summary of lint issues.",
    long_about = None
)]
struct Args {
    #[arg(
        long,
        default_value = "out/soong/lint-report-xml.zip",
        help = "Path to the lint-report-xml.zip file to analyze."
    )]
    lint_report_zip: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename = "issues")]
struct Issues {
    #[serde(rename = "issue", default)]
    issues: Vec<Issue>,
}

#[derive(Debug, Deserialize)]
struct Issue {
    #[serde(rename = "id")]
    id: String,
    #[serde(rename = "severity")]
    severity: String,
}

#[derive(Debug, Default, Serialize)]
struct LintReportSummary {
    issue_count: usize,
    target_count: usize,
    issues: Vec<IssueSummary>,
    targets: Vec<Target>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename = "target")]
struct Target {
    name: String,
    path: String,
    processed_target: String,
    skipped_targets: Vec<String>,
    issue_count: usize,
    issues: Vec<IssueSummary>,
}

#[derive(Clone, Debug, Default, Serialize)]
struct IssueSummary {
    id: String,
    severity: String,
    count: usize,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let zip_path = Path::new(&args.lint_report_zip);
    let Ok(file) = fs::File::open(zip_path) else {
        println!("Failed to open zip file: {}. Have you run `ANDROID_LINT_SUPPRESS_EXIT_CODE=true m lint-check`?", zip_path.display());
        return Ok(());
    };

    let mut archive = ZipArchive::new(file)?;
    let tmp_dir = tempfile::Builder::new().prefix("lint_report").tempdir()?;

    archive.extract(tmp_dir.path())?;

    let mut summary = LintReportSummary::default();
    let mut targets: HashMap<String, Target> = HashMap::new();
    let mut total_issue_summaries: HashMap<String, IssueSummary> = HashMap::new();

    for entry in walkdir::WalkDir::new(tmp_dir.path()) {
        let entry = entry?;
        let path = entry.path();
        let skip_message = || println!("Skipping unexpected file path: {}", path.display());
        if entry.path().is_dir() {
            continue;
        }
        if entry.file_name() != "lint-report.xml" {
            skip_message();
            continue;
        }
        let mut path_parts: Vec<_> = path.strip_prefix(tmp_dir.path())?.components().collect();
        let index = match path_parts
            .iter()
            .position(|&p| p.as_os_str().to_string_lossy().starts_with("android_common"))
        {
            Some(i) if i > 0 => i,
            _ => {
                skip_message();
                continue;
            }
        };

        let target_subdir = path_parts[index].as_os_str().to_string_lossy().into_owned();
        let target_name = path_parts[index - 1].as_os_str().to_string_lossy().into_owned();
        let target_path: PathBuf = path_parts.drain(..index - 1).collect();

        let content = fs::read_to_string(path)?;
        let issues: Issues = serde_xml_rs::from_str(&content)?;

        if let Some(target) = targets.get_mut(&target_name) {
            target.skipped_targets.push(target_subdir.clone());
            continue;
        }

        let mut target = Target {
            name: target_name.clone(),
            path: target_path.display().to_string(),
            processed_target: target_subdir.clone(),
            skipped_targets: Vec::new(),
            issues: Vec::new(),
            issue_count: 0,
        };

        let mut summaries: HashMap<String, IssueSummary> = HashMap::new();

        for issue in issues.issues {
            if issue.severity == "Error" {
                target.issue_count += 1;
                let summary = summaries.entry(issue.id.clone()).or_insert(IssueSummary {
                    id: issue.id.clone(),
                    severity: issue.severity,
                    count: 0,
                });
                summary.count += 1;
            }
        }

        for summary in summaries.values() {
            if summary.count > 0 {
                let total_summary =
                    total_issue_summaries.entry(summary.id.clone()).or_insert(IssueSummary {
                        id: summary.id.clone(),
                        severity: summary.severity.clone(),
                        count: 0,
                    });
                total_summary.count += summary.count;
            }
        }

        target.issues = summaries.values().filter(|&s| s.count > 0).cloned().collect();
        if target.issues.is_empty() {
            continue;
        }

        summary.target_count += 1;
        summary.issue_count += target.issue_count;

        target.issues.sort_by(|a, b| b.count.cmp(&a.count));
        targets.insert(target_name, target);
    }

    let mut targets: Vec<Target> = targets.values().cloned().collect();
    targets.sort_by(|a, b| b.issue_count.cmp(&a.issue_count));
    summary.targets = targets;

    let mut issues: Vec<IssueSummary> = total_issue_summaries.values().cloned().collect();
    issues.sort_by(|a, b| b.count.cmp(&a.count));
    summary.issues = issues;

    println!("{}", to_string_pretty(&summary)?);

    Ok(())
}
