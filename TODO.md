# TO-DO

- Vec2 -> Point
- Color + ColorId
- BlockId?
- DisplayBuf -> Bitmap
- remove DisplayBuf
- add Bitmap.with_glyph()
- CUBE_BITMAP -> CUBE_GLYPH
- Font.bitmaps -> Font.glyphs
- remove unused Bitmap functions
- add must_use in traits

- Test
  - from traits
  - GameState::default()
  - bitmap
  - display_buf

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
