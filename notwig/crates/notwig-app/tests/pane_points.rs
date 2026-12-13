//! Core panes draw through their Teilbar points with host implementations.
#![allow(clippy::default_trait_access)]

use egui::{Rect, pos2, vec2};
use notwig_ext_core::teilbar_ext::ExtensionPoint;
use notwig_ext_core::ui_layout::{PlacedKind, PlacedNode};
use notwig_ext_core::{PACK, TopBarEp, block_on};
use teilbar::{Runtime, RuntimeConfig};
use teilbar_ui::{UiBuilder, UiInput};

fn labels(node: &PlacedNode, out: &mut Vec<String>) {
    if let PlacedKind::Label { text, .. } = &node.kind {
        out.push(text.clone());
    }
    for child in &node.children {
        labels(child, out);
    }
}

fn runtime() -> Runtime {
    Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, notwig_ext_core::build)
        .build()
        .expect("runtime")
}

fn seed_runtime_slices(cx: &notwig_ext_core::ExtensionContext) {
    let seed = |name: &str, result: Result<(), notwig_ext_core::ExtensionError>| {
        result.unwrap_or_else(|error| panic!("seed {name}: {error}"));
    };
    seed(
        "transport",
        block_on(
            cx.extension(notwig_ext_core::AppTransportEp)
                .set(Default::default()),
        ),
    );
    seed(
        "meters",
        block_on(
            cx.extension(notwig_ext_core::AppMetersEp)
                .set(Default::default()),
        ),
    );
    seed(
        "audio files",
        block_on(
            cx.extension(notwig_ext_core::AppAudioFilesEp)
                .set(Default::default()),
        ),
    );
    seed(
        "audio settings",
        block_on(
            cx.extension(notwig_ext_core::AppAudioSettingsEp)
                .set(Default::default()),
        ),
    );
    seed(
        "engine",
        block_on(
            cx.extension(notwig_ext_core::AppEngineEp)
                .set(Default::default()),
        ),
    );
    seed(
        "dsp",
        block_on(
            cx.extension(notwig_ext_core::AppDspEp)
                .set(Default::default()),
        ),
    );
    seed(
        "project",
        block_on(
            cx.extension(notwig_ext_core::AppProjectEp)
                .set(Default::default()),
        ),
    );
    seed(
        "recording takes",
        block_on(
            cx.extension(notwig_ext_core::AppRecordingTakesEp)
                .set(Default::default()),
        ),
    );
    seed(
        "clipboard",
        block_on(
            cx.extension(notwig_ext_core::AppClipboardEp)
                .set(Default::default()),
        ),
    );
    seed(
        "extensions",
        block_on(
            cx.extension(notwig_ext_core::AppExtensionsEp)
                .set(Default::default()),
        ),
    );
    seed(
        "extension icons",
        block_on(
            cx.extension(notwig_ext_core::AppExtensionIconsEp)
                .set(Default::default()),
        ),
    );
    seed(
        "extension index",
        block_on(
            cx.extension(notwig_ext_core::AppExtensionIndexEp)
                .set(Default::default()),
        ),
    );
}

#[test]
fn chrome_pane_point_draws_host_content() {
    use notwig_core::ids::{DeviceChain, Track};
    use notwig_core::{Id, Meta, ProjectDoc, SampleRate};
    use notwig_ext_core::{AppDocumentEp, AppUiState};
    use uuid::Uuid;

    fn id<T>(n: u128) -> Id<T> {
        Id::from_uuid(Uuid::from_u128(n))
    }

    let doc = ProjectDoc::new_template(
        Meta {
            name: "Chrome".to_owned(),
            created_utc: 0,
            modified_utc: 0,
            sample_rate: SampleRate::DEFAULT,
            tempo_bpm: 120.0,
            time_sig_num: 4,
            time_sig_den: 4,
        },
        id::<Track>(1),
        id::<DeviceChain>(100),
    )
    .unwrap();
    let ui_state = AppUiState::default();
    let ctx = egui::Context::default();
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, notwig_ext_core::build)
        .build()
        .expect("runtime");
    let cx = runtime.context();
    block_on(cx.extension(AppDocumentEp).set(doc.clone())).expect("seed document");
    seed_runtime_slices(&cx);
    seed_ui_state(&cx, ui_state);
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(480.0, 300.0));
    let renderer = notwig_ui::Renderer::new(ctx.clone());
    let top = block_on(
        cx.extension(TopBarEp)
            .draw(UiBuilder::new(rect, UiInput::default())),
    )
    .expect("top bar draw");
    let scene = renderer.layout(&top.finish(), rect.size());
    let mut found = Vec::new();
    labels(&scene.root, &mut found);
    assert!(found.iter().any(|l| l == "FILE"), "{found:?}");
}

