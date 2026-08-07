use crossterm::event::KeyCode;
use tetris_v3::event_emitter::InputEvent;

#[must_use]
pub const fn key_events(key_code: KeyCode) -> Option<InputEvent> {
    Some(match key_code {
        KeyCode::Char('h') | KeyCode::Left => InputEvent::Move(-1),
        KeyCode::Char('j') | KeyCode::Down => InputEvent::SoftDrop,
        KeyCode::Char('l') | KeyCode::Right => InputEvent::Move(1),
        KeyCode::Char('k') | KeyCode::Up => InputEvent::Rotate(1),
        KeyCode::Char('z') => InputEvent::Rotate(-1),
        KeyCode::Char('x') => InputEvent::HardDrop(false),
        KeyCode::Char(' ') => InputEvent::HardDrop(true),
        KeyCode::Char('c') => InputEvent::Hold,
        KeyCode::Char('s') => InputEvent::Play,
        KeyCode::Char('p') => InputEvent::Pause,
        KeyCode::Char('q') => InputEvent::Quit,
        _ => return None,
    })
}
