use bevy::prelude::*;

use crate::components::*;
use crate::events::*;
use crate::resources::*;

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Menu), setup_menu)
            .add_systems(OnExit(AppState::Menu), cleanup::<MenuRoot>)
            .add_systems(OnEnter(AppState::Playing), setup_hud)
            .add_systems(OnExit(AppState::Playing), cleanup::<HudRoot>)
            .add_systems(OnEnter(AppState::GameOver), setup_game_over)
            .add_systems(OnExit(AppState::GameOver), cleanup::<GameOverRoot>)
            .add_systems(
                Update,
                menu_input.run_if(in_state(AppState::Menu)),
            )
            .add_systems(
                Update,
                (update_score_display, update_health_display, update_wave_display)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                Update,
                game_over_input.run_if(in_state(AppState::GameOver)),
            )
            .add_systems(
                Update,
                apply_power_up.run_if(in_state(AppState::Playing)),
            );
    }
}

// === Marker components for UI cleanup ===
#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct HudRoot;

#[derive(Component)]
struct GameOverRoot;

#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct KillsText;

#[derive(Component)]
struct HealthBar;

#[derive(Component)]
struct WaveText;

// === Menu ===

fn setup_menu(mut commands: Commands) {
    commands
        .spawn((
            MenuRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(20.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.05, 0.0, 0.95)),
        ))
        .with_children(|parent| {
            // Title
            parent.spawn((
                Text::new("ZOMBIE SURVIVOR"),
                TextFont {
                    font_size: 60.0,
                    ..default()
                },
                TextColor(Color::srgb(0.3, 0.9, 0.2)),
            ));

            // Subtitle
            parent.spawn((
                Text::new("A Bevy ECS Showcase"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::srgb(0.6, 0.6, 0.8)),
            ));

            // Instructions
            parent.spawn((
                Text::new("Press SPACE or ENTER to start"),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.8, 0.8)),
            ));

            // Controls
            parent.spawn((
                Text::new("WASD / Arrows: Move  |  Mouse / Space: Shoot toward cursor"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.5, 0.5, 0.6)),
            ));
        });
}

fn menu_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
    mut score: ResMut<GameScore>,
    mut wave: ResMut<WaveState>,
    mut spawn_timer: ResMut<EnemySpawnTimer>,
) {
    if keyboard.just_pressed(KeyCode::Space) || keyboard.just_pressed(KeyCode::Enter) {
        // Reset game state
        score.value = 0;
        score.kills = 0;
        *wave = WaveState::default();
        *spawn_timer = EnemySpawnTimer::default();
        next_state.set(AppState::Playing);
    }
}

// === HUD ===

fn setup_hud(mut commands: Commands) {
    commands
        .spawn((
            HudRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(16.0)),
                row_gap: Val::Px(8.0),
                ..default()
            },
        ))
        .with_children(|parent| {
            // Top row: Score, Kills, and Wave
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        ScoreText,
                        Text::new("Score: 0"),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));

                    row.spawn((
                        KillsText,
                        Text::new("Kills: 0"),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.4, 0.4)),
                    ));

                    row.spawn((
                        WaveText,
                        Text::new("Wave: 1"),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.8, 0.2)),
                    ));
                });

            // Health bar background
            parent
                .spawn((
                    Node {
                        width: Val::Px(200.0),
                        height: Val::Px(16.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.3, 0.0, 0.0)),
                ))
                .with_children(|bg| {
                    bg.spawn((
                        HealthBar,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.0, 0.8, 0.0)),
                    ));
                });
        });
}

fn update_score_display(
    mut ev_score: EventReader<ScoreEvent>,
    mut score: ResMut<GameScore>,
    mut score_query: Query<&mut Text, (With<ScoreText>, Without<KillsText>)>,
    mut kills_query: Query<&mut Text, (With<KillsText>, Without<ScoreText>)>,
) {
    for event in ev_score.read() {
        score.value += event.points;
    }

    if let Ok(mut text) = score_query.get_single_mut() {
        **text = format!("Score: {}", score.value);
    }
    if let Ok(mut text) = kills_query.get_single_mut() {
        **text = format!("Kills: {}", score.kills);
    }
}

fn update_health_display(
    player: Query<&Health, (With<Player>, Changed<Health>)>,
    mut health_bar: Query<&mut Node, With<HealthBar>>,
) {
    let Ok(health) = player.get_single() else {
        return;
    };
    let Ok(mut node) = health_bar.get_single_mut() else {
        return;
    };

    let pct = (health.current / health.max * 100.0).clamp(0.0, 100.0);
    node.width = Val::Percent(pct);
}

fn update_wave_display(
    wave: Res<WaveState>,
    mut query: Query<&mut Text, With<WaveText>>,
) {
    if !wave.is_changed() {
        return;
    }
    if let Ok(mut text) = query.get_single_mut() {
        **text = format!("Wave: {}", wave.number);
    }
}

// === Game Over ===

fn setup_game_over(mut commands: Commands, score: Res<GameScore>) {
    commands
        .spawn((
            GameOverRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(20.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.0, 0.0, 0.9)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("GAME OVER"),
                TextFont {
                    font_size: 60.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.2, 0.2)),
            ));

            parent.spawn((
                Text::new(format!("Final Score: {}", score.value)),
                TextFont {
                    font_size: 32.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            parent.spawn((
                Text::new(format!("Zombies Killed: {}", score.kills)),
                TextFont {
                    font_size: 28.0,
                    ..default()
                },
                TextColor(Color::srgb(0.3, 0.9, 0.2)),
            ));

            parent.spawn((
                Text::new("Press SPACE or ENTER to return to menu"),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.8, 0.8)),
            ));
        });
}

fn game_over_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
    mut commands: Commands,
    all_game_entities: Query<
        Entity,
        Or<(With<Player>, With<Enemy>, With<Projectile>, With<PowerUp>)>,
    >,
) {
    if keyboard.just_pressed(KeyCode::Space) || keyboard.just_pressed(KeyCode::Enter) {
        for entity in &all_game_entities {
            commands.entity(entity).despawn_recursive();
        }
        next_state.set(AppState::Menu);
    }
}

// === Power-up application ===

fn apply_power_up(
    mut ev_power: EventReader<PowerUpCollectedEvent>,
    mut player: Query<(&mut Health, &mut MovementSpeed, &mut FireRate), With<Player>>,
) {
    let Ok((mut health, mut speed, mut fire_rate)) = player.get_single_mut() else {
        return;
    };

    for event in ev_power.read() {
        match event.kind {
            PowerUpKind::HealthRestore => {
                health.current = (health.current + 25.0).min(health.max);
            }
            PowerUpKind::SpeedBoost => {
                speed.0 *= 1.2;
            }
            PowerUpKind::RapidFire => {
                let current = fire_rate.cooldown.duration().as_secs_f32();
                fire_rate
                    .cooldown
                    .set_duration(std::time::Duration::from_secs_f32(
                        (current * 0.7).max(0.05),
                    ));
            }
        }
    }
}

/// Generic cleanup system — despawns all entities with the given component
fn cleanup<T: Component>(mut commands: Commands, query: Query<Entity, With<T>>) {
    for entity in &query {
        commands.entity(entity).despawn_recursive();
    }
}
