//! Core panes draw through their Teilbar points using published frame state.

use egui::{Rect, pos2, vec2};
use notwig_ext_core::teilbar_ext::ExtensionPoint;
use notwig_ext_core::{AppBarEp, PACK, StatusBarEp, TopBarEp, UiFrameState, block_on, build};
use notwig_shell::ui_layout::{PlacedKind, PlacedNode};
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

fn find_label(node: &PlacedNode, text: &str) -> bool {
    if let PlacedKind::Label { text: found, .. } = &node.kind
        && found.contains(text)
    {
        return true;
    }
    node.children.iter().any(|child| find_label(child, text))
}

#[test]
fn app_bar_point_draws_the_published_project_name() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .with_state(UiFrameState {
            project_name: "Demo Project".to_owned(),
            tempo_bpm: 132.0,
            ..UiFrameState::default()
        })
        .add_internal(PACK, build)
        .build()
        .expect("runtime");

    let cx = runtime.context();
    assert_eq!(
        cx.state::<UiFrameState>()
            .map(|state| state.project_name.clone())
            .as_deref(),
        Some("Demo Project")
    );

    let handle = cx.extension(AppBarEp);
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 28.0));
    let builder = UiBuilder::new(rect, UiInput::default());
    let builder = block_on(handle.draw(builder)).expect("app bar draw");

    let renderer = notwig_ui::Renderer::new(egui::Context::default());
    let scene = renderer.layout(&builder.finish(), rect.size());
    let mut found = Vec::new();
    labels(&scene.root, &mut found);
    assert!(
        find_label(&scene.root, "Demo Project"),
        "app bar did not draw the published project name; labels: {found:?}"
    );
}

#[test]
fn top_bar_and_status_bar_points_draw_from_published_state() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .with_state(UiFrameState {
            playhead_beats: 8.0,
            playing: true,
            status: Some("Rendering".to_owned()),
            cpu_load: Some(12.5),
            ..UiFrameState::default()
        })
        .add_internal(PACK, build)
        .build()
        .expect("runtime");

    let cx = runtime.context();
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 40.0));
    let renderer = notwig_ui::Renderer::new(egui::Context::default());

    let top = block_on(
        cx.extension(TopBarEp)
            .draw(UiBuilder::new(rect, UiInput::default())),
    )
    .expect("top bar draw");
    let top_scene = renderer.layout(&top.finish(), rect.size());
    let mut found = Vec::new();
    labels(&top_scene.root, &mut found);
    assert!(
        found.iter().any(|label| label.contains("2.00 bar")),
        "top bar missed playhead: {found:?}"
    );

    let status = block_on(
        cx.extension(StatusBarEp)
            .draw(UiBuilder::new(rect, UiInput::default())),
    )
    .expect("status bar draw");
    let status_scene = renderer.layout(&status.finish(), rect.size());
    let mut found = Vec::new();
    labels(&status_scene.root, &mut found);
    assert!(
        found
            .iter()
            .any(|label| label.contains("Rendering") && label.contains("12.5%")),
        "status bar missed status/cpu: {found:?}"
    );
}

#[test]
fn core_pack_defines_and_implements_every_pane_point() {
    use notwig_ext_core::{
        AppBarEp, AppEp, ArrangerEp, AudioEditorBottomPanelEp, AudioEditorEp, AutomationEditorEp,
        CommandPaletteEp, DeviceBrowserEp, DeviceEditorEp, DspLoadEp, ExtensionBottomPanelEp,
        HelpEp, MidiEditorEp, NotificationsEp, ProjectPickerEp, RecoveryEp, RenderEp, SettingsEp,
        SidebarEp, StatusBarEp, TopBarEp, WindowsEp,
    };

    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, build)
        .build()
        .expect("runtime");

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
fn pane_point_can_read_the_host_core_ui_state() {
    use std::sync::Arc;

    use notwig_core::ids::{DeviceChain, Track};
    use notwig_core::{Id, Meta, ProjectDoc, SampleRate};
    use notwig_ext_core::{
        PaneDrawer, PaneDrawers, SidebarEp, core_ui_state, with_core_ui_state_ptr,
    };
    use notwig_shell::{AppUiState, CoreUiState, RuntimeView};
    use uuid::Uuid;

    fn id<T>(n: u128) -> Id<T> {
        Id::from_uuid(Uuid::from_u128(n))
    }

    struct StateReaderDrawer;

    impl PaneDrawer for StateReaderDrawer {
        fn draw(&self, mut ui: TeilbarUiBuilder) -> TeilbarUiBuilder {
            let name = core_ui_state::<CoreUiState<'_>, _>(|state| state.doc.meta.name.clone());
            ui.label(name.unwrap_or_else(|| "no state".to_owned()));
            ui
        }
    }

    type TeilbarUiBuilder = UiBuilder;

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
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, build)
        .build()
        .expect("runtime");
    runtime.shared_state().set(PaneDrawers {
        sidebar: Some(Arc::new(StateReaderDrawer)),
        ..PaneDrawers::default()
    });

    let mut ui_state = AppUiState::default();
    let runtime_view = RuntimeView::default();
    let ctx = egui::Context::default();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime_view,
        ctx: &ctx,
    };

    let cx = runtime.context();
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(240.0, 80.0));
    let builder = UiBuilder::new(rect, UiInput::default());
    let state_ptr = (&raw mut state).cast::<()>();
    let builder = with_core_ui_state_ptr(state_ptr, || {
        block_on(cx.extension(SidebarEp).draw(builder)).expect("sidebar draw")
    });

    let renderer = notwig_ui::Renderer::new(ctx);
    let scene = renderer.layout(&builder.finish(), rect.size());
    let mut found = Vec::new();
    labels(&scene.root, &mut found);
    assert!(
        found.iter().any(|label| label == "Borrowed State"),
        "extension could not read CoreUiState: {found:?}"
    );
}
