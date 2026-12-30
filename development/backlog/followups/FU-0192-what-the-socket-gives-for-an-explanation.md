---
id: FU-0192
picked_up_by: "SVC-0016"
status: "done: SVC-0016"
---

CORE-0022 settled how an explanation of a Function is looked at (D-201). Seven things follow for whoever gives the steps and takes the explanation.

- **Names.** SVC-0016 cuts them at 200 characters. Of the name of a step or an input Claude has to give back the first 100, and a longer one is refused. So `function_steps` sends what `name_to_repeat` of the Core gives, which has no ellipsis, and says how much is left out in a field of its own.
- **Numbers.** That of a step is `StepInCommit::number` on the explained side, and those of the inputs are in `Explained::inputs`. The number of an input or a step in the list of both Commits is another one.
- **`Functions::has`** asks the Snapshot of the explained side, and opens nothing. **`text`** is what `function_source` has, without the doc comment.
- **Orrery's answer goes before Claude's** at a step where `called` is `InFunction` or `InFile`. A stored explanation can have one there, if a later Orrery knows more.
- **Claude can name a Function at a decision, a loop or a list call.** D-186 has words only for a cube, so APP-0036 decides what is shown there.
- **The words of the tool** (MCP-0009) should say that a route has to be left out if one of its Functions is called by another name than its own, as `Page.constructor` is, or without a name, as `from` is by `.into()` in Rust.
- **A third answer from the state file** (STO-0006, D-204). Beside one that is there and none, a stored explanation can be `Unreadable`. It isn't none, so whoever asks should hear that, and a new one takes its place. The limit of 200 is `State::MOST_EXPLANATIONS`, and going over it is `ExplanationNotKept::TooMany`.

**Done in SVC-0016:** the names, the numbers, `has` and `text`, and the third answer. What is left stands elsewhere: that Orrery's answer goes before Claude's is an acceptance line of SVC-0018, what is shown at a decision is APP-0036's, and the words of the tool are MCP-0009's.
