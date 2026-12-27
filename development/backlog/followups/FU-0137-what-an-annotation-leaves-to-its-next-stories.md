---
id: FU-0137
picked_up_by: "SVC-0012"
status: "open"
---

CORE-0016 found three things that other stories of the notes have to deal with (D-157).

- **The answer of `step`** writes the Narration out as it is stored, on the socket (`StepState` in `crates/service/src/socket/answer.rs`) and in `crates/mcp/src/server.rs`. Once one has Annotations, their paths and parts would stand outside `repository_content`. SVC-0012 gives the answer a form of its own, by D-153: the File as its place in the Step and the part as two numbers.
- **The order of refusals.** The Core looks at the words, the lines, the path and the form of the part before anybody looks at the File. So an Annotation with a foreign File and an empty part is refused for the part, where the table in D-154 has the File first. SVC-0012 calls `Annotation::new` for one, looks at its File and its part in the line, and then goes on to the next. MCP-0006 pins the sentences and not that order.
- **APP-0027 says of #565** that the diff of `claims_for_routed` begins at 470 without the Annotation. It begins at 458, for the doc comment that changed. The run from 470 is the second, and that one begins at 468 with it.

What settles it: the tests of SVC-0012 for the first two, and an acceptance line of APP-0027 that is put right in its plan.
