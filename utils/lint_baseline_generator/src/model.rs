use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "issues")]
pub struct Issues {
    #[serde(rename = "format")]
    pub format: Option<String>,
    #[serde(rename = "by")]
    pub by: Option<String>,
    #[serde(rename = "type")]
    pub type_: Option<String>,
    #[serde(rename = "client")]
    pub client: Option<String>,
    #[serde(rename = "dependencies")]
    pub dependencies: Option<bool>,
    #[serde(rename = "name")]
    pub name: Option<String>,
    #[serde(rename = "variant")]
    pub variant: Option<String>,
    #[serde(rename = "version")]
    pub version: Option<String>,
    #[serde(rename = "issue", default)]
    pub issues: Vec<Issue>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Issue {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@severity")]
    pub severity: String,
    #[serde(rename = "@category")]
    pub category: String,
    #[serde(rename = "@message")]
    pub message: Option<String>,
    #[serde(rename = "@priority")]
    pub priority: String,
    #[serde(rename = "@summary")]
    pub summary: String,
    #[serde(rename = "@explanation")]
    pub explanation: String,
    #[serde(rename = "@url")]
    pub url: Option<String>,
    #[serde(rename = "@urls")]
    pub urls: Option<String>,
    #[serde(rename = "@errorLine1")]
    pub error_line_1: Option<String>,
    #[serde(rename = "@errorLine2")]
    pub error_line_2: Option<String>,
    #[serde(rename = "location", default)]
    pub locations: Vec<Location>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct Location {
    #[serde(rename = "@file")]
    pub file: String,
    #[serde(rename = "@line")]
    pub line: Option<String>,
    #[serde(rename = "@column")]
    pub column: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
#[serde(rename = "issues")]
pub struct BaselineIssues {
    #[serde(rename = "@format")]
    pub format: Option<String>,
    #[serde(rename = "@by")]
    pub by: Option<String>,
    #[serde(rename = "@type")]
    pub type_: String,
    #[serde(rename = "@client")]
    pub client: String,
    #[serde(rename = "@dependencies")]
    pub dependencies: bool,
    #[serde(rename = "@name")]
    pub name: String,
    #[serde(rename = "@variant")]
    pub variant: String,
    #[serde(rename = "@version")]
    pub version: String,
    #[serde(rename = "issue", default)]
    pub issues: Vec<BaselineIssue>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct BaselineIssue {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@message")]
    pub message: Option<String>,
    #[serde(rename = "@errorLine1")]
    pub error_line_1: Option<String>,
    #[serde(rename = "@errorLine2")]
    pub error_line_2: Option<String>,
    #[serde(rename = "location", default)]
    pub locations: Vec<Location>,
}

impl From<Issues> for BaselineIssues {
    fn from(issues: Issues) -> Self {
        BaselineIssues {
            format: issues.format,
            by: issues.by,
            type_: "baseline".to_string(),
            client: issues.client.unwrap_or_default(),
            dependencies: issues.dependencies.unwrap_or(true),
            name: issues.name.unwrap_or_default(),
            variant: issues.variant.unwrap_or_default(),
            version: issues.version.unwrap_or_default(),
            issues: issues.issues.into_iter().map(BaselineIssue::from).collect(),
        }
    }
}

impl From<Issue> for BaselineIssue {
    fn from(issue: Issue) -> Self {
        BaselineIssue {
            id: issue.id,
            message: issue.message,
            error_line_1: issue.error_line_1,
            error_line_2: issue.error_line_2,
            locations: issue.locations,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct LintReportSummary {
    pub issue_count: usize,
    pub target_count: usize,
    pub issues: Vec<IssueSummary>,
    pub targets: Vec<Target>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename = "target")]
pub struct Target {
    pub name: String,
    pub path: String,
    pub processed_target: String,
    pub skipped_targets: Vec<String>,
    pub issue_count: usize,
    pub issues: Vec<IssueSummary>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct IssueSummary {
    pub id: String,
    pub severity: String,
    pub count: usize,
}
