use core_rules::walk::{Annotation, Characters};

use crate::api::PullRequestState;

/// The open Pull request, and where the Annotations of one Step stand.
#[derive(Debug, Clone, PartialEq)]
pub struct Explained {
    /// What is open. The Annotations are those that it has.
    pub state: PullRequestState,
    /// Those of the Step, in their order. One without a place isn't about lines of the Step.
    pub annotations: Vec<(Annotation, Option<AnnotationPlace>)>,
}

/// Where an Annotation stands in a Step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnnotationPlace {
    /// The File that has its lines, by its place in the Step, from 0.
    pub file: usize,
    /// The part of its line, if there is one.
    pub part: Option<Characters>,
}
