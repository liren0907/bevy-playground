#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use crate::components::*;
    use crate::events::*;
    use crate::plugins::combat::CombatPlugin;
    use crate::plugins::game::GamePlugin;
    use crate::resources::*;

    // === Helper: create a minimal test App ===

    fn setup_test_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(bevy::state::app::StatesPlugin);
        app.init_state::<AppState>();
        app.init_resource::<GameScore>();
        app.init_resource::<WaveState>();
        app.init_resource::<EnemySpawnTimer>();
        app.add_event::<CollisionEvent>();
        app.add_event::<ScoreEvent>();
        app.add_event::<PlayerHitEvent>();
        app.add_event::<ZombieKilledEvent>();
        app.add_event::<SpawnExplosionEvent>();
        app.add_event::<WaveCompleteEvent>();
        app.add_event::<PowerUpCollectedEvent>();
        app
    }

    // =========================================
    // 1. Component 資料結構測試
    // =========================================

    #[test]
    fn test_health_new() {
        let health = Health::new(100.0);
        assert_eq!(health.current, 100.0);
        assert_eq!(health.max, 100.0);
    }

    #[test]
    fn test_health_damage() {
        let mut health = Health::new(50.0);
        health.current -= 20.0;
        assert_eq!(health.current, 30.0);
        assert_eq!(health.max, 50.0); // max unchanged
    }

    #[test]
    fn test_lifetime_timer() {
        let lifetime = Lifetime::from_seconds(2.0);
        assert!(!lifetime.timer.finished());
        assert_eq!(lifetime.timer.duration().as_secs_f32(), 2.0);
    }

    #[test]
    fn test_fire_rate_timer() {
        let fire_rate = FireRate::from_seconds(0.15);
        assert!(!fire_rate.cooldown.finished());
        assert_eq!(fire_rate.cooldown.duration().as_secs_f32(), 0.15);
    }

    #[test]
    fn test_zombie_kinds_are_distinct() {
        assert_ne!(ZombieKind::Walker, ZombieKind::Runner);
        assert_ne!(ZombieKind::Runner, ZombieKind::Spitter);
        assert_ne!(ZombieKind::Walker, ZombieKind::Spitter);
    }

    #[test]
    fn test_powerup_kinds_are_distinct() {
        assert_ne!(PowerUpKind::HealthRestore, PowerUpKind::SpeedBoost);
        assert_ne!(PowerUpKind::SpeedBoost, PowerUpKind::RapidFire);
        assert_ne!(PowerUpKind::HealthRestore, PowerUpKind::RapidFire);
    }

    // =========================================
    // 2. System 邏輯測試（透過 App 執行）
    // =========================================

    /// Test: apply_velocity moves entities based on their Velocity
    #[test]
    fn test_apply_velocity() {
        let mut app = setup_test_app();

        // Register the GamePlugin which contains apply_velocity
        app.add_plugins(GamePlugin);

        // Set state to Playing so systems run
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Playing);
        app.update(); // process state transition

        // Spawn an entity with Transform and Velocity
        let entity = app
            .world_mut()
            .spawn((
                Transform::from_xyz(0.0, 0.0, 0.0),
                Velocity(Vec2::new(100.0, 0.0)),
            ))
            .id();

        // Run a few updates (each update applies velocity * delta_time)
        for _ in 0..10 {
            app.update();
        }

        // The entity should have moved to the right
        let transform = app.world().entity(entity).get::<Transform>().unwrap();
        assert!(
            transform.translation.x > 0.0,
            "Entity should have moved right, but x = {}",
            transform.translation.x
        );
    }

    /// Test: two overlapping entities produce a CollisionEvent
    #[test]
    fn test_collision_detection() {
        let mut app = setup_test_app();

        app.add_plugins(CombatPlugin);

        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Playing);
        app.update();

        // Spawn two entities close together (distance < sum of radii)
        app.world_mut().spawn((
            Transform::from_xyz(0.0, 0.0, 0.0),
            Collider { radius: 20.0 },
        ));
        app.world_mut().spawn((
            Transform::from_xyz(10.0, 0.0, 0.0), // distance = 10, sum of radii = 40
            Collider { radius: 20.0 },
        ));

        app.update();

        // Check that CollisionEvent was emitted
        let collision_events = app.world().resource::<Events<CollisionEvent>>();
        let mut reader = collision_events.get_cursor();
        let count = reader.read(collision_events).count();
        assert!(
            count > 0,
            "Expected at least one CollisionEvent, got {}",
            count
        );
    }

    /// Test: two far-apart entities produce NO CollisionEvent
    #[test]
    fn test_no_collision_when_far_apart() {
        let mut app = setup_test_app();

        app.add_plugins(CombatPlugin);

        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Playing);
        app.update();

        // Spawn two entities far apart (distance > sum of radii)
        app.world_mut().spawn((
            Transform::from_xyz(0.0, 0.0, 0.0),
            Collider { radius: 10.0 },
        ));
        app.world_mut().spawn((
            Transform::from_xyz(100.0, 0.0, 0.0), // distance = 100, sum of radii = 20
            Collider { radius: 10.0 },
        ));

        app.update();

        let collision_events = app.world().resource::<Events<CollisionEvent>>();
        let mut reader = collision_events.get_cursor();
        let count = reader.read(collision_events).count();
        assert_eq!(count, 0, "Expected no CollisionEvent, got {}", count);
    }

    /// Test: ZombieKilledEvent increases score.kills
    #[test]
    fn test_zombie_killed_increases_kills() {
        let mut app = setup_test_app();

        app.add_plugins(CombatPlugin);

        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Playing);
        app.update();

        // Verify initial state
        {
            let score = app.world().resource::<GameScore>();
            assert_eq!(score.kills, 0);
            assert_eq!(score.value, 0);
        }

        // Send a ZombieKilledEvent
        app.world_mut()
            .resource_mut::<Events<ZombieKilledEvent>>()
            .send(ZombieKilledEvent {
                position: Vec2::new(100.0, 200.0),
                score_value: 150,
            });

        app.update();

        // Check that kills increased
        let score = app.world().resource::<GameScore>();
        assert_eq!(score.kills, 1, "Expected 1 kill, got {}", score.kills);
    }

    /// Test: ScoreEvent increases score.value (via UI plugin logic)
    #[test]
    fn test_zombie_killed_triggers_score_event() {
        let mut app = setup_test_app();

        app.add_plugins(CombatPlugin);

        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Playing);
        app.update();

        // Send ZombieKilledEvent
        app.world_mut()
            .resource_mut::<Events<ZombieKilledEvent>>()
            .send(ZombieKilledEvent {
                position: Vec2::ZERO,
                score_value: 200,
            });

        app.update();

        // Check that ScoreEvent was emitted
        let score_events = app.world().resource::<Events<ScoreEvent>>();
        let mut reader = score_events.get_cursor();
        let events: Vec<_> = reader.read(score_events).collect();
        assert!(
            !events.is_empty(),
            "Expected ScoreEvent to be emitted after ZombieKilledEvent"
        );
        assert_eq!(events[0].points, 200);
    }

    /// Test: Lifetime component causes entity to be despawned after time expires
    #[test]
    fn test_lifetime_despawns_entity() {
        let mut app = setup_test_app();

        app.add_plugins(CombatPlugin);

        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Playing);
        app.update();

        // Spawn an entity with a very short lifetime
        let entity = app
            .world_mut()
            .spawn((
                Lifetime::from_seconds(0.001), // nearly instant
                Transform::from_xyz(0.0, 0.0, 0.0),
            ))
            .id();

        // Run several updates to let the timer expire
        for _ in 0..20 {
            app.update();
        }

        // The entity should have been despawned
        assert!(
            app.world().get_entity(entity).is_err(),
            "Entity with expired Lifetime should have been despawned"
        );
    }

    // =========================================
    // 3. Game State 測試
    // =========================================

    /// Test: AppState starts at Menu
    #[test]
    fn test_initial_state_is_menu() {
        let mut app = setup_test_app();
        app.update();

        let state = app.world().resource::<State<AppState>>();
        assert_eq!(*state.get(), AppState::Menu);
    }

    /// Test: GameScore defaults to zero
    #[test]
    fn test_game_score_default() {
        let score = GameScore::default();
        assert_eq!(score.value, 0);
        assert_eq!(score.kills, 0);
    }

    /// Test: WaveState defaults to wave 1
    #[test]
    fn test_wave_state_default() {
        let wave = WaveState::default();
        assert_eq!(wave.number, 1);
        assert_eq!(wave.enemies_remaining, 0);
    }
}
