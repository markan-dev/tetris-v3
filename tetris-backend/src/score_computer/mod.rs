mod back_to_back;
mod config;
mod level_multiplier;
mod scored_action;

pub use back_to_back::*;
pub use config::*;
pub use level_multiplier::*;
pub use scored_action::*;
use tetris_core::Cow;
use tetris_core::arrayvec::ArrayVec;
use tetris_core::game::computers::score_computer::{
    Points,
    ScoreComputer,
    ScoredAction,
};

#[derive(Debug, Clone)]
pub struct ScoreComputerImpl<
    'a,
    const MAX_SCORED_ACTION_C: usize,
    const MAX_POINTS_C: usize,
> {
    config: &'a ScoreComputerConfig,
    line_combo: u64,
    back_to_back_combo: u64,
}

impl<'a, const MAX_SCORED_ACTION_C: usize, const MAX_POINTS_C: usize>
    ScoreComputerImpl<'a, MAX_SCORED_ACTION_C, MAX_POINTS_C>
{
    #[must_use]
    pub const fn new(config: &'a ScoreComputerConfig) -> Self {
        Self {
            config,
            line_combo: 0,
            back_to_back_combo: 0,
        }
    }

    const fn combo_count(&mut self, lines: Option<usize>) -> u64 {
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

    fn action_configs(
        &self,
        actions: ArrayVec<ScoredAction, MAX_SCORED_ACTION_C>,
        lines: Option<usize>,
        combo_count: u64,
    ) -> ArrayVec<Cow<'a, ScoredActionConfig>, MAX_POINTS_C> {
        let line_count = lines.unwrap_or(0);
        actions
            .into_iter()
            .map(|a| self.action_config(a, line_count))
            .chain([
                self.line_clear_action(line_count),
                self.combo_action(combo_count),
            ])
            .flatten()
            .collect()
    }

    const fn line_clear_action(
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

    const fn mini_t_spin_action(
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

    const fn t_spin_action(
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

    const fn perfect_clear_action(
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

    const fn soft_drop_action(&self) -> Cow<'a, ScoredActionConfig> {
        Cow::Borrowed(&self.config.soft_drop)
    }

    fn combo_action(
        &self,
        combo_count: u64,
    ) -> Option<Cow<'a, ScoredActionConfig>> {
        (combo_count > 1).then_some(Cow::Owned(
            self.config.combo.with_multiplied_points(combo_count),
        ))
    }

    fn hard_drop_action(
        &self,
        distance: u8,
    ) -> Option<Cow<'a, ScoredActionConfig>> {
        (distance > 0).then_some(Cow::Owned(
            self.config
                .hard_drop
                .with_multiplied_points(u64::from(distance)),
        ))
    }

    fn action_config(
        &self,
        action: ScoredAction,
        lines: usize,
    ) -> Option<Cow<'a, ScoredActionConfig>> {
        match action {
            ScoredAction::MiniTSpin => self.mini_t_spin_action(lines),
            ScoredAction::TSpin => self.t_spin_action(lines),
            ScoredAction::SoftDrop => Some(self.soft_drop_action()),
            ScoredAction::HardDrop(distance) => self.hard_drop_action(distance),
            ScoredAction::PerfectClear => self.perfect_clear_action(lines),
        }
    }
}

