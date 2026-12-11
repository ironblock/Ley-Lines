//! Ley Lines: a glossary of facts about one place, each from a named source or a command that shows it.
//!
//! - [`glossary`]: the file format, and the reasons `ley` refuses a glossary.
//! - [`command`]: split a row's command into words, with no shell.
//! - [`shape`]: the commands `ley check` is willing to run.
//! - [`run`]: run one, and count what it shows.
//! - [`check`], [`show`], [`since`], [`terms`]: the four things `ley` does with a glossary.
//! - [`rules`]: the rules a glossary follows, read from this project's own glossary.

pub mod check;
pub mod command;
pub mod glossary;
pub mod rules;
pub mod run;
pub mod shape;
pub mod show;
pub mod since;
pub mod terms;
pub mod text;
