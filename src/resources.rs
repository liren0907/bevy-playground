use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct GameScore {
    pub value: u32,
    pub kills: u32,
}

#[derive(Resource)]
pub struct WaveState {
    pub number: u32,
    pub enemies_remaining: u32,
}

impl Default for WaveState {
    fn default() -> Self {
        Self {
            number: 1,
            enemies_remaining: 0,
        }
    }
}

#[derive(Resource)]
pub struct EnemySpawnTimer(pub Timer);

impl Default for EnemySpawnTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(2.0, TimerMode::Repeating))
    }
}

#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Menu,
    Playing,
    GameOver,
}
