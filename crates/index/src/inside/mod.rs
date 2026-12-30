//! The steps inside a Function: the rule of D-119 and D-131, for any language.
//!
//! [`grammar`] says what a language's nodes are, [`steps`] and [`chain`] have the rule, and
//! [`tokens`] and [`texts`] write down what a step is called and what it says. [`names`] knows
//! what a name means where it stands, and [`flow`] what a value was read from. No part of it
//! calls itself, however deep a Function nests.

mod brought;
mod called;
mod chain;
mod flow;
mod grammar;
mod hand_over;
mod mend;
mod names;
pub mod rust;
mod steps;
mod texts;
mod tokens;
pub mod typescript;
