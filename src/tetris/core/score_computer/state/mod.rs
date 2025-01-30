use super::ScoredAction;

pub struct ScoreComputerState {
    pub back_to_back: usize,
    pub lines: usize,
    pub combo: usize,
    pub level: usize,
}

impl ScoreComputerState {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            back_to_back: 0,
            lines: 0,
            combo: 0,
            level: 0,
        }
    }

    pub fn update(&mut self, actions: &[ScoredAction], level: usize) {
        self.lines = get_lines_count(actions);
        self.update_back_to_back(actions);
        self.update_combo();
        self.level = level;
    }

    #[must_use]
    pub const fn is_back_to_back(&self) -> bool {
        self.back_to_back > 1
    }

    const fn update_combo(&mut self) {
        if self.lines > 0 {
            self.combo += 1;
        }
    }

    fn update_back_to_back(&mut self, actions: &[ScoredAction]) {
        if is_action_back_to_back(actions) {
            self.back_to_back += 1;
        } else if self.lines > 0 {
            self.back_to_back = 0;
        }
    }
}

impl Default for ScoreComputerState {
    fn default() -> Self {
        Self::new()
    }
}

fn get_lines_count(actions: &[ScoredAction]) -> usize {
    actions
        .iter()
        .find_map(|a| match a {
            ScoredAction::LineClear(count) => Some(*count),
            _ => None,
        })
        .unwrap_or(0)
}

fn is_action_back_to_back(actions: &[ScoredAction]) -> bool {
    actions.iter().any(|a| {
        matches!(
            *a,
            ScoredAction::LineClear(4)
                | ScoredAction::TSpin
                | ScoredAction::MiniTSpin
                | ScoredAction::PerfectClear
        )
    })
}
