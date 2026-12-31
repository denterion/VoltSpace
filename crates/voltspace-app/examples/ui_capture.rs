//! Run from a writable test directory. Uses the same desktop plugin as the native app.
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
    window::WindowResolution,
};
const SIZES: [(u32, u32); 3] = [(1280, 720), (1920, 1080), (2560, 1440)];
#[derive(Resource, Default)]
struct Capture {
    index: usize,
    frames: u32,
    retries: u8,
}
fn main() -> Result {
    let mut editor = voltspace_editor::Editor::new()?;
    if std::env::args().any(|a| a == "--start") {
        editor.start_page(true)?;
    }
    if std::env::args().any(|arg| arg == "--led") {
        editor.demo();
    }
    if std::env::args().any(|arg| arg == "--rlc") {
        editor.rlc_demo()?;
    }
    if std::env::args().any(|a| a == "--split") {
        editor.split_view();
    }
    if std::env::args().any(|a| a == "--scope") {
        editor.scope_demo();
    }
    for (flag, layer) in [
        ("--flow", voltspace_render::field::Layer::Flow),
        ("--map", voltspace_render::field::Layer::Voltage),
        ("--power", voltspace_render::field::Layer::Power),
        ("--xray", voltspace_render::field::Layer::Xray),
        ("--state", voltspace_render::field::Layer::State),
    ] {
        if std::env::args().any(|a| a == flag) {
            editor.visual_demo(layer);
        }
    }
    if std::env::args().any(|a| a == "--branches") {
        editor.field_lab(true);
    }
    if std::env::args().any(|a| a == "--relay") {
        editor.field_lab(false);
    }
    if std::env::args().any(|a| a == "--thermal") {
        editor.thermal_demo();
    }
    if std::env::args().any(|a| a == "--em") {
        editor.field_window();
    }
    if std::env::args().any(|a| a == "--iso") {
        editor.loop_surface();
    }
    if std::env::args().any(|a| a == "--logic" || a == "--logic-split") {
        editor.counter_demo();
        if std::env::args().any(|a| a == "--logic-split") {
            editor.split_view();
        }
    }
    for (flag, pcb) in [("--pcb", true), ("--breadboard", false)] {
        if std::env::args().any(|a| a == flag) {
            editor.mounting_demo(pcb)?;
        }
    }
    for flag in ["--ntc", "--ldr"] {
        if std::env::args().any(|a| a == flag) {
            editor.sensor_demo(flag == "--ldr")?;
        }
    }
    if std::env::args().any(|a| a == "--repair") {
        editor.repair_demo()?;
    }
    if std::env::args().any(|a| a == "--rails") {
        editor.rails_demo()?;
    }
    if std::env::args().any(|a| a == "--strip") {
        editor.strip_demo()?;
    }
    if std::env::args().any(|a| a == "--pull") {
        editor.pull_demo();
    }
    if std::env::args().any(|a| a == "--esp32") {
        editor.esp32_demo()?;
    }
    if std::env::args().any(|a| a == "--rms") {
        editor.rms_demo();
    }
    if std::env::args().any(|a| a == "--mount3d") {
        editor.mounting_demo(true)?;
        editor.mount_preview();
    }
    if std::env::args().any(|a| a == "--school") {
        editor.laboratory_demo()?;
    }
    if std::env::args().any(|a| a == "--library") {
        editor.laboratory_library();
    }
    if let Some(step) =
        std::env::args().find_map(|s| s.strip_prefix("--wiring=")?.parse::<u8>().ok())
    {
        editor.wiring_lesson(step);
    }
    if std::env::args().any(|a| a == "--preview") {
        editor.mount_preview();
    }
    let mut app = voltspace_app::desktop_with_editor(
        Window {
            title: "VoltSpace UI check".into(),
            resolution: WindowResolution::new(1280, 720).with_scale_factor_override(1.0),
            ..default()
        },
        editor,
    )?;
    app.init_resource::<Capture>();
    if std::env::args().any(|a| a == "--orbit") {
        app.add_systems(PreUpdate, record_orbit);
    } else {
        app.add_systems(Update, capture);
    }
    app.run();
    Ok(())
}
fn capture(
    mut commands: Commands,
    mut state: ResMut<Capture>,
    mut window: Single<&mut Window>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(&(w, h)) = SIZES.get(state.index) else {
        exit.write(AppExit::Success);
        return;
    };
    state.frames += 1;
    if state.frames == 1 {
        window.resolution.set_physical_resolution(w, h);
    }
    if state.frames == 80 {
        commands.spawn(Screenshot::primary_window()).observe(save);
    }
    assert!(state.frames < 600, "Screenshot timeout");
}
fn save(event: On<ScreenshotCaptured>, mut state: ResMut<Capture>) {
    let frame = event.image.clone().try_into_dynamic().unwrap().into_rgb8();
    let (w, h) = frame.dimensions();
    assert_eq!((w, h), SIZES[state.index]);
    // The chrome can appear a few frames before the 3D pipelines finish.
    // Wait for the meshes, not just the coloured axis handles and labels.
    let mut coloured = 0;
    for y in (h / 4..h * 3 / 5).step_by(2) {
        for x in (w / 4..w * 3 / 4).step_by(2) {
            let [r, g, b] = frame.get_pixel(x, y).0;
            if r.max(g).max(b).saturating_sub(r.min(g).min(b)) > 75 {
                coloured += 1;
            }
        }
    }
    let ready = if std::env::args().any(|a| a.starts_with("--wiring=")) {
        true
    } else if std::env::args().any(|a| a == "--start") {
        // Require ink on both the navigation rail and the example diagram.
        let has_ink = |xs: std::ops::Range<u32>, ys: std::ops::Range<u32>| {
            let [r, g, b] = frame.get_pixel(xs.start, ys.start).0;
            ys.filter(|&y| {
                xs.clone().any(|x| {
                    let [red, green, blue] = frame.get_pixel(x, y).0;
                    red.abs_diff(r).max(green.abs_diff(g)).max(blue.abs_diff(b)) > 80
                })
            })
            .count()
                > 80
        };
        has_ink(12..270, 12..h / 2) && has_ink(w / 2 - 160..w / 2 + 320, h / 2 - 140..h / 2 + 140)
    } else if std::env::args().any(|a| a == "--schematic") {
        // Thin schematic strokes must be sampled at every pixel, including in light mode.
        let columns = |ys: std::ops::Range<u32>, wire: bool| {
            (w / 4..w * 3 / 4)
                .filter(|&x| {
                    ys.clone().any(|y| {
                        let [r, g, b] = frame.get_pixel(x, y).0;
                        if wire {
                            b.saturating_sub(r) > 80 && b > g
                        } else {
                            g.saturating_sub(r) > 65 && g > b
                        }
                    })
                })
                .count()
        };
        columns(h / 6..h * 2 / 3, true) > 110 && columns(h * 73 / 100..h - 30, false) > 210
    } else if std::env::args().any(|a| a == "--em") {
        // The field viewer is a floating window anchored near the upper left.
        (120..580)
            .filter(|&y| {
                (390..940)
                    .step_by(2)
                    .filter(|&x| {
                        let [r, g, b] = frame.get_pixel(x, y).0;
                        g.saturating_sub(r) > 40 && b > 80
                    })
                    .count()
                    > 45
            })
            .count()
            > 240
    } else if std::env::args().any(|a| a == "--library") {
        (100..h - 100)
            .filter(|&y| {
                (200..w - 200).any(|x| {
                    let [r, g, b] = frame.get_pixel(x, y).0;
                    r > 180 && g > 180 && b > 180
                })
            })
            .count()
            > 100
    } else if std::env::args().any(|a| a == "--school") {
        (780..w - 24)
            .filter(|&x| {
                (216..370).any(|y| {
                    let [r, g, b] = frame.get_pixel(x, y).0;
                    r < 110 && g > 150 && b > 135
                })
            })
            .count()
            > 250
    } else if std::env::args().any(|a| a == "--logic" || a == "--logic-split") {
        (h / 4..h * 3 / 5)
            .step_by(2)
            .map(|y| {
                (w / 2..w * 4 / 5)
                    .step_by(2)
                    .filter(|&x| {
                        let [r, g, b] = frame.get_pixel(x, y).0;
                        r > 165 && g > 60 && b < 100 && r > g
                    })
                    .count()
            })
            .sum::<usize>()
            > 100
    } else if std::env::args().any(|a| a == "--pull") {
        // A cyan trace above a blue trace in the logic analyzer.
        (340..w - 300)
            .filter(|&x| {
                let mut first = None;
                for y in h * 2 / 3..h - 20 {
                    let [r, g, b] = frame.get_pixel(x, y).0;
                    if r < 105 && g > 115 && g >= b {
                        first.get_or_insert(y);
                    } else if b > 135
                        && b > g
                        && b - r.min(b) > 60
                        && first.is_some_and(|top| y > top + 5)
                    {
                        return true;
                    }
                }
                false
            })
            .count()
            > 250
    } else if std::env::args().any(|a| a == "--scope") {
        // Require both trace pixels in the floating window and copper leads in the scene.
        let leads = (h / 4..h * 2 / 3)
            .step_by(2)
            .map(|y| {
                (w / 2..w * 3 / 4)
                    .step_by(2)
                    .filter(|&x| {
                        let [r, g, b] = frame.get_pixel(x, y).0;
                        r > 165 && g > 60 && b < 100 && r > g
                    })
                    .count()
            })
            .sum::<usize>();
        let traces = (50..520)
            .filter(|&x| {
                (195..400).any(|y| {
                    let [r, g, b] = frame.get_pixel(x, y).0;
                    g > 145 && b > 150 && r < 115
                })
            })
            .count();
        leads > 70 && traces > 240
    } else if std::env::args().any(|a| a == "--rlc") {
        // The RLC trace is drawn in the floating plot, not in the 3D viewport.
        let mut columns = 0;
        for x in 140..710 {
            if (300..510).any(|y| {
                let [r, g, b] = frame.get_pixel(x, y).0;
                g > 150 && b > 110 && r < 110
            }) {
                columns += 1;
            }
        }
        columns > 400
    } else {
        coloured >= 450
    };
    if !ready {
        state.retries += 1;
        assert!(state.retries <= 6, "Empty render at {w}x{h}");
        state.frames = 2;
        return;
    }
    state.retries = 0;
    let path = format!("voltspace-{w}x{h}.png");
    let file = std::fs::File::create(&path).unwrap();
    let mut encoder = png::Encoder::new(file, w, h);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(frame.as_raw())
        .unwrap();
    println!("{path}");
    if std::env::args().any(|a| a.starts_with("--wiring=")) {
        state.index = SIZES.len();
    } else {
        state.index += 1;
    }
    state.frames = 0;
}

