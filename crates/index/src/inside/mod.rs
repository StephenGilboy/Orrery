//! The steps inside a Function: the rule of D-119 and D-131, for any language.
//!
//! [`grammar`] says what a language's nodes are, [`steps`] and [`chain`] have the rule, and
//! [`tokens`] and [`texts`] write down what a step is called and what it says. No part of it calls
//! itself, however deep a Function nests.

mod chain;
mod grammar;
mod hand_over;
mod mend;
pub mod rust;
mod steps;
mod texts;
mod tokens;
pub mod typescript;
