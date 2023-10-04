use bevy::prelude::*;
use bevy::sprite::collide_aabb::{collide, Collision};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

// constants

// Arena
const ARENA_WIDTH: f32 = 900.0;
const ARENA_HEIGHT: f32 = 600.0;
const WALL_THICKNESS: f32 = 24.0;

// Inner play bounds
const TOP_BOUND: f32 = ARENA_HEIGHT / 2.0 - WALL_THICKNESS / 2.0;
const BOTTOM_BOUND: f32 = -TOP_BOUND;

// Paddles
const PADDLE_SIZE: Vec2 = Vec2::new(22.0, 130.0);
const PADDLE_SPEED: f32 = 600.0;
const PADDLE_MARGIN: f32 = 50.0; // distance of paddle center from the side wall

// Ball
const BALL_SIZE: Vec2 = Vec2::new(24.0, 24.0);
const BALL_SPEED: f32 = 450.0;
const BALL_MAX_BOUNCE_ANGLE: f32 = std::f32::consts::FRAC_PI_3; // 60 degrees

// Colors
const BACKGROUND_COLOR: Color = Color::rgb(0.04, 0.04, 0.07);
const FOREGROUND_COLOR: Color = Color::rgb(0.92, 0.92, 0.95);

fn main() {
	App::new()
		.add_plugins(DefaultPlugins.set(WindowPlugin {
			primary_window: Some(Window {
				title: "Bevy Ping Pong".into(),
				resolution: (ARENA_WIDTH, ARENA_HEIGHT).into(),
				resizable: false,
				..default()
			}),
			..default()
		}))
		.insert_resource(ClearColor(BACKGROUND_COLOR))
		.insert_resource(Score::default())
		.insert_resource(GameRng(StdRng::seed_from_u64(0x9E37_79B9)))
		.add_systems(Startup, setup)
		.add_systems(
			Update,
			(
				move_paddles,
				apply_velocity,
				bounce_off_walls,
				bounce_off_paddles,
				score_points,
				update_scoreboard,
			)
				.chain(),
		)
		.run();
}

// Components and resources

#[derive(Component)]
struct Paddle;

/// Which player a paddle belongs to, and which keys control it.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Player {
	Left,
	Right,
}

#[derive(Component)]
struct Ball;

#[derive(Component, Deref, DerefMut)]
struct Velocity(Vec2);

#[derive(Component)]
struct ScoreboardText;

#[derive(Resource, Default)]
struct Score {
	left: u32,
	right: u32,
}

/// Seeded RNG resource so the serve direction varies deterministically.
#[derive(Resource, Deref, DerefMut)]
struct GameRng(StdRng);

// setup
fn setup(mut commands: Commands, mut rng: ResMut<GameRng>) {
	commands.spawn(Camera2dBundle::default());

	// Top & bottom walls.
	for y in [
		TOP_BOUND + WALL_THICKNESS / 2.0,
		BOTTOM_BOUND - WALL_THICKNESS / 2.0,
	] {
		commands.spawn(SpriteBundle {
			sprite: Sprite {
				color: FOREGROUND_COLOR,
				custom_size: Some(Vec2::new(ARENA_WIDTH, WALL_THICKNESS)),
				..default()
			},
			transform: Transform::from_xyz(0.0, y, 0.0),
			..default()
		});
	}

	// Dashed center line.
	let dash_count = 15;
	let dash_height = ARENA_HEIGHT / (dash_count as f32 * 2.0);
	for i in 0..dash_count {
		let y = ARENA_HEIGHT / 2.0 - dash_height * (i as f32 * 2.0 + 1.5);
		commands.spawn(SpriteBundle {
			sprite: Sprite {
				color: Color::rgba(0.92, 0.92, 0.95, 0.25),
				custom_size: Some(Vec2::new(6.0, dash_height)),
				..default()
			},
			transform: Transform::from_xyz(0.0, y, 0.0),
			..default()
		});
	}

	let paddle_x = ARENA_WIDTH / 2.0 - PADDLE_MARGIN;
	spawn_paddle(&mut commands, Player::Left, -paddle_x);
	spawn_paddle(&mut commands, Player::Right, paddle_x);

	spawn_ball(&mut commands, &mut rng);

	// Scoreboard.
	commands.spawn((
		TextBundle::from_section(
			"0   0",
			TextStyle {
				font_size: 64.0,
				color: FOREGROUND_COLOR,
				..default()
			},
		)
		.with_text_alignment(TextAlignment::Center)
		.with_style(Style {
			position_type: PositionType::Absolute,
			top: Val::Px(24.0),
			left: Val::Percent(50.0),
			margin: UiRect::left(Val::Px(-60.0)),
			..default()
		}),
		ScoreboardText,
	));
}

fn spawn_paddle(commands: &mut Commands, player: Player, x: f32) {
	commands.spawn((
		SpriteBundle {
			sprite: Sprite {
				color: FOREGROUND_COLOR,
				custom_size: Some(PADDLE_SIZE),
				..default()
			},
			transform: Transform::from_xyz(x, 0.0, 0.0),
			..default()
		},
		Paddle,
		player,
	));
}

