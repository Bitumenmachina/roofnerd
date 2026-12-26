//! What a file is, and the one place files come into a job and go out of it (DECISIONS.md call 242).
//!
//! `kind` says what a file is, by one rule, for the command line and the window alike. `bring` brings a file of a kind into a
//! job and `write` writes a job out as a file of a kind: the bodies of the command line's `import` and `export` verbs, moved here
//! so that the window calls what the command line calls. Nothing here sends anything anywhere.

pub mod bid;
pub mod body;
pub mod bring;
pub mod cad;
pub mod kind;
pub mod marks;
pub mod party;
pub mod said;
pub mod walls;
pub mod write;

pub use bring::{bring, Done, Flags};
pub use kind::Kind;
pub use write::{write, Out};
