use clap::Parser;

#[derive(Parser, Debug)]
#[command(about = "A tool for managing lint baselines.", long_about = None, infer_subcommands = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
    #[command(flatten)]
    pub run_args: RunArgs,
}

#[derive(clap::Subcommand, Debug)]
pub enum Commands {
    #[command(
        about = "Generates lint baseline files from a lint-report-xml.zip from a build.",
        long_about = None
    )]
    Run,
    #[command(
        about = "Clears existing lint baseline files based on a lint report summary.",
        long_about = None
    )]
    ClearExistingBaselines(ClearBaselinesArgs),
}

#[derive(clap::Args, Debug)]
#[command(next_line_help = true)]
pub struct RunArgs {
    #[arg(
        long,
        default_value = "out/soong/lint-report-xml.zip",
        help = "Path to the lint-report-xml.zip file to analyze."
    )]
    pub lint_report_zip: String,
    #[arg(
        long,
        help = "Fully qualified path to the top of the build checkout. Defaults to $ANDROID_BUILD_TOP."
    )]
    pub build_top: Option<String>,
    #[arg(long, help = "Prevents file system modifications.")]
    pub dry_run: bool,
    #[arg(long, help = "Regex to filter targets by name.")]
    pub target_name_regex: Option<String>,
    #[arg(long, help = "Prefix to filter targets by path.")]
    pub target_path_prefix: Option<String>,
    #[arg(
        long = "issue-id",
        help = "Only append new issues with the given ID. Can be specified multiple times."
    )]
    pub issue_id: Vec<String>,
}

#[derive(clap::Args, Debug)]
pub struct ClearBaselinesArgs {
    #[arg(
        long,
        default_value = "out/soong/lint-report-summary.json",
        help = "Path to the lint-report-summary.json file to analyze."
    )]
    pub lint_report_summary: String,
    #[arg(
        long,
        help = "Fully qualified path to the top of the build checkout. Defaults to $ANDROID_BUILD_TOP."
    )]
    pub build_top: Option<String>,
    #[arg(long, help = "Prevents file system modifications.")]
    pub dry_run: bool,
    #[arg(long, help = "Regex to filter targets by name.")]
    pub target_name_regex: Option<String>,
    #[arg(long, help = "Prefix to filter targets by path.")]
    pub target_path_prefix: Option<String>,
}