fn spawn_ball(commands: &mut Commands, rng: &mut StdRng) {
	commands.spawn((
		SpriteBundle {
			sprite: Sprite {
				color: FOREGROUND_COLOR,
				custom_size: Some(BALL_SIZE),
				..default()
			},
			transform: Transform::from_xyz(0.0, 0.0, 0.0),
			..default()
		},
		Ball,
		Velocity(serve_velocity(rng)),
	));
}

/// Pick a serve direction: left or right at random, with a shallow angle.
fn serve_velocity(rng: &mut StdRng) -> Vec2 {
	let horizontal = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
	let angle = rng.gen_range(-1.0..1.0) * (BALL_MAX_BOUNCE_ANGLE * 0.5);
	Vec2::new(horizontal * angle.cos(), angle.sin()) * BALL_SPEED
}

// main systems

fn move_paddles(
	keyboard: Res<Input<KeyCode>>,
	time: Res<Time>,
	mut paddles: Query<(&Player, &mut Transform), With<Paddle>>,
) {
	let limit = ARENA_HEIGHT / 2.0 - WALL_THICKNESS - PADDLE_SIZE.y / 2.0;
	for (player, mut transform) in &mut paddles {
		let (up, down) = match player {
			Player::Left => (KeyCode::W, KeyCode::S),
			Player::Right => (KeyCode::Up, KeyCode::Down),
		};

		let mut direction = 0.0;
		if keyboard.pressed(up) {
			direction += 1.0;
		}
		if keyboard.pressed(down) {
			direction -= 1.0;
		}

		transform.translation.y += direction * PADDLE_SPEED * time.delta_seconds();
		transform.translation.y = transform.translation.y.clamp(-limit, limit);
	}
}

fn apply_velocity(time: Res<Time>, mut balls: Query<(&mut Transform, &Velocity), With<Ball>>) {
	for (mut transform, velocity) in &mut balls {
		transform.translation.x += velocity.x * time.delta_seconds();
		transform.translation.y += velocity.y * time.delta_seconds();
	}
}

fn bounce_off_walls(mut balls: Query<(&mut Transform, &mut Velocity), With<Ball>>) {
	let half = BALL_SIZE.y / 2.0;
	for (mut transform, mut velocity) in &mut balls {
		let y = transform.translation.y;
		if y + half > TOP_BOUND && velocity.y > 0.0 {
			velocity.y = -velocity.y;
			transform.translation.y = TOP_BOUND - half;
		} else if y - half < BOTTOM_BOUND && velocity.y < 0.0 {
			velocity.y = -velocity.y;
			transform.translation.y = BOTTOM_BOUND + half;
		}
	}
}

fn bounce_off_paddles(
	mut balls: Query<(&Transform, &mut Velocity), With<Ball>>,
	paddles: Query<&Transform, (With<Paddle>, Without<Ball>)>,
) {
	for (ball_transform, mut velocity) in &mut balls {
		for paddle_transform in &paddles {
			let collision = collide(
				ball_transform.translation,
				BALL_SIZE,
				paddle_transform.translation,
				PADDLE_SIZE,
			);

			let Some(collision) = collision else { continue };

			// Only react to side hits, and only if the ball is heading inward.
			let approaching_from_left = matches!(collision, Collision::Left) && velocity.x > 0.0;
			let approaching_from_right = matches!(collision, Collision::Right) && velocity.x < 0.0;

			if approaching_from_left || approaching_from_right {
				// Steer the bounce based on where the ball struck the paddle:
				// edges send it off at a sharper angle than the center.
				let offset = (ball_transform.translation.y - paddle_transform.translation.y)
					/ (PADDLE_SIZE.y / 2.0);
				let angle = offset.clamp(-1.0, 1.0) * BALL_MAX_BOUNCE_ANGLE;
				let direction = if velocity.x > 0.0 { -1.0 } else { 1.0 };
				velocity.0 = Vec2::new(direction * angle.cos(), angle.sin()) * BALL_SPEED;
			}
		}
	}
}

fn score_points(
	mut commands: Commands,
	mut score: ResMut<Score>,
	mut rng: ResMut<GameRng>,
	balls: Query<(Entity, &Transform), With<Ball>>,
) {
	let goal_x = ARENA_WIDTH / 2.0 + BALL_SIZE.x;
	for (entity, transform) in &balls {
		let x = transform.translation.x;
		if x > goal_x {
			score.left += 1;
		} else if x < -goal_x {
			score.right += 1;
		} else {
			continue;
		}

		// Reset: despawn the scored ball and serve a fresh one.
		commands.entity(entity).despawn();
		spawn_ball(&mut commands, &mut rng);
	}
}

fn update_scoreboard(score: Res<Score>, mut query: Query<&mut Text, With<ScoreboardText>>) {
	if !score.is_changed() {
		return;
	}
	if let Ok(mut text) = query.get_single_mut() {
		text.sections[0].value = format!("{}   {}", score.left, score.right);
	}
}
