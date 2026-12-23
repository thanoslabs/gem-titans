use bevy::prelude::*;

mod client;

fn main() {
    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.09, 0.06, 0.14)))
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
        );
    client::install(&mut app);
    app.run();
}
