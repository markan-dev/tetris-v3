mod back_to_back;
mod level_multiplier;

pub use back_to_back::*;
pub use level_multiplier::*;

use crate::core::game::score_computer::Points;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ScoredActionConfig {
    pub points: usize,
    pub label: &'static str,
    pub back_to_back: BackToBack,
    pub level_multiplier: LevelMultiplier,
}

impl ScoredActionConfig {
    #[must_use]
    pub const fn new(
        points: usize,
        label: &'static str,
        back_to_back: BackToBack,
        level_multiplier: LevelMultiplier,
    ) -> Self {
        Self {
            points,
            label,
            back_to_back,
            level_multiplier,
        }
    }

    #[must_use]
    pub const fn with_multiplied_points(
        action: Self,
        multiplier: usize,
    ) -> Self {
        Self {
            points: action.points * multiplier,
            ..action
        }
    }

    #[must_use]
    pub fn get_points(&self, level: usize, is_back_to_back: bool) -> Points {
        let mut points = self.points;
        if is_back_to_back {
            if let BackToBack::Apply(applier) = self.back_to_back {
                points = applier(points);
            }
        }
        if let LevelMultiplier::Apply(applier) = self.level_multiplier {
            points = applier(points, level);
        }
        Points::new(self.label, points)
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;

    const LEVEL_APPLIER: fn(usize, usize) -> usize = |p, l| p + l;
    const B2B_APPLIER: fn(usize) -> usize = |p| p + 2;

    #[test]
    fn test_new() {
        let action_config = ScoredActionConfig::new(
            1,
            "label",
            BackToBack::Ignore,
            LevelMultiplier::Ignore,
        );
        let expected_action_config = ScoredActionConfig {
            points: 1,
            label: "label",
            back_to_back: BackToBack::Ignore,
            level_multiplier: LevelMultiplier::Ignore,
        };
        assert_eq!(action_config, expected_action_config);
    }

    #[test]
    fn test_with_multiplied_points() {
        let action_config = ScoredActionConfig::new(
            2,
            "label",
            BackToBack::Ignore,
            LevelMultiplier::Ignore,
        );
        let action_config =
            ScoredActionConfig::with_multiplied_points(action_config, 3);
        let expected_action_config = ScoredActionConfig {
            points: 6,
            ..action_config.clone()
        };
        assert_eq!(action_config, expected_action_config);
    }

    #[test_case(
        &ScoredActionConfig::new(
            4,
            "",
            BackToBack::Ignore,
            LevelMultiplier::Ignore
        ),
        false,
        4;
        "ignore_all"
    )]
    #[test_case(
        &ScoredActionConfig::new(
            4,
            "",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Ignore
        ),
        false,
        4;
        "apply_back_to_back_skip"
    )]
    #[test_case(
        &ScoredActionConfig::new(
            4,
            "",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Ignore
        ),
        true,
        6;
        "apply_back_to_back"
    )]
    #[test_case(
        &ScoredActionConfig::new(
            4,
            "",
            BackToBack::Ignore,
            LevelMultiplier::Apply(LEVEL_APPLIER)
        ),
        false,
        7;
        "apply_level_multiplier"
    )]
    #[test_case(
        &ScoredActionConfig::new(
            4,
            "",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Apply(LEVEL_APPLIER)
        ),
        true,
        9;
        "apply_both"
    )]
    fn test_get_points(
        action_config: &ScoredActionConfig,
        is_back_to_back: bool,
        points: usize,
    ) {
        let level = 3;
        assert_eq!(
            action_config.get_points(level, is_back_to_back),
            Points::new(action_config.label, points)
        );
    }
}
