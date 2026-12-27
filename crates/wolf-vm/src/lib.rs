//! Headless, deterministic WOLF RPG event interpreter and game state.
//!
//! Holds variables, databases and event execution. Emits draw/audio commands or state for
//! `wolf-runtime` to translate; must never depend on GPU, audio or platform crates.
