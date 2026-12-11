//! Some NVIDIA drivers evaluate `front_facing == true` as false on front faces. Bevy's
//! `winding_corrected_front_facing` compares with `==`, so double-sided materials get their
//! normals flipped and are lit from the wrong side. See bevyengine/bevy#26078.
//!
//! [`FrontFacingFixPlugin`] rewrites that one line with `&&`, `||` and `!`. It has the same
//! truth table, so it is safe on every GPU.

use bevy::{prelude::*, shader::Source};

const LIBRARY: &str = "embedded://bevy_pbr/render/pbr_functions.wesl";
const SHIPPED: &str = "return is_front == positive_determinant;";
const FIXED: &str =
    "return (is_front && positive_determinant) || (!is_front && !positive_determinant);";

/// Patches Bevy's PBR shader library once it has loaded.
pub struct FrontFacingFixPlugin;

impl Plugin for FrontFacingFixPlugin {
    fn build(&self, app: &mut App) {
        // Only apps that render have `Assets<Shader>`; elsewhere the plugin does nothing.
        let renders = resource_exists::<Assets<Shader>>;
        app.add_systems(Startup, load.run_if(renders))
            .add_systems(First, patch.run_if(resource_exists::<Library>));
    }
}

#[derive(Resource)]
struct Library {
    handle: Handle<Shader>,
    done: bool,
}

fn load(assets: Res<AssetServer>, mut commands: Commands) {
    commands.insert_resource(Library {
        handle: assets.load(LIBRARY),
        done: false,
    });
}

fn patch(mut library: ResMut<Library>, mut shaders: ResMut<Assets<Shader>>) {
    if library.done {
        return;
    }
    let Some(shader) = shaders.get(&library.handle) else {
        return; // Not loaded yet.
    };
    library.done = true;
    let Some(fixed) = fix(shader.source.as_str()) else {
        warn!(
            "bevy_front_facing_fix: line not found in {LIBRARY}; this Bevy version is not patched"
        );
        return;
    };
    if let Some(mut shader) = shaders.get_mut(&library.handle) {
        shader.source = Source::Wesl(fixed.into());
    }
}

/// The source with the line replaced, or `None` unless it appears exactly once.
fn fix(source: &str) -> Option<String> {
    (source.matches(SHIPPED).count() == 1).then(|| source.replace(SHIPPED, FIXED))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_truth_table() {
        for front in [false, true] {
            for positive in [false, true] {
                assert_eq!(
                    (front && positive) || (!front && !positive),
                    front == positive
                );
            }
        }
    }

    #[test]
    fn replaces_only_a_single_match() {
        let source = format!("fn f() -> bool {{\n    {SHIPPED}\n}}");
        assert_eq!(fix(&source), Some(source.replace(SHIPPED, FIXED)));
        assert_eq!(fix("fn f() {}"), None);
        assert_eq!(fix(&format!("{SHIPPED}{SHIPPED}")), None);
    }
}
