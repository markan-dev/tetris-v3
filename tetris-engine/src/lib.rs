pub mod core;
pub mod input;
pub mod prelude;
pub mod ui;

#[cfg(any(feature = "console", test))]
extern crate std;

#[cfg(test)]
mod test;
