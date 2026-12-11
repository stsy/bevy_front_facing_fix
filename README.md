# bevy_front_facing_fix

On some NVIDIA drivers, double-sided materials in Bevy are lit from the wrong side: the side facing the light is
dark and the side turned away from it is bright. On a front face the driver evaluates `front_facing == true` as
false, and Bevy's PBR shader makes exactly that comparison. The bug is reported as
[bevyengine/bevy#26078](https://github.com/bevyengine/bevy/issues/26078).

Seen on a GTX 1070 Ti (driver 550) and an RTX 2070 Super (driver 570), on Linux with Vulkan.

## Use

```toml
[dependencies]
bevy_front_facing_fix = { git = "https://github.com/stsy/bevy_front_facing_fix" }
```

```rust
app.add_plugins(bevy_front_facing_fix::FrontFacingFixPlugin);
```

The plugin rewrites one line in Bevy's shader library: the test in `winding_corrected_front_facing`
(`pbr_functions.wesl`), written with `&&`, `||` and `!` instead of `==`. It gives the same answer as Bevy's line on
every driver, so it is safe to add on any GPU. In an app without rendering it does nothing.

If Bevy changes that line, the plugin logs a warning and leaves the shader as it is. Your own shaders that compare
`front_facing` with `==` are not covered.

| Bevy | This crate |
|------|------------|
| 0.20 | 0.1 (checked against 0.20.1) |

## Tests

`cargo test` checks that the new line has the same truth table as Bevy's, and runs a headless app with Bevy's PBR
plugin to confirm that the shader library Bevy ships ends up with the new line. No GPU is needed for either. To see
the bug itself you need one of the affected NVIDIA drivers.
