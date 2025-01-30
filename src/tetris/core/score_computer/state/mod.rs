use super::ScoredAction;

#[derive(Debug, PartialEq, Eq)]
pub struct ScoreComputerState {
    pub back_to_back: bool,
    pub back_to_back_combo: usize,
    pub lines: usize,
    pub line_combo: usize,
}

impl ScoreComputerState {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            back_to_back: false,
            back_to_back_combo: 0,
            lines: 0,
            line_combo: 0,
        }
    }

    pub fn update(&mut self, actions: &[ScoredAction]) {
        self.lines = get_lines_count(actions);
        self.update_back_to_back(actions);
        self.update_combo();
    }

    const fn update_combo(&mut self) {
        if self.lines > 0 {
            self.line_combo += 1;
        }
    }

    fn update_back_to_back(&mut self, actions: &[ScoredAction]) {
        if is_action_back_to_back(actions) {
            self.back_to_back_combo += 1;
            if self.back_to_back_combo > 1 {
                self.back_to_back = true;
            }
        } else {
            self.back_to_back = false;
            if self.lines > 0 {
                self.back_to_back_combo = 0;
            }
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

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::ScoreComputerState;
    use crate::core::score_computer::ScoredAction;

    #[test]
    fn test_new() {
        let expected = ScoreComputerState {
            back_to_back: false,
            back_to_back_combo: 0,
            line_combo: 0,
            lines: 0,
        };
        assert_eq!(ScoreComputerState::new(), expected);
    }

    #[test_case(
        ScoreComputerState::new(),
        &[ScoredAction::SoftDrop],
        ScoreComputerState::new();
        "soft_drop"
    )]
    #[test_case(
        ScoreComputerState::new(),
        &[ScoredAction::HardDrop(20)],
        ScoreComputerState::new();
        "hard_drop"
    )]
    #[test_case(
        ScoreComputerState::new(),
        &[ScoredAction::LineClear(3)],
        ScoreComputerState{
            lines: 3,
            line_combo: 1,
            ..ScoreComputerState::default()
        };
        "line_clear"
    )]
    #[test_case(
        ScoreComputerState::new(),
        &[ScoredAction::TSpin],
        ScoreComputerState{
            back_to_back_combo: 1,
            ..ScoreComputerState::default()
        };
        "t_spin"
    )]
    #[test_case(
        ScoreComputerState::new(),
        &[ScoredAction::MiniTSpin],
        ScoreComputerState{
            back_to_back_combo: 1,
            ..ScoreComputerState::default()
        };
        "mini_t_spin"
    )]
    #[test_case(
        ScoreComputerState::new(),
        &[ScoredAction::PerfectClear],
        ScoreComputerState{
            back_to_back_combo: 1,
            ..ScoreComputerState::default()
        };
        "perfect_clear"
    )]
    #[test_case(
        ScoreComputerState::new(),
        &[ScoredAction::LineClear(4)],
        ScoreComputerState{
            lines: 4,
            line_combo: 1,
            back_to_back_combo: 1,
            ..ScoreComputerState::default()
        };
        "tetris"
    )]
    #[test_case(
        ScoreComputerState{
            back_to_back_combo: 1,
            ..ScoreComputerState::default()
        },
        &[ScoredAction::TSpin],
        ScoreComputerState{
            back_to_back: true,
            back_to_back_combo: 2,
            ..ScoreComputerState::default()
        };
        "back_to_back"
    )]
    #[test_case(
        ScoreComputerState{
            back_to_back: true,
            back_to_back_combo: 2,
            ..ScoreComputerState::default()
        },
        &[ScoredAction::SoftDrop],
        ScoreComputerState{
            back_to_back: false,
            back_to_back_combo: 2,
            ..ScoreComputerState::default()
        };
        "back_to_back_ignored"
    )]
    #[test_case(
        ScoreComputerState{
            back_to_back: true,
            back_to_back_combo: 2,
            ..ScoreComputerState::default()
        },
        &[ScoredAction::LineClear(2)],
        ScoreComputerState{
            lines: 2,
            line_combo: 1,
            back_to_back: false,
            back_to_back_combo: 0,
            ..ScoreComputerState::default()
        };
        "back_to_back_reset"
    )]
    fn test_update(
        mut state: ScoreComputerState,
        actions: &[ScoredAction],
        expected: ScoreComputerState,
    ) {
        state.update(actions);
        assert_eq!(state, expected);
    }
}
