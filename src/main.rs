mod board;
mod editor;
mod schedule;

use bevy::{prelude::*, window::WindowResizeConstraints, winit::WinitSettings};
use bevy_egui::{
    EguiContexts, EguiOutput, EguiPlugin, EguiPostUpdateSet, EguiPrimaryContextPass,
    PrimaryEguiContext,
};
use chrono::Local as Clock;

fn main() {
    let month = schedule::month(Clock::now().date_naive());
    App::new()
        .insert_resource(board::Board::new(month))
        .insert_resource(WinitSettings {
            focused_mode: bevy::winit::UpdateMode::reactive(std::time::Duration::from_millis(120)),
            ..WinitSettings::desktop_app()
        })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "RepBoard  ·  CrossFit 训练计划".into(),
                resolution: (1280, 820).into(),
                resize_constraints: WindowResizeConstraints {
                    min_width: 960.,
                    min_height: 640.,
                    ..default()
                },
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin::default())
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .add_systems(EguiPrimaryContextPass, draw)
        .add_systems(
            PostUpdate,
            input_method.after(EguiPostUpdateSet::ProcessOutput),
        )
        .run();
}

fn draw(
    mut contexts: EguiContexts,
    mut board: ResMut<board::Board>,
    mut ready: Local<bool>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    if !*ready {
        board::configure(ctx);
        *ready = true;
        ctx.request_repaint();
        return Ok(());
    }
    board.show(ctx);
    Ok(())
}

fn input_method(
    output: Single<&EguiOutput, With<PrimaryEguiContext>>,
    mut window: Single<&mut Window>,
) {
    let ime = output.platform_output.ime;
    if window.ime_enabled != ime.is_some() {
        window.ime_enabled = ime.is_some();
    }
    if let Some(ime) = ime {
        let pos = ime.cursor_rect.left_bottom();
        let position = Vec2::new(pos.x, pos.y) * output.pixels_per_point / window.scale_factor();
        if window.ime_position != position {
            window.ime_position = position;
        }
    }
}
