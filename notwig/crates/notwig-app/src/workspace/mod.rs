use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::clock::Instant;
use crate::engine_build::EngineBuild;
use crate::history::History;
use crate::plugins::{PluginCatalog, plugin_entries};
use notwig_core::dsp::{DeviceFactory, DeviceSpec, MonitorRegistry};
use notwig_core::{
    ArrangerSelection, AssetId, AudioAssetBuffer, DeviceId, Id, Meta, ProjectDoc, ProjectSelection,
    SampleRate,
};
use notwig_engine::EngineControl;
use notwig_engine::plugins::{PluginDescriptor, PluginState};
use notwig_contracts::{CoreExtensionRegistry, EP_NOTWIG_CLIPBOARD};
use notwig_ext_core::{
    ArrangerRegion, AudioEditorBottomPanelRegion, AutomationEditorRegion, BuilderArrangerRegion,
    BuilderAudioEditorRegion, BuilderAutomationEditorRegion, BuilderDeviceEditorRegion,
    BuilderMidiEditorRegion, BuilderShellRegion, BuilderSidebarRegion, DeviceEditorRegion,
    EP_CORE_ARRANGER, EP_CORE_AUDIO_EDITOR_BOTTOM_PANEL, EP_CORE_AUTOMATION_EDITOR,
    EP_CORE_DEVICE_EDITOR, EP_CORE_MIDI_EDITOR_BOTTOM_PANEL, EP_CORE_SHELL, EP_CORE_SIDEBAR,
    MidiEditorBottomPanelRegion, PluginEntry, ShellRegion, SidebarRegion, WaveformCache,
};
use uuid::Uuid;

#[cfg(not(target_arch = "wasm32"))]
use crate::engine_process::EngineClientHandle;

mod assets;
mod clipboard_provider;
mod clips;
mod commands;
mod device_clipboard;
mod devices;
mod document_edit;
mod engine;
mod persistence;
#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
pub mod project_registry;
mod recovery;
mod render;
mod sample_rate;
mod tracks;
mod transport;

pub use document_edit::{DocumentEdit, EditError, UndoPolicy};

pub use render::RenderSession;
#[cfg(not(target_arch = "wasm32"))]
pub use render::StemsRenderJob;

const PLUGIN_STATE_ENCODING: &str = "notwig.plugin-state.json";
const OFFLINE_BLOCK_SIZE: usize = 4096;

pub struct Workspace {
    pub doc: ProjectDoc,
    pub selection: ProjectSelection,
    pub bundle: Option<PathBuf>,
    pub dirty: bool,
    pub assets: BTreeMap<AssetId, Arc<AudioAssetBuffer>>,
    pub waveforms: Arc<WaveformCache>,
    pending_import_dirs: BTreeMap<AssetId, PathBuf>,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pending_audio_imports: std::collections::BTreeSet<AssetId>,
    plugin_states: BTreeMap<DeviceId, PluginState>,
    engine_control: EngineControl,
    engine_ready: bool,
    engine_playhead_samples: u64,
    pub plugins: Vec<PluginEntry>,
    plugin_descriptors: Vec<PluginDescriptor>,
    plugin_specs: BTreeMap<String, DeviceSpec>,
    extension_specs: BTreeMap<String, DeviceSpec>,
    extension_factory: Option<Arc<dyn DeviceFactory>>,
    monitors: Arc<MonitorRegistry>,
    pub status: Option<String>,
    pub error: Option<String>,
    pub last_autosave: Instant,
    pub play_start: Option<notwig_core::TimeMus>,
    pub audio_block_size: u32,
    low_latency_monitoring: bool,
    pub recovery_offered: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub recovery_candidates: Vec<project_registry::RecoveryCandidate>,
    extensions: CoreExtensionRegistry,
    device_clipboard: Option<device_clipboard::DeviceClipboard>,
    history: History,
    edit_epoch: u64,
    engine_build: EngineBuild,
    #[cfg(not(target_arch = "wasm32"))]
    engine_process: Option<EngineClientHandle>,
    #[cfg(not(target_arch = "wasm32"))]
    engine_process_build: crate::engine_build::EngineProcessBuild,
    extension_runtime: Option<crate::engine_build::EngineExtensionRuntime>,
}

impl Workspace {
    pub fn new_empty() -> Result<Self, String> {
        let meta = Meta {
            name: "Untitled".into(),
            created_utc: 0,
            modified_utc: 0,
            sample_rate: SampleRate::DEFAULT,
            tempo_bpm: 120.0,
            time_sig_num: 4,
            time_sig_den: 4,
        };
        let doc = ProjectDoc::new_template(
            meta,
            Id::from_uuid(Uuid::new_v4()),
            Id::from_uuid(Uuid::new_v4()),
        )
        .map_err(|err| err.to_string())?;
        tracing::debug!("created new empty project workspace");
        Ok(Self::from_doc(doc, None, true))
    }

    pub fn open(bundle: &Path) -> Result<Self, String> {
        let started = Instant::now();
        let loaded = notwig_project::open(bundle).map_err(|err| err.to_string())?;
        let issue_count = loaded.issues.len();
        let mut workspace = Self::from_doc(loaded.doc, Some(bundle.to_path_buf()), false);
        if !loaded.issues.is_empty() {
            let summary = loaded
                .issues
                .iter()
                .map(|issue| format!("{}: {}", issue.entity, issue.message))
                .collect::<Vec<_>>()
                .join("; ");
            tracing::warn!(
                issues = issue_count,
                "project loaded with issues: {summary}"
            );
            workspace.status = Some(format!("Project loaded with issues: {summary}"));
        }
        workspace.recovery_offered = loaded.recovery_offered;
        if loaded.recovery_offered {
            workspace.status = Some("Recovery autosaves are available.".into());
        }
        workspace.begin_session();
        tracing::info!(
            path = %bundle.display(),
            elapsed_ms = started.elapsed().as_millis(),
            tracks = workspace.doc.tracks.len(),
            clips = workspace.doc.arranger.clips.len(),
            devices = workspace.doc.devices.len(),
            issues = issue_count,
            "opened project"
        );
        Ok(workspace)
    }

