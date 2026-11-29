use bevy::prelude::*;

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((Player, Velocity::default(), Transform::default()));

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
        .add_systems(Update, (move_player, draw_player).chain())
        .add_systems(Update, move_player)
        .run();
}

#[derive(Component)]
struct Player;

#[derive(Component, Default)]
struct Velocity(Vec2);

const ROTATION_SPEED: f32 = 1.0;
const THRUST: f32 = 50.0;

fn draw_player(mut gizmos: Gizmos, player: Single<&Transform, With<Player>>) {
    let points = [
        Vec2::new(0.0, 20.0),
        Vec2::new(-12.0, -20.0),
        Vec2::new(12.0, -20.0),
        Vec2::new(0.0, 20.0),
    ];

    gizmos.linestrip_2d(
        points.map(|p| player.transform_point(p.extend(0.0)).truncate()),
        Color::WHITE,
    );
}

fn move_player(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    player: Single<(&mut Transform, &mut Velocity), With<Player>>,
) {
    let (mut transform, mut velocity) = player.into_inner();
    let dt = time.delta_secs();
    let mut turn = 0.0;

    if keyboard.any_pressed([KeyCode::KeyA]) {
        turn += 1.0;
    }
    if keyboard.any_pressed([KeyCode::KeyD]) {
        turn -= 1.0;
    }

    transform.rotate_z(turn * ROTATION_SPEED * dt);

    if keyboard.any_pressed([KeyCode::KeyW]) {
        let forward = transform.up().truncate();
        velocity.0 += forward * THRUST * dt;
    }

    transform.translation += velocity.0.extend(0.0) * dt;
}
