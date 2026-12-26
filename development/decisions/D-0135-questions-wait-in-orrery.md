### D-135 Questions about the code wait in Orrery [ENGINEERING 2026-12-26]

You can write notes beside code in Orrery, and Claude reads them when you say so. Stephen chose the first part on a card on Dec 26, 2026. The second and the third are defaults that he was told of and can change.

1. **A question waits in Orrery.** You write it beside the lines or the function it is about. You then say one sentence to Claude, such as “answer my questions in Orrery”, in the chat you use, or press a button that opens a new chat with that sentence typed. Claude reads the questions with a tool of Orrery's and answers with another, and each answer stands beside its code, marked as generated.
2. **A note for the backlog is on a list in Orrery** that Claude can read too. Claude files it where you say, with what that chat may use. Orrery itself files nothing.
3. **It is built after Zoom 1**, whose map changes how you point at code. The stories are written then.

Whatever its form, these hold. Notes are kept in Orrery's own state file, and nothing is written into the Repository. Orrery uses no network and no key for it. The link that opens a chat has only our own sentence in it, never a question or text from the Repository. Only the window can write a question or a note, never a tool or a message on the socket, so nothing else can pass for your words. Claude is given those marked as yours and the code marked as content. A question and an answer are shown like a Narration: nothing in them can be pressed (D-126).

*Why:* “A very nice feature would be to comment on the code to ask Claude to explain it and it could be a way to get something in the backlog if a walkthrough reveals something.” Orrery can't start Claude, so one press there is always yours. Pasting would leave the answer in the chat, away from the code. Calling Claude from Orrery would need a key and cost money for each answer (D-23). What was weighed and looked up is in `development/design/comments-on-code.md`.

*Way back:* Nothing is built. Until the stories are written, this is the only place to change. The first part changes only with Stephen. The stories have to say how the button opens a link, since the gate refuses code that starts a program.
