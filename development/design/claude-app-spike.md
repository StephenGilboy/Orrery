# What the Claude app does with a local server

MCP-0002. The program in `spikes/mcp/` is a stub server with one tool, `ping`. This page has the steps to try it in the Claude desktop app (HUMAN-06). The findings are added once they have been done.

## Before the steps

An agent builds the program on the Mac and starts it once, with a log of its own. It also reads the versions of macOS and of the Claude app, and reads the app's again after the steps, since the app may update itself when it is opened. The program is built outside `Documents`, `Desktop` and `Downloads`, which macOS guards. No other agent may be working on that Mac through the Claude app, since the steps quit it twice.

## The steps

About 5 minutes, of which 90 seconds are waiting. `PROGRAM` is the full path of `orrery-ping`, which the agent gives.

1. Quit the Claude app with Cmd-Q. Closing its window isn't enough. In Terminal, run `PROGRAM setup`. It says **Ready**, or lists all that is missing and changes nothing. If it isn't ready, stop and paste what it said.
2. Open the Claude app, wait ten seconds, and run `PROGRAM check`. It says **It works**. Please paste what it says too. If it doesn't, run it once more after half a minute. If that doesn't help, go to step 5.
3. Start a new chat and paste the first message below. When the app asks whether Claude may use `ping`, choose to always allow it. The chat is an ordinary one, not Cowork or Code.
4. As soon as Claude has written about the second call, the third is waiting for 90 seconds. Start a second chat then, also if the first has stopped before that, and paste the second message. Then go back to the first chat and wait until it is done, stops with an error, or hasn't moved for five minutes.
5. Quit the app with Cmd-Q and run `PROGRAM remove`. Paste all it prints, and what Claude wrote in both chats. The app can be opened again.

If the app won't open after step 1, or `remove` says **Not removed**, run the `cp` command that `setup` and `remove` print. It puts the settings back as they were. If the app won't open and no command was printed, there were no settings before, and step 5 is enough. If `remove` says that a copy is kept, something other than these steps took entries out of the settings: tell the agent before you run the command. The settings may hold keys of other servers, so please don't paste the file.

First message:

> Please call the tool `ping` of `orrery-ping` four times, one after the other, never two at once. After each call, and before the next one, write down what came back: its first line and its last line, or the error word for word. Carry on if one fails, and don't repeat a call.
>
> 1. text "one"
> 2. text "two", bytes 100000
> 3. text "three", seconds 90
> 4. text "four", bytes 1000000

Second message:

> Please call the tool `ping` of `orrery-ping` once, with text "second chat" and seconds 1, and tell me what came back.

## What answers which question

| Question | Where the answer is |
| --- | --- |
| Which versions are these? | The agent reads them, with `sw_vers` and from the app's `Info.plist` |
| Where is the app's settings file? | `~/Library/Application Support/Claude/claude_desktop_config.json`, by MCP's own page. **It works** in step 2 shows that the app read it there |
| When does the app start a server, and stop it? | `started`, `stdin-closed` and `terminated` in the log. A copy without either of the last two was killed |
| How many copies run with two chats open? | The copies that had started and not ended when the call with `seconds` 1 came, and whether the copy that answered it is the one that answered the first chat |
| What does the app call itself? | `connected` in the log |
| Does it list the tool? | `tools-listed` in the log, and Claude finds it |
| What happens after 90 seconds, and with 100,000 and 1,000,000 bytes? | Claude's report. An answer is numbered lines and ends with `END`, so a cut shows. `answered` or `cancelled` in the log says whether the app gave up, and when. A `cancelled` after the copy's `stdin-closed` is only the copy ending |
