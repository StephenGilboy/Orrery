---
id: CORE-0011
context: core
epic: CORE
title: The inside of a Function, before and after
status: done
type: domain
wave: 17
branch: story/CORE-0011-the-inside-before-and-after
model_tier: mid
paths:
  - "crates/core/src/inside/**"
  - crates/core/tests/inside_change.rs
  - "crates/core/tests/insides/**"
depends_on: [CORE-0010]
decisions: [D-11, D-17, D-80, D-119, D-121, D-125, D-131, D-151, D-160]
blocked_by_oq: []
acceptance:
  - "For claims_for_routed at the base and head of #565, both written by hand as D-119 has them, the list is: the diamond, the same, with missing_scope the same; filter, only in the base; checked_add · and_then, the same; std::iter::once, only in the head; ScopeClaims::new, changed; of the calls left out one clone is only in the head"
  - "A condition that was reworded is one changed diamond if it is the only one left between two matches, and one removed and one added if there are two"
  - "A step whose own text is the same with a change inside it says that something inside changed, at every level above the change, and isn't itself changed"
  - "Ways of an if are matched by yes and no, and those of a match by pattern: one new arm is one way only in the head, and the others are the same; arms that changed places are matched by their patterns, and two with one pattern in their order"
  - "A parameter with another type is changed, one with another name is one removed and one added, and another return type is a change of what comes out"
  - "Two equal Functions give only steps that are the same; one that is in one Commit only has all its steps there; and a body whose only change is a constant that is given back says that something else changed, and so does a Function of which only the order of what goes in did"
  - "For any two generated insides, each level of the list without what is only in the head is the base in its order, and without what is only in the base it is the head in its order; ways that changed places have the order of the head"
  - "Each line of what is used is in the base, the head or both: from the filter to ScopeClaims::new only in the base, from std::iter::once to it only in the head, from expires_at to it in both"
  - "A while that became a do … while with the same condition, and is the only loop left between two matches, has changed"
  - "100,000 calls of one chain that were left out, and a diamond with 100,000 ways, are compared in time by their number"
tasks:
  - "Matching one level"
  - "Ways, insides, and what goes in and out"
---

## Intent
What a change did to a Function shows as steps that came, went or changed, on one arrangement that doesn't move. On #565 that is a filter that went and one Scope that took its place.

## Interface
In: two `Inside`s, of which one may be missing. Out: one tree of steps, each with its state and with the step at the base, the head or both; what goes in and out; the lines of what is used; and the calls that were left out.

## Notes
The first line is what Stephen looks at in the gate of Zoom 1. The generated insides of CORE-0010's tests can be used here. Two insides of 2,000 steps on one level with nothing alike should be matched in well under a second; put the time in the notes.

## Out of scope
Matching a renamed Function (open question 7). Which lines of the diff belong to a step: its line range says it.
