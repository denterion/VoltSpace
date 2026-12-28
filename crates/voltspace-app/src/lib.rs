use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass};
use voltspace_editor::Editor;
use voltspace_render::{View, ViewPlugin};

#[derive(Resource)]
struct Desktop(Editor);

pub fn desktop_app(window: Window) -> Result<App> {
    let mut editor = Editor::new()?;
    #[cfg(feature = "frame-profile")]
    if std::env::args_os().any(|a| a == "--frame-profile") {
        return desktop_with_editor(window, editor);
    }
    editor.start_page(true)?;
    desktop_with_editor(window, editor)
}
pub fn desktop_with_editor(window: Window, editor: Editor) -> Result<App> {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(window),
        close_when_requested: false,
        ..default()
    }))
    .add_plugins((EguiPlugin::default(), ViewPlugin))
    .insert_resource(ClearColor(Color::srgb_u8(22, 25, 29)))
    .insert_resource(Desktop(editor))
    .add_systems(EguiPrimaryContextPass, desktop)
    .add_systems(Last, close);
    tracing::info!("Starting VoltSpace {}", env!("CARGO_PKG_VERSION"));
    Ok(app)
}
fn desktop(
    mut contexts: EguiContexts,
    mut state: ResMut<Desktop>,
    mut view: ResMut<View>,
) -> Result {
    state.0.show(contexts.ctx_mut()?, &mut view);
    Ok(())
}

fn close(
    mut requests: MessageReader<bevy::window::WindowCloseRequested>,
    mut state: ResMut<Desktop>,
    mut exit: MessageWriter<AppExit>,
) {
    if requests.read().count() > 0 {
        state.0.request_exit();
    }
    if state.0.exit_ready() {
        exit.write(AppExit::Success);
    }
}
