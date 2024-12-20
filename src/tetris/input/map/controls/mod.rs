use std::hash::Hash;

pub trait KeyId = Hash + Eq + Copy;

pub struct Controls<T: KeyId> {
    pub move_left: T,
    pub soft_drop: T,
    pub move_right: T,
    pub rotate_right: T,
    pub rotate_left: T,
    pub hard_drop: T,
    pub locking_hard_drop: T,
    pub hold: T,
    pub play: T,
    pub pause: T,
    pub quit: T,
}
