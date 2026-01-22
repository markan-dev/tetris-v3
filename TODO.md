# TO-DO

- Rect.position -> Rect.origin
- Rect.resize()
- drawing transparent colors
- Rect.bottom_right()
- Size.x -> Size.width
- Size.y -> Size.height
- math and points saturating operations
- Size.is_positive() -> Size.is_empty()
- remove Point.is_valid_pos()
- Rect.cut() -> Rect.intersection()
- Rect.merge() -> Rect.union()
- Rect.contains()
- Rect.is_empty()
- Size::from((usize, usize))

- Tests
  - intersection
  - union
  - descriptions
  - Bitmap
  - GameState

[UiConfig](https://codeberg.org/supersas/tetris_v3/src/commit/244f05e4b9c1c10510a36f81fb91b1699c641ad4/tetris-bin/src/console/config/ui/mod.rs)

- Create UI Widgets
  - Score
  - Points
  - Level
  - Lines Bar
  - Combo Bar
  - Back To Back Bar

- Implement Features
  - Double buffering
  - Move Reset Lock Delay
  - SRS
  - T-spins
  - Brightness
  - Auto key-repeat
  - LedMatrixDisplayImpl
  - ButtonMatrixEventEmitterImpl
  - Sounds
  - Music
  - High Scores Storage
