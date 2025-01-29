use super::score_table::ScoreTable;
use super::{
    Points, PointsLabel, ScoreComputer, ScoreComputerState, ScoredAction,
};
use crate::config::ScoreComputerConfig;

pub struct ScoreComputerImpl<'a> {
    score_table: &'a ScoreTable,
    state: ScoreComputerState,
}

impl<'a> ScoreComputerImpl<'a> {
    #[must_use]
    pub const fn new(config: &'a ScoreComputerConfig) -> Self {
        Self {
            score_table: &config.score_table,
            state: ScoreComputerState::new(),
        }
    }

    #[must_use]
    const fn get_line_clear_points(&self, count: usize) -> Points {
        Points::new(PointsLabel::LineClear(count), match count {
            1 => self.score_table.line_clears.single,
            2 => self.score_table.line_clears.double,
            3 => self.score_table.line_clears.triple,
            4 => self.score_table.line_clears.tetris,
            _ => 0,
        })
    }

    #[must_use]
    const fn get_mini_t_spin_points(&self) -> Points {
        Points::new(
            PointsLabel::MiniTSpin(self.state.lines),
            match self.state.lines {
                0 => self.score_table.mini_t_spins.no_lines,
                1 => self.score_table.mini_t_spins.single,
                2 => self.score_table.mini_t_spins.double,
                _ => 0,
            },
        )
    }

    #[must_use]
    const fn get_t_spin_points(&self) -> Points {
        Points::new(
            PointsLabel::TSpin(self.state.lines),
            match self.state.lines {
                0 => self.score_table.t_spins.no_lines,
                1 => self.score_table.t_spins.single,
                2 => self.score_table.t_spins.double,
                3 => self.score_table.t_spins.triple,
                _ => 0,
            },
        )
    }

    #[must_use]
    const fn get_soft_drop_points(&self) -> Points {
        Points::new(PointsLabel::SoftDrop, self.score_table.drops.soft)
    }

    #[must_use]
    const fn get_hard_drop_points(&self, distance: usize) -> Points {
        Points::new(
            PointsLabel::HardDrop(distance),
            self.score_table.drops.hard * distance,
        )
    }

    #[must_use]
    const fn get_perfect_clear_points(&self) -> Points {
        Points::new(
            PointsLabel::PerfectClear(self.state.lines),
            match self.state.lines {
                1 => self.score_table.perfect_clear.single,
                2 => self.score_table.perfect_clear.double,
                3 => self.score_table.perfect_clear.triple,
                4 => {
                    if self.state.is_back_to_back() {
                        self.score_table.perfect_clear.back_to_back_tetris
                    } else {
                        self.score_table.perfect_clear.tetris
                    }
                }
                _ => 0,
            },
        )
    }

    const fn get_action_points(&self, action: &ScoredAction) -> Points {
        match *action {
            ScoredAction::LineClear(count) => self.get_line_clear_points(count),
            ScoredAction::MiniTSpin => self.get_mini_t_spin_points(),
            ScoredAction::TSpin => self.get_t_spin_points(),
            ScoredAction::SoftDrop => self.get_soft_drop_points(),
            ScoredAction::HardDrop(dist) => self.get_hard_drop_points(dist),
            ScoredAction::PerfectClear => self.get_perfect_clear_points(),
        }
    }

    fn get_points(&self, actions: &[ScoredAction]) -> Vec<Points> {
        actions.iter().map(|a| self.get_action_points(a)).collect()
    }

    const fn compute_score_for_combo(&self) -> Points {
        Points::new(
            PointsLabel::Combo(self.state.combo),
            self.score_table.combo * self.state.combo,
        )
    }

    fn apply_back_to_back(&self, points: &mut [Points]) {
        for Points { label, points } in points.iter_mut() {
            #[allow(clippy::cast_possible_truncation)]
            #[allow(clippy::cast_precision_loss)]
            #[allow(clippy::cast_sign_loss)]
            if should_multiply_by_back_to_back(*label) {
                *points = (*points as f64
                    * self.score_table.back_to_back_multiplier)
                    as usize;
            }
        }
    }

    fn multiply_by_level(&self, points: &mut [Points]) {
        for Points { label, points } in points.iter_mut() {
            if should_multiply_by_level(*label) {
                *points *= self.state.level;
            }
        }
    }

    fn handle_combo(&self, points: &mut Vec<Points>) {
        if self.state.combo > 1 {
            points.push(self.compute_score_for_combo());
        };
    }

    fn handle_back_to_back(&self, points: &mut Vec<Points>) {
        if self.state.is_back_to_back() {
            self.apply_back_to_back(points);
            points.push(Points::new(PointsLabel::BackToBack, 0));
        };
    }
}

const fn should_multiply_by_level(label: PointsLabel) -> bool {
    !matches!(label, PointsLabel::HardDrop(_) | PointsLabel::SoftDrop)
}

const fn should_multiply_by_back_to_back(label: PointsLabel) -> bool {
    matches!(
        label,
        PointsLabel::LineClear(4)
            | PointsLabel::MiniTSpin(_)
            | PointsLabel::TSpin(_)
            | PointsLabel::PerfectClear(1..=3)
    )
}

impl ScoreComputer for ScoreComputerImpl<'_> {
    fn compute_score(
        &mut self,
        actions: &[ScoredAction],
        level: usize,
    ) -> Vec<Points> {
        self.state.update(actions, level);
        let mut points = self.get_points(actions);
        self.handle_back_to_back(&mut points);
        self.handle_combo(&mut points);
        self.multiply_by_level(&mut points);
        points
    }

    fn reset_combo(&mut self) {
        self.state.combo = 0;
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::ScoreComputerImpl;
    use crate::config::ScoreComputerConfig;
    use crate::core::score_computer::{
        DropsScoreTable, LineClearsScoreTable, MiniTSpinsScoreTable,
        PerfectClearScoreTable, Points, ScoreComputer, ScoreTable,
        ScoredAction, TSpinsScoreTable,
    };

    const CONFIG: ScoreComputerConfig = ScoreComputerConfig {
        score_table: ScoreTable {
            line_clears: LineClearsScoreTable {
                single: 100,
                double: 300,
                triple: 500,
                tetris: 800,
            },
            t_spins: TSpinsScoreTable {
                no_lines: 400,
                single: 800,
                double: 1200,
                triple: 1600,
            },
            mini_t_spins: MiniTSpinsScoreTable {
                no_lines: 100,
                single: 200,
                double: 400,
            },
            drops: DropsScoreTable { soft: 1, hard: 2 },
            perfect_clear: PerfectClearScoreTable {
                single: 800,
                double: 1200,
                triple: 1800,
                tetris: 2000,
                back_to_back_tetris: 3200,
            },
            combo: 50,
            back_to_back_multiplier: 1.5,
        },
    };

    #[test_case([], 1, vec![])]
    fn test_compute_score<const N: usize>(
        actions: [ScoredAction; N],
        level: usize,
        expected: Vec<Points>,
    ) {
        let mut score_computer = ScoreComputerImpl::new(&CONFIG);
        assert_eq!(score_computer.compute_score(&actions, level), expected);
    }
}
