use crate::cli::RunArgs;
use crate::files::{
    bp::{check_for_bpmodify, find_baseline_filename_in_bp, find_module_name_in_bp},
    xml::{check_for_xsltproc, XSLT_STYLESHEET},
};
use crate::model::{BaselineIssues, Issues};
use anyhow::Context;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

pub fn run(args: RunArgs) -> Result<(), Box<dyn std::error::Error>> {
    if !args.dry_run && check_for_bpmodify().is_err() {
        return Ok(());
    }
    if !args.dry_run && check_for_xsltproc().is_err() {
        return Ok(());
    }
    let build_top_str = match args.build_top {
        Some(path) => path,
        None => std::env::var("ANDROID_BUILD_TOP")?,
    };
    let zip_path = PathBuf::from(&args.lint_report_zip);
    let full_zip_path = PathBuf::from(&build_top_str).join(zip_path);
    let zip_path = &full_zip_path;
    let Ok(file) = fs::File::open(zip_path) else {
        println!("Failed to open zip file: {}. Have you run `ANDROID_LINT_SUPPRESS_EXIT_CODE=true m lint-check`?", zip_path.display());
        return Ok(());
    };

    let mut archive = ZipArchive::new(file)?;
    let tmp_dir = tempfile::Builder::new().prefix("lint_baseline").tempdir()?;

    archive.extract(tmp_dir.path())?;

    let mut targets: HashMap<PathBuf, Vec<(String, PathBuf)>> = HashMap::new();

    for entry in walkdir::WalkDir::new(tmp_dir.path()) {
        let entry = entry?;
        let path = entry.path();
        if entry.path().is_dir() {
            continue;
        }
        if entry.file_name() != "lint-report.xml" {
            println!("Skipping {} because it's not lint-report.xml", path.display());
            continue;
        }

        let mut path_parts: Vec<_> = path.strip_prefix(tmp_dir.path())?.components().collect();
        let index = match path_parts
            .iter()
            .position(|&p| p.as_os_str().to_string_lossy().starts_with("android_common"))
        {
            Some(i) if i > 0 => i,
            _ => continue,
        };

        let content = fs::read_to_string(path)?;
        if !content.contains("severity=\"Error\"") {
            continue;
        }

        let target_name = path_parts[index - 1].as_os_str().to_string_lossy().into_owned();
        let target_path: PathBuf = path_parts.drain(..index - 1).collect();

        let target_list = targets.entry(target_path).or_default();
        if !target_list.iter().any(|(name, _)| name == &target_name) {
            target_list.push((target_name, path.to_path_buf()));
        }
    }

    let build_top = Path::new(&build_top_str);
    let bpfmt_path = build_top.join("prebuilts/build-tools/linux-x86/bin/bpfmt");

    let target_name_re = match &args.target_name_regex {
        Some(s) => Some(regex::Regex::new(s)?),
        None => None,
    };

    let mut count = 0;
    for (target_path, all_targets_in_path) in targets.iter() {
        if let Some(prefix) = &args.target_path_prefix {
            if !target_path.starts_with(prefix) {
                continue;
            }
        }

        let filtered_targets_in_path: Vec<_> = all_targets_in_path
            .iter()
            .filter(|(name, _)| target_name_re.as_ref().is_none_or(|re| re.is_match(name)))
            .collect();

        if filtered_targets_in_path.is_empty() {
            continue;
        }

        let dest_dir = build_top.join(target_path);

        let bp_path = dest_dir.join("Android.bp");
        let bp_content = fs::read_to_string(&bp_path).unwrap();

        let is_single = filtered_targets_in_path.len() == 1;
        for (target_name, source_path) in filtered_targets_in_path {
            println!("Processing {}: {}", target_name, source_path.display());
            let mut existing_baseline: Option<(String, BaselineIssues)> = None;

            let module_name = find_module_name_in_bp(&bp_content, target_name).unwrap();
            if let Some(filename) = find_baseline_filename_in_bp(&bp_content, &module_name) {
                let baseline_path = dest_dir.join(&filename);
                let baseline_file = fs::read_to_string(&baseline_path).unwrap();
                let issues = serde_xml_rs::from_str::<BaselineIssues>(&baseline_file)
                    .context(format!(
                        "Failed to parse existing baseline file {}",
                        baseline_path.display()
                    ))
                    .unwrap();
                existing_baseline = Some((filename.clone(), issues));
            }

            let dest_file_name = if let Some((ref filename, _)) = existing_baseline {
                filename.to_string()
            } else if is_single {
                "lint-baseline.xml".to_string()
            } else {
                format!("lint-baseline-{}.xml", target_name)
            };
            let dest_file_path = dest_dir.join(&dest_file_name);

            let content = fs::read_to_string(source_path)?;
            let issues: Issues = serde_xml_rs::from_str(&content)?;
            let mut new_baseline_issues: BaselineIssues = issues.into();

            if !args.issue_id.is_empty() {
                new_baseline_issues.issues.retain(|issue| args.issue_id.contains(&issue.id));
            }

            let baseline_issues_to_write = if let Some((_, mut existing)) = existing_baseline {
                for new_issue in new_baseline_issues.issues {
                    if !existing.issues.contains(&new_issue) {
                        existing.issues.push(new_issue);
                    }
                }
                existing
            } else {
                new_baseline_issues
            };

            let serialized = serde_xml_rs::to_string(&baseline_issues_to_write)?;
            let new_content = if let Some(stripped) =
                serialized.strip_prefix("<?xml version=\"1.0\" encoding=\"UTF-8\"?>")
            {
                stripped.trim_start()
            } else {
                &serialized
            };

            if args.dry_run {
                println!(
                    "{}: would write processed file from {} to {}",
                    target_name,
                    source_path.display(),
                    dest_file_path.display()
                );
                println!(
                    "{}: would format {} with xmlstarlet",
                    target_name,
                    dest_file_path.display()
                );
                println!(
                    "{}: would set baseline_filename to {} in {}",
                    target_name,
                    dest_file_name,
                    bp_path.display()
                );
                println!("{}: would format {}", target_name, bp_path.display());
            } else {
                fs::write(&dest_file_path, new_content)?;
                println!(
                    "{}: processed and wrote file from {} to {}",
                    target_name,
                    source_path.display(),
                    dest_file_path.display()
                );

                let stylesheet_file = tempfile::NamedTempFile::new()?;
                fs::write(&stylesheet_file, XSLT_STYLESHEET)?;

                let xsltproc_output = std::process::Command::new("xsltproc")
                    .arg(stylesheet_file.path())
                    .arg(&dest_file_path)
                    .output()?;
                if xsltproc_output.status.success() {
                    fs::write(&dest_file_path, xsltproc_output.stdout)?;
                    println!("{}: formatted {}", target_name, dest_file_path.display());
                } else {
                    println!(
                        "Failed to run xsltproc on {}: {}",
                        dest_file_path.display(),
                        String::from_utf8_lossy(&xsltproc_output.stderr)
                    );
                }

                let output = std::process::Command::new("bpmodify")
                    .arg("-w")
                    .arg("-m")
                    .arg(&module_name)
                    .arg("-property")
                    .arg("lint.baseline_filename")
                    .arg("-str")
                    .arg(&dest_file_name)
                    .arg(&bp_path)
                    .output()?;
                if !output.status.success() {
                    println!(
                        "Failed to run bpmodify for {} on {}: {}",
                        module_name,
                        bp_path.display(),
                        String::from_utf8_lossy(&output.stderr)
                    );
                } else {
                    println!(
                        "{}: set baseline_filename to {} in {}",
                        module_name,
                        dest_file_name,
                        bp_path.display()
                    );
                    let bpfmt_output =
                        std::process::Command::new(&bpfmt_path).arg("-w").arg(&bp_path).output()?;
                    if !bpfmt_output.status.success() {
                        println!(
                            "Failed to run bpfmt on {}: {}",
                            bp_path.display(),
                            String::from_utf8_lossy(&bpfmt_output.stderr)
                        );
                    } else {
                        println!("{}: formatted {}", module_name, bp_path.display());
                    }
                }
            }
            count += 1;
        }
    }

    println!("{} total baselines generated", count);

    Ok(())
}
