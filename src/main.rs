use bevy::prelude::*;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.09, 0.06, 0.14)))
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Gem Titans".into(),
                        resolution: (960., 640.).into(),
                        resizable: false,
                        #[cfg(target_arch = "wasm32")]
                        canvas: Some("#gem-titans".into()),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Text2d::new("GEM TITANS"),
        TextFont::from_font_size(48.),
        TextColor(Color::srgb(0.95, 0.81, 0.49)),
    ));
}
