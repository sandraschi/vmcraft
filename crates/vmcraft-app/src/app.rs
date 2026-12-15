//! Tier-3 L3: workstation pages (VMs, snapshots, network, disks, shot, sandbox, commands bus).

use craft_biz_ui::i18n::{t, AppLocale, ChromeKey, LocaleState};
use craft_biz_ui::skins::{paint_backdrop, skin_toolbar_controls, SkinId, SkinState};
use eframe::egui::{self, RichText};
use std::sync::{mpsc, Arc};
use vmcraft_core::llm::{
    chat_with_settings, discover_local_models, ChatMessage, DiscoveryReport, LlmSettings,
};
use vmcraft_core::{dispatch, Command};

use crate::help_ui::HelpTab;
use crate::parsers::{
    format_action_summary, format_sandbox_output, parse_disk_blocks, parse_network_blocks,
    parse_vm_info_fields, DiskItem, FirecrackerInstance, NetworkItem, SnapshotItem, VmItem,
};
use crate::theme::{
    card_frame, handle_zoom, render_badge, render_kpi_card, render_provider_pill,
    render_state_pill, switch_on_hover, Palette, ACCENT_AMBER, ACCENT_CYAN, ACCENT_EMERALD,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StatusBarPos {
    Bottom,
    Top,
    Off,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Dashboard,
    Vms,
    Snapshots,
    Network,
    Disks,
    Isos,
    Shot,
    Detonate,
    Swarm,
    Sandbox,
    Commands,
    Settings,
    Help,
}

impl Page {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Page::Dashboard => "Dashboard",
            Page::Vms => "VMs",
            Page::Snapshots => "Snapshots",
            Page::Network => "Network",
            Page::Disks => "Disks",
            Page::Isos => "ISOs",
            Page::Shot => "Shot",
            Page::Detonate => "Detonate",
            Page::Swarm => "Swarm",
            Page::Sandbox => "Sandbox",
            Page::Commands => "Commands",
            Page::Settings => "Settings",
            Page::Help => "Help",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum VmFilterMode {
    All,
    Running,
    VirtualBox,
    HyperV,
}

pub enum AppMessage {
    Status(serde_json::Value),
    VmList(serde_json::Value),
    HostInfo(serde_json::Value),
    CommandResult {
        title: String,
        value: serde_json::Value,
    },
    LlmDiscovery(DiscoveryReport),
    LlmTestResult(Result<(String, u128), String>),
    ChatReply(Result<String, String>),
}

pub struct VmApp {
    rt: Option<Arc<tokio::runtime::Runtime>>,
    rt_error: Option<String>,
    tx: mpsc::Sender<AppMessage>,
    rx: mpsc::Receiver<AppMessage>,
    pending_tasks: usize,
    pub(crate) page: Page,
    pub(crate) status: String,
    host_info: Option<String>,
    pub(crate) vms: Vec<VmItem>,
    pub(crate) snapshots: Vec<SnapshotItem>,
    pub(crate) shot_image: Option<egui::ColorImage>,
    pub(crate) shot_texture: Option<egui::TextureHandle>,
    pub(crate) bus_cmd: String,
    pub(crate) bus_params: String,
    pub(crate) vm_output: String,
    pub(crate) vm_name: String,
    pub(crate) ostype: String,
    memory_mb: String,
    pub(crate) snap_name: String,
    pub(crate) net_ip: String,
    pub(crate) netmask: String,
    pub(crate) net_name: String,
    pub(crate) disk_path: String,
    pub(crate) disk_gb: String,
    pub(crate) shot_out: String,
    pub(crate) sandbox_code: String,
    pub(crate) sandbox_output: String,
    pub(crate) mutate_confirm: bool,
    dark_mode: bool,
    pub(crate) airgap_active: bool,
    pub(crate) disasm_code: String,
    pub(crate) detonate_keygen: String,
    pub(crate) detonate_target: String,
    pub(crate) detonate_disasm_exe: String,
    pub(crate) detonate_user: String,
    pub(crate) detonate_pass: String,
    pub(crate) detonate_guest_out: String,
    pub(crate) detonate_host_out: String,
    pub(crate) detonate_airgap: bool,
    pub(crate) swarm_instances: Vec<FirecrackerInstance>,
    pub(crate) swarm_selected_idx: Option<usize>,
    pub(crate) swarm_spawn_id: String,
    pub(crate) swarm_kernel: String,
    pub(crate) swarm_rootfs: String,
    pub(crate) swarm_kvm_available: Option<bool>,
    pub(crate) swarm_fc_installed: Option<bool>,
    pub(crate) swarm_probe_reason: Option<String>,
    help_tab: HelpTab,
    pub(crate) show_palette: bool,
    pub(crate) palette_query: String,
    pub(crate) show_shortcuts: bool,
    pub(crate) show_about: bool,
    pub(crate) show_licenses: bool,
    show_tab_bar: bool,
    status_bar_pos: StatusBarPos,
    vm_info_fields: Vec<(String, String)>,
    pub(crate) networks: Vec<NetworkItem>,
    pub(crate) disks: Vec<DiskItem>,
    pub(crate) sandbox_lang: String,
    pub(crate) last_action_summary: String,
    vm_filter: String,
    vm_filter_mode: VmFilterMode,
    activity_log: Vec<(String, bool)>,
    guest_user: String,
    guest_pass: String,
    guest_cmd: String,
    guest_output: String,
    naked_repo: String,
    naked_snapshot: String,
    naked_linux: bool,
    iso_state: crate::iso_ui::IsoUiState,
    pub(crate) skin_state: SkinState,
    pub(crate) locale_state: LocaleState,
    pub(crate) llm_settings: LlmSettings,
    pub(crate) llm_api_key_input: String,
    pub(crate) llm_discovery: DiscoveryReport,
    pub(crate) llm_status_note: String,
    pub(crate) chat: crate::chat_ui::ChatDockState,
    last_applied_skin: Option<(SkinId, craft_biz_ui::skins::CardDecorStyle)>,
}

impl VmApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        craft_biz_ui::theme::install_fonts(&cc.egui_ctx);
        let skin_state = SkinState::load("vmcraft");
        skin_state.apply_to_ctx(&cc.egui_ctx);
        let locale_state = LocaleState::load("vmcraft");
        let llm_settings = LlmSettings::load("vmcraft");
        let last_applied_skin = Some((skin_state.skin, skin_state.decor));
        let (tx, rx) = mpsc::channel();
        let built = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .or_else(|_| {
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
            });
        let (rt, rt_error) = match built {
            Ok(r) => (Some(Arc::new(r)), None),
            Err(e) => (None, Some(format!("runtime init failed: {e}"))),
        };

        let mut app = Self {
            rt,
            rt_error,
            tx,
            rx,
            pending_tasks: 0,
            page: Page::Dashboard,
            status: "Connecting to hypervisors…".to_string(),
            host_info: None,
            vms: Vec::new(),
            snapshots: Vec::new(),
            shot_image: None,
            shot_texture: None,
            bus_cmd: "vm.list".to_string(),
            bus_params: "{}".to_string(),
            vm_output: String::new(),
            vm_name: String::new(),
            ostype: "Ubuntu_64".to_string(),
            memory_mb: "4096".to_string(),
            snap_name: String::new(),
            net_ip: "192.168.56.1".to_string(),
            netmask: "255.255.255.0".to_string(),
            net_name: String::new(),
            disk_path: String::new(),
            disk_gb: "20".to_string(),
            shot_out: String::new(),
            sandbox_code: "print('hi-vm')".to_string(),
            sandbox_output: String::new(),
            mutate_confirm: false,
            dark_mode: true,
            airgap_active: false,
            disasm_code: String::new(),
            detonate_keygen: String::new(),
            detonate_target: String::new(),
            detonate_disasm_exe: "ida64.exe".to_string(),
            detonate_user: String::new(),
            detonate_pass: String::new(),
            detonate_guest_out: "C:\\detonate\\out.asm".to_string(),
            detonate_host_out: "out.asm".to_string(),
            detonate_airgap: true,
            swarm_instances: Vec::new(),
            swarm_selected_idx: None,
            swarm_spawn_id: "microvm-1".to_string(),
            swarm_kernel: "/vmlinux".to_string(),
            swarm_rootfs: "/rootfs.ext4".to_string(),
            swarm_kvm_available: None,
            swarm_fc_installed: None,
            swarm_probe_reason: None,
            help_tab: HelpTab::GetStarted,
            show_palette: false,
            palette_query: String::new(),
            show_shortcuts: false,
            show_about: false,
            show_licenses: false,
            show_tab_bar: true,
            status_bar_pos: StatusBarPos::Bottom,
            vm_info_fields: Vec::new(),
            networks: Vec::new(),
            disks: Vec::new(),
            sandbox_lang: "python".to_string(),
            last_action_summary: String::new(),
            vm_filter: String::new(),
            vm_filter_mode: VmFilterMode::All,
            activity_log: Vec::new(),
            guest_user: "user".to_string(),
            guest_pass: "user".to_string(),
            guest_cmd: "uname -a; lsb_release -ds 2>/dev/null || true".to_string(),
            guest_output: String::new(),
            naked_repo: "sandraschi/vmcraft".to_string(),
            naked_snapshot: "clean-desktop-2026-11-22".to_string(),
            naked_linux: true,
            iso_state: crate::iso_ui::IsoUiState::new(),
            skin_state,
            locale_state,
            llm_settings,
            llm_api_key_input: String::new(),
            llm_discovery: DiscoveryReport {
                note: "Probing local Ollama / LM Studio...".to_string(),
                ..Default::default()
            },
            llm_status_note: String::new(),
            chat: crate::chat_ui::ChatDockState::default(),
            last_applied_skin,
        };

        // Auto-fetch on startup so VM list, status, and local LLM discovery are ready
        app.refresh_all();
        app.spawn_llm_discovery();
        app
    }

    pub(crate) fn spawn_llm_discovery(&mut self) {
        let ollama_base = if self.llm_settings.provider == vmcraft_core::llm::Provider::Ollama
            && !self.llm_settings.base_url.trim().is_empty()
        {
            Some(self.llm_settings.base_url.clone())
        } else {
            None
        };
        let lms_base = if self.llm_settings.provider == vmcraft_core::llm::Provider::LmStudio
            && !self.llm_settings.base_url.trim().is_empty()
        {
            Some(self.llm_settings.base_url.clone())
        } else {
            None
        };
        self.spawn_task(move |tx| async move {
            let report = discover_local_models(ollama_base.as_deref(), lms_base.as_deref()).await;
            let _ = tx.send(AppMessage::LlmDiscovery(report));
        });
    }

    pub(crate) fn spawn_llm_test(&mut self) {
        let settings = self.llm_settings.clone();
        let api_key = if self.llm_api_key_input.trim().is_empty() {
            None
        } else {
            Some(self.llm_api_key_input.clone())
        };
        self.llm_status_note = "Testing LLM connection...".to_string();
        self.spawn_task(move |tx| async move {
            let started = std::time::Instant::now();
            let res = chat_with_settings(
                &settings,
                api_key,
                vec![ChatMessage::user("Reply with exactly: OK")],
            )
            .await
            .map(|reply| (reply, started.elapsed().as_millis()))
            .map_err(|e| e.to_string());
            let _ = tx.send(AppMessage::LlmTestResult(res));
        });
    }

    fn refresh_all(&mut self) {
        self.spawn_status();
        self.spawn_vms();
        self.spawn_host_info();
        self.spawn_command(
            "ISO List",
            Command::IsoList {
                dir: Some(self.iso_state.dest_dir.clone()),
            },
        );
    }

    fn spawn_status(&mut self) {
        self.spawn_task(|tx| async move {
            let res = dispatch(Command::Status).await;
            let _ = tx.send(AppMessage::Status(res));
        });
    }

    fn spawn_vms(&mut self) {
        self.spawn_task(|tx| async move {
            let res = dispatch(Command::VmList { limit: Some(50) }).await;
            let _ = tx.send(AppMessage::VmList(res));
        });
    }

    fn spawn_host_info(&mut self) {
        self.spawn_task(|tx| async move {
            let res = dispatch(Command::HostInfo).await;
            let _ = tx.send(AppMessage::HostInfo(res));
        });
    }

    pub(crate) fn spawn_command(&mut self, title: impl Into<String>, cmd: Command) {
        let t = title.into();
        self.spawn_task(move |tx| async move {
            let res = dispatch(cmd).await;
            let _ = tx.send(AppMessage::CommandResult {
                title: t,
                value: res,
            });
        });
    }

    pub(crate) fn spawn_task<F, Fut>(&mut self, make: F)
    where
        F: FnOnce(mpsc::Sender<AppMessage>) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = ()> + Send + 'static,
    {
        if let Some(ref rt) = self.rt {
            let tx = self.tx.clone();
            self.pending_tasks += 1;
            rt.spawn(async move {
                make(tx).await;
            });
        }
    }

    fn drain(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            if self.pending_tasks > 0 {
                self.pending_tasks -= 1;
            }
            match msg {
                AppMessage::Status(val) => {
                    let vbox = val
                        .get("vbox_present")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let hv = val
                        .get("hyperv_present")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let mut parts = Vec::new();
                    if vbox {
                        parts.push("VirtualBox: active");
                    } else {
                        parts.push("VirtualBox: absent");
                    }
                    if hv {
                        parts.push("Hyper-V: active");
                    } else {
                        parts.push("Hyper-V: absent");
                    }
                    self.status = parts.join(" | ");
                }
                AppMessage::VmList(val) => {
                    if let Some(arr) = val.get("vms").and_then(|v| v.as_array()) {
                        self.vms.clear();
                        for item in arr {
                            let name = item
                                .get("name")
                                .and_then(|n| n.as_str())
                                .unwrap_or("")
                                .to_string();
                            let uuid = item
                                .get("uuid")
                                .and_then(|u| u.as_str())
                                .unwrap_or("")
                                .to_string();
                            let provider = item
                                .get("provider")
                                .and_then(|p| p.as_str())
                                .unwrap_or("virtualbox")
                                .to_string();
                            let state = item
                                .get("state")
                                .and_then(|s| s.as_str())
                                .unwrap_or("off")
                                .to_string();
                            if !name.is_empty() {
                                self.vms.push(VmItem {
                                    name,
                                    uuid,
                                    provider,
                                    state,
                                });
                            }
                        }
                        if self.vm_name.is_empty() && !self.vms.is_empty() {
                            self.vm_name = self.vms[0].name.clone();
                        }
                    }
                    let summary: Vec<String> = self
                        .vms
                        .iter()
                        .map(|v| format!("{} ({})", v.name, v.provider))
                        .collect();
                    self.vm_output = if summary.is_empty() {
                        "No VMs found.".to_string()
                    } else {
                        format!("Found {} VMs: {}", summary.len(), summary.join(", "))
                    };
                }
                AppMessage::HostInfo(val) => {
                    if let Some(ver) = val.get("vbox_version").and_then(|s| s.as_str()) {
                        let count = val
                            .get("ostype_count")
                            .and_then(|c| c.as_u64())
                            .unwrap_or(0);
                        self.host_info = Some(format!("VBox {ver} ({count} templates)"));
                    }
                }
                AppMessage::CommandResult { title, value } => {
                    if title == "Snapshot List" {
                        self.snapshots.clear();
                        if let Some(arr) = value.get("snapshots").and_then(|s| s.as_array()) {
                            for s in arr {
                                let name = s
                                    .get("name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let uuid = s
                                    .get("uuid")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let description = s
                                    .get("description")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                if !name.is_empty() {
                                    self.snapshots.push(SnapshotItem {
                                        name,
                                        uuid,
                                        description,
                                    });
                                }
                            }
                        }
                    } else if title == "VM Screenshot" && !self.shot_out.is_empty() {
                        if let Ok(bytes) = std::fs::read(&self.shot_out) {
                            if let Ok(dyn_img) = image::load_from_memory(&bytes) {
                                let size = [dyn_img.width() as usize, dyn_img.height() as usize];
                                let rgba = dyn_img.to_rgba8();
                                let color_image =
                                    egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                                self.shot_image = Some(color_image);
                            }
                        }
                    } else if (title == "Pipeline Detonate" || title == "Detonate & Disassemble")
                        && !self.detonate_host_out.is_empty()
                    {
                        if let Ok(content) = std::fs::read_to_string(&self.detonate_host_out) {
                            self.disasm_code = content;
                        }
                        if let Some(shot) = value.get("screenshot").and_then(|v| v.as_str()) {
                            if let Ok(bytes) = std::fs::read(shot) {
                                if let Ok(dyn_img) = image::load_from_memory(&bytes) {
                                    let size =
                                        [dyn_img.width() as usize, dyn_img.height() as usize];
                                    let rgba = dyn_img.to_rgba8();
                                    self.shot_image =
                                        Some(egui::ColorImage::from_rgba_unmultiplied(
                                            size,
                                            rgba.as_raw(),
                                        ));
                                }
                            }
                        }
                    } else if title == "Airgap Sever" {
                        self.airgap_active = true;
                    } else if title == "Airgap Reconnect" {
                        self.airgap_active = false;
                    } else if title == "VM Info" {
                        self.vm_info_fields = parse_vm_info_fields(&value);
                    } else if title == "Network List" {
                        let raw = value.get("raw").and_then(|v| v.as_str()).unwrap_or("");
                        self.networks = parse_network_blocks(raw);
                    } else if title == "Disk List" {
                        let raw = value.get("raw").and_then(|v| v.as_str()).unwrap_or("");
                        self.disks = parse_disk_blocks(raw);
                    } else if matches!(
                        title.as_str(),
                        "ISO List" | "ISO Fetch" | "ISO Resolve URL" | "ISO Verify" | "ISO Attach"
                    ) {
                        self.iso_state.apply_response(&title, &value);
                        if title == "ISO Fetch"
                            && value.get("status").and_then(|v| v.as_str()) == Some("ok")
                        {
                            self.spawn_command(
                                "ISO List",
                                Command::IsoList {
                                    dir: Some(self.iso_state.dest_dir.clone()),
                                },
                            );
                        }
                    } else if title == "Sandbox Run" {
                        self.sandbox_output = format_sandbox_output(&value);
                    } else if title == "Guest Exec" || title == "Naked Test" {
                        let status = value
                            .get("status")
                            .and_then(|v| v.as_str())
                            .unwrap_or("unknown");
                        let mut lines = vec![format!("{title}: {status}")];
                        if let Some(steps) = value.get("steps").and_then(|v| v.as_array()) {
                            for step in steps {
                                if let Some(s) = step.as_str() {
                                    lines.push(format!("  - {s}"));
                                }
                            }
                        }
                        if let Some(out) = value.get("output").and_then(|v| v.as_str()) {
                            if !out.trim().is_empty() {
                                lines.push(String::new());
                                lines.push(out.trim_end().to_string());
                            }
                        }
                        if let Some(reason) = value.get("reason").and_then(|v| v.as_str()) {
                            lines.push(format!("Error: {reason}"));
                        }
                        self.guest_output = lines.join("\n");
                    } else if title == "Firecracker Probe" {
                        if value.get("status").and_then(|v| v.as_str()) == Some("ok") {
                            self.swarm_kvm_available =
                                value.get("kvm_available").and_then(|v| v.as_bool());
                            self.swarm_fc_installed =
                                value.get("installed").and_then(|v| v.as_bool());
                            self.swarm_probe_reason = None;
                        } else {
                            self.swarm_kvm_available = Some(false);
                            self.swarm_fc_installed = Some(false);
                            self.swarm_probe_reason = value
                                .get("reason")
                                .and_then(|v| v.as_str())
                                .map(|s| s.to_string());
                        }
                    } else if title == "Firecracker List" {
                        self.swarm_instances.clear();
                        if let Some(arr) = value.get("instances").and_then(|v| v.as_array()) {
                            for item in arr {
                                let pid = item
                                    .get("pid")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let binary = item
                                    .get("binary")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                if !pid.is_empty() {
                                    self.swarm_instances
                                        .push(FirecrackerInstance { pid, binary });
                                }
                            }
                        }
                        if let Some(idx) = self.swarm_selected_idx {
                            if idx >= self.swarm_instances.len() {
                                self.swarm_selected_idx = None;
                            }
                        }
                    }
                    let is_ok = value.get("status").and_then(|v| v.as_str()) == Some("ok");
                    self.last_action_summary = format_action_summary(&title, &value);
                    self.activity_log
                        .insert(0, (self.last_action_summary.clone(), is_ok));
                    self.activity_log.truncate(40);
                    if is_ok
                        && matches!(
                            title.as_str(),
                            "VM Start" | "VM Stop" | "Hyper-V Start" | "Hyper-V Stop"
                        )
                    {
                        self.spawn_vms();
                    }
                    let formatted =
                        serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string());
                    self.vm_output = format!("=== {title} ===\n{formatted}");
                }
                AppMessage::LlmDiscovery(report) => {
                    if self.llm_settings.model.trim().is_empty() {
                        if let Some(first_chat) = report.models.iter().find(|m| !m.is_embedding) {
                            self.llm_settings.provider = first_chat.provider;
                            self.llm_settings.model = first_chat.name.clone();
                        }
                    }
                    self.llm_discovery = report;
                }
                AppMessage::LlmTestResult(res) => match res {
                    Ok((reply, ms)) => {
                        let snippet: String = reply.trim().chars().take(80).collect();
                        self.llm_status_note = format!("OK ({ms} ms): {snippet}");
                    }
                    Err(e) => {
                        self.llm_status_note = format!("Connection failed: {e}");
                    }
                },
                AppMessage::ChatReply(res) => {
                    self.chat.busy = false;
                    match res {
                        Ok(reply) => {
                            if self.llm_settings.save_transcripts {
                                crate::chat_ui::append_transcript("assistant", &reply);
                            }
                            self.chat.entries.push(crate::chat_ui::ChatEntry {
                                role: "assistant".to_string(),
                                content: reply,
                                is_error: false,
                            });
                        }
                        Err(e) => {
                            self.chat.entries.push(crate::chat_ui::ChatEntry {
                                role: "error".to_string(),
                                content: e,
                                is_error: true,
                            });
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn confirm(&self) -> bool {
        self.mutate_confirm
    }

    fn filtered_vms(&self) -> Vec<VmItem> {
        let q = self.vm_filter.trim().to_lowercase();
        self.vms
            .iter()
            .filter(|vm| {
                let mode_ok = match self.vm_filter_mode {
                    VmFilterMode::All => true,
                    VmFilterMode::Running => vm.state.eq_ignore_ascii_case("running"),
                    VmFilterMode::VirtualBox => vm.provider == "virtualbox",
                    VmFilterMode::HyperV => vm.provider == "hyperv",
                };
                let text_ok = q.is_empty()
                    || vm.name.to_lowercase().contains(&q)
                    || vm.uuid.to_lowercase().contains(&q);
                mode_ok && text_ok
            })
            .cloned()
            .collect()
    }

    fn render_vm_filter_bar(&mut self, ui: &mut egui::Ui, pal: Palette) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Filter:").color(pal.text_muted));
            ui.add(
                egui::TextEdit::singleline(&mut self.vm_filter)
                    .hint_text("Search VM name or UUID...")
                    .desired_width(200.0),
            );
            for (mode, label) in [
                (VmFilterMode::All, "All"),
                (VmFilterMode::Running, "Running"),
                (VmFilterMode::VirtualBox, "VirtualBox"),
                (VmFilterMode::HyperV, "Hyper-V"),
            ] {
                if ui
                    .selectable_label(self.vm_filter_mode == mode, label)
                    .clicked()
                {
                    self.vm_filter_mode = mode;
                }
            }
            if !self.vm_filter.is_empty() && ui.button("Clear").clicked() {
                self.vm_filter.clear();
            }
        });
    }

    fn render_status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading(RichText::new("vmcraft").strong().color(ACCENT_CYAN));
            render_badge(
                ui,
                &format!("v{} (T2)", env!("CARGO_PKG_VERSION")),
                egui::Color32::from_rgb(14, 116, 144),
                egui::Color32::WHITE,
            );

            if ui.button("⟳ Refresh").clicked() {
                self.refresh_all();
            }

            if self.pending_tasks > 0 {
                ui.spinner();
                ui.label(RichText::new(format!("Loading ({}…)", self.pending_tasks)).weak());
            } else {
                ui.label(RichText::new(&self.status).color(ACCENT_EMERALD));
            }

            if let Some(ref host) = self.host_info {
                ui.separator();
                ui.label(RichText::new(host).weak());
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                skin_toolbar_controls(ui, &mut self.skin_state);
            });
        });

        ui.horizontal(|ui| {
            if self.airgap_active {
                render_badge(
                    ui,
                    "HARD AIRGAP ENFORCED - ALL VIRTUAL NICS SEVERED - CLIPBOARD LOCKED",
                    egui::Color32::from_rgb(120, 53, 15),
                    ACCENT_AMBER,
                );
            } else {
                render_badge(
                    ui,
                    "NETWORK ADAPTERS CONNECTED",
                    egui::Color32::from_rgb(6, 78, 59),
                    ACCENT_EMERALD,
                );
            }

            ui.separator();
            ui.checkbox(&mut self.mutate_confirm, "allow mutate (== --yes)");
            ui.label(
                RichText::new("mutating verbs need this checkbox or VMCRAFT_ALLOW_MUTATE=1").weak(),
            );
        });
    }
}

