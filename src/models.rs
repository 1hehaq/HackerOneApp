//! Domain models normalized from HackerOne's JSON:API responses, plus cache serialization.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub username: String,
    pub name: String,
    pub profile_picture: Option<String>,
    pub disabled: bool,
    pub created_at: Option<String>,
    pub bio: Option<String>,
    pub website: Option<String>,
    pub location: Option<String>,
    pub reputation: Option<f64>,
    pub rank: Option<i64>,
    pub signal: Option<f64>,
    pub signal_percentile: Option<f64>,
    pub impact: Option<f64>,
    pub impact_percentile: Option<f64>,
    pub hackerone_triager: bool,
    pub user_type: Option<String>,
}

impl Profile {
    pub fn profile_picture_url(&self) -> Option<String> {
        self.profile_picture.as_deref().and_then(normalize_asset_url)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReportSummary {
    pub id: String,
    pub title: String,
    pub state: String,
    pub created_at: Option<String>,
    pub submitted_at: Option<String>,
    pub triaged_at: Option<String>,
    pub closed_at: Option<String>,
    pub last_reporter_activity_at: Option<String>,
    pub last_program_activity_at: Option<String>,
    pub last_activity_at: Option<String>,
    pub last_public_activity_at: Option<String>,
    pub bounty_awarded_at: Option<String>,
    pub disclosed_at: Option<String>,
    pub vulnerability_information: Option<String>,
    pub program_handle: Option<String>,
    pub program_name: Option<String>,
    pub program_profile_picture: Option<String>,
    pub weakness_name: Option<String>,
    pub severity_rating: Option<String>,
    pub bounty_amount: Option<f64>,
    pub bounty_currency: Option<String>,
    pub cve_ids: Vec<String>,
    pub disclosed: bool,
    pub original_report_id: Option<String>,
}

impl ReportSummary {
    pub fn needs_action(&self) -> bool {
        self.state.eq_ignore_ascii_case("needs-more-info")
    }

    pub fn is_resolved(&self) -> bool {
        matches!(
            self.state.to_ascii_lowercase().as_str(),
            "resolved" | "informative" | "not-applicable" | "duplicate" | "spam"
        )
    }

    pub fn state_label(&self) -> String {
        state_label(&self.state)
    }

    pub fn program_label_ref(&self) -> &str {
        self.program_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| self.program_handle.as_deref().filter(|s| !s.trim().is_empty()))
            .unwrap_or("Unknown program")
    }

    pub fn program_logo_url(&self) -> Option<String> {
        self.program_profile_picture.as_deref().and_then(normalize_asset_url)
    }

    pub fn activity_at(&self) -> Option<&str> {
        self.last_public_activity_at
            .as_deref()
            .or(self.last_activity_at.as_deref())
            .or(self.submitted_at.as_deref())
            .or(self.created_at.as_deref())
    }

    pub fn bounty_display(&self) -> Option<String> {
        self.bounty_amount.map(|a| format_money(a, self.bounty_currency.as_deref().unwrap_or("USD")))
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Attachment {
    pub id: String,
    pub file_name: String,
    pub content_type: String,
    pub file_size: u64,
    pub expiring_url: String,
    pub created_at: Option<String>,
}

impl Attachment {
    pub fn size_display(&self) -> String {
        let n = self.file_size;
        if n >= 1_048_576 {
            format!("{:.1} MB", n as f64 / 1_048_576.0)
        } else if n >= 1024 {
            format!("{:.0} KB", n as f64 / 1024.0)
        } else {
            format!("{n} B")
        }
    }

    pub fn is_risky(&self) -> bool {
        let ct = self.content_type.to_ascii_lowercase();
        let name = self.file_name.trim().to_ascii_lowercase();
        let risky_ct = [
            "html", "xhtml", "svg", "javascript", "ecmascript", "executable", "x-msdownload",
            "x-dosexec", "x-msi", "java-archive", "x-sh", "x-shellscript", "x-bat", "x-httpd-php",
            "x-shockwave-flash", "vnd.android.package-archive", "vnd.ms-office", "macroenabled",
            "x-ms-installer", "x-msdos-program", "x-msi", "x-ms-shortcut", "x-ms-registry",
            "pdf", "text/xml", "application/xml", "x-ruby", "x-python", "x-perl",
        ];
        if risky_ct.iter().any(|k| ct.contains(k)) {
            return true;
        }
        let risky_ext = [
            ".html", ".htm", ".xhtml", ".svg", ".svgz", ".js", ".mjs", ".cjs", ".ps1", ".psm1",
            ".vbs", ".vbe", ".jse", ".wsf", ".wsh", ".hta", ".cmd", ".com", ".scr", ".pif",
            ".msi", ".msp", ".dll", ".jar", ".jnlp", ".lnk", ".reg", ".cpl", ".xll", ".exe",
            ".apk", ".bat", ".sh", ".py", ".rb", ".pl", ".php", ".jsp", ".asp", ".aspx",
            ".docm", ".xlsm", ".pptm", ".xlam", ".xla", ".dotm", ".potm", ".ppam",
            ".pdf", ".xml", ".xsl", ".xslt",
        ];
        risky_ext.iter().any(|ext| name.ends_with(ext))
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Activity {
    pub id: String,
    pub kind: String,
    pub message: Option<String>,
    pub internal: bool,
    pub created_at: Option<String>,
    pub actor_name: Option<String>,
    pub actor_username: Option<String>,
    pub actor_profile_picture: Option<String>,
    pub attachments: Vec<Attachment>,
}

impl Activity {
    pub fn actor_label(&self) -> String {
        self.actor_name
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| self.actor_username.clone().filter(|s| !s.trim().is_empty()))
            .unwrap_or_else(|| "HackerOne".to_string())
    }

    pub fn actor_avatar_url(&self) -> Option<String> {
        self.actor_profile_picture.as_deref().and_then(normalize_asset_url)
    }

    pub fn kind_label(&self) -> String {
        let k = self.kind.to_ascii_lowercase();
        if k.contains("comment") {
            "Comment".to_string()
        } else if k.contains("bug-resolved") {
            "Resolved".to_string()
        } else if k.contains("bug-triaged") {
            "Triaged".to_string()
        } else if k.contains("bounty") {
            "Bounty awarded".to_string()
        } else if k.contains("needs-more-info") || k.contains("more-info") {
            "Needs more info".to_string()
        } else if k.contains("disclos") {
            "Disclosure".to_string()
        } else if k.contains("assigned") {
            "Assigned".to_string()
        } else if k.contains("closed") {
            "Closed".to_string()
        } else if k.contains("activity") {
            title_case(&k.trim_start_matches("activity-").replace('-', " "))
        } else {
            "Update".to_string()
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Bounty {
    pub id: String,
    pub amount: Option<f64>,
    pub bonus_amount: Option<f64>,
    pub awarded_amount: Option<f64>,
    pub awarded_bonus_amount: Option<f64>,
    pub awarded_currency: Option<String>,
    pub created_at: Option<String>,
}

impl Bounty {
    pub fn display(&self) -> String {
        let amount = self.awarded_amount.or(self.amount).unwrap_or(0.0);
        let bonus = self.awarded_bonus_amount.or(self.bonus_amount).unwrap_or(0.0);
        let currency = self.awarded_currency.as_deref().unwrap_or("USD");
        if bonus > 0.0 {
            format!("{} + {} bonus", format_money(amount, currency), format_money(bonus, currency))
        } else {
            format_money(amount, currency)
        }
    }

}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Permissions {
    pub can_set_severity: bool,
    pub can_change_weakness: bool,
    pub can_change_structured_scope: bool,
    pub can_manage_collaborators: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DuplicateInfo {
    pub id: String,
    pub title: Option<String>,
    pub state: Option<String>,
    pub severity: Option<String>,
    pub submitted_at: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StructuredScope {
    pub id: String,
    pub asset_identifier: String,
    pub asset_type: String,
    pub eligible_for_bounty: bool,
    pub eligible_for_submission: bool,
    pub instruction: Option<String>,
    pub confidentiality_requirement: Option<String>,
    pub integrity_requirement: Option<String>,
    pub availability_requirement: Option<String>,
    pub max_severity: Option<String>,
    pub reference: Option<String>,
    pub bounty_table_row_id: Option<String>,
}

impl StructuredScope {
    pub fn type_label(&self) -> String {
        match self.asset_type.to_ascii_lowercase().as_str() {
            "url" => "URL".to_string(),
            "domain" => "Domain".to_string(),
            "ip_address" | "ip-address" => "IP address".to_string(),
            "cidr" => "CIDR".to_string(),
            "api" => "API".to_string(),
            "ai_model" => "AI model".to_string(),
            "android" => "Android".to_string(),
            "ios" => "iOS".to_string(),
            "testflight" => "TestFlight".to_string(),
            "other_ipa" => "Other IPA".to_string(),
            "other_apk" => "Other APK".to_string(),
            "apple_store_app_id" => "Apple Store app ID".to_string(),
            "google_play_app_id" => "Google Play app ID".to_string(),
            "windows_app_store_app_id" => "Windows Store app ID".to_string(),
            "aws_cloud_config" => "AWS cloud config".to_string(),
            "source_code" | "source-code" => "Source code".to_string(),
            "hardware" => "Hardware".to_string(),
            "other" => "Other".to_string(),
            other => title_case(other),
        }
    }

    pub fn max_severity_label(&self) -> String {
        match self.max_severity.as_deref() {
            Some("none") => "None".to_string(),
            Some(s) => severity_label(s),
            None => "No limit".to_string(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BountyRow {
    pub id: String,
    pub name: String,
    pub asset_identifier: Option<String>,
    pub description: Option<String>,
    pub default: bool,
    pub use_range: bool,
    pub low: Option<f64>,
    pub low_minimum: Option<f64>,
    pub medium: Option<f64>,
    pub medium_minimum: Option<f64>,
    pub high: Option<f64>,
    pub high_minimum: Option<f64>,
    pub critical: Option<f64>,
    pub critical_minimum: Option<f64>,
}

impl BountyRow {
    pub fn amount_for(&self, severity: &str) -> Option<f64> {
        match severity.to_ascii_lowercase().as_str() {
            "low" => self.low,
            "medium" => self.medium,
            "high" => self.high,
            "critical" => self.critical,
            _ => None,
        }
    }

    pub fn minimum_for(&self, severity: &str) -> Option<f64> {
        match severity.to_ascii_lowercase().as_str() {
            "low" => self.low_minimum,
            "medium" => self.medium_minimum,
            "high" => self.high_minimum,
            "critical" => self.critical_minimum,
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BountyTable {
    pub description: Option<String>,
    pub low_label: Option<String>,
    pub medium_label: Option<String>,
    pub high_label: Option<String>,
    pub critical_label: Option<String>,
    pub reward_groups: bool,
    pub updated_at: Option<String>,
    pub rows: Vec<BountyRow>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProgramUpdate {
    pub id: String,
    pub title: String,
    pub message: String,
    pub created_at: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ScopeExclusion {
    pub id: String,
    pub category: String,
    pub details: String,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PolicyVersion {
    pub id: String,
    pub policy: String,
    pub introduction: Option<String>,
    pub has_open_scope: bool,
    pub pays_within_one_month: bool,
    pub protected_by_gold_standard_safe_harbor: bool,
    pub protected_by_ai_safe_harbor: bool,
    pub disclosure_declaration: Option<String>,
    pub scope_exclusions: Vec<ScopeExclusion>,
    pub created_at: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Weakness {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub external_id: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomField {
    pub id: String,
    pub label: String,
    pub field_type: String,
    pub required: bool,
    pub helper_text: Option<String>,
    pub error_message: Option<String>,
    pub items: Vec<String>,
    pub checkbox_text: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SubmissionRequirements {
    pub signal_requirement: Option<f64>,
    pub asset_required: bool,
    pub weakness_required: bool,
    pub severity_calculation_methods: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SubmissionEligibility {
    pub identity_verification_needed: bool,
    pub subject_to_signal_requirement: bool,
    pub remaining_trial_reports: Option<i64>,
    pub trial_reports_exhausted_reason: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProgramSummary {
    pub id: String,
    pub handle: String,
    pub name: String,
    pub currency: Option<String>,
    pub policy: Option<String>,
    pub profile_picture: Option<String>,
    pub submission_state: Option<String>,
    pub triage_active: Option<bool>,
    pub state: Option<String>,
    pub started_accepting_at: Option<String>,
    pub number_of_reports_for_user: Option<i64>,
    pub number_of_valid_reports_for_user: Option<i64>,
    pub bounty_earned_for_user: Option<f64>,
    pub last_invitation_accepted_at_for_user: Option<String>,
    pub bookmarked: bool,
    pub allows_bounty_splitting: bool,
    pub offers_bounties: bool,
    pub open_scope: bool,
    pub fast_payments: bool,
    pub gold_standard_safe_harbor: bool,
    pub ai_safe_harbor: bool,
    pub gateway: bool,
}

impl ProgramSummary {
    pub fn display_name_ref(&self) -> &str {
        if self.name.trim().is_empty() { &self.handle } else { &self.name }
    }

    pub fn display_name(&self) -> String {
        self.display_name_ref().to_string()
    }

    pub fn initials(&self) -> String {
        initials(self.display_name_ref())
    }

    pub fn logo_url(&self) -> Option<String> {
        self.profile_picture.as_deref().and_then(normalize_asset_url)
    }

    pub fn is_open(&self) -> bool {
        self.submission_state.as_deref().map(|s| s.eq_ignore_ascii_case("open")).unwrap_or(true)
    }

    pub fn tags(&self) -> Vec<&'static str> {
        let mut tags = Vec::new();
        if self.offers_bounties { tags.push("Bounties"); }
        if self.gateway { tags.push("Gateway"); }
        if self.fast_payments { tags.push("Fast payouts"); }
        if self.gold_standard_safe_harbor { tags.push("Gold standard"); }
        if self.ai_safe_harbor { tags.push("AI safe harbor"); }
        if self.open_scope { tags.push("Open scope"); }
        tags
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProgramDetail {
    pub summary: ProgramSummary,
    pub has_required_custom_fields: bool,
    pub credential_instructions: Option<String>,
    pub credentials_available: bool,
    pub disclosure_declaration: Option<String>,
    pub introduction: Option<String>,
    pub platform_standards_exclusions: Vec<String>,
    pub exemplary_standards_exclusions: Vec<String>,
    pub contact_email: Option<String>,
    pub critical_submissions_enabled: bool,
    pub submission_requirements: SubmissionRequirements,
    pub submission_eligibility: SubmissionEligibility,
    pub attachments: Vec<Attachment>,
    pub structured_scopes: Vec<StructuredScope>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProgramExtras {
    pub structured_scopes: Vec<StructuredScope>,
    pub bounty_table: Option<BountyTable>,
    pub updates: Vec<ProgramUpdate>,
    pub policy_versions: Vec<PolicyVersion>,
    pub scope_exclusions: Vec<ScopeExclusion>,
    pub weaknesses: Vec<Weakness>,
    pub custom_fields: Vec<CustomField>,
    pub loaded: bool,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Notification {
    pub id: String,
    pub notification_type: String,
    pub unread: bool,
    pub created_at: Option<String>,
    pub actor_name: Option<String>,
    pub message: Option<String>,
    pub url: Option<String>,
    pub report_id: Option<String>,
    pub report_title: Option<String>,
    pub report_state: Option<String>,
    pub program_name: Option<String>,
    pub content_tier: String,
}

impl Notification {
    pub fn route(&self) -> String {
        if let Some(id) = &self.report_id {
            if !id.is_empty() { return format!("report/{id}"); }
        }
        if let Some(url) = &self.url {
            let raw = url.trim();
            let path = raw
                .strip_prefix("https://hackerone.com/")
                .or_else(|| raw.strip_prefix("http://hackerone.com/"))
                .unwrap_or(raw)
                .trim_start_matches('/');
            if let Some(id) = path.strip_prefix("reports/") {
                let id = id.split(['/', '?', '#']).next().unwrap_or("");
                if !id.is_empty() { return format!("report/{id}"); }
            }
            if let Some(handle) = path.strip_prefix("programs/") {
                let handle = handle.split(['/', '?', '#']).next().unwrap_or("");
                if !handle.is_empty() { return format!("program/{handle}"); }
            }
        }
        "notifications".to_string()
    }

    pub fn title(&self) -> String {
        if self.content_tier.eq_ignore_ascii_case("none") {
            return "New HackerOne notification".to_string();
        }
        self.program_name
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| self.actor_name.clone().filter(|s| !s.trim().is_empty()))
            .unwrap_or_else(|| "HackerOne".to_string())
    }

    pub fn body(&self) -> String {
        if self.content_tier.eq_ignore_ascii_case("none") {
            return "Open HackerOne to view this update.".to_string();
        }
        self.message
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| self.report_title.clone())
            .unwrap_or_else(|| "You have a new notification.".to_string())
    }

    pub fn display_program(&self) -> Option<String> {
        if self.content_tier.eq_ignore_ascii_case("none") {
            return None;
        }
        self.program_name.clone().filter(|s| !s.trim().is_empty())
    }

    pub fn display_type_label(&self) -> String {
        if self.content_tier.eq_ignore_ascii_case("none") {
            "Update".to_string()
        } else {
            self.type_label()
        }
    }

    pub fn type_label(&self) -> String {
        let t = self.notification_type.to_ascii_lowercase();
        if t.contains("comment") { "Comment".to_string() }
        else if t.contains("bounty") { "Bounty".to_string() }
        else if t.contains("state") || t.contains("triaged") || t.contains("resolved") { "Status".to_string() }
        else if t.contains("invitation") { "Invitation".to_string() }
        else if t.contains("payout") { "Payout".to_string() }
        else if t.contains("mention") { "Mention".to_string() }
        else if t.contains("report") { "Report".to_string() }
        else { "Update".to_string() }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Invitation {
    pub id: String,
    pub state: String,
    pub source: Option<String>,
    pub message: Option<String>,
    pub expires_at: Option<String>,
    pub terms_accepted_at: Option<String>,
    pub accepted_at: Option<String>,
    pub program_handle: Option<String>,
    pub program_name: Option<String>,
}

impl Invitation {
    pub fn program_label(&self) -> String {
        self.program_name
            .clone()
            .or_else(|| self.program_handle.clone())
            .unwrap_or_else(|| "Private program".to_string())
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Earning {
    pub id: String,
    pub kind: String,
    pub amount: f64,
    pub created_at: Option<String>,
    pub program_handle: Option<String>,
    pub program_name: Option<String>,
    pub report_id: Option<String>,
    pub report_title: Option<String>,
    pub currency: Option<String>,
}

impl Earning {
    pub fn type_label(&self) -> String {
        match self.kind.as_str() {
            "earning-bounty-earned" => "Bounty".to_string(),
            "earning-retest-completed" => "Retest".to_string(),
            "earning-pentest-completed" => "Pentest".to_string(),
            other => title_case(&other.replace('-', " ")),
        }
    }

    pub fn program_label(&self) -> String {
        self.program_name
            .clone()
            .or_else(|| self.program_handle.clone())
            .unwrap_or_else(|| "HackerOne".to_string())
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Payout {
    pub id: String,
    pub amount: f64,
    pub paid_out_at: Option<String>,
    pub reference: Option<String>,
    pub payout_provider: Option<String>,
    pub status: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HacktivityItem {
    pub id: String,
    pub title: String,
    pub substate: Option<String>,
    pub url: Option<String>,
    pub disclosed_at: Option<String>,
    pub submitted_at: Option<String>,
    pub disclosed: bool,
    pub cve_ids: Vec<String>,
    pub cwe: Option<String>,
    pub severity_rating: Option<String>,
    pub votes: Option<i64>,
    pub total_awarded_amount: Option<f64>,
    pub latest_disclosable_action: Option<String>,
    pub latest_disclosable_activity_at: Option<String>,
    pub program_handle: Option<String>,
    pub program_name: Option<String>,
    pub program_profile_picture: Option<String>,
    pub reporter_name: Option<String>,
    pub reporter_profile_picture: Option<String>,
    pub summary: Option<String>,
}

impl HacktivityItem {
    pub fn program_label_ref(&self) -> &str {
        self.program_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| self.program_handle.as_deref().filter(|s| !s.trim().is_empty()))
            .unwrap_or("HackerOne")
    }

    pub fn program_logo_url(&self) -> Option<String> {
        self.program_profile_picture.as_deref().and_then(normalize_asset_url)
    }

    pub fn reporter_avatar_url(&self) -> Option<String> {
        self.reporter_profile_picture.as_deref().and_then(normalize_asset_url)
    }

    pub fn activity_at(&self) -> Option<&str> {
        self.disclosed_at
            .as_deref()
            .or(self.latest_disclosable_activity_at.as_deref())
            .or(self.submitted_at.as_deref())
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReportIntent {
    pub id: String,
    pub title: String,
    pub description: String,
    pub state: String,
    pub has_failing_jobs: bool,
    pub has_canceled_jobs: bool,
    pub job_status_by_type: Vec<(String, String)>,
    pub metadata: Vec<(String, String)>,
    pub program_handle: Option<String>,
    pub program_name: Option<String>,
    pub program_id: Option<String>,
    pub report_id: Option<String>,
}

impl ReportIntent {
    pub fn state_label(&self) -> String {
        match self.state.as_str() {
            "ready_to_submit" => "Ready to submit".to_string(),
            "pending" => "Processing".to_string(),
            "submitted" => "Submitted".to_string(),
            "draft" => "Draft".to_string(),
            other => title_case(&other.replace('_', " ")),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CacheData {
    pub profile: Option<Profile>,
    pub reports: Vec<ReportSummary>,
    pub programs: Vec<ProgramSummary>,
    pub notifications: Vec<Notification>,
    pub balance: Option<f64>,
    pub earnings: Vec<Earning>,
    pub payouts: Vec<Payout>,
    pub invitations: Vec<Invitation>,
    pub hacktivity: Vec<HacktivityItem>,
    pub intents: Vec<ReportIntent>,
    pub read_notification_ids: Vec<String>,
    pub seen_notification_ids: Vec<String>,
    pub last_sync: Option<u64>,
    pub username: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    pub notifications_enabled: bool,
    pub poll_seconds: u64,
    pub capture_block: bool,
    pub lock_enabled: bool,
    pub reduce_motion: bool,
    pub compact: bool,
    pub font: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self::default_settings()
    }
}

impl Settings {
    pub fn default_settings() -> Self {
        Self {
            theme: "dark".to_string(),
            notifications_enabled: true,
            poll_seconds: 30,
            capture_block: true,
            lock_enabled: false,
            reduce_motion: false,
            compact: true,
            font: "app".to_string(),
        }
    }
}

// ---------------------------------------------------------------------------
// JSON:API normalization
// ---------------------------------------------------------------------------

fn attr<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.get("attributes").and_then(|a| a.get(key))
}

fn str_attr(v: &Value, key: &str) -> Option<String> {
    attr(v, key).and_then(|x| x.as_str()).map(|s| s.to_string())
}

fn bool_attr(v: &Value, key: &str) -> Option<bool> {
    attr(v, key).and_then(|x| x.as_bool())
}

fn num_attr(v: &Value, key: &str) -> Option<f64> {
    attr(v, key).and_then(|x| {
        x.as_f64().or_else(|| x.as_str().and_then(|s| s.parse::<f64>().ok()))
    })
}

fn int_attr(v: &Value, key: &str) -> Option<i64> {
    attr(v, key).and_then(|x| {
        x.as_i64().or_else(|| x.as_str().and_then(|s| s.parse::<i64>().ok()))
    })
}

fn rel<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.get("relationships")
        .and_then(|r| r.get(key))
        .and_then(|r| r.get("data"))
        .filter(|d| !d.is_null())
}

fn rel_str(v: &Value, key: &str, attr_key: &str) -> Option<String> {
    rel(v, key).and_then(|d| str_attr(d, attr_key))
}

fn picture_attr(v: &Value, key: &str) -> Option<String> {
    let raw = attr(v, key)?;
    if let Some(s) = raw.as_str() {
        return Some(s.to_string());
    }
    let obj = raw.as_object()?;
    for size in ["260x260", "110x110", "82x82", "62x62"] {
        if let Some(s) = obj.get(size).and_then(|x| x.as_str()) {
            if !s.trim().is_empty() {
                return Some(s.to_string());
            }
        }
    }
    for key in ["url", "original", "large", "medium", "small"] {
        if let Some(s) = obj.get(key).and_then(|x| x.as_str()) {
            if !s.trim().is_empty() {
                return Some(s.to_string());
            }
        }
    }
    None
}

fn rel_picture(v: &Value, key: &str) -> Option<String> {
    rel(v, key).and_then(|d| picture_attr(d, "profile_picture"))
}

fn normalize_asset_url(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    let lower = raw.to_ascii_lowercase();
    if lower.contains("/assets/avatars/default") || lower.contains("add-team") {
        return None;
    }
    if let Some(rest) = raw.strip_prefix("http://") {
        Some(format!("https://{rest}"))
    } else if raw.starts_with("https://") {
        Some(raw.to_string())
    } else if let Some(rest) = raw.strip_prefix("//") {
        Some(format!("https://{rest}"))
    } else if let Some(rest) = raw.strip_prefix('/') {
        Some(format!("https://hackerone.com/{rest}"))
    } else {
        Some(format!("https://hackerone.com/{raw}"))
    }
}

fn rel_num(v: &Value, key: &str, attr_key: &str) -> Option<f64> {
    rel(v, key).and_then(|d| num_attr(d, attr_key))
}


fn id_of(v: &Value) -> String {
    match v.get("id") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn string_list(v: &Value, key: &str) -> Vec<String> {
    attr(v, key)
        .and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default()
}

pub fn parse_profile(v: &Value) -> Profile {
    let d = v.get("data").unwrap_or(v);
    Profile {
        username: str_attr(d, "username").unwrap_or_default(),
        name: str_attr(d, "name").unwrap_or_default(),
        profile_picture: picture_attr(d, "profile_picture"),
        disabled: bool_attr(d, "disabled").unwrap_or(false),
        created_at: str_attr(d, "created_at"),
        bio: str_attr(d, "bio"),
        website: str_attr(d, "website"),
        location: str_attr(d, "location"),
        reputation: num_attr(d, "reputation"),
        rank: int_attr(d, "rank"),
        signal: num_attr(d, "signal"),
        signal_percentile: num_attr(d, "signal_percentile"),
        impact: num_attr(d, "impact"),
        impact_percentile: num_attr(d, "impact_percentile"),
        hackerone_triager: bool_attr(d, "hackerone_triager").unwrap_or(false),
        user_type: str_attr(d, "user_type"),
    }
}

pub fn parse_attachment(v: &Value) -> Attachment {
    Attachment {
        id: id_of(v),
        file_name: str_attr(v, "file_name").unwrap_or_else(|| "attachment".to_string()),
        content_type: str_attr(v, "content_type").unwrap_or_else(|| "application/octet-stream".to_string()),
        file_size: int_attr(v, "file_size").unwrap_or(0).max(0) as u64,
        expiring_url: str_attr(v, "expiring_url").unwrap_or_default(),
        created_at: str_attr(v, "created_at"),
    }
}

pub fn parse_report_summary(v: &Value) -> ReportSummary {
    let v = v.get("data").unwrap_or(v);
    let mut cve_ids = string_list(v, "cve_ids");
    if cve_ids.is_empty() {
        if let Some(arr) = attr(v, "cve_ids").and_then(|x| x.as_array()) {
            cve_ids = arr.iter().filter_map(|x| x.as_str().map(str::to_string)).collect();
        }
    }
    let bounties = rel(v, "bounties").and_then(|d| d.as_array());
    let mut bounty_amount = None;
    let mut bounty_currency = None;
    if let Some(arr) = bounties {
        let mut total = 0.0;
        let mut any = false;
        for b in arr {
            let base = num_attr(b, "awarded_amount").or_else(|| num_attr(b, "amount"));
            let bonus = num_attr(b, "awarded_bonus_amount").or_else(|| num_attr(b, "bonus_amount"));
            if base.is_some() || bonus.is_some() {
                any = true;
                total += base.unwrap_or(0.0) + bonus.unwrap_or(0.0);
            }
            if bounty_currency.is_none() {
                bounty_currency = str_attr(b, "awarded_currency");
            }
        }
        if any {
            bounty_amount = Some(total);
        }
    }
    ReportSummary {
        id: id_of(v),
        title: str_attr(v, "title").unwrap_or_else(|| "Untitled report".to_string()),
        state: str_attr(v, "state").unwrap_or_default(),
        created_at: str_attr(v, "created_at"),
        submitted_at: str_attr(v, "submitted_at"),
        triaged_at: str_attr(v, "triaged_at"),
        closed_at: str_attr(v, "closed_at"),
        last_reporter_activity_at: str_attr(v, "last_reporter_activity_at"),
        last_program_activity_at: str_attr(v, "last_program_activity_at"),
        last_activity_at: str_attr(v, "last_activity_at"),
        last_public_activity_at: str_attr(v, "last_public_activity_at"),
        bounty_awarded_at: str_attr(v, "bounty_awarded_at"),
        disclosed_at: str_attr(v, "disclosed_at"),
        vulnerability_information: str_attr(v, "vulnerability_information"),
        program_handle: rel_str(v, "program", "handle"),
        program_name: rel_str(v, "program", "name"),
        program_profile_picture: rel_picture(v, "program"),
        weakness_name: rel_str(v, "weakness", "name"),
        severity_rating: rel_str(v, "severity", "rating"),
        bounty_amount,
        bounty_currency,
        cve_ids,
        disclosed: bool_attr(v, "disclosed").unwrap_or(false) || attr(v, "disclosed_at").is_some_and(|x| !x.is_null()),
        original_report_id: str_attr(v, "original_report_id"),
    }
}

pub fn parse_report_detail(v: &Value) -> (ReportSummary, ReportDetail) {
    let d = v.get("data").unwrap_or(v);
    let summary = parse_report_summary(d);
    let mut activities = Vec::new();
    if let Some(arr) = rel(d, "activities").and_then(|x| x.as_array()) {
        for a in arr {
            let mut attachments = Vec::new();
            if let Some(atts) = rel(a, "attachments").and_then(|x| x.as_array()) {
                attachments = atts.iter().map(parse_attachment).collect();
            }
            activities.push(Activity {
                id: id_of(a),
                kind: a.get("type").and_then(|x| x.as_str()).unwrap_or("activity").to_string(),
                message: str_attr(a, "message"),
                internal: bool_attr(a, "internal").unwrap_or(false),
                created_at: str_attr(a, "created_at"),
                actor_name: rel_str(a, "actor", "name"),
                actor_username: rel_str(a, "actor", "username"),
                actor_profile_picture: rel_picture(a, "actor"),
                attachments,
            });
        }
    }
    let mut attachments = Vec::new();
    if let Some(arr) = rel(d, "attachments").and_then(|x| x.as_array()) {
        attachments = arr.iter().map(parse_attachment).collect();
    }
    let mut bounties = Vec::new();
    if let Some(arr) = rel(d, "bounties").and_then(|x| x.as_array()) {
        for b in arr {
            bounties.push(Bounty {
                id: id_of(b),
                amount: num_attr(b, "amount"),
                bonus_amount: num_attr(b, "bonus_amount"),
                awarded_amount: num_attr(b, "awarded_amount"),
                awarded_bonus_amount: num_attr(b, "awarded_bonus_amount"),
                awarded_currency: str_attr(b, "awarded_currency"),
                created_at: str_attr(b, "created_at"),
            });
        }
    }
    let mut swag = Vec::new();
    if let Some(arr) = rel(d, "swag").and_then(|x| x.as_array()) {
        for s in arr {
            if let Some(name) = str_attr(s, "name").or_else(|| str_attr(s, "description")) {
                swag.push(name);
            } else if bool_attr(s, "sent").unwrap_or(false) {
                swag.push("Swag sent".to_string());
            } else if str_attr(s, "created_at").is_some() {
                swag.push("Swag requested".to_string());
            }
        }
    }
    let mut summaries = Vec::new();
    if let Some(arr) = rel(d, "summaries").and_then(|x| x.as_array()) {
        for s in arr {
            if let Some(text) = str_attr(s, "content").or_else(|| str_attr(s, "summary")).or_else(|| str_attr(s, "message")) {
                summaries.push(text);
            }
        }
    }
    let duplicate_of = rel(d, "duplicate_of")
        .map(|dup| DuplicateInfo {
            id: id_of(dup),
            title: str_attr(dup, "title"),
            state: str_attr(dup, "state"),
            severity: str_attr(dup, "severity_rating"),
            submitted_at: str_attr(dup, "submitted_at"),
        })
        .filter(|dup| !dup.id.is_empty());
    let permissions_known = attr(d, "permissions").is_some();
    let permissions = attr(d, "permissions")
        .map(|p| Permissions {
            can_set_severity: p.get("can_set_severity").and_then(|x| x.as_bool()).unwrap_or(false),
            can_change_weakness: p.get("can_change_weakness").and_then(|x| x.as_bool()).unwrap_or(false),
            can_change_structured_scope: p.get("can_change_structured_scope").and_then(|x| x.as_bool()).unwrap_or(false),
            can_manage_collaborators: p.get("can_manage_collaborators").and_then(|x| x.as_bool()).unwrap_or(false),
        })
        .unwrap_or_default();
    let structured_scope = rel(d, "structured_scope").map(parse_structured_scope);
    let detail = ReportDetail {
        reporter_name: rel_str(d, "reporter", "name").or_else(|| rel_str(d, "reporter", "username")),
        reporter_profile_picture: rel_picture(d, "reporter"),
        assignee_name: rel_str(d, "assignee", "name").or_else(|| rel_str(d, "assignee", "username")),
        severity_score: rel_num(d, "severity", "score"),
        severity_rating: rel_str(d, "severity", "rating"),
        weakness_name: rel_str(d, "weakness", "name"),
        weakness_description: rel_str(d, "weakness", "description"),
        structured_scope,
        activities,
        attachments,
        bounties,
        swag,
        summaries,
        duplicate_of,
        permissions,
        permissions_known,
        subscribed: bool_attr(d, "subscribed").unwrap_or(false),
        self_closed: bool_attr(d, "self_closed").unwrap_or(false),
        comments_closed: bool_attr(d, "comments_closed").unwrap_or(false),
        source: str_attr(d, "source"),
    };
    (summary, detail)
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReportDetail {
    pub reporter_name: Option<String>,
    pub reporter_profile_picture: Option<String>,
    pub assignee_name: Option<String>,
    pub severity_score: Option<f64>,
    pub severity_rating: Option<String>,
    pub weakness_name: Option<String>,
    pub weakness_description: Option<String>,
    pub structured_scope: Option<StructuredScope>,
    pub activities: Vec<Activity>,
    pub attachments: Vec<Attachment>,
    pub bounties: Vec<Bounty>,
    pub swag: Vec<String>,
    pub summaries: Vec<String>,
    pub duplicate_of: Option<DuplicateInfo>,
    pub permissions: Permissions,
    pub permissions_known: bool,
    pub subscribed: bool,
    pub self_closed: bool,
    pub comments_closed: bool,
    pub source: Option<String>,
}

pub fn parse_structured_scope(v: &Value) -> StructuredScope {
    StructuredScope {
        id: id_of(v),
        asset_identifier: str_attr(v, "asset_identifier").unwrap_or_default(),
        asset_type: str_attr(v, "asset_type").unwrap_or_default(),
        eligible_for_bounty: bool_attr(v, "eligible_for_bounty").unwrap_or(false),
        eligible_for_submission: bool_attr(v, "eligible_for_submission").unwrap_or(false),
        instruction: str_attr(v, "instruction"),
        confidentiality_requirement: str_attr(v, "confidentiality_requirement"),
        integrity_requirement: str_attr(v, "integrity_requirement"),
        availability_requirement: str_attr(v, "availability_requirement"),
        max_severity: str_attr(v, "max_severity"),
        reference: str_attr(v, "reference"),
        bounty_table_row_id: rel(v, "bounty_table_row").map(id_of).filter(|s| !s.is_empty()),
    }
}

pub fn parse_program_summary(v: &Value) -> ProgramSummary {
    ProgramSummary {
        id: id_of(v),
        handle: str_attr(v, "handle").unwrap_or_default(),
        name: str_attr(v, "name").unwrap_or_default(),
        currency: str_attr(v, "currency"),
        policy: str_attr(v, "policy"),
        profile_picture: picture_attr(v, "profile_picture"),
        submission_state: str_attr(v, "submission_state"),
        triage_active: bool_attr(v, "triage_active"),
        state: str_attr(v, "state"),
        started_accepting_at: str_attr(v, "started_accepting_at"),
        number_of_reports_for_user: int_attr(v, "number_of_reports_for_user"),
        number_of_valid_reports_for_user: int_attr(v, "number_of_valid_reports_for_user"),
        bounty_earned_for_user: num_attr(v, "bounty_earned_for_user"),
        last_invitation_accepted_at_for_user: str_attr(v, "last_invitation_accepted_at_for_user"),
        bookmarked: bool_attr(v, "bookmarked").unwrap_or(false),
        allows_bounty_splitting: bool_attr(v, "allows_bounty_splitting").unwrap_or(false),
        offers_bounties: bool_attr(v, "offers_bounties").unwrap_or(false),
        open_scope: bool_attr(v, "open_scope").unwrap_or(false),
        fast_payments: bool_attr(v, "fast_payments").unwrap_or(false),
        gold_standard_safe_harbor: bool_attr(v, "gold_standard_safe_harbor").unwrap_or(false),
        ai_safe_harbor: bool_attr(v, "ai_safe_harbor").unwrap_or(false),
        gateway: bool_attr(v, "gateway").unwrap_or(false),
    }
}

pub fn parse_program_detail(v: &Value) -> ProgramDetail {
    let d = v.get("data").unwrap_or(v);
    let summary = parse_program_summary(d);
    let mut attachments = Vec::new();
    if let Some(arr) = rel(d, "attachments").and_then(|x| x.as_array()) {
        attachments = arr.iter().map(parse_attachment).collect();
    }
    let mut structured_scopes = Vec::new();
    if let Some(arr) = rel(d, "structured_scopes").and_then(|x| x.as_array()) {
        structured_scopes = arr.iter().map(parse_structured_scope).collect();
    }
    let req = attr(d, "submission_requirements");
    let elig = attr(d, "submission_eligibility");
    let mut platform_exclusions = Vec::new();
    if let Some(arr) = attr(d, "platform_standards_exclusions").and_then(|x| x.as_array()) {
        for e in arr {
            let standard = e.get("platform_standard").and_then(|x| x.as_str()).unwrap_or("");
            let just = e.get("justification").and_then(|x| x.as_str()).unwrap_or("");
            if just.trim().is_empty() {
                platform_exclusions.push(standard.to_string());
            } else {
                platform_exclusions.push(format!("{standard}: {just}"));
            }
        }
    }
    let mut exemplary_exclusions = Vec::new();
    if let Some(arr) = attr(d, "exemplary_standards_exclusions").and_then(|x| x.as_array()) {
        for e in arr {
            if let Some(s) = e.as_str() {
                exemplary_exclusions.push(s.to_string());
            } else {
                let standard = e.get("platform_standard").and_then(|x| x.as_str()).unwrap_or("");
                let just = e.get("justification").and_then(|x| x.as_str()).unwrap_or("");
                if just.trim().is_empty() {
                    exemplary_exclusions.push(standard.to_string());
                } else {
                    exemplary_exclusions.push(format!("{standard}: {just}"));
                }
            }
        }
    }
    ProgramDetail {
        summary,
        has_required_custom_fields: bool_attr(d, "has_required_custom_fields").unwrap_or(false),
        credential_instructions: str_attr(d, "credential_instructions"),
        credentials_available: bool_attr(d, "credentials_available").unwrap_or(false),
        disclosure_declaration: str_attr(d, "disclosure_declaration"),
        introduction: str_attr(d, "introduction"),
        platform_standards_exclusions: platform_exclusions,
        exemplary_standards_exclusions: exemplary_exclusions,
        contact_email: str_attr(d, "contact_email"),
        critical_submissions_enabled: bool_attr(d, "critical_submissions_enabled").unwrap_or(false),
        submission_requirements: SubmissionRequirements {
            signal_requirement: req.and_then(|r| r.get("signal_requirement")).and_then(|x| x.as_f64()),
            asset_required: req.and_then(|r| r.get("asset_required")).and_then(|x| x.as_bool()).unwrap_or(false),
            weakness_required: req.and_then(|r| r.get("weakness_required")).and_then(|x| x.as_bool()).unwrap_or(false),
            severity_calculation_methods: req
                .and_then(|r| r.get("severity_calculation_methods"))
                .and_then(|x| x.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
                .unwrap_or_default(),
        },
        submission_eligibility: SubmissionEligibility {
            identity_verification_needed: elig.and_then(|r| r.get("identity_verification_needed")).and_then(|x| x.as_bool()).unwrap_or(false),
            subject_to_signal_requirement: elig.and_then(|r| r.get("subject_to_signal_requirement")).and_then(|x| x.as_bool()).unwrap_or(false),
            remaining_trial_reports: elig.and_then(|r| r.get("remaining_trial_reports")).and_then(|x| x.as_i64()),
            trial_reports_exhausted_reason: elig.and_then(|r| r.get("trial_reports_exhausted_reason")).and_then(|x| x.as_str()).map(str::to_string),
        },
        attachments,
        structured_scopes,
    }
}

pub fn parse_bounty_table(v: &Value) -> BountyTable {
    let d = v.get("data").unwrap_or(v);
    let mut rows = Vec::new();
    if let Some(arr) = rel(d, "bounty_table_rows").and_then(|x| x.as_array()) {
        for r in arr {
            let asset = rel(r, "structured_scope").and_then(|s| str_attr(s, "asset_identifier"));
            let name = str_attr(r, "name")
                .filter(|s| !s.trim().is_empty())
                .or_else(|| asset.clone())
                .unwrap_or_else(|| "Rewards".to_string());
            rows.push(BountyRow {
                id: id_of(r),
                name,
                asset_identifier: asset,
                description: str_attr(r, "description"),
                default: bool_attr(r, "default").unwrap_or(false),
                use_range: bool_attr(r, "use_range").unwrap_or(false),
                low: num_attr(r, "low"),
                low_minimum: num_attr(r, "low_minimum"),
                medium: num_attr(r, "medium"),
                medium_minimum: num_attr(r, "medium_minimum"),
                high: num_attr(r, "high"),
                high_minimum: num_attr(r, "high_minimum"),
                critical: num_attr(r, "critical"),
                critical_minimum: num_attr(r, "critical_minimum"),
            });
        }
    }
    BountyTable {
        description: str_attr(d, "description"),
        low_label: str_attr(d, "low_label"),
        medium_label: str_attr(d, "medium_label"),
        high_label: str_attr(d, "high_label"),
        critical_label: str_attr(d, "critical_label"),
        reward_groups: bool_attr(d, "reward_groups").unwrap_or(false),
        updated_at: str_attr(d, "updated_at"),
        rows,
    }
}

pub fn parse_program_update(v: &Value) -> ProgramUpdate {
    ProgramUpdate {
        id: id_of(v),
        title: str_attr(v, "title").unwrap_or_else(|| "Program update".to_string()),
        message: str_attr(v, "message").unwrap_or_default(),
        created_at: str_attr(v, "created_at"),
    }
}

pub fn parse_scope_exclusion(v: &Value) -> ScopeExclusion {
    ScopeExclusion {
        id: id_of(v),
        category: str_attr(v, "category").unwrap_or_else(|| "Excluded".to_string()),
        details: str_attr(v, "details").unwrap_or_default(),
        created_at: str_attr(v, "created_at"),
        updated_at: str_attr(v, "updated_at"),
    }
}

pub fn parse_policy_version(v: &Value) -> PolicyVersion {
    let mut exclusions = Vec::new();
    if let Some(arr) = attr(v, "scope_exclusions").and_then(|x| x.as_array()) {
        for e in arr {
            exclusions.push(ScopeExclusion {
                id: String::new(),
                category: e.get("category").and_then(|x| x.as_str()).unwrap_or("Excluded").to_string(),
                details: e.get("details").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                created_at: None,
                updated_at: None,
            });
        }
    }
    PolicyVersion {
        id: id_of(v),
        policy: str_attr(v, "policy").unwrap_or_default(),
        introduction: str_attr(v, "introduction"),
        has_open_scope: bool_attr(v, "has_open_scope").unwrap_or(false),
        pays_within_one_month: bool_attr(v, "pays_within_one_month").unwrap_or(false),
        protected_by_gold_standard_safe_harbor: bool_attr(v, "protected_by_gold_standard_safe_harbor").unwrap_or(false),
        protected_by_ai_safe_harbor: bool_attr(v, "protected_by_ai_safe_harbor").unwrap_or(false),
        disclosure_declaration: str_attr(v, "disclosure_declaration"),
        scope_exclusions: exclusions,
        created_at: str_attr(v, "created_at"),
    }
}

pub fn parse_weakness(v: &Value) -> Weakness {
    Weakness {
        id: id_of(v),
        name: str_attr(v, "name").unwrap_or_else(|| "Weakness".to_string()),
        description: str_attr(v, "description"),
        external_id: str_attr(v, "external_id"),
        created_at: str_attr(v, "created_at"),
    }
}

pub fn parse_custom_field(v: &Value) -> CustomField {
    let items = attr(v, "items")
        .and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    CustomField {
        id: id_of(v),
        label: str_attr(v, "label").unwrap_or_else(|| "Question".to_string()),
        field_type: str_attr(v, "field_type").unwrap_or_else(|| "Text".to_string()),
        required: bool_attr(v, "required").unwrap_or(false),
        helper_text: str_attr(v, "helper_text"),
        error_message: str_attr(v, "error_message"),
        items,
        checkbox_text: str_attr(v, "checkbox_text"),
    }
}

pub fn parse_notification(v: &Value) -> Notification {
    Notification {
        id: id_of(v),
        notification_type: str_attr(v, "notification_type").unwrap_or_default(),
        unread: bool_attr(v, "unread").unwrap_or(false),
        created_at: str_attr(v, "created_at"),
        actor_name: str_attr(v, "actor_name"),
        message: str_attr(v, "message"),
        url: str_attr(v, "url"),
        report_id: str_attr(v, "report_id"),
        report_title: str_attr(v, "report_title"),
        report_state: str_attr(v, "report_state"),
        program_name: str_attr(v, "program_name"),
        content_tier: str_attr(v, "content_tier").unwrap_or_else(|| "minimal".to_string()),
    }
}

pub fn parse_invitation(v: &Value) -> Invitation {
    Invitation {
        id: id_of(v),
        state: str_attr(v, "state").unwrap_or_else(|| "open".to_string()),
        source: str_attr(v, "source"),
        message: str_attr(v, "message"),
        expires_at: str_attr(v, "expires_at"),
        terms_accepted_at: str_attr(v, "terms_accepted_at"),
        accepted_at: str_attr(v, "accepted_at"),
        program_handle: rel_str(v, "program", "handle"),
        program_name: rel_str(v, "program", "name"),
    }
}

pub fn parse_earning(v: &Value) -> Earning {
    let program = rel(v, "program").or_else(|| rel(v, "team"));
    let bounty = rel(v, "bounty");
    let report = bounty.and_then(|b| rel(b, "report"));
    Earning {
        id: id_of(v),
        kind: v.get("type").and_then(|x| x.as_str()).unwrap_or("earning").to_string(),
        amount: num_attr(v, "amount").unwrap_or(0.0),
        created_at: str_attr(v, "created_at"),
        program_handle: program.and_then(|p| str_attr(p, "handle")),
        program_name: program.and_then(|p| str_attr(p, "name")),
        report_id: report.map(id_of).filter(|s| !s.is_empty()),
        report_title: report.and_then(|r| str_attr(r, "title")),
        currency: str_attr(v, "currency").or_else(|| Some("USD".to_string())),
    }
}

pub fn parse_payout(v: &Value) -> Payout {
    let attrs = v.get("attributes").unwrap_or(v);
    let num = |key: &str| {
        attrs.get(key).and_then(|x| {
            x.as_f64().or_else(|| x.as_str().and_then(|s| s.parse::<f64>().ok()))
        })
    };
    let text = |key: &str| attrs.get(key).and_then(|x| x.as_str()).map(str::to_string);
    Payout {
        id: id_of(v),
        amount: num("amount").unwrap_or(0.0),
        paid_out_at: text("paid_out_at"),
        reference: text("reference"),
        payout_provider: text("payout_provider"),
        status: text("status"),
    }
}

pub fn parse_hacktivity(v: &Value) -> HacktivityItem {
    HacktivityItem {
        id: id_of(v),
        title: str_attr(v, "title").unwrap_or_else(|| "Disclosed report".to_string()),
        substate: str_attr(v, "substate"),
        url: str_attr(v, "url"),
        disclosed_at: str_attr(v, "disclosed_at"),
        submitted_at: str_attr(v, "submitted_at"),
        disclosed: bool_attr(v, "disclosed")
            .unwrap_or_else(|| str_attr(v, "disclosed_at").is_some()),
        cve_ids: string_list(v, "cve_ids"),
        cwe: str_attr(v, "cwe"),
        severity_rating: str_attr(v, "severity_rating"),
        votes: int_attr(v, "votes"),
        total_awarded_amount: num_attr(v, "total_awarded_amount"),
        latest_disclosable_action: str_attr(v, "latest_disclosable_action"),
        latest_disclosable_activity_at: str_attr(v, "latest_disclosable_activity_at"),
        program_handle: rel_str(v, "program", "handle"),
        program_name: rel_str(v, "program", "name"),
        program_profile_picture: rel_picture(v, "program"),
        reporter_name: rel_str(v, "reporter", "name").or_else(|| rel_str(v, "reporter", "username")),
        reporter_profile_picture: rel_picture(v, "reporter"),
        summary: rel_str(v, "report_generated_content", "hacktivity_summary"),
    }
}

pub fn parse_report_intent(v: &Value) -> ReportIntent {
    let mut jobs = Vec::new();
    if let Some(obj) = attr(v, "job_status_by_type").and_then(|x| x.as_object()) {
        for (k, val) in obj {
            jobs.push((k.clone(), val.as_str().unwrap_or("unknown").to_string()));
        }
    }
    let mut metadata = Vec::new();
    if let Some(obj) = attr(v, "metadata").and_then(|x| x.as_object()) {
        for (k, val) in obj {
            if !val.is_null() {
                metadata.push((k.clone(), val.as_str().map(str::to_string).unwrap_or_else(|| val.to_string())));
            }
        }
    }
    jobs.sort_by(|a, b| a.0.cmp(&b.0));
    metadata.sort_by(|a, b| a.0.cmp(&b.0));
    ReportIntent {
        id: id_of(v),
        title: str_attr(v, "title").unwrap_or_else(|| "Untitled intent".to_string()),
        description: str_attr(v, "description").unwrap_or_default(),
        state: str_attr(v, "state").unwrap_or_default(),
        has_failing_jobs: bool_attr(v, "has_failing_jobs").unwrap_or(false),
        has_canceled_jobs: bool_attr(v, "has_canceled_jobs").unwrap_or(false),
        job_status_by_type: jobs,
        metadata,
        program_handle: rel_str(v, "program", "handle"),
        program_name: rel_str(v, "program", "name"),
        program_id: rel(v, "program").map(id_of).filter(|s| !s.is_empty()),
        report_id: rel(v, "report").map(id_of).filter(|s| !s.is_empty()),
    }
}

// ---------------------------------------------------------------------------
// Formatting helpers
// ---------------------------------------------------------------------------

pub fn state_label(state: &str) -> String {
    match state.to_ascii_lowercase().as_str() {
        "new" => "New".to_string(),
        "pending-program-review" => "Pending review".to_string(),
        "triaged" => "Triaged".to_string(),
        "needs-more-info" => "Needs more info".to_string(),
        "resolved" => "Resolved".to_string(),
        "informative" => "Informative".to_string(),
        "not-applicable" => "Not applicable".to_string(),
        "duplicate" => "Duplicate".to_string(),
        "spam" => "Spam".to_string(),
        "retesting" => "Retesting".to_string(),
        "" => "Unknown".to_string(),
        other => title_case(&other.replace('-', " ")),
    }
}

pub fn severity_label(rating: &str) -> String {
    match rating.to_ascii_lowercase().as_str() {
        "critical" => "Critical".to_string(),
        "high" => "High".to_string(),
        "medium" => "Medium".to_string(),
        "low" => "Low".to_string(),
        "none" | "no_rating" | "" => "No rating".to_string(),
        other => title_case(other),
    }
}

pub fn title_case(s: &str) -> String {
    let mut out = String::new();
    let mut cap = true;
    for ch in s.chars() {
        if ch.is_whitespace() || ch == '-' || ch == '_' {
            if !out.ends_with(' ') { out.push(' '); }
            cap = true;
        } else if cap {
            out.extend(ch.to_uppercase());
            cap = false;
        } else {
            out.push(ch);
        }
    }
    out.trim().to_string()
}

pub fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split(|c: char| c.is_whitespace() || c == '-' || c == '_').filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return "?".to_string();
    }
    let mut out = String::new();
    for w in words.iter().take(2) {
        if let Some(ch) = w.chars().find(|c| c.is_alphanumeric()) {
            out.extend(ch.to_uppercase());
        }
    }
    if out.is_empty() { "?".to_string() } else { out }
}

pub fn format_money(amount: f64, currency: &str) -> String {
    let symbol = match currency.to_ascii_uppercase().as_str() {
        "USD" | "" => "$",
        "EUR" => "€",
        "GBP" => "£",
        "INR" => "₹",
        "CAD" => "CA$",
        "AUD" => "A$",
        "JPY" => "¥",
        _ => "",
    };
    let neg = amount < 0.0;
    let abs = amount.abs();
    let zero_decimal = matches!(currency.to_ascii_uppercase().as_str(), "JPY");
    let total_cents = if zero_decimal { (abs * 100.0).round() as u64 } else { (abs * 100.0).round() as u64 };
    let whole = total_cents / 100;
    let cents = total_cents % 100;
    let mut digits = whole.to_string();
    let mut grouped = String::new();
    while digits.len() > 3 {
        let split = digits.len() - 3;
        grouped = format!(",{}{}", &digits[split..], grouped);
        digits.truncate(split);
    }
    grouped = format!("{digits}{grouped}");
    let body = if zero_decimal || cents == 0 {
        format!("{symbol}{grouped}")
    } else {
        format!("{symbol}{grouped}.{cents:02}")
    };
    let signed = if neg { format!("-{body}") } else { body };
    if symbol.is_empty() {
        format!("{} {}", signed, currency.to_ascii_uppercase())
    } else {
        signed
    }
}



fn parse_ymd(s: &str) -> Option<(i64, u32, u32, u32, u32, u32)> {
    let s = s.trim();
    if s.len() < 19 { return None; }
    if s.as_bytes().get(4) != Some(&b'-')
        || s.as_bytes().get(7) != Some(&b'-')
        || s.as_bytes().get(10) != Some(&b'T')
        || s.as_bytes().get(13) != Some(&b':')
        || s.as_bytes().get(16) != Some(&b':')
    {
        return None;
    }
    let year: i64 = s.get(0..4)?.parse().ok()?;
    let month: u32 = s.get(5..7)?.parse().ok()?;
    let day: u32 = s.get(8..10)?.parse().ok()?;
    let hour: u32 = s.get(11..13)?.parse().ok()?;
    let min: u32 = s.get(14..16)?.parse().ok()?;
    let sec: u32 = s.get(17..19)?.parse().ok()?;
    if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) || hour > 23 || min > 59 || sec > 60 {
        return None;
    }
    Some((year, month, day, hour, min, sec))
}

fn days_in_month(year: i64, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 { 29 } else { 28 }
        }
        _ => 0,
    }
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn parse_timestamp(s: &str) -> Option<i64> {
    let (y, m, d, hh, mm, ss) = parse_ymd(s)?;
    let base = days_from_civil(y, m, d) * 86400 + hh as i64 * 3600 + mm as i64 * 60 + ss as i64;
    let mut rest = s.trim().get(19..).unwrap_or("");
    if let Some(after_dot) = rest.strip_prefix('.') {
        let digits = after_dot.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits == 0 {
            return None;
        }
        rest = &after_dot[digits..];
    }
    if rest.is_empty() || rest == "Z" || rest == "z" {
        return Some(base);
    }
    let sign = match rest.as_bytes().first()? {
        b'+' => 1i64,
        b'-' => -1i64,
        _ => return None,
    };
    let tz = &rest[1..];
    let (oh, om) = if let Some((h, m)) = tz.split_once(':') {
        (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?)
    } else if tz.len() == 4 {
        (tz[0..2].parse::<i64>().ok()?, tz[2..4].parse::<i64>().ok()?)
    } else {
        return None;
    };
    if oh > 23 || om > 59 {
        return None;
    }
    Some(base - sign * (oh * 3600 + om * 60))
}

pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn relative_time(iso: Option<&str>) -> String {
    let Some(ts) = iso.and_then(parse_timestamp) else { return "—".to_string(); };
    let now = now_unix() as i64;
    let diff = now - ts;
    if diff < 0 {
        return format_date(iso);
    }
    if diff < 60 { "just now".to_string() }
    else if diff < 3600 { format!("{}m ago", diff / 60) }
    else if diff < 86400 { format!("{}h ago", diff / 3600) }
    else if diff < 7 * 86400 { format!("{}d ago", diff / 86400) }
    else { format_date(iso) }
}

pub fn format_date(iso: Option<&str>) -> String {
    let Some(s) = iso else { return "—".to_string(); };
    let Some((y, m, d, _, _, _)) = parse_ymd(s) else { return s.to_string(); };
    let month = match m {
        1 => "Jan", 2 => "Feb", 3 => "Mar", 4 => "Apr", 5 => "May", 6 => "Jun",
        7 => "Jul", 8 => "Aug", 9 => "Sep", 10 => "Oct", 11 => "Nov", 12 => "Dec", _ => "?",
    };
    format!("{month} {d}, {y}")
}





#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn notification_route_maps_reports_programs_and_absolute_urls() {
        let mut n = Notification::default();
        n.report_id = Some("123".into());
        assert_eq!(n.route(), "report/123");
        n.report_id = None;
        n.url = Some("/programs/acme".into());
        assert_eq!(n.route(), "program/acme");
        n.url = Some("https://hackerone.com/reports/456?foo=1".into());
        assert_eq!(n.route(), "report/456");
        n.url = Some("https://evil.example/reports/789".into());
        assert_eq!(n.route(), "notifications");
    }

    #[test]
    fn notification_type_labels_cover_payout_and_mention() {
        let mut n = Notification::default();
        n.notification_type = "payout-sent".into();
        assert_eq!(n.type_label(), "Payout");
        n.notification_type = "mention".into();
        assert_eq!(n.type_label(), "Mention");
        n.notification_type = "comment-posted".into();
        assert_eq!(n.type_label(), "Comment");
    }

    #[test]
    fn notification_content_tiers() {
        let mut n = Notification::default();
        n.content_tier = "none".into();
        n.program_name = Some("Acme".into());
        n.message = Some("Secret".into());
        assert_eq!(n.title(), "New HackerOne notification");
        assert!(n.body().contains("Open HackerOne"));
        assert_eq!(n.display_program(), None);
        assert_eq!(n.display_type_label(), "Update");
        n.content_tier = "minimal".into();
        assert_eq!(n.title(), "Acme");
        assert_eq!(n.body(), "Secret");
    }

    #[test]
    fn report_detail_reads_permissions_from_attributes() {
        let v = json!({
            "data": {
                "id": "1",
                "type": "report",
                "attributes": {
                    "title": "Test",
                    "state": "triaged",
                    "permissions": {
                        "can_set_severity": true,
                        "can_change_weakness": false,
                        "can_change_structured_scope": true,
                        "can_manage_collaborators": false
                    }
                }
            }
        });
        let (_, detail) = parse_report_detail(&v);
        assert!(detail.permissions_known);
        assert!(detail.permissions.can_set_severity);
        assert!(!detail.permissions.can_change_weakness);
        assert!(detail.permissions.can_change_structured_scope);
    }

    #[test]
    fn payout_parses_flat_attributes_and_status() {
        let v = json!({
            "id": "9",
            "type": "payout",
            "attributes": {
                "amount": "125.50",
                "status": "sent",
                "paid_out_at": "2026-01-02T03:04:05Z",
                "payout_provider": "PayPal",
                "reference": "abc"
            }
        });
        let p = parse_payout(&v);
        assert_eq!(p.amount, 125.5);
        assert_eq!(p.status.as_deref(), Some("sent"));
        assert_eq!(p.payout_provider.as_deref(), Some("PayPal"));
    }

    #[test]
    fn hacktivity_disclosure_defaults_from_disclosed_at() {
        let v = json!({
            "id": "h1",
            "type": "hacktivity_item",
            "attributes": { "title": "Disclosed", "disclosed_at": "2026-01-01T00:00:00Z" }
        });
        let h = parse_hacktivity(&v);
        assert!(h.disclosed);
    }

    #[test]
    fn risky_attachments_cover_scripts_and_documents() {
        let mut a = Attachment::default();
        a.file_name = "report.html".into();
        assert!(a.is_risky());
        a.file_name = "root.rb".into();
        a.content_type = "application/octet-stream".into();
        assert!(a.is_risky());
        a.file_name = "photo.png".into();
        a.content_type = "image/png".into();
        assert!(!a.is_risky());
    }

    #[test]
    fn money_and_timestamp_formatting() {
        assert_eq!(format_money(1234.5, "USD"), "$1,234.50");
        assert_eq!(format_money(-5.0, "USD"), "-$5");
        assert_eq!(format_money(1000.0, "JPY"), "¥1,000");
        assert_eq!(format_money(12.0, "XYZ"), "12 XYZ");
        assert!(parse_timestamp("2026-01-02T03:04:05+05:30").is_some());
        assert!(parse_timestamp("2026-01-02T03:04:05.000Z").is_some());
        assert!(parse_timestamp("2026-01-02T03:04:05.123456+05:30").is_some());
        assert!(parse_timestamp("2026-13-02T03:04:05Z").is_none());
        assert!(parse_timestamp("2026-02-30T03:04:05Z").is_none());
        assert!(parse_timestamp("2026-01-02 03:04:05").is_none());
    }
}
