use std::hash::Hash;

pub struct ControlsConfig<KeyId>
where
    KeyId: Hash + Eq + Copy,
{
    pub move_left: KeyId,
    pub soft_drop: KeyId,
    pub move_right: KeyId,
    pub rotate_right: KeyId,
    pub rotate_left: KeyId,
    pub hard_drop: KeyId,
    pub locking_hard_drop: KeyId,
    pub hold: KeyId,
    pub play: KeyId,
    pub pause: KeyId,
    pub quit: KeyId,
}
