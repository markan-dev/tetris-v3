mod back_to_back;
mod level_multiplier;

pub use back_to_back::*;
pub use level_multiplier::*;

use crate::core::game::score_computer::Points;

#[derive(Clone)]
pub struct ScoredActionConfig {
    pub points: usize,
    pub label: &'static str,
    pub b2b: BackToBack,
    pub level_multiplier: LevelMultiplier,
}

impl ScoredActionConfig {
    #[must_use]
    pub const fn new(
        points: usize,
        label: &'static str,
        b2b: BackToBack,
        level_multiplier: LevelMultiplier,
    ) -> Self {
        Self {
            points,
            label,
            b2b,
            level_multiplier,
        }
    }

    #[must_use]
    pub fn with_multiplied_points(action: &Self, multiplier: usize) -> Self {
        Self {
            points: action.points * multiplier,
            ..action.clone()
        }
    }

    #[must_use]
    pub fn get_points(&self, level: usize, is_back_to_back: bool) -> Points {
        let mut points = self.points;
        if let BackToBack::Apply(applier) = self.b2b {
            points = applier(points);
        }
        if is_back_to_back {
            if let LevelMultiplier::Apply(applier) = self.level_multiplier {
                points = applier(points, level);
            }
        }
        Points::new(self.label, points)
    }
}
