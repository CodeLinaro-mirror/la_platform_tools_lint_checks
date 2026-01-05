//! Utility functions for dealing Android.bp files. BEWARE that these are largely vibe coded and not intended to be bulletproof. They're intended for
//! use ~once per year during a lint version upgrade.
use anyhow::{bail, Result};
use std::fs;
use std::path::Path;

pub fn find_module_name_in_bp(bp_content: &str, module_name: &str) -> Result<String> {
    let module_name_in_quotes = format!("\"{}\"", module_name);
    if bp_content.lines().any(|line| {
        !line.trim().starts_with("//")
            && line.contains("name:")
            && line.contains(&module_name_in_quotes)
    }) {
        return Ok(module_name.to_string());
    } else if let Some(base_module) = module_name.strip_suffix(".impl") {
        let base_module_name_in_quotes = format!("\"{}\"", base_module);
        if bp_content.lines().any(|line| {
            !line.trim().starts_with("//")
                && line.contains("name:")
                && line.contains(&base_module_name_in_quotes)
        }) {
            return Ok(base_module.to_string());
        }
    }
    bail!("Module {module_name} not found in Android.bp")
}

// A more robust parser for Android.bp files to find the baseline_filename property.
pub fn find_baseline_filename_in_bp(bp_content: &str, module_name: &str) -> Option<String> {
    let mut module_content: Option<String> = None;
    let mut current_block = String::new();
    let mut brace_level = 0;

    for line in bp_content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }

        let open_braces = line.matches('{').count();
        let close_braces = line.matches('}').count();

        let starts_block = brace_level == 0 && open_braces > 0;

        if starts_block {
            current_block.clear();
        }

        if brace_level > 0 || starts_block {
            current_block.push_str(line);
            current_block.push('\n');
        }

        brace_level += open_braces;
        brace_level -= close_braces;

        if brace_level == 0 && !current_block.is_empty() {
            let name_pattern = format!("name: \"{}\"", module_name);
            if current_block.contains(&name_pattern) {
                module_content = Some(current_block.clone());
                break;
            }
            current_block.clear();
        }
    }

    if let Some(module_block) = module_content {
        let mut in_lint_block = false;
        let mut lint_brace_level = 0;
        for line in module_block.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }

            if !in_lint_block {
                if trimmed.starts_with("lint:") {
                    in_lint_block = true;
                    lint_brace_level += trimmed.matches('{').count();
                    lint_brace_level -= trimmed.matches('}').count();
                    if trimmed.contains("baseline_filename:") {
                        return trimmed.split('"').nth(1).map(|s| s.to_string());
                    }
                    if lint_brace_level == 0 {
                        in_lint_block = false;
                    }
                }
            } else {
                lint_brace_level += trimmed.matches('{').count();
                lint_brace_level -= trimmed.matches('}').count();
                if trimmed.contains("baseline_filename:") {
                    return trimmed.split('"').nth(1).map(|s| s.to_string());
                }
                if lint_brace_level == 0 {
                    break;
                }
            }
        }
    }

    None
}

/// Cleans up the Android.bp file by removing empty white space lines
/// inside the lint block.
///
/// This is necessary because bpmodify doesn't do this automatically.
pub fn cleanup_bp_file(bp_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string(bp_path)?;
    let lines: Vec<_> = content.lines().collect();
    let mut new_lines: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim().starts_with("lint:") && line.contains('{') {
            let mut lint_block_lines = vec![line.to_string()];
            let mut brace_count =
                line.matches('{').count() as i32 - line.matches('}').count() as i32;
            let mut j = i + 1;
            while j < lines.len() && brace_count > 0 {
                let inner_line = lines[j];
                lint_block_lines.push(inner_line.to_string());
                brace_count += inner_line.matches('{').count() as i32;
                brace_count -= inner_line.matches('}').count() as i32;
                j += 1;
            }

            // We have the full block now in lint_block_lines.
            let inner_content: Vec<_> = if lint_block_lines.len() > 1 {
                lint_block_lines[1..lint_block_lines.len() - 1]
                    .iter()
                    .filter(|l| !l.trim().is_empty())
                    .cloned()
                    .collect()
            } else {
                // Single line block, e.g. `lint: { prop: val }`
                // Check if there is content between the braces.
                let block_content = &lint_block_lines[0];
                let start_brace = block_content.find('{').unwrap();
                let end_brace = block_content.rfind('}').unwrap();
                if block_content[start_brace + 1..end_brace].trim().is_empty() {
                    vec![]
                } else {
                    vec![block_content.clone()]
                }
            };

            if !inner_content.is_empty() {
                if lint_block_lines.len() > 1 {
                    new_lines.push(lint_block_lines[0].clone());
                    new_lines.extend(inner_content);
                    new_lines.push(lint_block_lines.last().unwrap().clone());
                } else {
                    new_lines.extend(inner_content);
                }
            } else {
                // Block is empty, collapse it.
                let first_line = &lint_block_lines[0];
                let indentation = &first_line[..first_line.find("lint:").unwrap_or(0)];
                let last_line = lint_block_lines.last().unwrap();
                let comma = if last_line.trim().ends_with(',') { "," } else { "" };
                new_lines.push(format!("{}lint: {{}}{}", indentation, comma));
            }

            i = j; // Move the outer loop iterator past the processed block
        } else {
            new_lines.push(line.to_string());
            i += 1;
        }
    }
    fs::write(bp_path, new_lines.join("\n") + "\n")?;
    Ok(())
}

pub fn check_for_bpmodify() -> Result<(), Box<dyn std::error::Error>> {
    let bpmodify_check = std::process::Command::new("bpmodify").arg("--help").output();
    if bpmodify_check.is_err() || !bpmodify_check.unwrap().status.success() {
        println!("Error: `bpmodify` not found or not executable.");
        println!("Please run `m bpmodify` and ensure it is in your PATH.");
        // Use a more specific error type if desired.
        return Err("bpmodify check failed".into());
    }
    Ok(())
}
