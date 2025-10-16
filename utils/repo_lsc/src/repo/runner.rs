use std::path::Path;
use std::process::{Command, Stdio};

fn confirm_and_run(command: &mut Command, interactive: bool) {
    let command_str = format!("{:?}", command);
    if interactive && !crate::prompt_for_confirmation(&command_str) {
        println!("Skipping command.");
        return;
    }
    command.status().expect("Failed to execute command.");
}

pub fn command_exists(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

pub fn get_repo_status(android_build_top: &str) -> String {
    let repo_status = Command::new("repo")
        .arg("status")
        .current_dir(android_build_top)
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to execute repo status.");

    let output = repo_status.wait_with_output().expect("Failed to wait for repo status.");

    String::from_utf8_lossy(&output.stdout).to_string()
}

pub fn start_repo_branch(branch: &str, path: &Path, interactive: bool) {
    let mut command = Command::new("repo");
    command.arg("start").arg(branch).arg(".").current_dir(path);
    confirm_and_run(&mut command, interactive);
}

pub fn add_all_git_files(path: &Path, interactive: bool) {
    let mut command = Command::new("git");
    command.arg("add").arg("-A").current_dir(path);
    confirm_and_run(&mut command, interactive);
}

pub fn add_git_file(file: &str, path: &Path, interactive: bool) {
    let mut command = Command::new("git");
    command.arg("add").arg(file).current_dir(path);
    confirm_and_run(&mut command, interactive);
}

pub fn commit_git_files(message: &str, path: &Path, interactive: bool) {
    let mut command = Command::new("git");
    command.arg("commit").arg("-m").arg(message).current_dir(path);
    confirm_and_run(&mut command, interactive);
}

pub fn git_checkout_new_branch(branch: &str, path: &Path, interactive: bool) {
    let mut command = Command::new("git");
    command.arg("checkout").arg("-b").arg(branch).current_dir(path);
    confirm_and_run(&mut command, interactive);
}

pub fn find_project_for_branch(branch: &str, android_build_top: &str) -> Option<String> {
    let command = format!(
        "if [ $(git rev-parse --verify refs/heads/{} 2>/dev/null) ]; then echo $REPO_PATH; fi",
        branch
    );
    let output = Command::new("repo")
        .arg("forall")
        .arg("-c")
        .arg(&command)
        .current_dir(android_build_top)
        .output()
        .expect("Failed to execute repo forall.");

    let output_str = String::from_utf8_lossy(&output.stdout);
    let project_path = output_str.lines().find(|line| !line.is_empty());
    project_path.map(|s| s.to_string())
}

pub fn upload_repo_branch(
    topic: &Option<String>,
    hashtag: &Option<String>,
    path: &Path,
    interactive: bool,
    auto_yes: bool,
) {
    if auto_yes {
        let mut repo_command = "yes | repo upload -c . --no-verify".to_string();
        if let Some(topic) = topic {
            repo_command.push_str(&format!(" --topic={}", topic));
        }
        if let Some(hashtag) = hashtag {
            repo_command.push_str(&format!(" --hashtag={}", hashtag));
        }
        let mut command = Command::new("bash");
        command.arg("-c").arg(repo_command).current_dir(path);
        confirm_and_run(&mut command, interactive);
    } else {
        let mut command = Command::new("repo");
        command.arg("upload").arg("-c").arg(".").arg("--no-verify");

        if let Some(topic) = topic {
            command.arg("--topic").arg(topic);
        }
        if let Some(hashtag) = hashtag {
            command.arg("--hashtag").arg(hashtag);
        }

        command.current_dir(path);
        confirm_and_run(&mut command, interactive);
    }
}
