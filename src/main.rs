use bevy::color::palettes::css::{BLUE, RED};
use bevy::prelude::*;

#[derive(Component)]
struct Velocity(Vec2);

#[derive(Component)]
struct CueBall;

#[derive(Resource)]
struct TableConfig {
    width: f32,
    height: f32,
    ball_radius: f32,
    ball_friction: f32,
    ball_stop_threshold: f32,
    wall_friction: f32,
}

impl Default for TableConfig {
    fn default() -> Self {
        Self {
            width: 600.0,
            height: 450.0,
            ball_radius: 30.0,
            wall_friction: 0.8,
            ball_friction: 1.0,
            ball_stop_threshold: 1.0,
        }
    }
}

fn setup(
    mut commands: Commands,
    table_config: Res<TableConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>
) {
    commands.spawn(Camera2d::default());

    commands.spawn((
        Mesh2d(meshes.add(Circle::new(table_config.ball_radius))),
        MeshMaterial2d(materials.add(Color::from(RED))),
        CueBall,
        Velocity(Vec2::new(70.0, 70.0)),
    ));
    commands.spawn((
        Mesh2d(meshes.add(Circle::new(table_config.ball_radius))),
        MeshMaterial2d(materials.add(Color::from(BLUE))),
        CueBall,
        Velocity(Vec2::new(-70.0, 70.0)),
    ));
}

fn apply_velocity(time: Res<Time>, mut query: Query<(&mut Transform, &Velocity)>) {
    for (mut transform, velocity) in &mut query {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}

fn check_cueball_collision(
    table_config: Res<TableConfig>,
    mut cueball_query: Query<(&mut Transform, &mut Velocity), With<CueBall>>
) {
    let half_w = table_config.width / 2.0;
    let half_h = table_config.height / 2.0;

    for (mut transform, mut velocity) in &mut cueball_query {
        let pos = transform.translation;

        if pos.x + table_config.ball_radius > half_w {
            velocity.0.x *= -table_config.wall_friction;
            transform.translation.x = half_w - table_config.ball_radius;
        } else if pos.x - table_config.ball_radius < -half_w {
            velocity.0.x *= -table_config.wall_friction;
            transform.translation.x = -half_w + table_config.ball_radius;
        }

        if pos.y + table_config.ball_radius > half_h {
            velocity.0.y *= -table_config.wall_friction;
            transform.translation.y = half_h - table_config.ball_radius;
        } else if pos.y - table_config.ball_radius < -half_h {
            velocity.0.y *= -table_config.wall_friction;
            transform.translation.y = -half_h + table_config.ball_radius;
        }
    }
}

fn apply_cueball_friction(
    table_config: Res<TableConfig>,
    time: Res<Time>,
    mut query: Query<&mut Velocity, With<CueBall>>
) {
    for mut velocity in &mut query {
        velocity.0 *= table_config.ball_friction.powf(time.delta_secs());

        if velocity.0.length() < table_config.ball_stop_threshold {
            velocity.0 = Vec2::ZERO;
        }
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<TableConfig>()
        .add_systems(Startup, setup)
        .add_systems(Update, (apply_velocity, check_cueball_collision, apply_cueball_friction))
        .run();
}
