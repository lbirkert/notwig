/// Semantic engine action for one command or committed edit transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EngineEffect {
    /// No engine publication is needed.
    #[default]
    None,
    /// Publish schedule, track state, parameters, and automation.
    Sync,
    /// Publish the final transport state.
    Transport { all_notes_off: bool },
    /// Publish only the metronome state.
    Metronome,
    /// Rebuild the plan and prepared runtime.
    Structural,
}

impl EngineEffect {
    /// Combines two command effects into one transaction effect.
    #[must_use]
    pub fn combine(self, other: Self) -> Self {
        match (self, other) {
            (Self::Structural, _) | (_, Self::Structural) => Self::Structural,
            (
                Self::Transport {
                    all_notes_off: left,
                },
                Self::Transport {
                    all_notes_off: right,
                },
            ) => Self::Transport {
                all_notes_off: left || right,
            },
            (Self::Transport { all_notes_off }, _) | (_, Self::Transport { all_notes_off }) => {
                Self::Transport { all_notes_off }
            }
            (Self::Sync, _) | (_, Self::Sync) => Self::Sync,
            (Self::Metronome, _) | (_, Self::Metronome) => Self::Metronome,
            (Self::None, Self::None) => Self::None,
        }
    }
}
