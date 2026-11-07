use crate::backend::score_computer::{BackToBack, LevelMultiplier};
use crate::computer::score_computer::Points;

#[derive(Debug, Clone)]
pub struct ScoredActionConfig {
    pub points: u64,
    pub label: &'static [u8],
    pub back_to_back: BackToBack,
    pub level_multiplier: LevelMultiplier,
}

impl ScoredActionConfig {
    #[must_use]
    pub const fn new(
        points: u64,
        label: &'static [u8],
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
    pub fn with_multiplied_points(&self, multiplier: u64) -> Self {
        Self {
            points: self.points * multiplier,
            ..self.clone()
        }
    }

    #[must_use]
    pub fn points(&self, level: u64, is_back_to_back: bool) -> Points {
        let mut points = self.points;
        if is_back_to_back && let BackToBack::Apply(applier) = self.back_to_back
        {
            points = applier(points);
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

    fn level_applier(points: u64, level: u64) -> u64 {
        points + level
    }

    fn b2b_applier(points: u64) -> u64 {
        points + 2
    }

    #[test]
    fn test_new() {
        let config = ScoredActionConfig::new(
            1,
            b"label",
            BackToBack::Ignore,
            LevelMultiplier::Ignore,
        );

        assert_eq!(config.points, 1);
        assert_eq!(config.label, b"label");
    }

    #[test]
    fn test_with_multiplied_points() {
        let action_config = ScoredActionConfig::new(
            2,
            b"label",
            BackToBack::Ignore,
            LevelMultiplier::Ignore,
        );
        let config = action_config.with_multiplied_points(3);
        let expected_points = 6;
        assert_eq!(config.points, expected_points);
    }

    #[test_case(
        &ScoredActionConfig::new(
            4,
            b"",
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
            b"",
            BackToBack::Apply(b2b_applier),
            LevelMultiplier::Ignore
        ),
        false,
        4;
        "skip_back_to_back"
    )]
    #[test_case(
        &ScoredActionConfig::new(
            4,
            b"",
            BackToBack::Apply(b2b_applier),
            LevelMultiplier::Ignore
        ),
        true,
        6;
        "apply_back_to_back"
    )]
    #[test_case(
        &ScoredActionConfig::new(
            4,
            b"",
            BackToBack::Ignore,
            LevelMultiplier::Apply(level_applier)
        ),
        false,
        7;
        "apply_level_multiplier"
    )]
    #[test_case(
        &ScoredActionConfig::new(
            4,
            b"",
            BackToBack::Apply(b2b_applier),
            LevelMultiplier::Apply(level_applier)
        ),
        true,
        9;
        "apply_both"
    )]
    fn test_points(
        action_config: &ScoredActionConfig,
        is_back_to_back: bool,
        points: u64,
    ) {
        let level = 3;
        assert_eq!(
            action_config.points(level, is_back_to_back),
            Points::new(action_config.label, points)
        );
    }
}
