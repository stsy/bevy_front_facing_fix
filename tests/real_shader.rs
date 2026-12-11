//! Runs the plugin in a headless app with Bevy's own PBR plugin, and checks that the shader library Bevy ships
//! ends up with the fixed line. No GPU is needed: rendering is off, but the shader assets load the same way.

use std::time::Duration;

use bevy::{
    prelude::*,
    render::{
        RenderPlugin,
        settings::{RenderCreation, WgpuSettings},
    },
};
use bevy_front_facing_fix::FrontFacingFixPlugin;

const LIBRARY: &str = "embedded://bevy_pbr/render/pbr_functions.wesl";

#[test]
fn bevys_shader_library_gets_the_fixed_line() {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins.set(RenderPlugin {
            render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                backends: None,
                ..default()
            })),
            ..default()
        }),
        FrontFacingFixPlugin,
    ));
    app.finish();
    app.cleanup();
    let library: Handle<Shader> = app.world().resource::<AssetServer>().load(LIBRARY);

    // Loading runs on other threads; give it up to ten seconds.
    for _ in 0..2000 {
        app.update();
        let shaders = app.world().resource::<Assets<Shader>>();
        if let Some(shader) = shaders.get(&library) {
            let source = shader.source.as_str();
            if !source.contains("return is_front == positive_determinant;") {
                assert!(source.contains(
                    "return (is_front && positive_determinant) || (!is_front && !positive_determinant);"
                ));
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("{LIBRARY} still has Bevy's `==` line after ten seconds");
}
