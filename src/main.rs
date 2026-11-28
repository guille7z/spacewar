use bevy::prelude::*;

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    let mut seed = 0xACE1u32;
    let mut next = || {
        seed ^= seed << 7;
        seed ^= seed >> 9;
        seed ^= seed << 8;
        seed
    };

    for _ in 0..64 {
        let x = (next() % 1024) as f32 - 512.0;
        let y = (next() % 768) as f32 - 384.0;
        commands.spawn((
            Sprite::from_color(Color::srgb(0.8, 0.8, 0.85), Vec2::splat(2.0)),
            Transform::from_xyz(x, y, 0.0),
        ));
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Spacewar!".into(),
                resolution: (1024, 768).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(Startup, setup)
        .run();
}
