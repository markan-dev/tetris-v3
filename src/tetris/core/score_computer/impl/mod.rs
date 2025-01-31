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
    const fn get_line_clear_points(&self, count: usize) -> Points<PointsLabel> {
        Points::new(PointsLabel::LineClear(count), match count {
            1 => self.score_table.line_clears.single,
            2 => self.score_table.line_clears.double,
            3 => self.score_table.line_clears.triple,
            4 => self.score_table.line_clears.tetris,
            _ => 0,
        })
    }

    #[must_use]
    const fn get_mini_t_spin_points(&self) -> Points<PointsLabel> {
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
    const fn get_t_spin_points(&self) -> Points<PointsLabel> {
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
    const fn get_soft_drop_points(&self) -> Points<PointsLabel> {
        Points::new(PointsLabel::SoftDrop, self.score_table.drops.soft)
    }

    #[must_use]
    const fn get_hard_drop_points(
        &self,
        distance: usize,
    ) -> Points<PointsLabel> {
        Points::new(
            PointsLabel::HardDrop(distance),
            self.score_table.drops.hard * distance,
        )
    }

    #[must_use]
    const fn get_perfect_clear_points(&self) -> Points<PointsLabel> {
        Points::new(
            PointsLabel::PerfectClear(self.state.lines),
            match self.state.lines {
                1 => self.score_table.perfect_clear.single,
                2 => self.score_table.perfect_clear.double,
                3 => self.score_table.perfect_clear.triple,
                4 => self.get_perfect_clear_tetris_points(),
                _ => 0,
            },
        )
    }

    const fn get_perfect_clear_tetris_points(&self) -> usize {
        if self.state.back_to_back {
            self.score_table.perfect_clear.back_to_back_tetris
        } else {
            self.score_table.perfect_clear.tetris
        }
    }

    const fn get_action_points(
        &self,
        action: &ScoredAction,
    ) -> Points<PointsLabel> {
        match *action {
            ScoredAction::LineClear(count) => self.get_line_clear_points(count),
            ScoredAction::MiniTSpin => self.get_mini_t_spin_points(),
            ScoredAction::TSpin => self.get_t_spin_points(),
            ScoredAction::SoftDrop => self.get_soft_drop_points(),
            ScoredAction::HardDrop(dist) => self.get_hard_drop_points(dist),
            ScoredAction::PerfectClear => self.get_perfect_clear_points(),
        }
    }

    fn get_points(&self, actions: &[ScoredAction]) -> Vec<Points<PointsLabel>> {
        actions.iter().map(|a| self.get_action_points(a)).collect()
    }

    const fn compute_score_for_combo(&self) -> Points<PointsLabel> {
        Points::new(
            PointsLabel::Combo(self.state.line_combo),
            self.score_table.combo * self.state.line_combo,
        )
    }

    fn apply_back_to_back(&self, points: &mut [Points<PointsLabel>]) {
        for Points { label, points } in points {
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

    fn handle_combo(&self, points: &mut Vec<Points<PointsLabel>>) {
        if self.state.line_combo > 1 && self.state.lines > 0 {
            points.push(self.compute_score_for_combo());
        }
    }

    fn handle_back_to_back(&self, points: &mut Vec<Points<PointsLabel>>) {
        if self.state.back_to_back {
            self.apply_back_to_back(points);
            points.push(Points::new(PointsLabel::BackToBack, 0));
        }
    }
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
const fn should_multiply_by_level(label: PointsLabel) -> bool {
    !matches!(label, PointsLabel::HardDrop(_) | PointsLabel::SoftDrop)
}

fn multiply_by_level(points: &mut [Points<PointsLabel>], level: usize) {
    for Points { label, points } in points.iter_mut() {
        if should_multiply_by_level(*label) {
            *points *= level;
        }
    }
}

impl ScoreComputer for ScoreComputerImpl<'_> {
    type PointsLabel = PointsLabel;

    fn compute_score(
        &mut self,
        actions: &[ScoredAction],
        level: usize,
    ) -> Vec<Points<Self::PointsLabel>> {
        self.state.update(actions);
        let mut points = self.get_points(actions);
        self.handle_back_to_back(&mut points);
        self.handle_combo(&mut points);
        multiply_by_level(&mut points, level);
        points
    }

    fn reset_combo(&mut self) {
        self.state.line_combo = 0;
    }
}

#[cfg(test)]
mod tests {
    use std::usize;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::ScoreComputerImpl;
    use crate::config::ScoreComputerConfig;
    use crate::core::score_computer::{
        DropsScoreTable, LineClearsScoreTable, MiniTSpinsScoreTable,
        PerfectClearScoreTable, Points, PointsLabel, ScoreComputer, ScoreTable,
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

    #[test_case(
        [ScoredAction::LineClear(1)],
        vec![Points::new(PointsLabel::LineClear(1), 200)];
        "line_clear_single"
    )]
    #[test_case(
        [ScoredAction::LineClear(2)],
        vec![Points::new(PointsLabel::LineClear(2), 600)];
        "line_clear_double"
    )]
    #[test_case(
        [ScoredAction::LineClear(3)],
        vec![Points::new(PointsLabel::LineClear(3), 1000)];
        "line_clear_triple"
    )]
    #[test_case(
        [ScoredAction::LineClear(4)],
        vec![Points::new(PointsLabel::LineClear(4), 1600)];
        "line_clear_tetris"
    )]
    #[test_case(
        [ScoredAction::MiniTSpin],
        vec![Points::new(PointsLabel::MiniTSpin(0), 200)];
        "mini_t_spin_no_lines"
    )]
    #[test_case(
        [ScoredAction::LineClear(1), ScoredAction::MiniTSpin],
        vec![
            Points::new(PointsLabel::LineClear(1), 200),
            Points::new(PointsLabel::MiniTSpin(1), 400),
        ];
        "mini_t_spin_single"
    )]
    #[test_case(
        [ScoredAction::LineClear(2), ScoredAction::MiniTSpin],
        vec![
            Points::new(PointsLabel::LineClear(2), 600),
            Points::new(PointsLabel::MiniTSpin(2), 800),
        ];
        "mini_t_spin_double"
    )]
    #[test_case(
        [ScoredAction::TSpin],
        vec![Points::new(PointsLabel::TSpin(0), 800)];
        "t_spin_no_lines"
    )]
    #[test_case(
        [ScoredAction::LineClear(1), ScoredAction::TSpin],
        vec![
            Points::new(PointsLabel::LineClear(1), 200),
            Points::new(PointsLabel::TSpin(1), 1600),
        ];
        "t_spin_single"
    )]
    #[test_case(
        [ScoredAction::LineClear(2), ScoredAction::TSpin],
        vec![
            Points::new(PointsLabel::LineClear(2), 600),
            Points::new(PointsLabel::TSpin(2), 2400),
        ];
        "t_spin_double"
    )]
    #[test_case(
        [ScoredAction::LineClear(3), ScoredAction::TSpin],
        vec![
            Points::new(PointsLabel::LineClear(3), 1000),
            Points::new(PointsLabel::TSpin(3), 3200),
        ];
        "t_spin_triple"
    )]
    #[test_case(
        [ScoredAction::SoftDrop],
        vec![Points::new(PointsLabel::SoftDrop, 1)];
        "soft_drop"
    )]
    #[test_case(
        [ScoredAction::HardDrop(8)],
        vec![Points::new(PointsLabel::HardDrop(8), 16)];
        "hard_drop"
    )]
    #[test_case(
        [ScoredAction::LineClear(1), ScoredAction::PerfectClear],
        vec![
            Points::new(PointsLabel::LineClear(1), 200),
            Points::new(PointsLabel::PerfectClear(1), 1600),
        ];
        "perfect_clear_single"
    )]
    #[test_case(
        [ScoredAction::LineClear(2), ScoredAction::PerfectClear],
        vec![
            Points::new(PointsLabel::LineClear(2), 600),
            Points::new(PointsLabel::PerfectClear(2), 2400),
        ];
        "perfect_clear_double"
    )]
    #[test_case(
        [ScoredAction::LineClear(3), ScoredAction::PerfectClear],
        vec![
            Points::new(PointsLabel::LineClear(3), 1000),
            Points::new(PointsLabel::PerfectClear(3), 3600),
        ];
        "perfect_clear_triple"
    )]
    #[test_case(
        [ScoredAction::LineClear(4), ScoredAction::PerfectClear],
        vec![
            Points::new(PointsLabel::LineClear(4), 1600),
            Points::new(PointsLabel::PerfectClear(4), 4000),
        ];
        "perfect_clear_tetris"
    )]
    fn test_compute_score_single_action<const N: usize>(
        actions: [ScoredAction; N],
        expected: Vec<Points<PointsLabel>>,
    ) {
        let mut score_computer = ScoreComputerImpl::new(&CONFIG);
        assert_eq!(score_computer.compute_score(&actions, 2), expected);
    }

    #[test_case(
        [
            &[ScoredAction::LineClear(2)],
            &[ScoredAction::LineClear(1)],
            &[ScoredAction::SoftDrop],
            &[ScoredAction::HardDrop(3)],
            &[ScoredAction::LineClear(4)],
            &[ScoredAction::LineClear(3)],
        ],
        [5],
        [
            vec![Points::new(PointsLabel::LineClear(2), 600)],
            vec![
                Points::new(PointsLabel::LineClear(1), 200),
                Points::new(PointsLabel::Combo(2), 200),
                ],
            vec![Points::new(PointsLabel::SoftDrop, 1)],
            vec![Points::new(PointsLabel::HardDrop(3), 6)],
            vec![
                Points::new(PointsLabel::LineClear(4), 1600),
                Points::new(PointsLabel::Combo(3), 300),
            ],
            vec![Points::new(PointsLabel::LineClear(3), 1000)],
        ];
        "combo"
    )]
    #[test_case(
        [
            &[ScoredAction::MiniTSpin],
            &[ScoredAction::LineClear(4)],
            &[ScoredAction::LineClear(4), ScoredAction::PerfectClear],
            &[ScoredAction::SoftDrop],
            &[ScoredAction::HardDrop(10)],
            &[ScoredAction::LineClear(3), ScoredAction::TSpin],
            &[ScoredAction::LineClear(2)],
        ],
        [2, 4, 6],
        [
            vec![Points::new(PointsLabel::MiniTSpin(0), 200)],
            vec![
                Points::new(PointsLabel::LineClear(4), 2400),
                Points::new(PointsLabel::BackToBack, 0),
            ],
            vec![
                Points::new(PointsLabel::LineClear(4), 2400),
                Points::new(PointsLabel::PerfectClear(4), 6400),
                Points::new(PointsLabel::BackToBack, 0),
            ],
            vec![Points::new(PointsLabel::SoftDrop, 1)],
            vec![Points::new(PointsLabel::HardDrop(10), 20)],
            vec![
                Points::new(PointsLabel::LineClear(3), 1000),
                Points::new(PointsLabel::TSpin(3), 4800),
                Points::new(PointsLabel::BackToBack, 0),
            ],
            vec![Points::new(PointsLabel::LineClear(2), 600)],
        ];
        "back_to_back"
    )]
    fn test_compute_score_multiple_actions<const N: usize, const M: usize>(
        actions_list: [&[ScoredAction]; N],
        reset_combo_at: [usize; M],
        expected: [Vec<Points<PointsLabel>>; N],
    ) {
        let mut score_computer = ScoreComputerImpl::new(&CONFIG);
        let mut actual = Vec::new();
        for (i, actions) in actions_list.iter().enumerate() {
            if reset_combo_at.contains(&i) {
                score_computer.reset_combo();
            }
            actual.push(score_computer.compute_score(actions, 2));
        }
        assert_eq!(actual, expected);
    }
}
