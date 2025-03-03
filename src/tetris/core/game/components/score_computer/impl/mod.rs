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

    fn compute_line_combo(&mut self, lines: Option<usize>) -> usize {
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

    fn is_back_to_back(&mut self, actions: &[Cow<ScoredActionConfig>]) -> bool {
        if actions
            .iter()
            .any(|a| matches!(a.b2b, BackToBack::Apply(_)))
        {
            self.back_to_back_combo += 1;
            return self.back_to_back_combo > 1;
        } else if actions.iter().any(|a| matches!(a.b2b, BackToBack::Break)) {
            self.back_to_back_combo = 0;
        }
        false
    }

    fn create_scored_actions(
        &self,
        actions: &[ScoredAction],
        lines: usize,
    ) -> Vec<Cow<'a, ScoredActionConfig>> {
        actions
            .iter()
            .filter_map(|a| self.get_action(a, lines))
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
            &self.config.hard_drop,
            length,
        ))
    }

    fn get_action(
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

impl ScoreComputer for ScoreComputerImpl<'_> {
    fn compute_score(
        &mut self,
        actions: &[ScoredAction],
        level: usize,
        lines: Option<usize>,
    ) -> Vec<Points> {
        let line_combo = self.compute_line_combo(lines);
        let mut scored_actions =
            self.create_scored_actions(actions, lines.unwrap_or(0));
        if line_combo > 1 {
            scored_actions.push(Cow::Owned(
                ScoredActionConfig::with_multiplied_points(
                    &self.config.combo,
                    line_combo,
                ),
            ));
        }
        let is_back_to_back = self.is_back_to_back(&scored_actions);
        if is_back_to_back {
            scored_actions.push(Cow::Borrowed(&self.config.back_to_back));
        }
        scored_actions
            .iter()
            .map(|a| a.get_points(level, is_back_to_back))
            .collect()
    }
}