#[test]
fn core_pack_defines_and_implements_every_pane_point() {
    use notwig_ext_core::{
        AppBarEp, AppEp, ArrangerEp, AudioEditorBottomPanelEp, AudioEditorEp, AutomationEditorEp,
        CommandPaletteEp, DeviceBrowserEp, DeviceEditorEp, DspLoadEp, ExtensionBottomPanelEp,
        HelpEp, MidiEditorEp, NotificationsEp, ProjectPickerEp, RecoveryEp, RenderEp, SettingsEp,
        SidebarEp, StatusBarEp, TopBarEp, WindowsEp,
    };

    let runtime = runtime();

    macro_rules! check {
        ($($name:literal => $point:ty),+ $(,)?) => {
            $({
                let id = <$point>::id();
                assert!(
                    !runtime.targets(&id, <$point>::HASH, <$point>::ABI_VERSION).is_empty(),
                    "point {} ({id}) has no implementation",
                    $name
                );
            })+
        };
    }
    check! {
        "app" => AppEp,
        "app_bar" => AppBarEp,
        "top_bar" => TopBarEp,
        "status_bar" => StatusBarEp,
        "sidebar" => SidebarEp,
        "arranger" => ArrangerEp,
        "audio_editor" => AudioEditorEp,
        "midi_editor" => MidiEditorEp,
        "device_editor" => DeviceEditorEp,
        "automation_editor" => AutomationEditorEp,
        "audio_editor_bottom_panel" => AudioEditorBottomPanelEp,
        "extension_bottom_panel" => ExtensionBottomPanelEp,
        "command_palette" => CommandPaletteEp,
        "settings" => SettingsEp,
        "help" => HelpEp,
        "notifications" => NotificationsEp,
        "dsp_load" => DspLoadEp,
        "render" => RenderEp,
        "project_picker" => ProjectPickerEp,
        "recovery" => RecoveryEp,
        "device_browser" => DeviceBrowserEp,
        "windows" => WindowsEp,
    }
}

#[test]
fn host_point_can_read_the_host_app_state() {
    use notwig_core::ids::{DeviceChain, Track};
    use notwig_core::{Id, Meta, ProjectDoc, SampleRate};
    use notwig_ext_core::SidebarEp;
    use notwig_ext_core::{AppDocumentEp, AppUiState};
    use uuid::Uuid;

    fn id<T>(n: u128) -> Id<T> {
        Id::from_uuid(Uuid::from_u128(n))
    }

    let doc = ProjectDoc::new_template(
        Meta {
            name: "Borrowed State".to_owned(),
            created_utc: 0,
            modified_utc: 0,
            sample_rate: SampleRate::DEFAULT,
            tempo_bpm: 120.0,
            time_sig_num: 4,
            time_sig_den: 4,
        },
        id::<Track>(1),
        id::<DeviceChain>(100),
    )
    .unwrap();
    let ui_state = AppUiState::default();
    let ctx = egui::Context::default();
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, notwig_ext_core::build)
        .build()
        .expect("runtime");
    let cx = runtime.context();
    block_on(cx.extension(AppDocumentEp).set(doc.clone())).expect("seed document");
    seed_runtime_slices(&cx);
    seed_ui_state(&cx, ui_state);

    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(240.0, 80.0));
    let builder = block_on(
        cx.extension(SidebarEp)
            .draw(UiBuilder::new(rect, UiInput::default())),
    )
    .expect("sidebar draw");

    let renderer = notwig_ui::Renderer::new(ctx.clone());
    let scene = renderer.layout(&builder.finish(), rect.size());
    let mut found = Vec::new();
    labels(&scene.root, &mut found);
    assert!(!found.is_empty(), "host sidebar drew no labels: {found:?}");
}
fn seed_ui_state(cx: &notwig_ext_core::ExtensionContext, state: notwig_ext_core::AppUiState) {
    let seed = |name: &str, result: Result<(), notwig_ext_core::ExtensionError>| {
        result.unwrap_or_else(|error| panic!("seed {name}: {error}"));
    };
    seed(
        "shell",
        block_on(cx.extension(notwig_ext_core::AppShellEp).set(state.shell)),
    );
    seed(
        "timeline",
        block_on(
            cx.extension(notwig_ext_core::AppTimelineEp)
                .set(state.timeline),
        ),
    );
    seed(
        "editors",
        block_on(
            cx.extension(notwig_ext_core::AppEditorEp)
                .set(state.editors),
        ),
    );
    seed(
        "commands",
        block_on(
            cx.extension(notwig_ext_core::AppCommandEp)
                .set(state.commands),
        ),
    );
    seed(
        "settings",
        block_on(
            cx.extension(notwig_ext_core::AppSettingsEp)
                .set(state.settings),
        ),
    );
    seed(
        "render",
        block_on(cx.extension(notwig_ext_core::AppRenderEp).set(state.render)),
    );
    seed(
        "project_picker",
        block_on(
            cx.extension(notwig_ext_core::AppProjectPickerEp)
                .set(state.project_picker),
        ),
    );
    seed(
        "analyzer",
        block_on(
            cx.extension(notwig_ext_core::AppAnalyzerEp)
                .set(state.analyzer),
        ),
    );
    seed(
        "debug",
        block_on(cx.extension(notwig_ext_core::AppDebugEp).set(state.debug)),
    );
}
