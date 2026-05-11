use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub enum GameState {
    Started {
        hinted: bool,
        played_before_pause: Option<Duration>,
        start_time: Instant,
    },
    Paused {
        played_before_pause: Duration,
    },
}

impl std::default::Default for GameState {
    fn default() -> Self {
        Self::started(false)
    }
}

impl GameState {
    pub fn started(hinted: bool) -> Self {
        GameState::Started {
            hinted,
            played_before_pause: None,
            start_time: Instant::now(),
        }
    }

    pub fn hinted(&self) -> bool {
        match *self {
            GameState::Started {
                hinted,
                played_before_pause,
                ..
            } => hinted || played_before_pause.is_some(),
            GameState::Paused { .. } => true,
        }
    }

    pub fn get_current_duration(&self) -> Duration {
        match *self {
            GameState::Started {
                played_before_pause,
                start_time,
                ..
            } => played_before_pause.unwrap_or_default() + (Instant::now() - start_time),
            GameState::Paused {
                played_before_pause,
            } => played_before_pause,
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            GameState::Started { .. } => GameState::Paused {
                played_before_pause: self.get_current_duration(),
            },
            GameState::Paused {
                played_before_pause,
            } => GameState::Started {
                hinted: true,
                played_before_pause: Some(played_before_pause),
                start_time: Instant::now(),
            },
        }
    }
}
