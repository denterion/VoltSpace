#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "frame-profile")),
    windows_subsystem = "windows"
)]

use bevy::{
    prelude::*,
    window::{MonitorSelection, WindowPosition, WindowResizeConstraints},
};
fn main() -> Result {
    #[cfg(feature = "frame-profile")]
    let start = std::time::Instant::now();
    let mut app = voltspace_app::desktop_app(Window {
        title: "VoltSpace".into(),
        position: WindowPosition::Centered(MonitorSelection::Primary),
        resolution: (1200, 700).into(),
        resize_constraints: WindowResizeConstraints {
            min_width: 960.,
            min_height: 600.,
            ..default()
        },
        ..default()
    })?;
    #[cfg(feature = "frame-profile")]
    if std::env::args_os().any(|a| a == "--frame-profile") {
        profile(&mut app, start);
    }
    app.run();
    Ok(())
}

#[cfg(feature = "frame-profile")]
fn profile(app: &mut App, start: std::time::Instant) {
    use std::time::Instant;
    voltspace_render::profile_grid(app);
    let mut last = None;
    let mut frames = Vec::new();
    let mut stage = 0;
    let sizes = [0, 10, 100, 1000, 10000];
    let mut warm = 40;
    app.add_systems(
        Last,
        move |mut v: ResMut<voltspace_render::View>, mut exit: MessageWriter<AppExit>| {
            let now = Instant::now();
            let Some(t) = last.replace(now) else {
                println!("startup_ms {:.3}", start.elapsed().as_secs_f64() * 1000.);
                return;
            };
            if stage >= sizes.len() {
                return;
            }
            if warm > 0 {
                warm -= 1;
                if warm == 0 {
                    println!("begin {} {}", sizes[stage], v.quality);
                }
                return;
            }
            frames.push((now - t).as_secs_f64() * 1000.);
            if frames.len() == 90 {
                frames.sort_by(f64::total_cmp);
                let mean = frames.iter().sum::<f64>() / 90.;
                println!(
                    "frames {} mean_ms {:.3} p95_ms {:.3} fps {:.2}",
                    sizes[stage],
                    mean,
                    frames[85],
                    1000. / mean
                );
                tracing::info!(
                    count = sizes[stage],
                    mean_ms = mean,
                    p95_ms = frames[85],
                    "Frame profile"
                );
                stage += 1;
                if stage == sizes.len() {
                    exit.write(AppExit::Success);
                } else {
                    v.profile_count = sizes[stage];
                    warm = 30;
                    frames.clear();
                }
            }
        },
    );
}