// Offline camera pass for the trailer. The editor and solver remain unchanged.
fn record_orbit(
    mut commands: Commands,
    mut state: ResMut<Capture>,
    mut view: ResMut<voltspace_render::View>,
    mut exit: MessageWriter<AppExit>,
) {
    const FRAMES: u32 = 120;
    state.frames += 1;
    let frame = state.frames.saturating_sub(80);
    view.yaw = -0.65 + frame as f32 * 1.35 / (FRAMES - 1) as f32;
    if state.frames >= 80 && frame < FRAMES {
        commands.spawn(Screenshot::primary_window()).observe(
            move |event: On<ScreenshotCaptured>, mut done: ResMut<Capture>| {
                let rgb = event.image.clone().try_into_dynamic().unwrap().into_rgb8();
                let file = std::fs::File::create(format!("orbit-{frame:03}.png")).unwrap();
                let mut png = png::Encoder::new(file, rgb.width(), rgb.height());
                png.set_color(png::ColorType::Rgb);
                png.set_compression(png::Compression::Fast);
                png.write_header()
                    .unwrap()
                    .write_image_data(rgb.as_raw())
                    .unwrap();
                done.index += 1;
            },
        );
    }
    if state.index == FRAMES as usize {
        exit.write(AppExit::Success);
    }
    assert!(state.frames < 600, "Orbit capture timeout");
}
