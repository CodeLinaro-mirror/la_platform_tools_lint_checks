use crate::cli::ClearBaselinesArgs;
use crate::files::bp::{check_for_bpmodify, cleanup_bp_file, find_module_name_in_bp};
use crate::model::LintReportSummary;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn clear_existing_baselines(
    args: ClearBaselinesArgs,
) -> Result<(), Box<dyn std::error::Error>> {
    if !args.dry_run && check_for_bpmodify().is_err() {
        return Ok(());
    }
    let build_top_str = match args.build_top {
        Some(path) => path,
        None => std::env::var("ANDROID_BUILD_TOP")?,
    };
    let summary_path = PathBuf::from(&args.lint_report_summary);
    let full_summary_path = PathBuf::from(&build_top_str).join(summary_path);
    let summary_path = &full_summary_path;
    let content = fs::read_to_string(summary_path)?;
    let summary: LintReportSummary = serde_json::from_str(&content)?;

    let target_name_re = match &args.target_name_regex {
        Some(s) => Some(regex::Regex::new(s)?),
        None => None,
    };

    let mut modules_by_bp = HashMap::new();
    for target in summary.targets {
        if let Some(re) = &target_name_re {
            if !re.is_match(&target.name) {
                continue;
            }
        }
        if let Some(prefix) = &args.target_path_prefix {
            if !target.path.starts_with(prefix) {
                continue;
            }
        }
        modules_by_bp.entry(target.path).or_insert_with(Vec::new).push(target.name);
    }

    let build_top = Path::new(&build_top_str);
    for (path, modules) in modules_by_bp {
        let bp_path = build_top.join(&path).join("Android.bp");
        if args.dry_run {
            println!("Would run bpmodify on {} for modules {:?}", bp_path.display(), modules);
            continue;
        }

        let content = match fs::read_to_string(&bp_path) {
            Ok(c) => c,
            Err(_) => {
                println!(
                    "Warning: Could not read Android.bp file at {}, skipping.",
                    bp_path.display()
                );
                continue;
            }
        };

        let mut verified_modules = std::collections::HashSet::new();
        for module in &modules {
            verified_modules.insert(find_module_name_in_bp(&content, module).unwrap());
        }

        if verified_modules.is_empty() {
            continue;
        }

        let modules_to_run: Vec<String> = verified_modules.into_iter().collect();

        let output = std::process::Command::new("bpmodify")
            .arg("-w")
            .arg("-m")
            .arg(modules_to_run.join(","))
            .arg("-property")
            .arg("lint.baseline_filename")
            .arg("-remove-property")
            .arg(&bp_path)
            .output()?;

        if output.status.success() {
            println!("{}: removed baseline for modules {:?}", bp_path.display(), modules_to_run);
            cleanup_bp_file(&bp_path)?;
            continue;
        }

        // Batch failed, try individually.
        println!(
            "bpmodify failed for modules: {:?}, falling back to individual modification for {}",
            modules_to_run,
            bp_path.display()
        );

        let mut any_success = false;
        for module in &modules_to_run {
            let output = std::process::Command::new("bpmodify")
                .arg("-w")
                .arg("-m")
                .arg(module)
                .arg("-property")
                .arg("lint.baseline_filename")
                .arg("-remove-property")
                .arg(&bp_path)
                .output()?;

            if output.status.success() {
                println!("{}: removed baseline for module {}", bp_path.display(), module);
                any_success = true;
            } else {
                println!(
                    "Failed to run bpmodify for module {} on {}: {}",
                    module,
                    bp_path.display(),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }

        if any_success {
            println!("{}: cleaning up", bp_path.display());
            cleanup_bp_file(&bp_path)?;
        }
    }

    Ok(())
}