    fn from_doc(doc: ProjectDoc, bundle: Option<PathBuf>, dirty: bool) -> Self {
        let plugin_descriptors = PluginCatalog::global().descriptors();
        let plugins = plugin_entries(&plugin_descriptors);
        let engine_control = EngineControl::new();
        let mut workspace = Self {
            doc,
            selection: ProjectSelection::default(),
            bundle,
            dirty,
            assets: BTreeMap::new(),
            waveforms: Arc::default(),
            pending_import_dirs: BTreeMap::new(),
            pending_audio_imports: std::collections::BTreeSet::new(),
            plugin_states: BTreeMap::new(),
            engine_control,
            engine_ready: false,
            engine_playhead_samples: 0,
            plugins,
            plugin_descriptors,
            plugin_specs: BTreeMap::new(),
            extension_specs: BTreeMap::new(),
            extension_factory: None,
            monitors: Arc::new(MonitorRegistry::new()),
            status: None,
            error: None,
            last_autosave: Instant::now(),
            play_start: None,
            audio_block_size: 512,
            low_latency_monitoring: cfg!(not(target_arch = "wasm32")),
            recovery_offered: false,
            #[cfg(not(target_arch = "wasm32"))]
            recovery_candidates: Vec::new(),
            extensions: {
                let mut extensions = CoreExtensionRegistry::new();
                extensions
                    .register(
                        EP_NOTWIG_CLIPBOARD,
                        "notwig.core.clipboard",
                        std::sync::Arc::new(clipboard_provider::CoreClipboardProvider::default()),
                    )
                    .expect("core clipboard registration");
                let sidebar: Arc<dyn SidebarRegion> = Arc::new(BuilderSidebarRegion);
                extensions
                    .register(EP_CORE_SIDEBAR, "notwig.core.sidebar", sidebar.clone())
                    .expect("core sidebar registration");
                let arranger: Arc<dyn ArrangerRegion> = Arc::new(BuilderArrangerRegion::default());
                extensions
                    .register(EP_CORE_ARRANGER, "notwig.core.arranger", arranger.clone())
                    .expect("core arranger registration");
                let audio_editor: Arc<dyn AudioEditorBottomPanelRegion> =
                    Arc::new(BuilderAudioEditorRegion);
                extensions
                    .register(
                        EP_CORE_AUDIO_EDITOR_BOTTOM_PANEL,
                        "notwig.core.audio_editor",
                        audio_editor.clone(),
                    )
                    .expect("core audio editor registration");
                let midi_editor: Arc<dyn MidiEditorBottomPanelRegion> =
                    Arc::new(BuilderMidiEditorRegion::default());
                extensions
                    .register(
                        EP_CORE_MIDI_EDITOR_BOTTOM_PANEL,
                        "notwig.core.midi_editor",
                        midi_editor.clone(),
                    )
                    .expect("core MIDI editor registration");
                let device_editor: Arc<dyn DeviceEditorRegion> =
                    Arc::new(BuilderDeviceEditorRegion);
                extensions
                    .register(
                        EP_CORE_DEVICE_EDITOR,
                        "notwig.core.device_editor",
                        device_editor.clone(),
                    )
                    .expect("core device editor registration");
                let automation_editor: Arc<dyn AutomationEditorRegion> =
                    Arc::new(BuilderAutomationEditorRegion);
                extensions
                    .register(
                        EP_CORE_AUTOMATION_EDITOR,
                        "notwig.core.automation_editor",
                        automation_editor.clone(),
                    )
                    .expect("core automation editor registration");
                extensions
                    .register(
                        EP_CORE_SHELL,
                        "notwig.core.shell",
                        Arc::new(BuilderShellRegion::with_regions(
                            sidebar,
                            arranger,
                            audio_editor,
                            midi_editor,
                            device_editor,
                            automation_editor,
                        )) as Arc<dyn ShellRegion>,
                    )
                    .expect("core shell registration");
                extensions
            },
            device_clipboard: None,
            history: History::default(),
            edit_epoch: 0,
            engine_build: EngineBuild::new(),
            #[cfg(not(target_arch = "wasm32"))]
            engine_process: None,
            #[cfg(not(target_arch = "wasm32"))]
            engine_process_build: crate::engine_build::EngineProcessBuild::default(),
            extension_runtime: None,
        };
        workspace.refresh_plugin_specs();
        workspace.load_assets();
        workspace.load_plugin_states();
        workspace.request_engine_rebuild();
        workspace
    }
}

impl Workspace {
    /// Returns the in-process core extension registry.
    #[must_use]
    pub fn core_extensions(&self) -> &CoreExtensionRegistry {
        &self.extensions
    }

    pub fn set_arranger_selection(&mut self, selection: ArrangerSelection) {
        self.selection.arranger = selection;
        self.selection.prune(&self.doc);
    }

    pub fn set_selection(&mut self, selection: ProjectSelection) {
        self.selection = selection;
        self.selection.prune(&self.doc);
    }

    #[must_use]
    pub fn edit_epoch(&self) -> u64 {
        self.edit_epoch
    }

    pub(super) fn bump_edit_epoch(&mut self) {
        self.edit_epoch = self.edit_epoch.saturating_add(1);
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        for dir in self.pending_import_dirs.values() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
