use std::borrow::Cow;

use super::{Points, ScoreComputer, ScoredAction};
use crate::config::ScoreComputerConfig;
use crate::config::scored_action::{BackToBack, ScoredActionConfig};

pub struct ScoreComputerImpl<'a> {
    config: &'a ScoreComputerConfig,
    line_combo: usize,
    back_to_back_combo: usize,
}

impl<'a> ScoreComputerImpl<'a> {
    #[must_use]
    pub const fn new(config: &'a ScoreComputerConfig) -> Self {
        Self {
            config,
            line_combo: 0,
            back_to_back_combo: 0,
        }
    }

    fn compute_combo(&mut self, lines: Option<usize>) -> usize {
        if let Some(lines) = lines {
            if lines > 0 {
                self.line_combo += 1;
                if self.line_combo > 1 {
                    return self.line_combo;
                }
            } else {
                self.line_combo = 0;
            }
        }
        0
    }

    fn is_back_to_back(
        &mut self,
        actions: &[Cow<'a, ScoredActionConfig>],
    ) -> bool {
        if actions
            .iter()
            .any(|a| matches!(a.back_to_back, BackToBack::Apply(_)))
        {
            self.back_to_back_combo += 1;
            return self.back_to_back_combo > 1;
        } else if actions
            .iter()
            .any(|a| matches!(a.back_to_back, BackToBack::Break))
        {
            self.back_to_back_combo = 0;
        }
        false
    }

    fn create_action_configs(
        &self,
        actions: &[ScoredAction],
        lines: Option<usize>,
    ) -> Vec<Cow<'a, ScoredActionConfig>> {
        actions
            .iter()
            .filter_map(|a| self.get_action_config(a, lines.unwrap_or(0)))
            .collect()
    }

    const fn get_line_clear_action(
        &self,
        lines: usize,
    ) -> Option<Cow<'a, ScoredActionConfig>> {
        Some(Cow::Borrowed(match lines {
            1 => &self.config.single,
            2 => &self.config.double,
            3 => &self.config.triple,
            4 => &self.config.tetris,
            _ => return None,
        }))
    }

    const fn get_mini_t_spin_action(
        &self,
        lines: usize,
    ) -> Option<Cow<'a, ScoredActionConfig>> {
        Some(Cow::Borrowed(match lines {
            0 => &self.config.mini_t_spin,
            1 => &self.config.mini_t_spin_single,
            2 => &self.config.mini_t_spin_double,
            _ => return None,
        }))
    }

    const fn get_t_spin_action(
        &self,
        lines: usize,
    ) -> Option<Cow<'a, ScoredActionConfig>> {
        Some(Cow::Borrowed(match lines {
            0 => &self.config.t_spin,
            1 => &self.config.t_spin_single,
            2 => &self.config.t_spin_double,
            3 => &self.config.t_spin_triple,
            _ => return None,
        }))
    }

    const fn get_perfect_clear_action(
        &self,
        lines: usize,
    ) -> Option<Cow<'a, ScoredActionConfig>> {
        Some(Cow::Borrowed(match lines {
            1 => &self.config.perfect_clear_single,
            2 => &self.config.perfect_clear_double,
            3 => &self.config.perfect_clear_triple,
            4 => &self.config.perfect_clear_tetris,
            _ => return None,
        }))
    }

    const fn get_soft_drop_action(&self) -> Cow<'a, ScoredActionConfig> {
        Cow::Borrowed(&self.config.soft_drop)
    }

    fn get_hard_drop_action(
        &self,
        length: usize,
    ) -> Cow<'a, ScoredActionConfig> {
        Cow::Owned(ScoredActionConfig::with_multiplied_points(
            self.config.hard_drop.clone(),
            length,
        ))
    }

    fn get_action_config(
        &self,
        action: &ScoredAction,
        lines: usize,
    ) -> Option<Cow<'a, ScoredActionConfig>> {
        match *action {
            ScoredAction::LineClear => self.get_line_clear_action(lines),
            ScoredAction::MiniTSpin => self.get_mini_t_spin_action(lines),
            ScoredAction::TSpin => self.get_t_spin_action(lines),
            ScoredAction::SoftDrop => Some(self.get_soft_drop_action()),
            ScoredAction::HardDrop(height) => {
                Some(self.get_hard_drop_action(height))
            }
            ScoredAction::PerfectClear => self.get_perfect_clear_action(lines),
        }
    }
}

