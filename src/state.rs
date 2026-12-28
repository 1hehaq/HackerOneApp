//! Application state, navigation, sync, notifications, deep links, and privacy controls.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use rune::{
    AppHandle, BackGestureEvent, ColorScheme, Image, ImageCache, Key, KeyEvent, NetworkStatus,
    SecretInput, SecretString, StatusBarStyle, SystemChrome, TextEdit, Tx, UserPresenceError,
    UserPresenceOptions, Waker, WindowHandle,
};

use crate::api::{ApiClient, ApiError, ErrorKind};
use crate::models::*;
use crate::storage;
use crate::update::{self, UpdateError, UpdateInfo, UpdateStatus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionState {
    Unknown,
    Allowed,
    Provisional,
    NotDetermined,
    Denied,
    Unavailable,
    Requesting,
}

impl PermissionState {
    pub fn from_rune(p: rune_notify::Permission) -> Self {
        match p {
            rune_notify::Permission::Allowed => Self::Allowed,
            rune_notify::Permission::Provisional => Self::Provisional,
            rune_notify::Permission::NotDetermined => Self::NotDetermined,
            rune_notify::Permission::Denied => Self::Denied,
            rune_notify::Permission::Unavailable => Self::Unavailable,
            _ => Self::Unknown,
        }
    }

    pub fn allowed(self) -> bool {
        matches!(self, Self::Allowed | Self::Provisional)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Unknown => "Checking…",
            Self::Allowed => "Allowed",
            Self::Provisional => "Quiet delivery",
            Self::NotDetermined => "Not asked yet",
            Self::Denied => "Blocked in system settings",
            Self::Unavailable => "Unavailable on this device",
            Self::Requesting => "Waiting for permission…",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub message: String,
    pub kind: ToastKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnboardingStep {
    Welcome,
    Connect,
    Permissions,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Onboarding(OnboardingStep),
    Connect,
    Home,
    Inbox,
    Report(String),
    Notifications,
    Programs,
    Program(String),
    Earnings,
    Profile,
    Settings,
    Search,
    Invitations,
    Hacktivity,
    HacktivityDetail(String),
    Intents,
    About,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Home,
    Inbox,
    Programs,
    Hacktivity,
    Account,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InboxFilter {
    All,
    NeedsAction,
    Resolved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InboxSort {
    Recent,
    Newest,
    Oldest,
    Bounty,
    Severity,
    Status,
    Title,
}

impl InboxSort {
    pub fn label(self) -> &'static str {
        match self {
            InboxSort::Recent => "Recently updated",
            InboxSort::Newest => "Newest submission",
            InboxSort::Oldest => "Oldest submission",
            InboxSort::Bounty => "Highest bounty",
            InboxSort::Severity => "Highest severity",
            InboxSort::Status => "Status",
            InboxSort::Title => "Title A–Z",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramFilter {
    All,
    Bounties,
    Bookmarked,
    Gateway,
    OpenScope,
    FastPayouts,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramSort {
    Name,
    Newest,
    Reports,
    Earned,
    Bookmarked,
    Gateway,
}

impl ProgramSort {
    pub fn label(self) -> &'static str {
        match self {
            ProgramSort::Name => "Name A–Z",
            ProgramSort::Newest => "Newest",
            ProgramSort::Reports => "Most reports",
            ProgramSort::Earned => "Highest earned",
            ProgramSort::Bookmarked => "Bookmarked first",
            ProgramSort::Gateway => "Gateway first",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationFilter {
    All,
    Unread,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestNotificationKind {
    Comment,
    Bounty,
    Triaged,
    Resolved,
    Mention,
    Invitation,
    Payout,
    ProgramUpdate,
    NewReport,
    NoPreview,
}

impl TestNotificationKind {
    pub const ALL: [Self; 10] = [
        Self::Comment,
        Self::Bounty,
        Self::Triaged,
        Self::Resolved,
        Self::Mention,
        Self::Invitation,
        Self::Payout,
        Self::ProgramUpdate,
        Self::NewReport,
        Self::NoPreview,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Comment => "comment",
            Self::Bounty => "bounty",
            Self::Triaged => "triaged",
            Self::Resolved => "resolved",
            Self::Mention => "mention",
            Self::Invitation => "invitation",
            Self::Payout => "payout",
            Self::ProgramUpdate => "program-update",
            Self::NewReport => "report",
            Self::NoPreview => "no-preview",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Comment => "Comment",
            Self::Bounty => "Bounty awarded",
            Self::Triaged => "Report triaged",
            Self::Resolved => "Report resolved",
            Self::Mention => "Mention",
            Self::Invitation => "Invitation",
            Self::Payout => "Payout sent",
            Self::ProgramUpdate => "Program update",
            Self::NewReport => "New report",
            Self::NoPreview => "No preview",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Comment => "Program comment on your report",
            Self::Bounty => "$500 bounty on your report",
            Self::Triaged => "Report moved to Triaged",
            Self::Resolved => "Report marked Resolved",
            Self::Mention => "You were mentioned in a comment",
            Self::Invitation => "Invite to a private program",
            Self::Payout => "Payout confirmation",
            Self::ProgramUpdate => "Scope or rewards changed",
            Self::NewReport => "Report submitted or updated",
            Self::NoPreview => "Content tier: none",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Payout | Self::NewReport => "HackerOne",
            Self::NoPreview => "New HackerOne notification",
            _ => "Acme Security",
        }
    }

    pub fn body(self) -> &'static str {
        match self {
            Self::Comment => "New comment on your report: We're reviewing this now.",
            Self::Bounty => "Bounty awarded: $500 for 'Stored XSS in search'.",
            Self::Triaged => "Your report 'Stored XSS in search' was triaged.",
            Self::Resolved => "Your report 'Stored XSS in search' was resolved.",
            Self::Mention => "You were mentioned in a comment on 'Stored XSS in search'.",
            Self::Invitation => "You're invited to a private program: Acme Security.",
            Self::Payout => "Payout of $500 sent via PayPal.",
            Self::ProgramUpdate => "New program update: expanded scope and rewards.",
            Self::NewReport => "New report activity on 'Stored XSS in search'.",
            Self::NoPreview => "Open HackerOne to view this update.",
        }
    }

    pub fn route(self) -> &'static str {
        match self {
            Self::Bounty | Self::Payout => "earnings",
            Self::Invitation => "invitations",
            _ => "notifications",
        }
    }

    pub fn urgency(self) -> rune_notify::Urgency {
        match self {
            Self::NoPreview => rune_notify::Urgency::Low,
            _ => rune_notify::Urgency::Normal,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HacktivityFilter {
    All,
    Bounties,
    Critical,
    High,
    Medium,
    Low,
    Cve,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HacktivitySort {
    Newest,
    Oldest,
    HighestBounty,
    LowestBounty,
    Severity,
    Votes,
    Title,
    Program,
}

impl HacktivitySort {
    pub fn label(self) -> &'static str {
        match self {
            HacktivitySort::Newest => "Newest",
            HacktivitySort::Oldest => "Oldest",
            HacktivitySort::HighestBounty => "Highest bounty",
            HacktivitySort::LowestBounty => "Lowest bounty",
            HacktivitySort::Severity => "Highest severity",
            HacktivitySort::Votes => "Most votes",
            HacktivitySort::Title => "Title A–Z",
            HacktivitySort::Program => "Program A–Z",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchTab {
    Reports,
    Programs,
    Scopes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramTab {
    Overview,
    Scope,
    Rewards,
    Policy,
    Updates,
    Weaknesses,
    CustomFields,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportTab {
    Overview,
    Activity,
    Attachments,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeFilter {
    All,
    Bounty,
    Submission,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sheet {
    Sort,
    ProgramSort,
    HacktivitySort,
    ReportActions(String),
    ProgramActions(String),
    TokenHelp,
    DisconnectConfirm,
    NotificationHelp,
    TestNotifications,
    AttachmentWarning(String),
    About,
    UpdateAvailable,
}

pub enum AppEvent {
    Boot {
        session: Option<(String, String)>,
        cache: Option<CacheData>,
        pending: Option<String>,
        settings: Settings,
    },
    TokenValidated {
        generation: u64,
        username: String,
        token: SecretString,
        result: Result<Profile, ApiError>,
    },
    SyncCore {
        generation: u64,
        profile: Result<Profile, ApiError>,
        reports: Result<(Vec<ReportSummary>, bool), ApiError>,
        programs: Result<(Vec<ProgramSummary>, bool), ApiError>,
        notifications: Result<Vec<Notification>, ApiError>,
        balance: Result<f64, ApiError>,
    },
    SyncSecondary {
        generation: u64,
        earnings: Result<Vec<Earning>, ApiError>,
        payouts: Result<Vec<Payout>, ApiError>,
        invitations: Result<Vec<Invitation>, ApiError>,
        hacktivity: Result<Vec<HacktivityItem>, ApiError>,
        intents: Result<Vec<ReportIntent>, ApiError>,
    },
    ReportLoaded {
        generation: u64,
        id: String,
        result: Result<(ReportSummary, ReportDetail), ApiError>,
    },
    ProgramLoaded {
        generation: u64,
        handle: String,
        result: Result<ProgramDetail, ApiError>,
    },
    ProgramExtrasLoaded {
        generation: u64,
        handle: String,
        result: ProgramExtras,
    },
    LogoLoaded {
        url: String,
        result: Result<Vec<u8>, String>,
    },
    UpdateChecked {
        manual: bool,
        result: Result<UpdateInfo, UpdateError>,
    },
}

pub struct State {
    pub handle: AppHandle<State>,
    pub window: Arc<Mutex<Option<WindowHandle>>>,
    pub click_rx: Receiver<(String, String)>,

    pub booting: bool,
    pub connected: bool,
    pub username: String,
    pub profile: Option<Profile>,
    pub reports: Vec<ReportSummary>,
    pub programs: Vec<ProgramSummary>,
    pub notifications: Vec<Notification>,
    pub report_index: HashMap<String, usize>,
    pub program_index: HashMap<String, usize>,
    pub program_name_index: HashMap<String, usize>,
    pub hacktivity_index: HashMap<String, usize>,
    pub balance: Option<f64>,
    pub earnings: Vec<Earning>,
    pub payouts: Vec<Payout>,
    pub invitations: Vec<Invitation>,
    pub hacktivity: Vec<HacktivityItem>,
    pub intents: Vec<ReportIntent>,

    pub report_details: HashMap<String, ReportDetail>,
    pub report_fetched_at: HashMap<String, u64>,
    pub program_details: HashMap<String, ProgramDetail>,
    pub program_fetched_at: HashMap<String, u64>,
    pub program_extras: HashMap<String, ProgramExtras>,
    pub program_extras_loading: HashSet<String>,
    pub report_loading: HashSet<String>,
    pub report_errors: HashMap<String, ApiError>,
    pub program_loading: HashSet<String>,
    pub program_errors: HashMap<String, ApiError>,

    pub syncing: bool,
    pub sync_error: Option<ApiError>,
    pub notifications_error: Option<ApiError>,
    pub auth_expired: bool,
    pub last_sync: Option<u64>,
    pub notifications_seeded: bool,
    pub next_poll_at: u64,
    pub generation: u64,
    pub connect_generation: u64,

    pub settings: Settings,
    pub notification_permission: PermissionState,
    pub read_notification_ids: HashSet<String>,
    pub seen_notification_ids: HashSet<String>,

    pub screen: Screen,
    pub tab: Tab,
    pub nav_epoch: u64,
    pub stack: Vec<Screen>,
    pub sheet: Option<Sheet>,
    pub toast: Option<Toast>,
    pub toast_until: u64,
    pub update_status: UpdateStatus,
    pub update_prompted: bool,
    pub update_banner_dismissed: bool,

    pub privacy_cover: bool,
    pub locked: bool,
    pub lock_error: Option<String>,
    pub lock_pending: bool,
    pub lock_unavailable: bool,
    pub pending_route: Option<String>,
    pub deep_link_error: Option<String>,

    pub inbox_filter: InboxFilter,
    pub inbox_sort: InboxSort,
    pub program_filter: ProgramFilter,
    pub program_sort: ProgramSort,
    pub notification_filter: NotificationFilter,
    pub hacktivity_filter: HacktivityFilter,
    pub hacktivity_sort: HacktivitySort,
    pub search_tab: SearchTab,
    pub program_tab: ProgramTab,
    pub report_tab: ReportTab,
    pub scope_filter: ScopeFilter,
    pub program_tabs: HashMap<String, ProgramTab>,
    pub program_scope_filters: HashMap<String, ScopeFilter>,

    pub inbox_query: TextEdit,
    pub search_query: TextEdit,
    pub program_query: TextEdit,
    pub hacktivity_query: TextEdit,
    pub username_input: TextEdit,
    pub token_input: SecretInput,
    pub connect_error: Option<ApiError>,
    pub connecting: bool,
    pub online: bool,
    pub capture_applied: Option<bool>,
    pub chrome_applied: Option<bool>,
    pub image_cache: Option<ImageCache>,
    pub logo_images: HashMap<String, Image>,
    pub logo_loading: HashSet<String>,
    pub logo_failed: HashSet<String>,
    pub pull_opacity: rune::Live<f32>,
    pub pull_offset: rune::Live<[f32; 2]>,
    pub pull_armed: bool,
}

impl State {
    pub fn new(
        handle: AppHandle<State>,
        window: Arc<Mutex<Option<WindowHandle>>>,
        click_rx: Receiver<(String, String)>,
    ) -> Self {
        Self {
            handle,
            window,
            click_rx,
            booting: true,
            connected: false,
            username: String::new(),
            profile: None,
            reports: Vec::new(),
            programs: Vec::new(),
            notifications: Vec::new(),
            report_index: HashMap::new(),
            program_index: HashMap::new(),
            program_name_index: HashMap::new(),
            hacktivity_index: HashMap::new(),
            balance: None,
            earnings: Vec::new(),
            payouts: Vec::new(),
            invitations: Vec::new(),
            hacktivity: Vec::new(),
            intents: Vec::new(),
            report_details: HashMap::new(),
            report_fetched_at: HashMap::new(),
            program_details: HashMap::new(),
            program_fetched_at: HashMap::new(),
            program_extras: HashMap::new(),
            program_extras_loading: HashSet::new(),
            report_loading: HashSet::new(),
            report_errors: HashMap::new(),
            program_loading: HashSet::new(),
            program_errors: HashMap::new(),
            syncing: false,
            sync_error: None,
            notifications_error: None,
            auth_expired: false,
            last_sync: None,
            notifications_seeded: false,
            next_poll_at: 0,
            generation: 0,
            connect_generation: 0,
            settings: Settings::default_settings(),
            notification_permission: PermissionState::Unknown,
            read_notification_ids: HashSet::new(),
            seen_notification_ids: HashSet::new(),
            screen: Screen::Onboarding(OnboardingStep::Welcome),
            tab: Tab::Home,
            nav_epoch: 0,
            stack: Vec::new(),
            sheet: None,
            toast: None,
            toast_until: 0,
            update_status: UpdateStatus::Idle,
            update_prompted: false,
            update_banner_dismissed: false,
            privacy_cover: false,
            locked: false,
            lock_error: None,
            lock_pending: false,
            lock_unavailable: false,
            pending_route: None,
            deep_link_error: None,
            inbox_filter: InboxFilter::All,
            inbox_sort: InboxSort::Recent,
            program_filter: ProgramFilter::All,
            program_sort: ProgramSort::Name,
            notification_filter: NotificationFilter::All,
            hacktivity_filter: HacktivityFilter::All,
            hacktivity_sort: HacktivitySort::Newest,
            search_tab: SearchTab::Reports,
            program_tab: ProgramTab::Overview,
            report_tab: ReportTab::Overview,
            scope_filter: ScopeFilter::All,
            program_tabs: HashMap::new(),
            program_scope_filters: HashMap::new(),
            inbox_query: TextEdit::new(""),
            search_query: TextEdit::new(""),
            program_query: TextEdit::new(""),
            hacktivity_query: TextEdit::new(""),
            username_input: TextEdit::new(""),
            token_input: SecretInput::new(""),
            connect_error: None,
            connecting: false,
            online: true,
            capture_applied: None,
            chrome_applied: None,
            image_cache: None,
            logo_images: HashMap::new(),
            logo_loading: HashSet::new(),
            logo_failed: HashSet::new(),
            pull_opacity: rune::Live::new(0.0),
            pull_offset: rune::Live::new([0.0, -44.0]),
            pull_armed: false,
        }
    }

    pub fn setup(&mut self, waker: Waker) {
        let cache = ImageCache::new(waker);
        self.image_cache = Some(cache);
        self.bootstrap();
    }

    pub fn is_dark(&self, system_dark: bool) -> bool {
        match self.settings.theme.as_str() {
            "light" => false,
            "system" => system_dark,
            _ => true,
        }
    }

    pub fn set_font(&mut self, font: &str) {
        self.settings.font = if font == "system" { "system" } else { "app" }.to_string();
        self.persist_settings();
    }

    pub fn set_pull(&mut self, value: f32, syncing: bool) -> bool {
        let v = value.clamp(0.0, 96.0);
        let alpha = if syncing { 1.0 } else { (v / 40.0).clamp(0.0, 1.0) };
        let y = if syncing { 6.0 } else { (-44.0 + v * 0.75).clamp(-44.0, 28.0) };
        let b = self.pull_opacity.set(alpha);
        let c = self.pull_offset.set([0.0, y]);
        b || c
    }

    pub fn snap_pull(&mut self) {
        self.pull_opacity.snap(0.0);
        self.pull_offset.snap([0.0, -44.0]);
        self.pull_armed = false;
    }

    pub fn rebuild_indexes(&mut self) {
        self.program_index.clear();
        self.program_name_index.clear();
        self.report_index.clear();
        self.hacktivity_index.clear();
        for (i, p) in self.programs.iter().enumerate() {
            self.program_index.insert(p.handle.clone(), i);
            let name = p.display_name_ref().trim().to_lowercase();
            if !name.is_empty() {
                self.program_name_index.entry(name).or_insert(i);
            }
        }
        for (i, r) in self.reports.iter().enumerate() {
            self.report_index.insert(r.id.clone(), i);
        }
        for (i, h) in self.hacktivity.iter().enumerate() {
            self.hacktivity_index.insert(h.id.clone(), i);
        }
    }

    pub fn bootstrap(&mut self) {
        let handle = self.handle.clone();
        let _ = rune::task::spawn("researcher-boot", move || {
            let session = storage::load_session();
            let cache = storage::load_cache();
            let pending = storage::take_pending_route();
            let settings = storage::load_settings();
            handle.update(move |s, tx| {
                s.apply_event(
                    AppEvent::Boot { session, cache, pending, settings },
                    tx,
                );
                tx.instant();
            });
        });
        let h = self.handle.clone();
        rune_notify::permission(move |p| {
            let state = PermissionState::from_rune(p);
            let h = h.clone();
            h.update(move |s, tx| {
                s.notification_permission = state;
                tx.instant();
            });
        });
    }

    pub fn apply_event(&mut self, event: AppEvent, tx: &mut Tx) {
        match event {
            AppEvent::Boot { session, cache, pending, settings } => {
                self.booting = false;
                self.settings = settings;
                let force_light = self.chrome_force_light();
                apply_chrome(tx, &self.settings.theme, force_light);
                self.chrome_applied = Some(force_light);
                self.apply_capture_block();
                if let Some(route) = pending {
                    self.pending_route = Some(route);
                }
                let lock = self.settings.lock_enabled;
                if let Some(cache) = cache {
                    if let Some((u, _)) = &session {
                        if cache.username == *u {
                            self.apply_cache(cache);
                        }
                    }
                }
                if let Some((username, _)) = session {
                    self.connected = true;
                    self.username = username;
                    let changed = self.screen != Screen::Home;
                    self.screen = Screen::Home;
                    self.tab = Tab::Home;
                    self.stack.clear();
                    if changed {
                        self.bump_nav();
                    }
                    self.finish_boot(lock, tx);
                    self.start_sync();
                } else {
                    let changed = self.screen != Screen::Onboarding(OnboardingStep::Welcome);
                    self.screen = Screen::Onboarding(OnboardingStep::Welcome);
                    self.tab = Tab::Home;
                    self.stack.clear();
                    if changed {
                        self.bump_nav();
                    }
                    self.apply_pending_route(tx);
                }
                self.start_update_check(false);
            }
            AppEvent::TokenValidated { generation, username, token, result } => {
                if generation != self.connect_generation {
                    return;
                }
                self.connecting = false;
                match result {
                    Ok(profile) => {
                        self.reset_account_state();
                        self.connected = true;
                        self.profile = Some(profile);
                        self.username = username;
                        self.connect_error = None;
                        let changed = self.screen != Screen::Onboarding(OnboardingStep::Permissions);
                        self.screen = Screen::Onboarding(OnboardingStep::Permissions);
                        self.tab = Tab::Home;
                        self.stack.clear();
                        self.sheet = None;
                        if changed {
                            self.bump_nav();
                        }
                        self.token_input.clear_and_hide();
                        let _ = cache_worker().send(CacheCommand::Clear(None));
                        self.start_sync();
                        self.toast("Connected to HackerOne", ToastKind::Success);
                    }
                    Err(e) => {
                        if self.token_input.is_empty() {
                            self.token_input.replace(token);
                        }
                        self.connect_error = Some(e);
                    }
                }
            }
            AppEvent::SyncCore { generation, profile, reports, programs, notifications, balance } => {
                if generation != self.generation || !self.connected {
                    return;
                }
                self.syncing = false;
                self.snap_pull();
                let mut any_ok = false;
                let mut first_err: Option<ApiError> = None;
                let mut unauthorized = false;
                match profile {
                    Ok(p) => {
                        self.profile = Some(p);
                        any_ok = true;
                    }
                    Err(e) => {
                        if e.kind == ErrorKind::Unauthorized {
                            unauthorized = true;
                        }
                        first_err.get_or_insert(e);
                    }
                }
                match reports {
                    Ok((list, _)) => {
                        self.reports = list;
                        any_ok = true;
                    }
                    Err(e) => {
                        if e.kind == ErrorKind::Unauthorized {
                            unauthorized = true;
                        }
                        first_err.get_or_insert(e);
                    }
                }
                match programs {
                    Ok((list, _)) => {
                        self.programs = list;
                        any_ok = true;
                    }
                    Err(e) => {
                        if e.kind == ErrorKind::Unauthorized {
                            unauthorized = true;
                        }
                        first_err.get_or_insert(e);
                    }
                }
                match notifications {
                    Ok(list) => {
                        let first = !self.notifications_seeded;
                        self.post_new_notifications(&list, first);
                        self.notifications = list;
                        self.notifications_seeded = true;
                        self.notifications_error = None;
                        any_ok = true;
                    }
                    Err(e) => {
                        if e.kind == ErrorKind::Unauthorized {
                            unauthorized = true;
                        }
                        self.notifications_error = Some(e);
                    }
                }
                match balance {
                    Ok(b) => {
                        self.balance = Some(b);
                        any_ok = true;
                    }
                    Err(e) => {
                        if e.kind == ErrorKind::Unauthorized {
                            unauthorized = true;
                        }
                    }
                }
                self.rebuild_indexes();
                let program_names: HashMap<String, String> = self
                    .programs
                    .iter()
                    .map(|p| (p.handle.clone(), p.display_name_ref().to_string()))
                    .collect();
                for r in &mut self.reports {
                    if r.program_name.as_deref().map(|n| n.trim().is_empty()).unwrap_or(true) {
                        if let Some(handle) = r.program_handle.as_deref() {
                            if let Some(name) = program_names.get(handle) {
                                r.program_name = Some(name.clone());
                            }
                        }
                    }
                }
                if unauthorized {
                    self.auth_expired = true;
                }
                if any_ok {
                    self.last_sync = Some(now_unix());
                }
                self.sync_error = first_err;
                self.next_poll_at = now_unix() + self.poll_seconds();
                if any_ok {
                    self.persist();
                }
                self.update_badge();
                if self.auth_expired {
                    self.toast("Your API token was not accepted", ToastKind::Error);
                }
            }
            AppEvent::SyncSecondary { generation, earnings, payouts, invitations, hacktivity, intents } => {
                if generation != self.generation || !self.connected {
                    return;
                }
                let mut any_ok = false;
                let mut first_err: Option<ApiError> = None;
                let mut unauthorized = false;
                let note = |e: ApiError, first_err: &mut Option<ApiError>, unauthorized: &mut bool| {
                    if e.kind == ErrorKind::Unauthorized {
                        *unauthorized = true;
                    }
                    first_err.get_or_insert(e);
                };
                match earnings {
                    Ok(v) => {
                        self.earnings = v;
                        any_ok = true;
                    }
                    Err(e) => note(e, &mut first_err, &mut unauthorized),
                }
                match payouts {
                    Ok(v) => {
                        self.payouts = v;
                        any_ok = true;
                    }
                    Err(e) => note(e, &mut first_err, &mut unauthorized),
                }
                match invitations {
                    Ok(v) => {
                        self.invitations = v;
                        any_ok = true;
                    }
                    Err(e) => note(e, &mut first_err, &mut unauthorized),
                }
                match hacktivity {
                    Ok(v) => {
                        self.hacktivity = v;
                        any_ok = true;
                    }
                    Err(e) => note(e, &mut first_err, &mut unauthorized),
                }
                match intents {
                    Ok(v) => {
                        self.intents = v;
                        any_ok = true;
                    }
                    Err(e) => note(e, &mut first_err, &mut unauthorized),
                }
                self.rebuild_indexes();
                if unauthorized {
                    self.auth_expired = true;
                }
                if any_ok {
                    self.last_sync = Some(now_unix());
                }
                if self.sync_error.is_none() {
                    self.sync_error = first_err;
                }
                if any_ok {
                    self.persist();
                }
            }
            AppEvent::LogoLoaded { url, result } => {
                self.logo_loading.remove(&url);
                match result {
                    Ok(bytes) => {
                        if let Some(cache) = &self.image_cache {
                            let image = cache.load(bytes);
                            self.logo_images.insert(url, image);
                        }
                    }
                    Err(_) => {
                        self.logo_failed.insert(url);
                    }
                }
            }
            AppEvent::UpdateChecked { manual, result } => {
                let current = update::current_version();
                let previous_version = self.available_update().map(|info| info.version.clone());
                match result {
                    Ok(info) => {
                        if info.is_newer_than(current) {
                            let version = info.version.clone();
                            if previous_version.as_deref() != Some(version.as_str()) {
                                self.update_banner_dismissed = false;
                            }
                            self.update_status = UpdateStatus::Available(info);
                            if manual {
                                self.toast(format!("Update available · v{version}"), ToastKind::Info);
                                if !self.show_update_sheet() {
                                    if matches!(self.sheet, Some(Sheet::UpdateAvailable)) {
                                        self.update_prompted = true;
                                    } else if self.sheet.is_some() {
                                        self.update_prompted = false;
                                    }
                                }
                            } else {
                                self.maybe_prompt_update();
                            }
                        } else {
                            self.update_status = UpdateStatus::UpToDate;
                            if manual {
                                self.toast(
                                    format!("You're on the latest version · v{current}"),
                                    ToastKind::Success,
                                );
                            }
                        }
                    }
                    Err(e) => {
                        let message = e.user_message();
                        self.update_status = UpdateStatus::Failed(e);
                        if manual {
                            self.toast(
                                format!("Couldn't check for updates — {message}"),
                                ToastKind::Error,
                            );
                        }
                    }
                }
            }
            AppEvent::ReportLoaded { generation, id, result } => {
                if generation != self.generation || !self.connected {
                    return;
                }
                self.report_loading.remove(&id);
                match result {
                    Ok((summary, detail)) => {
                        if let Some(pos) = self.reports.iter().position(|r| r.id == id) {
                            self.reports[pos] = summary;
                        } else {
                            self.reports.insert(0, summary);
                        }
                        self.rebuild_indexes();
                        self.report_fetched_at.insert(id.clone(), now_unix());
                        self.report_details.insert(id.clone(), detail);
                        self.report_errors.remove(&id);
                    }
                    Err(e) => {
                        self.report_errors.insert(id, e);
                    }
                }
            }
            AppEvent::ProgramLoaded { generation, handle, result } => {
                if generation != self.generation || !self.connected {
                    return;
                }
                self.program_loading.remove(&handle);
                match result {
                    Ok(detail) => {
                        if let Some(pos) = self.programs.iter().position(|p| p.handle == handle) {
                            self.programs[pos] = detail.summary.clone();
                        } else {
                            self.programs.insert(0, detail.summary.clone());
                        }
                        self.rebuild_indexes();
                        self.program_fetched_at.insert(handle.clone(), now_unix());
                        self.program_details.insert(handle.clone(), detail);
                        self.program_errors.remove(&handle);
                        if !self.program_extras.contains_key(&handle) {
                            self.start_program_extras(&handle);
                        }
                    }
                    Err(e) => {
                        self.program_errors.insert(handle, e);
                    }
                }
            }
            AppEvent::ProgramExtrasLoaded { generation, handle, result } => {
                if generation != self.generation || !self.connected {
                    return;
                }
                self.program_extras_loading.remove(&handle);
                self.program_extras.insert(handle, result);
            }
        }
    }

    pub fn poll_seconds(&self) -> u64 {
        self.settings.poll_seconds.clamp(15, 300)
    }

    pub fn logo_image(&self, url: &str) -> Option<&Image> {
        self.logo_images.get(url)
    }

    pub fn request_logo(&mut self, url: &str) {
        let url = url.trim();
        if url.is_empty()
            || self.logo_images.contains_key(url)
            || self.logo_loading.contains(url)
            || self.logo_failed.contains(url)
        {
            return;
        }
        self.logo_loading.insert(url.to_string());
        let handle = self.handle.clone();
        let url_owned = url.to_string();
        let url_event = url_owned.clone();
        let _ = rune::task::spawn("researcher-logo", move || {
            let result = fetch_logo(&url_owned);
            handle.update(move |s, tx| {
                s.apply_event(AppEvent::LogoLoaded { url: url_event, result }, tx);
                tx.instant();
            });
        });
    }

    pub fn start_sync(&mut self) {
        if !self.connected || self.syncing {
            return;
        }
        self.generation += 1;
        let generation = self.generation;
        self.syncing = true;
        self.sync_error = None;
        self.auth_expired = false;
        self.next_poll_at = now_unix() + self.poll_seconds();
        let handle = self.handle.clone();
        let _ = rune::task::spawn("researcher-sync", move || {
            let session = storage::load_session();
            let client = session.map(|(u, t)| ApiClient::new(u, t));
            let (profile, reports, programs, notifications, balance) = if let Some(c) = &client {
                (
                    c.fetch_profile(),
                    c.fetch_reports(),
                    c.fetch_programs(),
                    c.fetch_notifications(),
                    c.fetch_balance(),
                )
            } else {
                let e = || ApiError::new(ErrorKind::Unauthorized, "Not connected");
                (Err(e()), Err(e()), Err(e()), Err(e()), Err(e()))
            };
            let unauthorized = matches!(&profile, Err(e) if e.kind == ErrorKind::Unauthorized);
            let h = handle.clone();
            h.update(move |s, tx| {
                s.apply_event(
                    AppEvent::SyncCore { generation, profile, reports, programs, notifications, balance },
                    tx,
                );
                tx.instant();
            });
            if unauthorized {
                return;
            }
            let (earnings, payouts, invitations, hacktivity, intents) = if let Some(c) = &client {
                (
                    c.fetch_earnings(),
                    c.fetch_payouts(),
                    c.fetch_invitations(),
                    c.fetch_hacktivity(),
                    c.fetch_intents(),
                )
            } else {
                let e = || ApiError::new(ErrorKind::Unauthorized, "Not connected");
                (Err(e()), Err(e()), Err(e()), Err(e()), Err(e()))
            };
            let h = handle.clone();
            h.update(move |s, tx| {
                s.apply_event(
                    AppEvent::SyncSecondary { generation, earnings, payouts, invitations, hacktivity, intents },
                    tx,
                );
                tx.instant();
            });
        });
    }

    pub fn start_report_detail(&mut self, id: &str) {
        if self.report_details.contains_key(id) || self.report_loading.contains(id) {
            return;
        }
        self.fetch_report_detail(id);
    }

    fn fetch_report_detail(&mut self, id: &str) {
        self.report_loading.insert(id.to_string());
        self.report_errors.remove(id);
        let handle = self.handle.clone();
        let id_owned = id.to_string();
        let id_event = id_owned.clone();
        let generation = self.generation;
        let _ = rune::task::spawn("researcher-report", move || {
            let result = match storage::load_session() {
                Some((u, t)) => ApiClient::new(u, t).fetch_report(&id_owned),
                None => Err(ApiError::new(ErrorKind::Unauthorized, "Not connected")),
            };
            handle.update(move |s, tx| {
                s.apply_event(AppEvent::ReportLoaded { generation, id: id_event, result }, tx);
                tx.instant();
            });
        });
    }

    pub fn reload_report(&mut self, id: &str) {
        if self.report_loading.contains(id) {
            return;
        }
        self.fetch_report_detail(id);
    }

    pub fn reload_program(&mut self, handle: &str) {
        if self.program_loading.contains(handle) {
            return;
        }
        self.program_extras.remove(handle);
        self.fetch_program_detail(handle);
    }

    pub fn start_program_detail(&mut self, handle: &str) {
        let has_detail = self.program_details.contains_key(handle);
        let has_extras = self.program_extras.get(handle).is_some_and(|e| e.error.is_none());
        if has_detail && has_extras {
            return;
        }
        if has_detail {
            self.start_program_extras(handle);
            return;
        }
        if self.program_loading.contains(handle) {
            return;
        }
        self.fetch_program_detail(handle);
    }

    fn fetch_program_detail(&mut self, handle: &str) {
        self.program_loading.insert(handle.to_string());
        self.program_errors.remove(handle);
        let h = self.handle.clone();
        let handle_owned = handle.to_string();
        let handle_event = handle_owned.clone();
        let generation = self.generation;
        let _ = rune::task::spawn("researcher-program", move || {
            let result = match storage::load_session() {
                Some((u, t)) => ApiClient::new(u, t).fetch_program(&handle_owned),
                None => Err(ApiError::new(ErrorKind::Unauthorized, "Not connected")),
            };
            h.update(move |s, tx| {
                s.apply_event(AppEvent::ProgramLoaded { generation, handle: handle_event, result }, tx);
                tx.instant();
            });
        });
    }

    pub fn start_program_extras(&mut self, handle: &str) {
        if self.program_extras.get(handle).is_some_and(|e| e.error.is_none()) {
            return;
        }
        if self.program_extras_loading.contains(handle) {
            return;
        }
        self.program_extras_loading.insert(handle.to_string());
        self.program_extras.remove(handle);
        let h = self.handle.clone();
        let handle_owned = handle.to_string();
        let handle_event = handle_owned.clone();
        let generation = self.generation;
        let _ = rune::task::spawn("researcher-program-extras", move || {
            let result = match storage::load_session() {
                Some((u, t)) => ApiClient::new(u, t).fetch_program_extras(&handle_owned),
                None => ProgramExtras {
                    loaded: false,
                    error: Some("Not connected".to_string()),
                    ..ProgramExtras::default()
                },
            };
            h.update(move |s, tx| {
                s.apply_event(AppEvent::ProgramExtrasLoaded { generation, handle: handle_event, result }, tx);
                tx.instant();
            });
        });
    }

    pub fn submit_connect(&mut self) {
        if self.connecting {
            return;
        }
        let username = self.username_input.text.trim().to_string();
        if username.is_empty() {
            self.connect_error = Some(ApiError::new(ErrorKind::Validation, "Enter your HackerOne username"));
            return;
        }
        let token = self.token_input.take_secret();
        if token.expose_secret(|t| t.trim().is_empty()) {
            self.token_input.replace(token);
            self.connect_error = Some(ApiError::new(ErrorKind::Validation, "Enter your API token"));
            return;
        }
        self.connecting = true;
        self.connect_error = None;
        self.connect_generation += 1;
        let generation = self.connect_generation;
        let handle = self.handle.clone();
        let _ = rune::task::spawn("researcher-validate", move || {
            let result = token.expose_secret(|t| ApiClient::new(username.clone(), t.trim()).validate());
            let result = match result {
                Ok(profile) => match token.expose_secret(|t| storage::save_session(&username, t.trim())) {
                    Ok(()) => Ok(profile),
                    Err(e) => Err(ApiError::new(ErrorKind::Config, e)),
                },
                Err(e) => Err(e),
            };
            handle.update(move |s, tx| {
                s.apply_event(AppEvent::TokenValidated { generation, username, token, result }, tx);
                tx.instant();
            });
        });
    }

    fn finish_boot(&mut self, lock: bool, tx: &mut Tx) {
        if lock && self.connected {
            self.locked = true;
            self.privacy_cover = true;
        } else {
            self.apply_pending_route(tx);
        }
    }

    fn reset_account_state(&mut self) {
        let _ = rune_notify::remove_group("researcher-notifications");
        self.generation += 1;
        self.connect_generation += 1;
        self.connected = false;
        self.username.clear();
        self.profile = None;
        self.reports.clear();
        self.programs.clear();
        self.notifications.clear();
        self.balance = None;
        self.earnings.clear();
        self.payouts.clear();
        self.invitations.clear();
        self.hacktivity.clear();
        self.intents.clear();
        self.report_details.clear();
        self.report_fetched_at.clear();
        self.program_details.clear();
        self.program_fetched_at.clear();
        self.program_extras.clear();
        self.program_extras_loading.clear();
        self.report_loading.clear();
        self.program_loading.clear();
        self.report_errors.clear();
        self.program_errors.clear();
        self.syncing = false;
        self.sync_error = None;
        self.notifications_error = None;
        self.auth_expired = false;
        self.last_sync = None;
        self.notifications_seeded = false;
        self.read_notification_ids.clear();
        self.seen_notification_ids.clear();
        self.inbox_filter = InboxFilter::All;
        self.inbox_sort = InboxSort::Recent;
        self.program_filter = ProgramFilter::All;
        self.program_sort = ProgramSort::Name;
        self.notification_filter = NotificationFilter::All;
        self.hacktivity_filter = HacktivityFilter::All;
        self.hacktivity_sort = HacktivitySort::Newest;
        self.hacktivity_query = TextEdit::new("");
        self.snap_pull();
        self.rebuild_indexes();
        self.search_tab = SearchTab::Reports;
        self.program_tab = ProgramTab::Overview;
        self.report_tab = ReportTab::Overview;
        self.scope_filter = ScopeFilter::All;
        self.inbox_query = TextEdit::new("");
        self.search_query = TextEdit::new("");
        self.program_query = TextEdit::new("");
        self.username_input = TextEdit::new("");
        self.token_input.clear_and_hide();
        self.connect_error = None;
        self.connecting = false;
        self.stack.clear();
        self.sheet = None;
        self.deep_link_error = None;
        self.next_poll_at = 0;
        self.program_tabs.clear();
        self.program_scope_filters.clear();
        self.logo_images.clear();
        self.logo_loading.clear();
        self.logo_failed.clear();
    }

    pub fn disconnect(&mut self) {
        self.reset_account_state();
        self.screen = Screen::Onboarding(OnboardingStep::Welcome);
        self.tab = Tab::Home;
        self.bump_nav();
        self.locked = false;
        self.privacy_cover = false;
        self.lock_error = None;
        self.lock_pending = false;
        self.lock_unavailable = false;
        self.pending_route = None;
        let _ = rune_notify::remove_group("researcher-notifications");
        let (ack_tx, ack_rx) = mpsc::channel();
        let wiped = if cache_worker().send(CacheCommand::Wipe(ack_tx)).is_ok() {
            ack_rx.recv_timeout(Duration::from_secs(3)).unwrap_or_else(|_| Err("Timed out erasing local data".to_string()))
        } else {
            Err("Local data worker unavailable".to_string())
        };
        match wiped {
            Ok(()) => self.toast("Disconnected and local data erased", ToastKind::Success),
            Err(e) => self.toast(format!("Disconnected, but local erase failed: {e}"), ToastKind::Error),
        }
    }

    pub fn open_connect(&mut self) {
        self.connect_generation += 1;
        self.connecting = false;
        let prefill = self.username.clone();
        self.username_input = TextEdit::new(prefill);
        self.token_input.clear_and_hide();
        self.connect_error = None;
        self.navigate(Screen::Connect);
    }

    pub fn open_onboarding_connect(&mut self) {
        self.connect_generation += 1;
        self.connecting = false;
        self.username_input = TextEdit::new("");
        self.token_input.clear_and_hide();
        self.connect_error = None;
        self.screen = Screen::Onboarding(OnboardingStep::Connect);
        self.stack.clear();
        self.sheet = None;
        self.bump_nav();
    }

    pub fn back_to_welcome(&mut self) {
        self.connect_generation += 1;
        self.connecting = false;
        self.connect_error = None;
        self.token_input.clear_and_hide();
        self.screen = Screen::Onboarding(OnboardingStep::Welcome);
        self.stack.clear();
        self.sheet = None;
        self.bump_nav();
    }

    pub fn finish_permissions(&mut self, tx: &mut Tx) {
        let changed = self.screen != Screen::Home;
        self.screen = Screen::Home;
        self.tab = Tab::Home;
        self.stack.clear();
        self.sheet = None;
        if changed {
            self.bump_nav();
        }
        self.apply_pending_route(tx);
    }

    fn bump_nav(&mut self) {
        self.nav_epoch = self.nav_epoch.wrapping_add(1);
    }

    pub fn tab_root(tab: Tab) -> Screen {
        match tab {
            Tab::Home => Screen::Home,
            Tab::Inbox => Screen::Inbox,
            Tab::Programs => Screen::Programs,
            Tab::Hacktivity => Screen::Hacktivity,
            Tab::Account => Screen::Profile,
        }
    }

    pub fn shows_tab_bar(&self) -> bool {
        matches!(
            self.screen,
            Screen::Home | Screen::Inbox | Screen::Programs | Screen::Hacktivity | Screen::Profile
        )
    }

    fn tab_for_screen(screen: &Screen) -> Option<Tab> {
        match screen {
            Screen::Home => Some(Tab::Home),
            Screen::Inbox => Some(Tab::Inbox),
            Screen::Programs => Some(Tab::Programs),
            Screen::Hacktivity => Some(Tab::Hacktivity),
            Screen::Profile => Some(Tab::Account),
            _ => None,
        }
    }

    fn save_program_view(&mut self) {
        if let Screen::Program(h) = &self.screen {
            self.program_tabs.insert(h.clone(), self.program_tab);
            self.program_scope_filters.insert(h.clone(), self.scope_filter);
        }
    }

    fn restore_program_view(&mut self, handle: &str) {
        self.program_tab = self.program_tabs.get(handle).copied().unwrap_or(ProgramTab::Overview);
        self.scope_filter = self.program_scope_filters.get(handle).copied().unwrap_or(ScopeFilter::All);
    }

    pub fn tap_tab(&mut self, tab: Tab, tx: &mut Tx) {
        if self.tab == tab && self.screen == Self::tab_root(tab) && self.stack.is_empty() {
            self.sheet = None;
            tx.scroll_to_instant("scroll-body", 0.0, 0.0);
        } else {
            self.open_tab(tab);
        }
    }

    pub fn open_tab(&mut self, tab: Tab) {
        let next = Self::tab_root(tab);
        let changed = self.screen != next || self.tab != tab;
        self.save_program_view();
        self.tab = tab;
        self.screen = next;
        self.stack.clear();
        self.sheet = None;
        if changed {
            self.bump_nav();
        }
    }

    pub fn navigate(&mut self, screen: Screen) {
        let changed = self.screen != screen;
        if changed {
            self.save_program_view();
            self.stack.push(self.screen.clone());
        }
        if let Some(tab) = Self::tab_for_screen(&screen) {
            self.tab = tab;
        }
        self.screen = screen;
        self.sheet = None;
        if changed {
            self.bump_nav();
        }
    }

    pub fn can_go_back(&self) -> bool {
        if self.sheet.is_some() {
            return true;
        }
        match &self.screen {
            Screen::Onboarding(OnboardingStep::Welcome) => return false,
            Screen::Onboarding(OnboardingStep::Connect) => return true,
            _ => {}
        }
        !self.stack.is_empty()
            || self.screen != Self::tab_root(self.tab)
            || self.tab != Tab::Home
    }

    pub fn go_back(&mut self) -> bool {
        if self.sheet.is_some() {
            self.sheet = None;
            return true;
        }
        match &self.screen {
            Screen::Onboarding(OnboardingStep::Welcome) => return false,
            Screen::Onboarding(OnboardingStep::Connect) => {
                self.screen = Screen::Onboarding(OnboardingStep::Welcome);
                self.bump_nav();
                return true;
            }
            _ => {}
        }
        if let Some(prev) = self.stack.pop() {
            self.screen = prev;
            if let Some(tab) = Self::tab_for_screen(&self.screen) {
                self.tab = tab;
            }
            if let Screen::Program(h) = &self.screen {
                let h = h.clone();
                self.restore_program_view(&h);
            }
            self.bump_nav();
            return true;
        }
        if let Screen::Connect = self.screen {
            self.screen = Screen::Onboarding(OnboardingStep::Connect);
            self.bump_nav();
            return true;
        }
        let root = Self::tab_root(self.tab);
        if self.screen != root {
            self.screen = root;
            self.bump_nav();
            return true;
        }
        if self.tab != Tab::Home {
            self.tab = Tab::Home;
            self.screen = Screen::Home;
            self.bump_nav();
            return true;
        }
        false
    }

    pub fn open_report(&mut self, id: &str) {
        self.navigate(Screen::Report(id.to_string()));
        self.report_tab = ReportTab::Overview;
        self.start_report_detail(id);
    }

    pub fn open_program(&mut self, handle: &str) {
        self.navigate(Screen::Program(handle.to_string()));
        self.restore_program_view(handle);
        self.start_program_detail(handle);
    }

    pub fn open_inbox(&mut self) {
        self.inbox_filter = InboxFilter::All;
        self.inbox_query = TextEdit::new("");
        self.open_tab(Tab::Inbox);
    }

    pub fn open_inbox_filter(&mut self, filter: InboxFilter) {
        self.inbox_filter = filter;
        self.inbox_query = TextEdit::new("");
        self.open_tab(Tab::Inbox);
    }

    pub fn open_program_tab(&mut self, handle: &str, tab: ProgramTab) {
        self.navigate(Screen::Program(handle.to_string()));
        self.restore_program_view(handle);
        self.program_tab = tab;
        self.start_program_detail(handle);
    }

    pub fn open_notifications(&mut self) {
        self.navigate(Screen::Notifications);
    }

    pub fn open_settings(&mut self) {
        self.navigate(Screen::Settings);
    }

    pub fn open_search(&mut self) {
        self.navigate(Screen::Search);
    }

    pub fn open_earnings(&mut self) {
        self.navigate(Screen::Earnings);
    }

    pub fn open_profile(&mut self) {
        self.navigate(Screen::Profile);
    }

    pub fn open_invitations(&mut self) {
        self.navigate(Screen::Invitations);
    }

    pub fn open_hacktivity(&mut self) {
        self.navigate(Screen::Hacktivity);
    }

    pub fn open_hacktivity_item(&mut self, id: &str) {
        self.navigate(Screen::HacktivityDetail(id.to_string()));
    }

    pub fn refresh_current(&mut self) {
        if self.syncing || !self.connected {
            return;
        }
        match &self.screen {
            Screen::Report(id) => {
                let id = id.clone();
                self.start_sync();
                self.reload_report(&id);
            }
            Screen::Program(handle) => {
                let handle = handle.clone();
                self.start_sync();
                self.reload_program(&handle);
            }
            _ => self.start_sync(),
        }
    }

    pub fn open_intents(&mut self) {
        self.navigate(Screen::Intents);
    }

    pub fn open_about(&mut self) {
        self.navigate(Screen::About);
    }

    pub fn available_update(&self) -> Option<&UpdateInfo> {
        self.update_status.available()
    }

    pub fn update_target_url(&self) -> Option<String> {
        self.available_update().map(UpdateInfo::target_url)
    }

    pub fn start_update_check(&mut self, manual: bool) {
        if matches!(self.update_status, UpdateStatus::Checking) {
            if manual {
                self.toast("Checking for updates…", ToastKind::Info);
            }
            return;
        }
        self.update_status = UpdateStatus::Checking;
        let handle = self.handle.clone();
        let spawned = rune::task::spawn("researcher-update", move || {
            let result = update::fetch_latest();
            handle.update(move |s, tx| {
                s.apply_event(AppEvent::UpdateChecked { manual, result }, tx);
                tx.instant();
            });
        });
        if spawned.is_err() {
            self.update_status = UpdateStatus::Failed(UpdateError::Internal(
                "could not start background task".to_string(),
            ));
            if manual {
                self.toast("Couldn't check for updates — try again", ToastKind::Error);
            }
        }
    }

    pub fn check_updates_manual(&mut self) {
        self.start_update_check(true);
    }

    pub fn open_update_sheet(&mut self) {
        if matches!(self.sheet, Some(Sheet::UpdateAvailable)) {
            self.update_prompted = true;
            return;
        }
        let _ = self.show_update_sheet();
    }

    pub fn dismiss_update_banner(&mut self) {
        self.update_banner_dismissed = true;
    }

    fn show_update_sheet(&mut self) -> bool {
        if self.booting || self.locked || self.privacy_cover || self.sheet.is_some() {
            return false;
        }
        if self.available_update().is_none() {
            return false;
        }
        self.sheet = Some(Sheet::UpdateAvailable);
        self.update_prompted = true;
        true
    }

    fn maybe_prompt_update(&mut self) -> bool {
        if self.update_prompted {
            return false;
        }
        self.show_update_sheet()
    }

    fn maybe_retry_update(&mut self) {
        if self.booting || !self.online {
            return;
        }
        if matches!(self.update_status, UpdateStatus::Idle | UpdateStatus::Failed(_)) {
            self.start_update_check(false);
        }
    }

    fn valid_segment(s: &str) -> bool {
        !s.is_empty()
            && s != "."
            && s != ".."
            && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    }

    pub fn handle_url(&mut self, url: &str) {
        let raw = url.trim();
        let route = raw
            .strip_prefix("researcher://")
            .unwrap_or(raw)
            .trim_start_matches('/');
        if route.is_empty() {
            return;
        }
        if self.booting || !self.connected || self.locked {
            self.pending_route = Some(route.to_string());
            let _ = storage::save_pending_route(route);
            return;
        }
        self.route_to(route);
    }

    pub fn apply_pending_route(&mut self, _tx: &mut Tx) {
        if self.booting || !self.connected || self.locked {
            return;
        }
        if let Some(route) = self.pending_route.take() {
            self.route_to(&route);
        }
    }

    pub fn route_to(&mut self, route: &str) {
        let route = route.trim().trim_start_matches('/');
        let route = route
            .strip_prefix("reports/")
            .map(|id| format!("report/{id}"))
            .or_else(|| route.strip_prefix("programs/").map(|h| format!("program/{h}")))
            .unwrap_or_else(|| route.to_string());
        let route = route.as_str();
        if let Some(id) = route.strip_prefix("report/") {
            if Self::valid_segment(id) {
                self.open_report(id);
                return;
            }
        }
        if let Some(handle) = route.strip_prefix("program/") {
            if Self::valid_segment(handle) {
                self.open_program(handle);
                return;
            }
        }
        if route == "notifications" {
            self.open_notifications();
            return;
        }
        if route == "settings" {
            self.open_settings();
            return;
        }
        if route == "inbox" {
            self.open_inbox();
            return;
        }
        if route == "search" {
            self.open_search();
            return;
        }
        if route == "earnings" {
            self.open_earnings();
            return;
        }
        if route == "profile" {
            self.open_profile();
            return;
        }
        if route == "invitations" {
            self.open_invitations();
            return;
        }
        if route == "hacktivity" {
            self.open_hacktivity();
            return;
        }
        if route == "intents" {
            self.open_intents();
            return;
        }
        if route == "about" {
            self.open_about();
            return;
        }
        self.deep_link_error = Some(format!("Unknown link: {route}"));
        self.toast("That link is not supported", ToastKind::Error);
    }

    pub fn handle_notification_click(&mut self, route: &str, id: &str) {
        if self.booting || !self.connected || self.locked {
            if !route.is_empty() {
                self.pending_route = Some(route.to_string());
                let _ = storage::save_pending_route(route);
            }
            return;
        }
        if !id.is_empty() {
            let nid = id.strip_prefix("researcher-").unwrap_or(id);
            self.mark_notification_read(nid);
            let _ = rune_notify::remove(&[id]);
        }
        if route.is_empty() {
            self.open_notifications();
        } else {
            self.route_to(route);
        }
    }

    pub fn post_new_notifications(&mut self, list: &[Notification], first_sync: bool) {
        let can_post = !first_sync
            && self.settings.notifications_enabled
            && self.notification_permission.allowed()
            && !rune_notify::app_focused();
        let mut posted = 0usize;
        for n in list {
            let is_new = !self.seen_notification_ids.contains(&n.id);
            if can_post && is_new && n.unread && posted < 5 {
                self.post_local_notification(n);
                posted += 1;
            }
            self.seen_notification_ids.insert(n.id.clone());
        }
    }

    fn notification_avatar() -> rune_notify::NotificationImage {
        rune_notify::NotificationImage::png(
            include_bytes!("../res/drawable-nodpi/notification_mark.png").to_vec(),
        )
    }

    pub fn post_local_notification(&self, n: &Notification) {
        let mut notif = rune_notify::Notification::new(format!("researcher-{}", n.id), n.title())
            .body(n.body())
            .avatar(Self::notification_avatar())
            .info("route", n.route())
            .group("researcher-notifications");
        if n.content_tier.eq_ignore_ascii_case("full") {
            notif = notif.urgency(rune_notify::Urgency::Normal);
        } else {
            notif = notif.urgency(rune_notify::Urgency::Low);
        }
        let _ = rune_notify::post(&notif);
    }

    pub fn post_test_notification(&mut self) {
        self.post_test_notifications(&[TestNotificationKind::Comment]);
    }

    pub fn post_test_notification_kind(&mut self, kind: TestNotificationKind) {
        self.post_test_notifications(&[kind]);
    }

    pub fn post_all_test_notifications(&mut self) {
        self.post_test_notifications(&TestNotificationKind::ALL);
    }

    fn post_test_notifications(&mut self, kinds: &[TestNotificationKind]) {
        if !self.settings.notifications_enabled {
            self.settings.notifications_enabled = true;
            self.persist_settings();
        }
        if !self.notification_permission.allowed() {
            self.request_notification_permission();
            self.toast("Allow notifications, then tap again", ToastKind::Info);
            return;
        }
        let _ = rune_notify::remove(&["researcher-test"]);
        let mut posted = 0usize;
        for kind in kinds {
            let notif = rune_notify::Notification::new(
                format!("researcher-test-{}", kind.id()),
                kind.title(),
            )
            .body(kind.body())
            .avatar(Self::notification_avatar())
            .info("route", kind.route())
            .group("researcher-notifications")
            .urgency(kind.urgency());
            if rune_notify::post(&notif) {
                posted += 1;
            }
        }
        if posted == kinds.len() {
            if kinds.len() == 1 {
                self.toast(format!("Sent {} notification", kinds[0].label().to_lowercase()), ToastKind::Success);
            } else {
                self.toast(format!("Sent {posted} test notifications"), ToastKind::Success);
            }
        } else if posted > 0 {
            self.toast(format!("Sent {posted} of {} test notifications", kinds.len()), ToastKind::Info);
        } else {
            self.toast("Could not post notification", ToastKind::Error);
        }
    }

    pub fn request_notification_permission(&mut self) {
        if self.notification_permission == PermissionState::Requesting {
            return;
        }
        if self.notification_permission == PermissionState::Denied {
            self.open_notification_settings();
            return;
        }
        if self.notification_permission == PermissionState::Unavailable {
            self.toast("Notifications are unavailable on this device", ToastKind::Info);
            return;
        }
        self.notification_permission = PermissionState::Requesting;
        let handle = self.handle.clone();
        rune_notify::request_permission(move |p| {
            let state = PermissionState::from_rune(p);
            let h = handle.clone();
            h.update(move |s, tx| {
                s.notification_permission = state;
                tx.instant();
            });
        });
    }

    pub fn open_notification_settings(&mut self) {
        if let Err(e) = rune_notify::open_settings() {
            self.toast(format!("Could not open system settings: {e}"), ToastKind::Error);
        }
    }

    pub fn update_badge(&self) {
        let _ = rune_notify::set_badge(self.unread_count() as u32);
    }

    pub fn mark_notification_read(&mut self, id: &str) {
        if self.read_notification_ids.insert(id.to_string()) {
            let _ = rune_notify::remove(&[&format!("researcher-{id}")]);
            self.persist();
            self.update_badge();
        }
    }

    pub fn mark_all_notifications_read(&mut self) {
        let mut changed = false;
        for n in &self.notifications {
            if n.unread && self.read_notification_ids.insert(n.id.clone()) {
                changed = true;
            }
        }
        if changed {
            let _ = rune_notify::remove_group("researcher-notifications");
            self.persist();
            self.update_badge();
            self.toast("All notifications marked read", ToastKind::Success);
        }
    }

    pub fn is_notification_unread(&self, n: &Notification) -> bool {
        n.unread && !self.read_notification_ids.contains(&n.id)
    }

    pub fn unread_count(&self) -> usize {
        self.notifications.iter().filter(|n| self.is_notification_unread(n)).count()
    }

    pub fn needs_action_count(&self) -> usize {
        self.reports.iter().filter(|r| r.needs_action()).count()
    }



    pub fn total_earnings(&self) -> f64 {
        self.earnings.iter().map(|e| e.amount).sum()
    }

    pub fn total_payouts(&self) -> f64 {
        self.payouts.iter().map(|p| p.amount).sum()
    }

    pub fn report_detail_stale(&self, id: &str) -> bool {
        self.report_fetched_at
            .get(id)
            .map(|t| now_unix().saturating_sub(*t) > 50 * 60)
            .unwrap_or(false)
    }

    pub fn program_detail_stale(&self, handle: &str) -> bool {
        self.program_fetched_at
            .get(handle)
            .map(|t| now_unix().saturating_sub(*t) > 50 * 60)
            .unwrap_or(false)
    }

    pub fn report_by_id(&self, id: &str) -> Option<&ReportSummary> {
        self.report_index.get(id).and_then(|&i| self.reports.get(i))
    }

    pub fn program_by_handle(&self, handle: &str) -> Option<&ProgramSummary> {
        self.program_index.get(handle).and_then(|&i| self.programs.get(i))
    }

    pub fn program_by_name(&self, name: &str) -> Option<&ProgramSummary> {
        let key = name.trim().to_lowercase();
        self.program_name_index.get(&key).and_then(|&i| self.programs.get(i))
    }

    pub fn hacktivity_by_id(&self, id: &str) -> Option<&HacktivityItem> {
        self.hacktivity_index.get(id).and_then(|&i| self.hacktivity.get(i))
    }

    pub fn filtered_report_indices(&self) -> Vec<usize> {
        let q = self.inbox_query.text.trim().to_lowercase();
        let mut list: Vec<usize> = self
            .reports
            .iter()
            .enumerate()
            .filter(|(_, r)| match self.inbox_filter {
                InboxFilter::All => true,
                InboxFilter::NeedsAction => r.needs_action(),
                InboxFilter::Resolved => r.is_resolved(),
            })
            .filter(|(_, r)| {
                q.is_empty()
                    || r.title.to_lowercase().contains(&q)
                    || r.program_label_ref().to_lowercase().contains(&q)
                    || r.id.contains(&q)
                    || r.weakness_name.as_deref().unwrap_or("").to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
        match self.inbox_sort {
            InboxSort::Recent => list.sort_by_cached_key(|&i| {
                Reverse(parse_timestamp(self.reports[i].activity_at().unwrap_or("")).unwrap_or(0))
            }),
            InboxSort::Newest => list.sort_by_cached_key(|&i| {
                Reverse(parse_timestamp(self.reports[i].submitted_at.as_deref().unwrap_or("")).unwrap_or(0))
            }),
            InboxSort::Oldest => list.sort_by_cached_key(|&i| {
                parse_timestamp(self.reports[i].submitted_at.as_deref().unwrap_or("")).unwrap_or(i64::MAX)
            }),
            InboxSort::Bounty => list.sort_by(|&a, &b| {
                self.reports[b]
                    .bounty_amount
                    .unwrap_or(0.0)
                    .partial_cmp(&self.reports[a].bounty_amount.unwrap_or(0.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            }),
            InboxSort::Severity => list.sort_by_cached_key(|&i| {
                let r = &self.reports[i];
                (
                    Reverse(severity_rank(r.severity_rating.as_deref())),
                    Reverse(parse_timestamp(r.activity_at().unwrap_or("")).unwrap_or(0)),
                )
            }),
            InboxSort::Status => list.sort_by_cached_key(|&i| {
                let r = &self.reports[i];
                (
                    report_state_rank(&r.state),
                    Reverse(parse_timestamp(r.activity_at().unwrap_or("")).unwrap_or(0)),
                )
            }),
            InboxSort::Title => list.sort_by_cached_key(|&i| self.reports[i].title.to_lowercase()),
        }
        list
    }

    fn sort_program_indices(&self, list: &mut [usize]) {
        match self.program_sort {
            ProgramSort::Name => list.sort_by_cached_key(|&i| self.programs[i].display_name_ref().to_lowercase()),
            ProgramSort::Newest => list.sort_by_cached_key(|&i| {
                let p = &self.programs[i];
                (
                    Reverse(parse_timestamp(p.started_accepting_at.as_deref().unwrap_or("")).unwrap_or(0)),
                    p.display_name_ref().to_lowercase(),
                )
            }),
            ProgramSort::Reports => list.sort_by_cached_key(|&i| {
                let p = &self.programs[i];
                (
                    Reverse(p.number_of_reports_for_user.unwrap_or(0)),
                    p.display_name_ref().to_lowercase(),
                )
            }),
            ProgramSort::Earned => list.sort_by_cached_key(|&i| {
                let p = &self.programs[i];
                (
                    Reverse((p.bounty_earned_for_user.unwrap_or(0.0) * 100.0).round() as i64),
                    p.display_name_ref().to_lowercase(),
                )
            }),
            ProgramSort::Bookmarked => list.sort_by_cached_key(|&i| {
                let p = &self.programs[i];
                (Reverse(p.bookmarked), p.display_name_ref().to_lowercase())
            }),
            ProgramSort::Gateway => list.sort_by_cached_key(|&i| {
                let p = &self.programs[i];
                (Reverse(p.gateway), p.display_name_ref().to_lowercase())
            }),
        }
    }

    pub fn filtered_program_indices(&self) -> Vec<usize> {
        let q = self.program_query.text.trim().to_lowercase();
        let mut list: Vec<usize> = self
            .programs
            .iter()
            .enumerate()
            .filter(|(_, p)| match self.program_filter {
                ProgramFilter::All => true,
                ProgramFilter::Bounties => p.offers_bounties,
                ProgramFilter::Bookmarked => p.bookmarked,
                ProgramFilter::Gateway => p.gateway,
                ProgramFilter::OpenScope => p.open_scope,
                ProgramFilter::FastPayouts => p.fast_payments,
            })
            .filter(|(_, p)| {
                q.is_empty()
                    || p.display_name_ref().to_lowercase().contains(&q)
                    || p.handle.to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
        self.sort_program_indices(&mut list);
        list
    }

    pub fn filtered_notification_indices(&self) -> Vec<usize> {
        let mut list: Vec<usize> = self
            .notifications
            .iter()
            .enumerate()
            .filter(|(_, n)| match self.notification_filter {
                NotificationFilter::All => true,
                NotificationFilter::Unread => self.is_notification_unread(n),
            })
            .map(|(i, _)| i)
            .collect();
        list.sort_by_cached_key(|&i| {
            Reverse(parse_timestamp(self.notifications[i].created_at.as_deref().unwrap_or("")).unwrap_or(0))
        });
        list
    }

    pub fn filtered_hacktivity_indices(&self) -> Vec<usize> {
        let q = self.hacktivity_query.text.trim().to_lowercase();
        let mut list: Vec<usize> = self
            .hacktivity
            .iter()
            .enumerate()
            .filter(|(_, h)| h.disclosed)
            .filter(|(_, h)| match self.hacktivity_filter {
                HacktivityFilter::All => true,
                HacktivityFilter::Bounties => h.total_awarded_amount.unwrap_or(0.0) > 0.0,
                HacktivityFilter::Critical => h
                    .severity_rating
                    .as_deref()
                    .map(|s| s.eq_ignore_ascii_case("critical"))
                    .unwrap_or(false),
                HacktivityFilter::High => h
                    .severity_rating
                    .as_deref()
                    .map(|s| s.eq_ignore_ascii_case("high"))
                    .unwrap_or(false),
                HacktivityFilter::Medium => h
                    .severity_rating
                    .as_deref()
                    .map(|s| s.eq_ignore_ascii_case("medium"))
                    .unwrap_or(false),
                HacktivityFilter::Low => h
                    .severity_rating
                    .as_deref()
                    .map(|s| s.eq_ignore_ascii_case("low"))
                    .unwrap_or(false),
                HacktivityFilter::Cve => !h.cve_ids.is_empty(),
            })
            .filter(|(_, h)| {
                q.is_empty()
                    || h.title.to_lowercase().contains(&q)
                    || h.program_label_ref().to_lowercase().contains(&q)
                    || h.program_handle.as_deref().unwrap_or("").to_lowercase().contains(&q)
                    || h.reporter_name.as_deref().unwrap_or("").to_lowercase().contains(&q)
                    || h.cve_ids.iter().any(|c| c.to_lowercase().contains(&q))
                    || h.cwe.as_deref().unwrap_or("").to_lowercase().contains(&q)
                    || h.summary.as_deref().unwrap_or("").to_lowercase().contains(&q)
                    || h.id.contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
        match self.hacktivity_sort {
            HacktivitySort::Newest => list.sort_by_cached_key(|&i| {
                Reverse(parse_timestamp(self.hacktivity[i].activity_at().unwrap_or("")).unwrap_or(0))
            }),
            HacktivitySort::Oldest => list.sort_by_cached_key(|&i| {
                parse_timestamp(self.hacktivity[i].activity_at().unwrap_or("")).unwrap_or(i64::MAX)
            }),
            HacktivitySort::HighestBounty => list.sort_by_cached_key(|&i| {
                let h = &self.hacktivity[i];
                (
                    Reverse((h.total_awarded_amount.unwrap_or(0.0) * 100.0).round() as i64),
                    Reverse(parse_timestamp(h.activity_at().unwrap_or("")).unwrap_or(0)),
                )
            }),
            HacktivitySort::LowestBounty => list.sort_by_cached_key(|&i| {
                self.hacktivity[i]
                    .total_awarded_amount
                    .map(|a| (a * 100.0).round() as i64)
                    .unwrap_or(i64::MAX)
            }),
            HacktivitySort::Severity => list.sort_by_cached_key(|&i| {
                let h = &self.hacktivity[i];
                (
                    Reverse(severity_rank(h.severity_rating.as_deref())),
                    Reverse(parse_timestamp(h.activity_at().unwrap_or("")).unwrap_or(0)),
                )
            }),
            HacktivitySort::Votes => list.sort_by_cached_key(|&i| {
                let h = &self.hacktivity[i];
                (
                    Reverse(h.votes.unwrap_or(0)),
                    Reverse(parse_timestamp(h.activity_at().unwrap_or("")).unwrap_or(0)),
                )
            }),
            HacktivitySort::Title => list.sort_by_cached_key(|&i| self.hacktivity[i].title.to_lowercase()),
            HacktivitySort::Program => list.sort_by_cached_key(|&i| {
                let h = &self.hacktivity[i];
                (h.program_label_ref().to_lowercase(), h.title.to_lowercase())
            }),
        }
        list
    }

    pub fn search_report_indices(&self, query: &str) -> Vec<usize> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut list: Vec<usize> = self
            .reports
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                r.title.to_lowercase().contains(&q)
                    || r.program_label_ref().to_lowercase().contains(&q)
                    || r.id.contains(&q)
                    || r.weakness_name.as_deref().unwrap_or("").to_lowercase().contains(&q)
                    || r.vulnerability_information.as_deref().unwrap_or("").to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
        list.sort_by_cached_key(|&i| {
            Reverse(parse_timestamp(self.reports[i].activity_at().unwrap_or("")).unwrap_or(0))
        });
        list
    }

    pub fn search_program_indices(&self, query: &str) -> Vec<usize> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut list: Vec<usize> = self
            .programs
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.display_name_ref().to_lowercase().contains(&q)
                    || p.handle.to_lowercase().contains(&q)
                    || p.policy.as_deref().unwrap_or("").to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
        self.sort_program_indices(&mut list);
        list
    }

    pub fn search_scopes(&self, query: &str) -> Vec<(String, StructuredScope)> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for (handle, extras) in &self.program_extras {
            for s in &extras.structured_scopes {
                if s.asset_identifier.to_lowercase().contains(&q)
                    || s.asset_type.to_lowercase().contains(&q)
                    || s.instruction.as_deref().unwrap_or("").to_lowercase().contains(&q)
                {
                    out.push((handle.clone(), s.clone()));
                }
            }
        }
        for (handle, detail) in &self.program_details {
            for s in &detail.structured_scopes {
                if s.asset_identifier.to_lowercase().contains(&q)
                    || s.asset_type.to_lowercase().contains(&q)
                    || s.instruction.as_deref().unwrap_or("").to_lowercase().contains(&q)
                {
                    let key = if s.id.is_empty() {
                        format!("{}:{}", s.asset_type, s.asset_identifier)
                    } else {
                        s.id.clone()
                    };
                    if !out.iter().any(|(h, x)| {
                        let xkey = if x.id.is_empty() {
                            format!("{}:{}", x.asset_type, x.asset_identifier)
                        } else {
                            x.id.clone()
                        };
                        h == handle && xkey == key
                    }) {
                        out.push((handle.clone(), s.clone()));
                    }
                }
            }
        }
        out.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.asset_identifier.cmp(&b.1.asset_identifier))
                .then_with(|| a.1.id.cmp(&b.1.id))
        });
        out
    }

    pub fn persist(&self) {
        let data = CacheData {
            profile: self.profile.clone(),
            reports: self.reports.clone(),
            programs: self.programs.clone(),
            notifications: self.notifications.clone(),
            balance: self.balance,
            earnings: self.earnings.clone(),
            payouts: self.payouts.clone(),
            invitations: self.invitations.clone(),
            hacktivity: self.hacktivity.clone(),
            intents: self.intents.clone(),
            read_notification_ids: self.read_notification_ids.iter().cloned().collect(),
            seen_notification_ids: self.seen_notification_ids.iter().cloned().collect(),
            last_sync: self.last_sync,
            username: self.username.clone(),
        };
        let _ = cache_worker().send(CacheCommand::Save(data));
    }

    pub fn apply_cache(&mut self, data: CacheData) {
        self.profile = data.profile;
        self.reports = data.reports;
        self.programs = data.programs;
        self.notifications = data.notifications;
        self.balance = data.balance;
        self.earnings = data.earnings;
        self.payouts = data.payouts;
        self.invitations = data.invitations;
        self.hacktivity = data.hacktivity;
        self.intents = data.intents;
        self.read_notification_ids = data.read_notification_ids.into_iter().collect();
        self.seen_notification_ids = data.seen_notification_ids.into_iter().collect();
        self.last_sync = data.last_sync;
        self.username = data.username;
        self.notifications_seeded = !self.notifications.is_empty();
        self.notifications_error = None;
        self.rebuild_indexes();
    }

    pub fn toast(&mut self, message: impl Into<String>, kind: ToastKind) {
        self.toast = Some(Toast { message: message.into(), kind });
        self.toast_until = now_unix() + 3;
    }

    pub fn clear_cache(&mut self) {
        let _ = rune_notify::remove_group("researcher-notifications");
        self.update_badge();
        self.profile = None;
        self.reports.clear();
        self.programs.clear();
        self.notifications.clear();
        self.balance = None;
        self.earnings.clear();
        self.payouts.clear();
        self.invitations.clear();
        self.hacktivity.clear();
        self.intents.clear();
        self.report_details.clear();
        self.report_fetched_at.clear();
        self.program_details.clear();
        self.program_fetched_at.clear();
        self.program_extras.clear();
        self.program_extras_loading.clear();
        self.read_notification_ids.clear();
        self.seen_notification_ids.clear();
        self.last_sync = None;
        self.notifications_seeded = false;
        self.report_errors.clear();
        self.program_errors.clear();
        self.logo_images.clear();
        self.logo_loading.clear();
        self.logo_failed.clear();
        self.sync_error = None;
        self.notifications_error = None;
        self.rebuild_indexes();
        let (ack_tx, ack_rx) = mpsc::channel();
        let cleared = if cache_worker().send(CacheCommand::Clear(Some(ack_tx))).is_ok() {
            ack_rx.recv_timeout(Duration::from_secs(3)).unwrap_or_else(|_| Err("Timed out clearing cache".to_string()))
        } else {
            Err("Cache worker unavailable".to_string())
        };
        match cleared {
            Ok(()) => {
                self.toast("Local cache cleared", ToastKind::Success);
                if self.connected {
                    self.start_sync();
                }
            }
            Err(e) => self.toast(format!("Could not clear cache: {e}"), ToastKind::Error),
        }
    }

    fn persist_settings(&mut self) {
        if let Err(e) = storage::save_settings(&self.settings) {
            self.toast(format!("Could not save settings: {e}"), ToastKind::Error);
        }
    }

    pub fn set_theme(&mut self, theme: &str, tx: &mut Tx) {
        self.settings.theme = theme.to_string();
        self.persist_settings();
        let force_light = self.chrome_force_light();
        apply_chrome(tx, theme, force_light);
        self.chrome_applied = Some(force_light);
    }

    pub fn apply_capture_block(&mut self) {
        let on = self.settings.capture_block;
        if let Ok(guard) = self.window.lock() {
            if let Some(w) = guard.as_ref() {
                w.set_exclude_from_capture(on);
                self.capture_applied = Some(on);
            }
        }
    }

    pub fn set_capture_block(&mut self, on: bool) {
        self.settings.capture_block = on;
        self.persist_settings();
        self.apply_capture_block();
    }

    pub fn set_notifications_enabled(&mut self, on: bool) {
        self.settings.notifications_enabled = on;
        self.persist_settings();
        if on && !self.notification_permission.allowed() {
            self.request_notification_permission();
        }
        if !on {
            let _ = rune_notify::remove_group("researcher-notifications");
        }
    }

    pub fn set_lock_enabled(&mut self, on: bool, tx: &mut Tx) {
        if !on {
            self.settings.lock_enabled = false;
            self.persist_settings();
            self.locked = false;
            self.privacy_cover = false;
            self.lock_error = None;
            self.lock_pending = false;
            self.lock_unavailable = false;
            return;
        }
        if self.settings.lock_enabled || self.lock_pending {
            return;
        }
        self.lock_pending = true;
        self.lock_error = None;
        let options = UserPresenceOptions::new("Enable app lock");
        tx.request_user_presence(options, |s: &mut State, result, tx| {
            s.lock_pending = false;
            match result {
                Ok(()) => {
                    s.settings.lock_enabled = true;
                    s.persist_settings();
                    s.locked = false;
                    s.privacy_cover = false;
                    s.lock_error = None;
                    s.lock_unavailable = false;
                    s.toast("App lock enabled", ToastKind::Success);
                }
                Err(e) => {
                    s.settings.lock_enabled = false;
                    s.persist_settings();
                    s.lock_error = Some(presence_error_message(&e));
                    s.toast(presence_error_message(&e), ToastKind::Error);
                }
            }
            tx.instant();
        });
    }

    pub fn set_reduce_motion(&mut self, on: bool) {
        self.settings.reduce_motion = on;
        self.persist_settings();
    }

    pub fn set_compact(&mut self, on: bool) {
        self.settings.compact = on;
        self.persist_settings();
    }

    pub fn set_poll_seconds(&mut self, secs: u64, tx: &mut Tx) {
        self.settings.poll_seconds = secs.clamp(15, 300);
        self.persist_settings();
        self.next_poll_at = now_unix() + self.poll_seconds();
        tx.wake_after(Duration::from_secs(self.poll_seconds()));
        tx.instant();
    }

    pub fn lock_now(&mut self) {
        if self.settings.lock_enabled {
            self.locked = true;
            self.privacy_cover = true;
            self.lock_error = None;
            self.lock_unavailable = false;
        } else {
            self.toast("Enable app lock in Settings first", ToastKind::Info);
        }
    }

    pub fn request_unlock(&mut self, tx: &mut Tx) {
        if !self.locked || self.lock_pending {
            return;
        }
        self.lock_pending = true;
        self.lock_error = None;
        let options = UserPresenceOptions::new("Unlock HackerOne");
        tx.request_user_presence(options, |s: &mut State, result, tx| {
            s.lock_pending = false;
            match result {
                Ok(()) => {
                    s.locked = false;
                    s.privacy_cover = false;
                    s.lock_error = None;
                    s.lock_unavailable = false;
                    s.apply_pending_route(tx);
                    s.maybe_prompt_update();
                }
                Err(e) => {
                    if matches!(e, UserPresenceError::Unavailable | UserPresenceError::NotEnrolled) {
                        s.lock_unavailable = true;
                    }
                    s.lock_error = Some(presence_error_message(&e));
                }
            }
            tx.instant();
        });
    }

    pub fn disable_lock_and_unlock(&mut self, tx: &mut Tx) {
        if !self.lock_unavailable {
            return;
        }
        self.settings.lock_enabled = false;
        self.persist_settings();
        self.locked = false;
        self.privacy_cover = false;
        self.lock_error = None;
        self.lock_unavailable = false;
        self.toast("App lock disabled", ToastKind::Info);
        self.apply_pending_route(tx);
        self.maybe_prompt_update();
        tx.instant();
    }

    pub fn copy_text(&mut self, tx: &mut Tx, text: &str, label: &str) {
        tx.copy(text);
        self.toast(format!("{label} copied"), ToastKind::Success);
    }

    pub fn open_external(&mut self, tx: &mut Tx, url: &str) {
        if tx.open_url(url).is_err() {
            self.toast("Could not open link", ToastKind::Error);
        }
    }

    pub fn on_visibility(&mut self, visible: bool) {
        if visible {
            self.privacy_cover = false;
            self.maybe_retry_update();
            self.maybe_prompt_update();
            if self.connected && !self.syncing && !self.auth_expired {
                let stale = self
                    .last_sync
                    .map(|t| now_unix().saturating_sub(t) > 60)
                    .unwrap_or(true);
                if stale {
                    self.start_sync();
                }
            }
        } else {
            self.privacy_cover = true;
            if self.settings.lock_enabled {
                self.locked = true;
            }
        }
    }

    pub fn on_focus(&mut self, focused: bool) {
        if focused {
            self.privacy_cover = false;
            self.maybe_retry_update();
            self.maybe_prompt_update();
        } else {
            self.privacy_cover = true;
            if self.settings.lock_enabled {
                self.locked = true;
            }
        }
    }

    pub fn on_network_change(&mut self, status: NetworkStatus) {
        self.online = status.online;
        if status.online {
            self.maybe_retry_update();
            self.maybe_prompt_update();
        }
        if status.online && self.connected && !self.syncing && !self.auth_expired {
            let stale = self
                .last_sync
                .map(|t| now_unix().saturating_sub(t) > 60)
                .unwrap_or(true);
            if stale {
                self.start_sync();
            }
        }
    }

    fn chrome_force_light(&self) -> bool {
        self.booting
            || self.privacy_cover
            || self.locked
            || matches!(self.screen, Screen::Onboarding(_))
    }

    pub fn poll(&mut self, tx: &mut Tx) -> bool {
        let mut changed = false;
        while let Ok((route, id)) = self.click_rx.try_recv() {
            rune_notify::bring_to_front();
            self.handle_notification_click(&route, &id);
            changed = true;
        }
        if self.capture_applied != Some(self.settings.capture_block) {
            self.apply_capture_block();
        }
        let force_light = self.chrome_force_light();
        if self.chrome_applied != Some(force_light) {
            apply_chrome(tx, &self.settings.theme, force_light);
            self.chrome_applied = Some(force_light);
            changed = true;
        }
        let now = now_unix();
        if self.toast.is_some() && now >= self.toast_until {
            self.toast = None;
            changed = true;
        }
        if self.maybe_prompt_update() {
            changed = true;
        }
        if self.connected && !self.syncing && !self.auth_expired && now >= self.next_poll_at {
            self.start_sync();
            self.next_poll_at = now + self.poll_seconds();
            changed = true;
        }
        let mut deadline: Option<u64> = None;
        if self.connected && !self.auth_expired {
            deadline = Some(self.next_poll_at.max(now + 1));
        }
        if self.toast.is_some() {
            deadline = Some(deadline.map_or(self.toast_until, |d| d.min(self.toast_until)));
        }
        if self.available_update().is_some()
            && !self.update_prompted
            && !self.booting
            && !self.locked
            && !self.privacy_cover
            && self.sheet.is_some()
        {
            let soon = now + 1;
            deadline = Some(deadline.map_or(soon, |d| d.min(soon)));
        }
        if let Some(d) = deadline {
            let secs = d.saturating_sub(now).max(1);
            tx.wake_after(Duration::from_secs(secs));
        }
        changed
    }

    pub fn on_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if self.locked || self.privacy_cover || self.booting {
            return false;
        }
        if matches!(ev.key, Key::Escape) {
            if self.sheet.is_some() || self.can_go_back() {
                self.go_back();
                tx.instant();
                return true;
            }
            return false;
        }
        if self.sheet.is_some() {
            return false;
        }
        if self.connected {
            if ev.is_command('r') {
                if !self.syncing {
                    self.start_sync();
                    self.toast("Refreshing…", ToastKind::Info);
                }
                tx.instant();
                return true;
            }
            if ev.is_command('f') {
                self.open_search();
                tx.instant();
                return true;
            }
            if ev.is_command(',') {
                self.open_settings();
                tx.instant();
                return true;
            }
        }
        false
    }
}

pub fn setup(s: &mut State, waker: Waker) {
    s.setup(waker);
}

pub fn on_visibility(s: &mut State, visible: bool, tx: &mut Tx) {
    s.on_visibility(visible);
    tx.instant();
}

pub fn on_focus(s: &mut State, focused: bool, tx: &mut Tx) {
    s.on_focus(focused);
    tx.instant();
}

pub fn on_network_change(s: &mut State, status: NetworkStatus, tx: &mut Tx) {
    s.on_network_change(status);
    tx.instant();
}

pub fn on_open_url(s: &mut State, url: &str, tx: &mut Tx) {
    s.handle_url(url);
    tx.instant();
}

pub fn on_back_gesture(s: &mut State, ev: BackGestureEvent, tx: &mut Tx) -> bool {
    if s.locked || s.privacy_cover || s.booting {
        return false;
    }
    match ev {
        BackGestureEvent::Started { .. } | BackGestureEvent::Progressed { .. } => s.can_go_back(),
        BackGestureEvent::Cancelled => true,
        BackGestureEvent::Committed => {
            let handled = s.go_back();
            if handled {
                tx.instant();
            }
            handled
        }
    }
}

pub fn poll(s: &mut State, _secs: f64, tx: &mut Tx) -> bool {
    s.poll(tx)
}

pub fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    s.on_key(ev, tx)
}

fn apply_chrome(tx: &mut Tx, theme: &str, force_light: bool) {
    let scheme = match theme {
        "light" => ColorScheme::Light,
        "system" => ColorScheme::System,
        _ => ColorScheme::Dark,
    };
    let style = if force_light {
        StatusBarStyle::Light
    } else {
        match theme {
            "light" => StatusBarStyle::Dark,
            "system" => StatusBarStyle::Auto,
            _ => StatusBarStyle::Light,
        }
    };
    tx.set_color_scheme(scheme);
    tx.set_system_chrome(SystemChrome::new().status_bar_style(style));
}

enum CacheCommand {
    Save(CacheData),
    Wipe(Sender<Result<(), String>>),
    Clear(Option<Sender<Result<(), String>>>),
}

fn cache_worker() -> &'static Sender<CacheCommand> {
    static TX: OnceLock<Sender<CacheCommand>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<CacheCommand>();
        let _ = std::thread::Builder::new()
            .name("researcher-cache".to_string())
            .spawn(move || {
                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        CacheCommand::Save(data) => {
                            let _ = storage::save_cache(&data);
                        }
                        CacheCommand::Wipe(ack) => {
                            let result = storage::wipe_local_data();
                            let _ = ack.send(result);
                        }
                        CacheCommand::Clear(ack) => {
                            let result = storage::clear_cache();
                            if let Some(ack) = ack {
                                let _ = ack.send(result);
                            }
                        }
                    }
                }
            });
        tx
    })
}

fn presence_error_message(e: &UserPresenceError) -> String {
    match e {
        UserPresenceError::Unavailable => "Device authentication is not available on this device.".to_string(),
        UserPresenceError::NotEnrolled => "Set up a device lock or biometric first.".to_string(),
        UserPresenceError::Cancelled => "Authentication was cancelled.".to_string(),
        UserPresenceError::LockedOut => "Too many attempts. Try again later.".to_string(),
        UserPresenceError::Failed(_) => "Authentication failed. Try again.".to_string(),
        _ => "Authentication failed. Try again.".to_string(),
    }
}


fn severity_rank(rating: Option<&str>) -> u8 {
    match rating.unwrap_or("").to_ascii_lowercase().as_str() {
        "critical" => 5,
        "high" => 4,
        "medium" => 3,
        "low" => 2,
        "none" => 1,
        _ => 0,
    }
}

fn report_state_rank(state: &str) -> u8 {
    match state.to_ascii_lowercase().as_str() {
        "needs-more-info" => 0,
        "new" | "pending-program-review" => 1,
        "triaged" => 2,
        "retesting" => 3,
        "resolved" => 4,
        "informative" | "not-applicable" | "duplicate" | "spam" => 5,
        _ => 6,
    }
}


fn fetch_logo(url: &str) -> Result<Vec<u8>, String> {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    let agent = AGENT.get_or_init(|| {
        ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(8))
            .timeout(Duration::from_secs(12))
            .user_agent("HackerOne/0.1 (independent unofficial client)")
            .build()
    });
    let resp = agent
        .get(url)
        .set("Accept", "image/avif,image/webp,image/png,image/jpeg,image/*;q=0.8")
        .set("Referer", "https://hackerone.com/")
        .call()
        .map_err(|e| e.to_string())?;
    if let Some(content_type) = resp.header("Content-Type") {
        let lower = content_type.to_ascii_lowercase();
        if lower.contains("text/html") || lower.contains("application/json") {
            return Err(format!("not an image: {content_type}"));
        }
    }
    let mut bytes = Vec::new();
    resp.into_reader()
        .take(4 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.is_empty() {
        return Err("empty image".to_string());
    }
    Ok(bytes)
}
