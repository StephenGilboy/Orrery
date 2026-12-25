### D-99 How the server for the Claude app answers [ENGINEERING 2026-12-25]

**The form.** An answer is one JSON object in a text. What comes from the Repository is in its field `repository_content`, and nowhere else: not in the list of tools, the server's instructions or an error. It is text with one record a line, and only a newline ends one. Paths, names, titles and headings in it are JSON strings, and a line of a diff or a message comes after a bar, so no text from the Repository can start a record.

**Parts.** The content of the four tools that read has at most 40,000 bytes in one answer, counted as JSON. It is cut at the end of a line. A longer line is cut inside, and then the next part says `starts_inside_a_line` beside its content. What you or Claude can change stands beside the content, so it moves no cut. Nothing is kept between two parts. These four ask for a limit of 100,000 characters by `anthropic/maxResultSizeChars`.

**Errors** are fixed sentences of our own, one for each reason. The socket's words can hold a path and go to the log only. If the app took a message and gave no answer, `set_narration` and `move_marker` say that it may or may not have worked. Arguments that are no JSON object are refused by the SDK, which repeats them to whoever sent them.

**Time.** A call has 60 seconds in all. A busy app is asked again for 10 of them. An answer over 256 MB is given up.

**The writer's name** is the one that the client gives. If it is one of the Claude app's own, `claude-ai` or `local-agent-mode-` with more, it is sent as `Claude (<that name>)`.

Adds to D-20, D-53, D-72 and D-96.

*Why:* In tests by others, Claude Code put 50,000 characters into the chat and saved one more to a file, and the Claude app saved 100,000 bytes. Records in place of JSON for each line take about half the space. A Narration beside the content is generated text, not Orrery's word, so it keeps its flag and its writer. `local-agent-mode-orrery` alone would tell a reader nothing.

*Way back:* All of it is in `crates/mcp`. Nothing of it is stored but the writer's name.
