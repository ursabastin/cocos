mod scene;
mod state;
mod ui;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use bevy_egui::EguiPlugin;
use state::{AppState, resolve_asset_path};

fn main() {
    let app_state = AppState::initialize();
    let assets_dir = resolve_asset_path("assets");

    App::new()
        .insert_resource(app_state)
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Cocos — Personal Movement & Stretching Studio".to_string(),
                        resolution: (1440, 900).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: assets_dir.to_string_lossy().to_string(),
                    ..default()
                }),
        )
        .add_plugins(EguiPlugin::default())
        .add_plugins(scene::ScenePlugin)
        .add_plugins(ui::UiPlugin)
        .run();
}