impl<const MAX_SCORED_ACTION_C: usize, const MAX_POINTS_C: usize>
    ScoreComputer<MAX_SCORED_ACTION_C, MAX_POINTS_C>
    for ScoreComputerImpl<'_, MAX_SCORED_ACTION_C, MAX_POINTS_C>
{
    fn compute(
        &mut self,
        actions: ArrayVec<ScoredAction, MAX_SCORED_ACTION_C>,
        level: u64,
        lines: Option<usize>,
    ) -> ArrayVec<Points, MAX_POINTS_C> {
        let combo_count = self.combo_count(lines);
        let mut action_configs =
            self.action_configs(actions, lines, combo_count);
        let is_back_to_back = self.is_back_to_back(&action_configs);
        if is_back_to_back {
            action_configs.push(Cow::Borrowed(&self.config.back_to_back));
        }
        action_configs
            .iter()
            .map(|a| a.points(level, is_back_to_back))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;
    use tetris_core::game::computers::score_computer::Points;
    use tetris_core::utils;

    use super::*;
    use crate::score_computer::LevelMultiplier;

    const LEVEL_APPLIER: fn(u64, u64) -> u64 = |p, _| p + 1;
    const B2B_APPLIER: fn(u64) -> u64 = |p| p + 2;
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
            Points::new("mini_t_spin_single", 201),
            Points::new("t_spin_single", 801),
            Points::new("soft_drop", 1),
            Points::new("hard_drop", 4),
            Points::new("perfect_clear_single", 901),
            Points::new("single", 101),
        ];
        "one_line"
    )]
    #[test_case(
        Some(2),
        &[
            Points::new("mini_t_spin_double", 401),
            Points::new("t_spin_double", 1201),
            Points::new("soft_drop", 1),
            Points::new("hard_drop", 4),
            Points::new("perfect_clear_double", 1501),
            Points::new("double", 201),
        ];
        "two_lines"
    )]
    #[test_case(
        Some(3),
        &[
            Points::new("t_spin_triple", 1601),
            Points::new("soft_drop", 1),
            Points::new("hard_drop", 4),
            Points::new("perfect_clear_triple", 2301),
            Points::new("triple", 501),
        ];
        "three_lines"
    )]
    #[test_case(
        Some(4),
        &[
            Points::new("soft_drop", 1),
            Points::new("hard_drop", 4),
            Points::new("perfect_clear_tetris", 2801),
            Points::new("tetris", 801),
        ];
        "tetris"
    )]
    fn test_single_action(lines: Option<usize>, expected: &[Points]) {
        let level = 2;
        let actions = ArrayVec::from([
            ScoredAction::MiniTSpin,
            ScoredAction::TSpin,
            ScoredAction::SoftDrop,
            ScoredAction::HardDrop(2),
            ScoredAction::PerfectClear,
        ]);
        let mut score_computer = ScoreComputerImpl::<5, 6>::new(&CONFIG);
        assert_eq!(&score_computer.compute(actions, level, lines), expected);
    }

    #[test]
    fn test_combo() {
        let mut score_computer = ScoreComputerImpl::<4, 2>::new(&CONFIG);
        let level = 1;
        assert_eq!(
            score_computer.compute(ArrayVec::new(), level, Some(3)),
            utils::vec([Points::new("triple", 501)])
        );
        assert_eq!(
            score_computer.compute(ArrayVec::new(), level, None),
            ArrayVec::new()
        );
        assert_eq!(
            score_computer.compute(ArrayVec::new(), level, Some(1)),
            utils::vec([Points::new("single", 101), Points::new("combo", 101)])
        );
        assert_eq!(
            score_computer.compute(ArrayVec::new(), level, Some(0)),
            ArrayVec::new()
        );
        assert_eq!(
            score_computer.compute(ArrayVec::new(), level, Some(4)),
            utils::vec([Points::new("tetris", 801)])
        );
        assert_eq!(
            score_computer.compute(ArrayVec::new(), level, Some(2)),
            utils::vec([Points::new("double", 201), Points::new("combo", 101)])
        );
    }

    #[test]
    fn test_back_to_back() {
        let mut score_computer = ScoreComputerImpl::<4, 4>::new(&CONFIG);
        let level = 1;
        assert_eq!(
            score_computer.compute(
                utils::vec([ScoredAction::MiniTSpin]),
                level,
                None
            ),
            utils::vec([Points::new("mini_t_spin", 101)])
        );
        assert_eq!(
            score_computer.compute(ArrayVec::new(), level, Some(2)),
            utils::vec([Points::new("double", 201)])
        );
        assert_eq!(
            score_computer.compute(ArrayVec::new(), level, Some(4)),
            utils::vec([Points::new("tetris", 801), Points::new("combo", 101)])
        );
        assert_eq!(
            score_computer.compute(
                utils::vec([ScoredAction::TSpin]),
                level,
                Some(1)
            ),
            utils::vec([
                Points::new("t_spin_single", 803),
                Points::new("single", 101),
                Points::new("combo", 151),
                Points::new("back_to_back", 0)
            ])
        );
        assert_eq!(
            score_computer.compute(ArrayVec::new(), level, Some(1)),
            utils::vec([Points::new("single", 101), Points::new("combo", 201)])
        );
        assert_eq!(
            score_computer.compute(ArrayVec::new(), level, None),
            ArrayVec::new()
        );
    }
}
