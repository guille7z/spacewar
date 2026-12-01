use bevy::prelude::*;

/* setup */

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    /* player setup */

    /* player 1 <WASD+SPACE> */
    commands.spawn((
        Player {
            turn_left: KeyCode::KeyA,
            turn_right: KeyCode::KeyD,
            thrust: KeyCode::KeyW,
            fire: KeyCode::Space,
            color: Color::WHITE,
        },
        Velocity::default(),
        Transform::from_xyz(-400.0, 0.0, 0.0)
            .with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2)), // spawn on the left, look to the right
    ));

    /* player 2 <IJKL+ENTER> */
    commands.spawn((
        Player {
            turn_left: KeyCode::KeyJ,
            turn_right: KeyCode::KeyL,
            thrust: KeyCode::KeyI,
            fire: KeyCode::Enter,
            color: Color::srgb(1.0, 0.0, 0.0),
        },
        Velocity::default(),
        Transform::from_xyz(400.0, 0.0, 0.0)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)), // spawn on the right, look to the left
    ));

    /* star field */

    let mut seed = 0xACE1u32;
    let mut next = || {
        // xorshift
        seed ^= seed << 7;
        seed ^= seed >> 9;
        seed ^= seed << 8;
        seed
    };

    for _ in 0..64 {
        // spawns 64 stars
        let x = (next() % 1024) as f32 - 512.0;
        let y = (next() % 768) as f32 - 384.0;
        commands.spawn((
            // spawns each one
            Sprite::from_color(Color::srgb(0.8, 0.8, 0.85), Vec2::splat(2.0)),
            Transform::from_xyz(x, y, 0.0),
        ));
    }
}

/* :3 */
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
        .add_systems(
            Update,
            (move_player, fire, move_bullet, draw_player).chain(),
        )
        .run();
}

/* player and bullet components + functions */

#[derive(Component)]
struct Player {
    turn_left: KeyCode,
    turn_right: KeyCode,
    thrust: KeyCode,
    fire: KeyCode,
    color: Color,
}

#[derive(Component)]
struct Bullet {
    direction: Vec2,
    spawned: f32,
}

fn fire(
    mut commands: Commands,
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    players: Query<(&Player, &Transform)>,
) {
    for (player, transform) in &players {
        if !keyboard.just_pressed(player.fire) { continue; }

        commands.spawn((
            Bullet {
                direction: transform.up().truncate(),
                spawned: time.elapsed_secs(),
            },
            Transform::from_xyz(transform.translation.x, transform.translation.y, 1.0),
            Sprite::from_color(player.color, Vec2::splat(4.0)),
        ));
    }
}

fn move_bullet(
    time: Res<Time>,
    mut commands: Commands,
    mut bullets: Query<(Entity, &Bullet, &mut Transform)>,
) {
    let dt = time.delta_secs();

    for (entity, bullet, mut transform) in &mut bullets {
        transform.translation += (bullet.direction * BULLET_SPEED * dt).extend(0.0); // actively moves bullet toward desired `bullet.direction`
        if time.elapsed_secs() - bullet.spawned > BULLET_LIFETIME {                  // ...until it gets to `BULLET_LIFETIME`
            commands.entity(entity).despawn();
        }
    }
}

#[derive(Component, Default)]
struct Velocity(Vec2);

const ROTATION_SPEED: f32 = 3.0;
const THRUST: f32 = 150.0;
const BULLET_SPEED: f32 = 400.0;
const BULLET_LIFETIME: f32 = 2.0;

fn draw_player(mut gizmos: Gizmos, players: Query<(&Transform, &Player)>) {
    let points = [  
        Vec2::new(0.0, 20.0),
        Vec2::new(-12.0, -20.0),
        Vec2::new(12.0, -20.0),
        Vec2::new(0.0, 20.0),
    ];

    for (transform, player) in &players {
        gizmos.linestrip_2d(
            points.map(|p| transform.transform_point(p.extend(0.0)).truncate()),
            player.color,
        );
    }
}

fn move_player(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    players: Query<(&Player, &mut Transform, &mut Velocity)>,
) {
    let dt = time.delta_secs();

    for (player, mut transform, mut velocity) in players {
        let mut turn = 0.0;

        if keyboard.pressed(player.turn_left) {
            turn += 1.0;
        }
        if keyboard.pressed(player.turn_right) {
            turn -= 1.0;
        }

        transform.rotate_z(turn * ROTATION_SPEED * dt);

        if keyboard.pressed(player.thrust) {
            let forward = transform.up().truncate();
            velocity.0 += forward * THRUST * dt;
        }

        transform.translation += velocity.0.extend(0.0) * dt;
    }
}