fn create_points(
    action_configs: &[Cow<ScoredActionConfig>],
    level: usize,
    is_back_to_back: bool,
) -> Vec<Points> {
    action_configs
        .iter()
        .map(|a| a.get_points(level, is_back_to_back))
        .collect()
}

impl ScoreComputer for ScoreComputerImpl<'_> {
    fn compute_score(
        &mut self,
        actions: &[ScoredAction],
        level: usize,
        lines: Option<usize>,
    ) -> Vec<Points> {
        let combo = self.compute_combo(lines);
        let mut action_configs = self.create_action_configs(actions, lines);
        if combo > 1 {
            action_configs.push(Cow::Owned(
                ScoredActionConfig::with_multiplied_points(
                    self.config.combo.clone(),
                    combo,
                ),
            ));
        }
        let is_back_to_back = self.is_back_to_back(&action_configs);
        if is_back_to_back {
            action_configs.push(Cow::Borrowed(&self.config.back_to_back));
        }
        create_points(&action_configs, level, is_back_to_back)
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;
    use crate::config::scored_action::LevelMultiplier;

    const ALL_ACTIONS: [ScoredAction; 6] = [
        ScoredAction::LineClear,
        ScoredAction::MiniTSpin,
        ScoredAction::TSpin,
        ScoredAction::SoftDrop,
        ScoredAction::HardDrop(2),
        ScoredAction::PerfectClear,
    ];
    const LEVEL_APPLIER: fn(usize, usize) -> usize = |p, _| p + 1;
    const B2B_APPLIER: fn(usize) -> usize = |p| p + 2;
    const CONFIG: ScoreComputerConfig = ScoreComputerConfig {
        single: ScoredActionConfig::new(
            100,
            "single",
            BackToBack::Break,
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        double: ScoredActionConfig::new(
            200,
            "double",
            BackToBack::Break,
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        triple: ScoredActionConfig::new(
            500,
            "triple",
            BackToBack::Break,
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        tetris: ScoredActionConfig::new(
            800,
            "tetris",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        mini_t_spin: ScoredActionConfig::new(
            100,
            "mini_t_spin",
            BackToBack::Ignore,
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        t_spin: ScoredActionConfig::new(
            400,
            "t_spin",
            BackToBack::Ignore,
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        mini_t_spin_single: ScoredActionConfig::new(
            200,
            "mini_t_spin_single",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        t_spin_single: ScoredActionConfig::new(
            800,
            "t_spin_single",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        mini_t_spin_double: ScoredActionConfig::new(
            400,
            "mini_t_spin_double",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        t_spin_double: ScoredActionConfig::new(
            1200,
            "t_spin_double",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        t_spin_triple: ScoredActionConfig::new(
            1600,
            "t_spin_triple",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        soft_drop: ScoredActionConfig::new(
            1,
            "soft_drop",
            BackToBack::Ignore,
            LevelMultiplier::Ignore,
        ),
        hard_drop: ScoredActionConfig::new(
            2,
            "hard_drop",
            BackToBack::Ignore,
            LevelMultiplier::Ignore,
        ),
        perfect_clear_single: ScoredActionConfig::new(
            900,
            "perfect_clear_single",
            BackToBack::Ignore,
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        perfect_clear_double: ScoredActionConfig::new(
            1500,
            "perfect_clear_double",
            BackToBack::Ignore,
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        perfect_clear_triple: ScoredActionConfig::new(
            2300,
            "perfect_clear_triple",
            BackToBack::Ignore,
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        perfect_clear_tetris: ScoredActionConfig::new(
            2800,
            "perfect_clear_tetris",
            BackToBack::Apply(|_| 4000),
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        combo: ScoredActionConfig::new(
            50,
            "combo",
            BackToBack::Ignore,
            LevelMultiplier::Apply(LEVEL_APPLIER),
        ),
        back_to_back: ScoredActionConfig::new(
            0,
            "back_to_back",
            BackToBack::Ignore,
            LevelMultiplier::Ignore,
        ),
    };

    #[test_case(
        None,
        &[
            Points::new("mini_t_spin", 101),
            Points::new("t_spin", 401),
            Points::new("soft_drop", 1),
            Points::new("hard_drop", 4),
        ];
        "no_lines"
    )]
    #[test_case(
        Some(0),
        &[
            Points::new("mini_t_spin", 101),
            Points::new("t_spin", 401),
            Points::new("soft_drop", 1),
            Points::new("hard_drop", 4),
        ];
        "zero_lines"
    )]
    #[test_case(
        Some(1),
        &[
            Points::new("single", 101),
            Points::new("mini_t_spin_single", 201),
            Points::new("t_spin_single", 801),
            Points::new("soft_drop", 1),
            Points::new("hard_drop", 4),
            Points::new("perfect_clear_single", 901),
        ];
        "one_line"
    )]
    #[test_case(
        Some(2),
        &[
            Points::new("double", 201),
            Points::new("mini_t_spin_double", 401),
            Points::new("t_spin_double", 1201),
            Points::new("soft_drop", 1),
            Points::new("hard_drop", 4),
            Points::new("perfect_clear_double", 1501),
        ];
        "two_lines"
    )]
    #[test_case(
        Some(3),
        &[
            Points::new("triple", 501),
            Points::new("t_spin_triple", 1601),
            Points::new("soft_drop", 1),
            Points::new("hard_drop", 4),
            Points::new("perfect_clear_triple", 2301),
        ];
        "three_lines"
    )]
    #[test_case(
        Some(4),
        &[
            Points::new("tetris", 801),
            Points::new("soft_drop", 1),
            Points::new("hard_drop", 4),
            Points::new("perfect_clear_tetris", 2801),
        ];
        "tetris"
    )]
    fn test_compute_score_single_action(
        lines: Option<usize>,
        expected: &[Points],
    ) {
        let level = 2;
        let mut score_computer = ScoreComputerImpl::new(&CONFIG);
        assert_eq!(
            score_computer.compute_score(&ALL_ACTIONS, level, lines),
            expected
        );
    }

    #[test]
    fn test_combo() {
        let mut score_computer = ScoreComputerImpl::new(&CONFIG);
        let level = 1;
        assert_eq!(score_computer.compute_score(&[], level, Some(3)), &[]);
        assert_eq!(score_computer.compute_score(&[], level, None), &[]);
        assert_eq!(
            score_computer.compute_score(&[], level, Some(1)),
            &[Points::new("combo", 101)]
        );
        assert_eq!(score_computer.compute_score(&[], level, Some(0)), &[]);
        assert_eq!(score_computer.compute_score(&[], level, Some(4)), &[]);
        assert_eq!(
            score_computer.compute_score(&[], level, Some(2)),
            &[Points::new("combo", 101)]
        );
    }

    #[test]
    fn test_back_to_back() {
        let mut score_computer = ScoreComputerImpl::new(&CONFIG);
        let level = 1;
        assert_eq!(
            score_computer.compute_score(
                &[ScoredAction::MiniTSpin],
                level,
                None
            ),
            &[Points::new("mini_t_spin", 101)]
        );
        assert_eq!(
            score_computer.compute_score(
                &[ScoredAction::LineClear],
                level,
                Some(2)
            ),
            &[Points::new("double", 201)]
        );
        assert_eq!(
            score_computer.compute_score(
                &[ScoredAction::LineClear],
                level,
                Some(4)
            ),
            &[Points::new("tetris", 801), Points::new("combo", 101)]
        );
        assert_eq!(
            score_computer.compute_score(
                &[ScoredAction::TSpin],
                level,
                Some(1)
            ),
            &[
                Points::new("t_spin_single", 803),
                Points::new("combo", 151),
                Points::new("back_to_back", 0)
            ]
        );
        assert_eq!(
            score_computer.compute_score(
                &[ScoredAction::LineClear],
                level,
                Some(1)
            ),
            &[Points::new("single", 101), Points::new("combo", 201)]
        );
        assert_eq!(score_computer.compute_score(&[], level, None), &[]);
    }
}