impl eframe::App for VmApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain();

        let current_skin_key = (self.skin_state.skin, self.skin_state.decor);
        if self.last_applied_skin != Some(current_skin_key) {
            self.skin_state.apply_to_ctx(ui.ctx());
            self.last_applied_skin = Some(current_skin_key);
        }
        self.dark_mode = !self.skin_state.skin.is_light();

        let skin_pal = self.skin_state.palette();
        let t_sec = ui.ctx().input(|i| i.time) as f32;
        paint_backdrop(
            ui,
            &skin_pal,
            self.skin_state.backdrop,
            if self.skin_state.animate_backdrop {
                t_sec
            } else {
                0.0
            },
            0.0,
            self.skin_state.backdrop_intensity,
        );
        if self.skin_state.animate_backdrop && self.skin_state.backdrop.animated() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(60));
        }

        // Handle Ctrl+MouseWheel zooming and global shortcuts
        handle_zoom(ui.ctx());
        ui.ctx().input(|i| {
            if (i.modifiers.ctrl && i.key_pressed(egui::Key::K))
                || (i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::P))
            {
                self.show_palette = !self.show_palette;
            }
            if i.key_pressed(egui::Key::F1) || (i.modifiers.ctrl && i.key_pressed(egui::Key::Slash))
            {
                self.show_shortcuts = !self.show_shortcuts;
            }
            if i.key_pressed(egui::Key::F5) {
                self.refresh_all();
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Comma) {
                self.page = Page::Settings;
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::J) {
                self.chat.open = !self.chat.open;
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Num1) {
                ui.ctx().set_zoom_factor(1.0);
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Equals) {
                let z = (ui.ctx().zoom_factor() * 1.1).clamp(0.6, 2.5);
                ui.ctx().set_zoom_factor(z);
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Minus) {
                let z = (ui.ctx().zoom_factor() / 1.1).clamp(0.6, 2.5);
                ui.ctx().set_zoom_factor(z);
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Q) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::B) {
                self.show_tab_bar = !self.show_tab_bar;
            }
        });

        if self.pending_tasks > 0 {
            ui.ctx().request_repaint();
        }

        if let Some(err) = self.rt_error.clone() {
            ui.colored_label(egui::Color32::RED, err);
            return;
        }

        // Standard Craft Menu Bar (Session, Edit, View, Command, Window, Help)
        let loc = self.locale_state.locale;
        egui::MenuBar::new().ui(ui, |ui| {
            let mut titles = Vec::with_capacity(6);

            let r_session = ui.menu_button("Session", |ui| {
                if ui.button("Refresh Hypervisors\tF5").clicked() {
                    self.refresh_all();
                    ui.close();
                }
                if ui
                    .button(if self.mutate_confirm {
                        "Disable Mutate Gate"
                    } else {
                        "Enable Mutate Gate"
                    })
                    .clicked()
                {
                    self.mutate_confirm = !self.mutate_confirm;
                    ui.close();
                }
                ui.separator();
                if ui
                    .button(format!("{}\tCtrl+Q", t(ChromeKey::Exit, loc)))
                    .clicked()
                {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    ui.close();
                }
            });
            titles.push(r_session.response);

            let r_edit = ui.menu_button(t(ChromeKey::Edit, loc), |ui| {
                if ui.button("Copy Output").clicked() {
                    ui.ctx().copy_text(self.vm_output.clone());
                    ui.close();
                }
                if ui.button("Clear Output").clicked() {
                    self.vm_output.clear();
                    ui.close();
                }
                ui.separator();
                if ui
                    .button(format!("{}...\tCtrl+,", t(ChromeKey::Settings, loc)))
                    .clicked()
                {
                    self.page = Page::Settings;
                    ui.close();
                }
            });
            titles.push(r_edit.response);

            let r_view = ui.menu_button(t(ChromeKey::View, loc), |ui| {
                if ui.button("Zoom In\tCtrl+=").clicked() {
                    let z = (ui.ctx().zoom_factor() * 1.1).clamp(0.6, 2.5);
                    ui.ctx().set_zoom_factor(z);
                    ui.close();
                }
                if ui.button("Zoom Out\tCtrl+-").clicked() {
                    let z = (ui.ctx().zoom_factor() / 1.1).clamp(0.6, 2.5);
                    ui.ctx().set_zoom_factor(z);
                    ui.close();
                }
                if ui
                    .button(format!("{}\tCtrl+1", t(ChromeKey::ResetZoom, loc)))
                    .clicked()
                {
                    ui.ctx().set_zoom_factor(1.0);
                    ui.close();
                }
                ui.separator();
                if ui
                    .checkbox(&mut self.show_tab_bar, "Show Tab Bar\tCtrl+B")
                    .changed()
                {
                    ui.close();
                }
                ui.menu_button(t(ChromeKey::ShowStatusBar, loc), |ui| {
                    if ui
                        .selectable_label(self.status_bar_pos == StatusBarPos::Bottom, "Bottom")
                        .clicked()
                    {
                        self.status_bar_pos = StatusBarPos::Bottom;
                        ui.close();
                    }
                    if ui
                        .selectable_label(self.status_bar_pos == StatusBarPos::Top, "Top")
                        .clicked()
                    {
                        self.status_bar_pos = StatusBarPos::Top;
                        ui.close();
                    }
                    if ui
                        .selectable_label(self.status_bar_pos == StatusBarPos::Off, "Off")
                        .clicked()
                    {
                        self.status_bar_pos = StatusBarPos::Off;
                        ui.close();
                    }
                });
                ui.separator();
                ui.menu_button(t(ChromeKey::InterfaceSkin, loc), |ui| {
                    for skin in SkinId::ALL {
                        if ui
                            .selectable_label(self.skin_state.skin == skin, skin.label())
                            .clicked()
                        {
                            self.skin_state.select(skin);
                            ui.close();
                        }
                    }
                    ui.separator();
                    if ui.button("Toggle Daylight / Dark").clicked() {
                        self.skin_state.toggle_daylight();
                        ui.close();
                    }
                });
                ui.menu_button("Language", |ui| {
                    for l in AppLocale::ALL {
                        if ui
                            .selectable_label(
                                self.locale_state.locale == l,
                                format!("{} ({})", l.display_name(), l.short_badge()),
                            )
                            .clicked()
                        {
                            self.locale_state.select(l);
                            ui.close();
                        }
                    }
                });
            });
            titles.push(r_view.response);

            let r_cmd = ui.menu_button("Command", |ui| {
                if ui.button("Command Palette...\tCtrl+K").clicked() {
                    self.show_palette = true;
                    ui.close();
                }
                if ui.button("Command Bus Tab").clicked() {
                    self.page = Page::Commands;
                    ui.close();
                }
                ui.separator();
                if ui.button("Probe Hypervisors").clicked() {
                    self.spawn_status();
                    ui.close();
                }
                if ui.button("Probe Firecracker KVM").clicked() {
                    self.spawn_command("Firecracker Probe", Command::FirecrackerProbe);
                    ui.close();
                }
            });
            titles.push(r_cmd.response);

            let r_win = ui.menu_button(t(ChromeKey::Window, loc), |ui| {
                for p in [
                    Page::Dashboard,
                    Page::Vms,
                    Page::Snapshots,
                    Page::Network,
                    Page::Disks,
                    Page::Isos,
                    Page::Shot,
                    Page::Detonate,
                    Page::Swarm,
                    Page::Sandbox,
                    Page::Commands,
                    Page::Settings,
                    Page::Help,
                ] {
                    if ui.selectable_label(self.page == p, p.label()).clicked() {
                        self.page = p;
                        ui.close();
                    }
                }
                ui.separator();
                if ui
                    .checkbox(
                        &mut self.chat.open,
                        format!("{}\tCtrl+J", t(ChromeKey::Chat, loc)),
                    )
                    .changed()
                {
                    ui.close();
                }
            });
            titles.push(r_win.response);

            let r_help = ui.menu_button(t(ChromeKey::Help, loc), |ui| {
                if ui.button("Command Palette...\tCtrl+K").clicked() {
                    self.show_palette = true;
                    ui.close();
                }
                if ui.button("Keyboard Shortcuts...\tF1").clicked() {
                    self.show_shortcuts = true;
                    ui.close();
                }
                ui.separator();
                for tab in [
                    HelpTab::GetStarted,
                    HelpTab::Usage,
                    HelpTab::Tips,
                    HelpTab::Safety,
                    HelpTab::BundledSkills,
                    HelpTab::Planned,
                    HelpTab::OtherCrafts,
                ] {
                    if ui.button(format!("{}...", tab.label())).clicked() {
                        self.help_tab = tab;
                        self.page = Page::Help;
                        ui.close();
                    }
                }
                if ui.button("Project Files & Docs...").clicked() {
                    self.help_tab = HelpTab::Functions;
                    self.page = Page::Help;
                    ui.close();
                }
                ui.separator();
                if ui.button("Licenses & Notices...").clicked() {
                    self.show_licenses = true;
                    ui.close();
                }
                if ui.button("About vmcraft").clicked() {
                    self.show_about = true;
                    ui.close();
                }
            });
            titles.push(r_help.response);

            switch_on_hover(ui.ctx(), &titles);
        });
        ui.separator();

        if self.status_bar_pos == StatusBarPos::Top {
            self.render_status_bar(ui);
            ui.separator();
        }

        if self.status_bar_pos == StatusBarPos::Bottom {
            egui::Panel::bottom("vmcraft_status_bar").show(ui, |ui| {
                self.render_status_bar(ui);
            });
        }

        let pal = Palette::from_skin(&self.skin_state);

        // In-app Chat right dock (Window -> Chat, Ctrl+J)
        self.render_chat_dock(ui, pal);

        // Page navigation bar (hideable single-click alternative to Window menu)
        if self.show_tab_bar {
            ui.horizontal_wrapped(|ui| {
                for p in [
                    Page::Dashboard,
                    Page::Vms,
                    Page::Snapshots,
                    Page::Network,
                    Page::Disks,
                    Page::Isos,
                    Page::Shot,
                    Page::Detonate,
                    Page::Swarm,
                    Page::Sandbox,
                    Page::Commands,
                    Page::Settings,
                    Page::Help,
                ] {
                    let is_selected = self.page == p;
                    let btn = if is_selected {
                        egui::Button::new(RichText::new(p.label()).strong().color(pal.accent))
                            .fill(pal.tab_active_bg)
                            .stroke(egui::Stroke::new(1.0, pal.accent))
                    } else {
                        egui::Button::new(RichText::new(p.label()).color(pal.text_primary))
                    };
                    if ui.add(btn).clicked() {
                        self.page = p;
                    }
                }
            });
            ui.separator();
        }

        match self.page {
            Page::Dashboard => {
                let total_vms = self.vms.len();
                let running_vms = self
                    .vms
                    .iter()
                    .filter(|v| v.state.eq_ignore_ascii_case("running"))
                    .count();
                let vbox_count = self.vms.iter().filter(|v| v.provider != "hyperv").count();
                let hv_count = total_vms.saturating_sub(vbox_count);
                let selected_label = if self.vm_name.is_empty() {
                    "None".to_string()
                } else {
                    self.vm_name.clone()
                };

                // KPI Summary Cards
                ui.horizontal_wrapped(|ui| {
                    render_kpi_card(
                        ui,
                        pal,
                        "TOTAL VMS",
                        &total_vms.to_string(),
                        pal.accent,
                        &format!("{vbox_count} VirtualBox, {hv_count} Hyper-V"),
                    );
                    render_kpi_card(
                        ui,
                        pal,
                        "RUNNING NOW",
                        &running_vms.to_string(),
                        if running_vms > 0 {
                            pal.ok_fg
                        } else {
                            pal.text_muted
                        },
                        if running_vms > 0 {
                            "Active guest(s)"
                        } else {
                            "All guests powered off"
                        },
                    );
                    render_kpi_card(
                        ui,
                        pal,
                        "SELECTED TARGET",
                        &selected_label,
                        pal.text_primary,
                        "Click any VM row to switch",
                    );
                    card_frame(pal).show(ui, |ui| {
                        ui.set_min_width(170.0);
                        ui.label(RichText::new("QUICK JUMP").small().color(pal.text_muted));
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.button("Snapshots").clicked() {
                                self.page = Page::Snapshots;
                            }
                            if ui.button("Shot").clicked() {
                                self.page = Page::Shot;
                            }
                            if ui.button("Sandbox").clicked() {
                                self.page = Page::Sandbox;
                            }
                        });
                    });
                });
                ui.add_space(6.0);

                // Virtual Machines Card
                card_frame(pal).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading("Virtual Machines");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("⟳ Refresh").clicked() {
                                self.refresh_all();
                            }
                        });
                    });
                    self.render_vm_filter_bar(ui, pal);
                    ui.add_space(4.0);

                    let visible = self.filtered_vms();
                    if self.vms.is_empty() {
                        if self.pending_tasks > 0 {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label("Loading VMs from hypervisors…");
                            });
                        } else {
                            ui.label("No virtual machines registered. Click '⟳ Refresh' or create a VM in the 'VMs' tab.");
                        }
                    } else if visible.is_empty() {
                        ui.label(
                            RichText::new("No VMs match the current filter.").color(pal.text_muted),
                        );
                    } else {
                        let mut action_cmd: Option<(&'static str, Command)> = None;
                        let mut select_vm: Option<String> = None;

                        egui::ScrollArea::vertical()
                            .max_height(240.0)
                            .show(ui, |ui| {
                                egui::Grid::new("vm_dashboard_grid")
                                    .striped(true)
                                    .spacing([14.0, 8.0])
                                    .show(ui, |ui| {
                                        ui.label(RichText::new("VM Name").strong());
                                        ui.label(RichText::new("State").strong());
                                        ui.label(RichText::new("Provider").strong());
                                        ui.label(RichText::new("UUID").strong());
                                        ui.label(RichText::new("Actions").strong());
                                        ui.end_row();

                                        for vm in &visible {
                                            let is_sel = self.vm_name == vm.name;
                                            let name_text = if is_sel {
                                                RichText::new(&vm.name).strong().color(pal.accent)
                                            } else {
                                                RichText::new(&vm.name)
                                                    .strong()
                                                    .color(pal.text_primary)
                                            };
                                            if ui.selectable_label(is_sel, name_text).clicked() {
                                                select_vm = Some(vm.name.clone());
                                            }
                                            render_state_pill(ui, pal, &vm.state);
                                            render_provider_pill(ui, pal, &vm.provider);
                                            ui.label(
                                                RichText::new(&vm.uuid)
                                                    .monospace()
                                                    .small()
                                                    .color(pal.text_muted),
                                            );
                                            ui.horizontal(|ui| {
                                                if vm.provider == "hyperv" {
                                                    if ui.button("Start").clicked() {
                                                        select_vm = Some(vm.name.clone());
                                                        action_cmd = Some((
                                                            "Hyper-V Start",
                                                            Command::HypervStart {
                                                                vm: vm.name.clone(),
                                                                confirm: self.confirm(),
                                                            },
                                                        ));
                                                    }
                                                    if ui.button("Stop").clicked() {
                                                        select_vm = Some(vm.name.clone());
                                                        action_cmd = Some((
                                                            "Hyper-V Stop",
                                                            Command::HypervStop {
                                                                vm: vm.name.clone(),
                                                                force: false,
                                                                confirm: self.confirm(),
                                                            },
                                                        ));
                                                    }
                                                } else {
                                                    if ui.button("Info").clicked() {
                                                        select_vm = Some(vm.name.clone());
                                                        self.page = Page::Vms;
                                                        action_cmd = Some((
                                                            "VM Info",
                                                            Command::VmInfo {
                                                                vm: vm.name.clone(),
                                                            },
                                                        ));
                                                    }
                                                    if ui.button("Start").clicked() {
                                                        select_vm = Some(vm.name.clone());
                                                        action_cmd = Some((
                                                            "VM Start",
                                                            Command::VmStart {
                                                                vm: vm.name.clone(),
                                                                confirm: self.confirm(),
                                                            },
                                                        ));
                                                    }
                                                    if ui.button("Stop").clicked() {
                                                        select_vm = Some(vm.name.clone());
                                                        action_cmd = Some((
                                                            "VM Stop",
                                                            Command::VmStop {
                                                                vm: vm.name.clone(),
                                                                force: false,
                                                                confirm: self.confirm(),
                                                            },
                                                        ));
                                                    }
                                                }
                                            });
                                            ui.end_row();
                                        }
                                    });
                            });

                        if let Some(target) = select_vm {
                            self.vm_name = target;
                        }
                        if let Some((title, cmd)) = action_cmd {
                            self.spawn_command(title, cmd);
                        }
                    }
                });

                ui.add_space(6.0);
                // Recent Activity Card (human-readable feed)
                card_frame(pal).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Recent Activity").strong());
                        if !self.activity_log.is_empty() && ui.button("Clear").clicked() {
                            self.activity_log.clear();
                        }
                    });
                    if self.activity_log.is_empty() {
                        ui.label(
                            RichText::new("No actions run yet in this session.")
                                .color(pal.text_muted),
                        );
                    } else {
                        egui::ScrollArea::vertical()
                            .max_height(130.0)
                            .show(ui, |ui| {
                                for (msg, is_ok) in self.activity_log.iter().take(12) {
                                    ui.horizontal(|ui| {
                                        let dot = if *is_ok { pal.ok_fg } else { pal.warn_fg };
                                        ui.label(RichText::new("●").color(dot));
                                        ui.label(msg);
                                    });
                                }
                            });
                    }
                    ui.add_space(4.0);
                    egui::CollapsingHeader::new("Raw Command Output (JSON)")
                        .default_open(false)
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .max_height(160.0)
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::TextEdit::multiline(&mut self.vm_output)
                                            .desired_rows(8)
                                            .desired_width(f32::INFINITY)
                                            .font(egui::TextStyle::Monospace),
                                    );
                                });
                        });
                });
            }
            Page::Vms => {
                ui.heading("Virtual Machines Management");

                if !self.vms.is_empty() {
                    let mut quick_select: Option<String> = None;
                    ui.horizontal(|ui| {
                        ui.label("Quick Select:");
                        for vm in &self.vms {
                            let is_selected = self.vm_name == vm.name;
                            if ui.selectable_label(is_selected, &vm.name).clicked() {
                                quick_select = Some(vm.name.clone());
                            }
                        }
                    });
                    if let Some(target) = quick_select {
                        self.vm_name = target;
                    }
                    ui.separator();
                }

                ui.horizontal(|ui| {
                    ui.label("Target VM:");
                    ui.text_edit_singleline(&mut self.vm_name);
                    ui.label("OS Type:");
                    ui.text_edit_singleline(&mut self.ostype);
                    ui.label("Memory (MB):");
                    ui.text_edit_singleline(&mut self.memory_mb);
                });

                ui.horizontal(|ui| {
                    if ui.button("⟳ List VMs").clicked() {
                        self.spawn_vms();
                    }
                    if ui.button("ℹ Info").clicked() {
                        let name = self.vm_name.clone();
                        self.spawn_command("VM Info", Command::VmInfo { vm: name });
                    }
                    if ui.button("➕ Create").clicked() {
                        let mem = self.memory_mb.trim().parse::<u32>().unwrap_or(4096);
                        self.spawn_command(
                            "VM Create",
                            Command::VmCreate {
                                vm: self.vm_name.clone(),
                                ostype: self.ostype.clone(),
                                memory_mb: mem,
                                confirm: self.confirm(),
                            },
                        );
                    }
                    if ui.button("▶ Start").clicked() {
                        self.spawn_command(
                            "VM Start",
                            Command::VmStart {
                                vm: self.vm_name.clone(),
                                confirm: self.confirm(),
                            },
                        );
                    }
                    if ui.button("⏹ Stop").clicked() {
                        self.spawn_command(
                            "VM Stop",
                            Command::VmStop {
                                vm: self.vm_name.clone(),
                                force: false,
                                confirm: self.confirm(),
                            },
                        );
                    }
                    if ui.button("🗑 Delete").clicked() {
                        self.spawn_command(
                            "VM Delete",
                            Command::VmDelete {
                                vm: self.vm_name.clone(),
                                confirm: self.confirm(),
                            },
                        );
                    }
                });

                ui.separator();
                if !self.vms.is_empty() {
                    let mut vms_action: Option<(String, Option<(&'static str, Command)>)> = None;
                    card_frame(pal).show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("Registered VMs ({})", self.vms.len())).strong(),
                        );
                        ui.add_space(4.0);
                        egui::Grid::new("vms_page_table")
                            .striped(true)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                ui.label(RichText::new("Name").strong());
                                ui.label(RichText::new("State").strong());
                                ui.label(RichText::new("Provider").strong());
                                ui.label(RichText::new("UUID").strong());
                                ui.label(RichText::new("Actions").strong());
                                ui.end_row();
                                for vm in &self.vms {
                                    let selected = self.vm_name == vm.name;
                                    if ui.selectable_label(selected, &vm.name).clicked() {
                                        vms_action = Some((vm.name.clone(), None));
                                    }
                                    render_state_pill(ui, pal, &vm.state);
                                    render_provider_pill(ui, pal, &vm.provider);
                                    ui.label(
                                        RichText::new(&vm.uuid)
                                            .monospace()
                                            .small()
                                            .color(pal.text_muted),
                                    );
                                    ui.horizontal(|ui| {
                                        if ui.button("Info").clicked() {
                                            vms_action = Some((
                                                vm.name.clone(),
                                                Some((
                                                    "VM Info",
                                                    Command::VmInfo {
                                                        vm: vm.name.clone(),
                                                    },
                                                )),
                                            ));
                                        }
                                        if ui.button("Start").clicked() {
                                            vms_action = Some((
                                                vm.name.clone(),
                                                Some((
                                                    "VM Start",
                                                    Command::VmStart {
                                                        vm: vm.name.clone(),
                                                        confirm: self.confirm(),
                                                    },
                                                )),
                                            ));
                                        }
                                        if ui.button("Stop").clicked() {
                                            vms_action = Some((
                                                vm.name.clone(),
                                                Some((
                                                    "VM Stop",
                                                    Command::VmStop {
                                                        vm: vm.name.clone(),
                                                        force: false,
                                                        confirm: self.confirm(),
                                                    },
                                                )),
                                            ));
                                        }
                                    });
                                    ui.end_row();
                                }
                            });
                    });
                    if let Some((name, cmd_opt)) = vms_action {
                        self.vm_name = name;
                        if let Some((title, cmd)) = cmd_opt {
                            self.spawn_command(title, cmd);
                        }
                    }
                    ui.add_space(6.0);
                }

                if !self.vm_info_fields.is_empty() {
                    card_frame(pal).show(ui, |ui| {
                        ui.label(RichText::new("Selected VM Details").strong());
                        ui.add_space(4.0);
                        egui::Grid::new("vm_info_details_grid")
                            .striped(true)
                            .spacing([16.0, 4.0])
                            .show(ui, |ui| {
                                for (k, v) in &self.vm_info_fields {
                                    ui.label(RichText::new(k).strong().color(pal.text_muted));
                                    ui.label(RichText::new(v).color(pal.text_primary));
                                    ui.end_row();
                                }
                            });
                    });
                    ui.add_space(6.0);
                }

                // Guest Shell & Clean-Room Linux Craft Test Card
                card_frame(pal).show(ui, |ui| {
                    ui.label(RichText::new("Guest Runner & Clean-Room Linux Craft Test").strong());
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label("User:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.guest_user).desired_width(90.0),
                        );
                        ui.label("Pass:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.guest_pass)
                                .password(true)
                                .desired_width(90.0),
                        );
                        ui.label("Guest Cmd:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.guest_cmd).desired_width(260.0),
                        );
                        if ui.button("▶ Run in Guest").clicked() {
                            self.spawn_command(
                                "Guest Exec",
                                Command::GuestExec {
                                    vm: self.vm_name.clone(),
                                    user: self.guest_user.clone(),
                                    pass: self.guest_pass.clone(),
                                    exe: "/bin/bash".to_string(),
                                    args: vec!["-lc".to_string(), self.guest_cmd.clone()],
                                    timeout_secs: Some(60),
                                },
                            );
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Repo:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.naked_repo).desired_width(180.0),
                        );
                        ui.label("Snapshot:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.naked_snapshot)
                                .desired_width(180.0),
                        );
                        ui.checkbox(&mut self.naked_linux, "Linux guest");
                        if ui.button("🧪 Run Naked Test").clicked() {
                            self.spawn_command(
                                "Naked Test",
                                Command::PipelineNakedInstall {
                                    repo: self.naked_repo.clone(),
                                    baseline_vm: Some(self.vm_name.clone()),
                                    user: self.guest_user.clone(),
                                    pass: self.guest_pass.clone(),
                                    snapshot: if self.naked_snapshot.trim().is_empty() {
                                        None
                                    } else {
                                        Some(self.naked_snapshot.clone())
                                    },
                                    command: None,
                                    linux: self.naked_linux,
                                    confirm: self.confirm(),
                                },
                            );
                        }
                    });
                    if !self.guest_output.is_empty() {
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical()
                            .max_height(120.0)
                            .show(ui, |ui| {
                                ui.add(
                                    egui::TextEdit::multiline(&mut self.guest_output)
                                        .desired_rows(5)
                                        .desired_width(f32::INFINITY)
                                        .font(egui::TextStyle::Monospace),
                                );
                            });
                    }
                });
                ui.add_space(4.0);

                egui::CollapsingHeader::new("Raw Command Output (JSON)")
                    .default_open(false)
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut self.vm_output)
                                    .desired_rows(10)
                                    .desired_width(f32::INFINITY)
                                    .font(egui::TextStyle::Monospace),
                            );
                        });
                    });
            }
            Page::Snapshots => self.render_snapshots_page(ui, pal),
            Page::Network => self.render_network_page(ui),
            Page::Disks => self.render_disks_page(ui),
            Page::Isos => {
                let colors = crate::iso_ui::IsoThemeColors {
                    card_bg: pal.card_bg,
                    card_border: pal.card_border,
                    text_primary: pal.text_primary,
                    text_muted: pal.text_muted,
                    accent: pal.accent,
                    ok_bg: pal.ok_bg,
                    ok_fg: pal.ok_fg,
                    warn_bg: pal.warn_bg,
                    warn_fg: pal.warn_fg,
                    info_bg: pal.info_bg,
                    info_fg: pal.info_fg,
                };
                let can_confirm = self.confirm();
                let actions = crate::iso_ui::render_iso_page(
                    ui,
                    &mut self.iso_state,
                    &colors,
                    &self.vm_name,
                    can_confirm,
                );
                for act in actions {
                    match act {
                        crate::iso_ui::IsoUiAction::Dispatch { title, cmd } => {
                            self.spawn_command(title, *cmd);
                        }
                        crate::iso_ui::IsoUiAction::CreateVmFromEntry { ostype } => {
                            self.ostype = ostype;
                            self.page = Page::Vms;
                        }
                    }
                }
            }
            Page::Shot => self.render_shot_page(ui),
            Page::Detonate => self.render_detonate_page(ui),
            Page::Swarm => self.render_swarm_page(ui),
            Page::Sandbox => self.render_sandbox_page(ui),
            Page::Commands => self.render_commands_page(ui, pal),
            Page::Settings => self.render_settings_page(ui, pal),
            Page::Help => {
                let colors = crate::help_ui::HelpThemeColors {
                    card_bg: pal.card_bg,
                    card_border: pal.card_border,
                    text_primary: pal.text_primary,
                    text_muted: pal.text_muted,
                    accent: pal.accent,
                    tab_active_bg: pal.tab_active_bg,
                    warn_fg: pal.warn_fg,
                };
                crate::help_ui::render_help_page(ui, &mut self.help_tab, &colors);
            }
        }

        self.render_modals(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::filter_palette_commands;

    #[test]
    fn page_labels_are_distinct() {
        let pages = [
            Page::Dashboard,
            Page::Vms,
            Page::Snapshots,
            Page::Network,
            Page::Disks,
            Page::Shot,
            Page::Detonate,
            Page::Swarm,
            Page::Sandbox,
            Page::Commands,
            Page::Settings,
            Page::Help,
        ];
        for (i, p1) in pages.iter().enumerate() {
            for (j, p2) in pages.iter().enumerate() {
                if i != j {
                    assert_ne!(p1.label(), p2.label());
                }
            }
        }
    }

    #[test]
    fn vmlist_message_parses_into_items() {
        let (tx, rx) = mpsc::channel();
        let mut app = VmApp {
            rt: None,
            rt_error: None,
            tx: tx.clone(),
            rx,
            pending_tasks: 1,
            page: Page::Dashboard,
            status: "starting…".to_string(),
            host_info: None,
            vms: Vec::new(),
            snapshots: Vec::new(),
            shot_image: None,
            shot_texture: None,
            bus_cmd: "vm.list".to_string(),
            bus_params: "{}".to_string(),
            vm_output: String::new(),
            vm_name: String::new(),
            ostype: "Ubuntu_64".to_string(),
            memory_mb: "4096".to_string(),
            snap_name: String::new(),
            net_ip: "192.168.56.1".to_string(),
            netmask: "255.255.255.0".to_string(),
            net_name: String::new(),
            disk_path: String::new(),
            disk_gb: "20".to_string(),
            shot_out: String::new(),
            sandbox_code: String::new(),
            sandbox_output: String::new(),
            mutate_confirm: false,
            dark_mode: true,
            airgap_active: false,
            disasm_code: String::new(),
            detonate_keygen: String::new(),
            detonate_target: String::new(),
            detonate_disasm_exe: "ida64.exe".to_string(),
            detonate_user: String::new(),
            detonate_pass: String::new(),
            detonate_guest_out: "C:\\detonate\\out.asm".to_string(),
            detonate_host_out: "out.asm".to_string(),
            detonate_airgap: true,
            swarm_instances: Vec::new(),
            swarm_selected_idx: None,
            swarm_spawn_id: "microvm-1".to_string(),
            swarm_kernel: "/vmlinux".to_string(),
            swarm_rootfs: "/rootfs.ext4".to_string(),
            swarm_kvm_available: None,
            swarm_fc_installed: None,
            swarm_probe_reason: None,
            help_tab: HelpTab::GetStarted,
            show_palette: false,
            palette_query: String::new(),
            show_shortcuts: false,
            show_about: false,
            show_licenses: false,
            show_tab_bar: true,
            status_bar_pos: StatusBarPos::Bottom,
            vm_info_fields: Vec::new(),
            networks: Vec::new(),
            disks: Vec::new(),
            sandbox_lang: "python".to_string(),
            last_action_summary: String::new(),
            vm_filter: String::new(),
            vm_filter_mode: VmFilterMode::All,
            activity_log: Vec::new(),
            guest_user: "user".to_string(),
            guest_pass: "user".to_string(),
            guest_cmd: "uname -a; lsb_release -ds 2>/dev/null || true".to_string(),
            guest_output: String::new(),
            naked_repo: "sandraschi/vmcraft".to_string(),
            naked_snapshot: "clean-desktop-2026-11-22".to_string(),
            naked_linux: true,
            iso_state: crate::iso_ui::IsoUiState::new(),
            skin_state: SkinState {
                app: String::new(),
                ..Default::default()
            },
            locale_state: LocaleState {
                app: String::new(),
                ..Default::default()
            },
            llm_settings: LlmSettings::default(),
            llm_api_key_input: String::new(),
            llm_discovery: DiscoveryReport::default(),
            llm_status_note: String::new(),
            chat: crate::chat_ui::ChatDockState::default(),
            last_applied_skin: None,
        };

        let sample_json = serde_json::json!({
            "status": "ok",
            "vms": [
                { "name": "ubu-2404-lts", "uuid": "{ef4f7178-1087-42a5-9539-e6d37a0c5616}", "provider": "virtualbox" },
                { "name": "podman-machine-default", "uuid": "9154eea3-78ed-4191-91fa-b16dc8597949", "provider": "hyperv" }
            ]
        });

        let _ = tx.send(AppMessage::VmList(sample_json));
        app.drain();

        assert_eq!(app.vms.len(), 2);
        assert_eq!(app.vms[0].name, "ubu-2404-lts");
        assert_eq!(app.vms[0].provider, "virtualbox");
        assert_eq!(app.vms[1].name, "podman-machine-default");
        assert_eq!(app.vms[1].provider, "hyperv");
        assert_eq!(app.vm_name, "ubu-2404-lts");
        assert_eq!(app.pending_tasks, 0);
    }

    #[test]
    fn firecracker_probe_and_list_populate_state() {
        let (tx, rx) = mpsc::channel();
        let mut app = VmApp {
            rt: None,
            rt_error: None,
            tx: tx.clone(),
            rx,
            pending_tasks: 2,
            page: Page::Swarm,
            status: String::new(),
            host_info: None,
            vms: Vec::new(),
            snapshots: Vec::new(),
            shot_image: None,
            shot_texture: None,
            bus_cmd: "vm.list".to_string(),
            bus_params: "{}".to_string(),
            vm_output: String::new(),
            vm_name: String::new(),
            ostype: "Ubuntu_64".to_string(),
            memory_mb: "4096".to_string(),
            snap_name: String::new(),
            net_ip: "192.168.56.1".to_string(),
            netmask: "255.255.255.0".to_string(),
            net_name: String::new(),
            disk_path: String::new(),
            disk_gb: "20".to_string(),
            shot_out: String::new(),
            sandbox_code: String::new(),
            sandbox_output: String::new(),
            mutate_confirm: false,
            dark_mode: true,
            airgap_active: false,
            disasm_code: String::new(),
            detonate_keygen: String::new(),
            detonate_target: String::new(),
            detonate_disasm_exe: "ida64.exe".to_string(),
            detonate_user: String::new(),
            detonate_pass: String::new(),
            detonate_guest_out: "C:\\detonate\\out.asm".to_string(),
            detonate_host_out: "out.asm".to_string(),
            detonate_airgap: true,
            swarm_instances: Vec::new(),
            swarm_selected_idx: None,
            swarm_spawn_id: "microvm-1".to_string(),
            swarm_kernel: "/vmlinux".to_string(),
            swarm_rootfs: "/rootfs.ext4".to_string(),
            swarm_kvm_available: None,
            swarm_fc_installed: None,
            swarm_probe_reason: None,
            help_tab: HelpTab::GetStarted,
            show_palette: false,
            palette_query: String::new(),
            show_shortcuts: false,
            show_about: false,
            show_licenses: false,
            show_tab_bar: true,
            status_bar_pos: StatusBarPos::Bottom,
            vm_info_fields: Vec::new(),
            networks: Vec::new(),
            disks: Vec::new(),
            sandbox_lang: "python".to_string(),
            last_action_summary: String::new(),
            vm_filter: String::new(),
            vm_filter_mode: VmFilterMode::All,
            activity_log: Vec::new(),
            guest_user: "user".to_string(),
            guest_pass: "user".to_string(),
            guest_cmd: "uname -a; lsb_release -ds 2>/dev/null || true".to_string(),
            guest_output: String::new(),
            naked_repo: "sandraschi/vmcraft".to_string(),
            naked_snapshot: "clean-desktop-2026-11-22".to_string(),
            naked_linux: true,
            iso_state: crate::iso_ui::IsoUiState::new(),
            skin_state: SkinState {
                app: String::new(),
                ..Default::default()
            },
            locale_state: LocaleState {
                app: String::new(),
                ..Default::default()
            },
            llm_settings: LlmSettings::default(),
            llm_api_key_input: String::new(),
            llm_discovery: DiscoveryReport::default(),
            llm_status_note: String::new(),
            chat: crate::chat_ui::ChatDockState::default(),
            last_applied_skin: None,
        };

        let _ = tx.send(AppMessage::CommandResult {
            title: "Firecracker Probe".to_string(),
            value: serde_json::json!({
                "status": "ok",
                "kvm_available": true,
                "installed": false,
            }),
        });
        let _ = tx.send(AppMessage::CommandResult {
            title: "Firecracker List".to_string(),
            value: serde_json::json!({
                "status": "ok",
                "instances": [
                    { "pid": "4242", "binary": "/usr/local/bin/firecracker", "provider": "firecracker" }
                ]
            }),
        });
        app.drain();

        assert_eq!(app.swarm_kvm_available, Some(true));
        assert_eq!(app.swarm_fc_installed, Some(false));
        assert_eq!(app.swarm_instances.len(), 1);
        assert_eq!(app.swarm_instances[0].pid, "4242");
        assert_eq!(app.pending_tasks, 0);
    }

    #[test]
    fn help_tabs_have_distinct_labels() {
        let tabs = [
            HelpTab::GetStarted,
            HelpTab::Functions,
            HelpTab::Usage,
            HelpTab::Tips,
            HelpTab::Safety,
            HelpTab::Planned,
            HelpTab::OtherCrafts,
        ];
        for (i, t1) in tabs.iter().enumerate() {
            for (j, t2) in tabs.iter().enumerate() {
                if i != j {
                    assert_ne!(t1.label(), t2.label());
                }
            }
        }
    }

    #[test]
    fn filter_palette_commands_matches_and_lists_all() {
        let all = filter_palette_commands("");
        assert!(all.len() >= 30);

        let fc = filter_palette_commands("firecracker");
        assert!(!fc.is_empty());
        assert!(fc.iter().all(|(id, label, desc)| {
            id.to_lowercase().contains("firecracker")
                || label.to_lowercase().contains("firecracker")
                || desc.to_lowercase().contains("firecracker")
        }));
    }

    #[test]
    fn airgap_messages_toggle_state() {
        let (tx, rx) = mpsc::channel();
        let mut app = VmApp {
            rt: None,
            rt_error: None,
            tx: tx.clone(),
            rx,
            pending_tasks: 2,
            page: Page::Dashboard,
            status: String::new(),
            host_info: None,
            vms: Vec::new(),
            snapshots: Vec::new(),
            shot_image: None,
            shot_texture: None,
            bus_cmd: "vm.list".to_string(),
            bus_params: "{}".to_string(),
            vm_output: String::new(),
            vm_name: String::new(),
            ostype: "Ubuntu_64".to_string(),
            memory_mb: "4096".to_string(),
            snap_name: String::new(),
            net_ip: "192.168.56.1".to_string(),
            netmask: "255.255.255.0".to_string(),
            net_name: String::new(),
            disk_path: String::new(),
            disk_gb: "20".to_string(),
            shot_out: String::new(),
            sandbox_code: String::new(),
            sandbox_output: String::new(),
            mutate_confirm: false,
            dark_mode: true,
            airgap_active: false,
            disasm_code: String::new(),
            detonate_keygen: String::new(),
            detonate_target: String::new(),
            detonate_disasm_exe: "ida64.exe".to_string(),
            detonate_user: String::new(),
            detonate_pass: String::new(),
            detonate_guest_out: "C:\\detonate\\out.asm".to_string(),
            detonate_host_out: "out.asm".to_string(),
            detonate_airgap: true,
            swarm_instances: Vec::new(),
            swarm_selected_idx: None,
            swarm_spawn_id: "microvm-1".to_string(),
            swarm_kernel: "/vmlinux".to_string(),
            swarm_rootfs: "/rootfs.ext4".to_string(),
            swarm_kvm_available: None,
            swarm_fc_installed: None,
            swarm_probe_reason: None,
            help_tab: HelpTab::GetStarted,
            show_palette: false,
            palette_query: String::new(),
            show_shortcuts: false,
            show_about: false,
            show_licenses: false,
            show_tab_bar: true,
            status_bar_pos: StatusBarPos::Bottom,
            vm_info_fields: Vec::new(),
            networks: Vec::new(),
            disks: Vec::new(),
            sandbox_lang: "python".to_string(),
            last_action_summary: String::new(),
            vm_filter: String::new(),
            vm_filter_mode: VmFilterMode::All,
            activity_log: Vec::new(),
            guest_user: "user".to_string(),
            guest_pass: "user".to_string(),
            guest_cmd: "uname -a; lsb_release -ds 2>/dev/null || true".to_string(),
            guest_output: String::new(),
            naked_repo: "sandraschi/vmcraft".to_string(),
            naked_snapshot: "clean-desktop-2026-11-22".to_string(),
            naked_linux: true,
            iso_state: crate::iso_ui::IsoUiState::new(),
            skin_state: SkinState {
                app: String::new(),
                ..Default::default()
            },
            locale_state: LocaleState {
                app: String::new(),
                ..Default::default()
            },
            llm_settings: LlmSettings::default(),
            llm_api_key_input: String::new(),
            llm_discovery: DiscoveryReport::default(),
            llm_status_note: String::new(),
            chat: crate::chat_ui::ChatDockState::default(),
            last_applied_skin: None,
        };

        let _ = tx.send(AppMessage::CommandResult {
            title: "Airgap Sever".to_string(),
            value: serde_json::json!({"status": "ok"}),
        });
        app.drain();
        assert!(app.airgap_active);

        let _ = tx.send(AppMessage::CommandResult {
            title: "Airgap Reconnect".to_string(),
            value: serde_json::json!({"status": "ok"}),
        });
        app.drain();
        assert!(!app.airgap_active);
    }

    #[test]
    fn parse_vm_info_fields_extracts_human_readable_summary() {
        let val = serde_json::json!({
            "status": "ok",
            "info": "name=\"ubu-2404-lts\"\r\nostype=\"Ubuntu (64-bit)\"\r\nVMState=\"poweroff\"\r\ncpus=4\r\nmemory=8192\r\nCurrentSnapshotName=\"clean-desktop-2026-11-22\"\r\n"
        });
        let fields = parse_vm_info_fields(&val);
        assert!(fields
            .iter()
            .any(|(k, v)| k == "Name" && v == "ubu-2404-lts"));
        assert!(fields
            .iter()
            .any(|(k, v)| k == "OS Type" && v == "Ubuntu (64-bit)"));
        assert!(fields.iter().any(|(k, v)| k == "Memory" && v == "8192 MB"));
        assert!(fields.iter().any(|(k, v)| k == "CPUs" && v == "4"));
        assert!(fields.iter().any(|(k, v)| k == "State" && v == "poweroff"));
    }

    #[test]
    fn parse_network_and_disk_blocks_work() {
        let nets = parse_network_blocks(
            "Name: VirtualBox Host-Only Ethernet Adapter\nIPAddress: 192.168.56.1\nNetworkMask: 255.255.255.0\nStatus: Up\n",
        );
        assert_eq!(nets.len(), 1);
        assert_eq!(nets[0].ip, "192.168.56.1");

        let disks = parse_disk_blocks(
            "UUID: abc-123\nState: created\nStorage format: VDI\nCapacity: 40960 MBytes\nLocation: C:\\vms\\u.vdi\n",
        );
        assert_eq!(disks.len(), 1);
        assert_eq!(disks[0].format, "VDI");
        assert_eq!(disks[0].capacity, "40960 MBytes");
    }

    #[test]
    fn format_sandbox_output_is_human_readable() {
        let ok = serde_json::json!({"status": "ok", "exit": 0, "stdout": "hi-vm\n", "stderr": ""});
        let s = format_sandbox_output(&ok);
        assert!(s.contains("Status: ok (exit 0)"));
        assert!(s.contains("hi-vm"));
    }
}
