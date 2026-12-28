---
id: FU-0137
picked_up_by: "APP-0027"
status: "done: APP-0027"
---

CORE-0016 found four things that other stories of the notes have to deal with (D-157).

- **The answer of `step`** writes the Narration out as it is stored, on the socket (`StepState` in `crates/service/src/socket/answer.rs`) and in `crates/mcp/src/server.rs`. Once one has Annotations, their paths and parts would stand outside `repository_content`. SVC-0012 gives the answer a form of its own, by D-153: the File as its place in the Step and the part as two numbers.
- **The order of refusals.** The Core looks at the words, the lines, the path and the form of the part before anybody looks at the File. So an Annotation with a foreign File and an empty part is refused for the part, where the table in D-154 has the File first. SVC-0012 calls `Annotation::new` for one, looks at its File and its part in the line, and then goes on to the next. MCP-0006 pins the sentences and not that order. The text and the number of Annotations come before the first Annotation, so SVC-0012 has to look at those two itself before it calls `Annotation::new`, or an empty text with a wrong Annotation is refused for the Annotation.
- **APP-0027 says of #565** that the diff of `claims_for_routed` begins at 470 without the Annotation. It begins at 458, for the doc comment that changed. The run from 470 is the second, and that one begins at 468 with it.
- **What serde says can hold a text.** That a refusal holds nothing that was handed in is true of `AnnotationError`. If a number is a text, serde's own error quotes it (`invalid type: string "..."`). So SVC-0012 must not hand on or log serde's error for these fields.

What settles it: the tests of SVC-0012 for the first two and the last, and an acceptance line of APP-0027 that is put right in its plan.

SVC-0012 has settled the first two and the last (D-159). What is left is the line of APP-0027.

The last review of SVC-0012 has one more for APP-0027: no test of the window's count by change has two runs with usual lines (`crates/app/src/panels/rows.rs`). Its round 4 (PR 3) gives the row of the test that is missing.
