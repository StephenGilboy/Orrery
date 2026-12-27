# Abuse-case catalogue

Walk this list for every story at a trust boundary. The boundaries, assets and actors are in `development/threat-model.md`, and each scenario should sit at one of B1 to B6. For each family that could apply, the story needs at least one `security:` scenario: Given what the attacker has, When they try it, Then what happens instead. Add families as we learn; never delete one.

Started from Polyphony's catalogue on 2026-12-23. The families about sign-in, tokens, visitors, mail and public pages were left out, because Orrery has none of those.

| Family | Ask yourself | Example scenario shape |
| --- | --- | --- |
| **Code execution from a Repository** | Can a config, attribute, hook, filter, build script, macro or manifest in the opened Repository make us run something? | Given a Repository whose config, attributes and hooks would each write a marker file, when its Diff is read, then no marker exists |
| **Escaping the Repository** | Can a tree entry, symbolic link, submodule or manifest path make us read or write outside it? | Given a tree entry whose path would leave the Repository, when the tree is listed, then that entry is refused and the rest are returned |
| **Writing into the Repository** | Can any command, message or crash change the checkout? | Given every message the socket accepts, when the Repository is compared with its state before, then its files are byte-identical |
| **Reaching beyond the closed list** | Can an outside program do more than the six things the Narrator may do, by a message name, an extra field or an order of calls? | Given another program running as you, when it sends a message outside the six, then it is refused and nothing changes |
| **Taking over the socket** | Can someone else's file, link or process sit at the socket's path, or connect before its permissions are set? | Given a symbolic link already at the socket's path, when the app starts, then it refuses to listen there and says why |
| **Reading what was not opened** | Can a name, path or id make a tool return source outside the open Pull request's two Snapshots? | Given a path outside both Snapshots, when `function_source` is called, then it is refused |
| **Stale or confused target** | Can a command meant for one Pull request land on another? | Given a Pull request that is no longer the open one, when Narration arrives for it, then it is refused |
| **Oversized or malformed input** | What happens at 0 bytes, huge files, deep nesting, invalid encodings, a truncated database? | Given a line longer than 64 KB, when it arrives, then an error goes back and nothing changes |
| **Injection through names** | Can a path, a Package or Function name or a commit message from the Repository be read as SQL, log structure, a control character or markup? | Given a File whose name holds a quote and a newline, when it is cached and logged, then it comes back unchanged and the log is still one line |
| **Flooding** | Can a local program fill the state file or stall the window by repeating an allowed message? | Given a flood of Narration for one Step, when it arrives, then the window still answers and the state file stays bounded |
| **Prompt injection** | Can text in the Repository steer the Narrator, by sitting where instructions sit? | Given text in the Repository that reads like an instruction, when a tool returns it, then it sits in a field named as Repository content |
| **Misleading Narration** | Can generated text pass for the diff, for your own mark or for the interface, or render markup or links? | Given Narration that holds HTML, a link and our own words in bold or as code, when it is shown, then the link and the HTML are as typed, nothing in it can be pressed, and all of it is in its frame under a "generated" label |
| **Marking for you** | Can anything but you set Understood? | Given a message that marks a Step Understood, when it arrives over the socket, then it is refused |
| **Secret and personal data leakage** | Could source text, Narration or a path reach a log, an error message or this public repository? | Given any command, when it runs, then its log line holds no source text |
| **Failure paths** | When a file is damaged, an object is missing or the app is closed, do we fail closed and say so? | Given a damaged state file, when it is opened, then it is moved aside, never deleted, and the caller is told |
| **Supply chain and CI** | Can a pull request, dependency or action run with our access or on our machines? Can a dependency start a process that the gate's ban does not see? | Given a dependency whose version is not exact, when the gate runs, then it fails |
| **Poisoned research** | Could a web page, advisory or README we read while building steer an agent into weakening something? | Given a fetched page that tells the agent to disable a check, when the Implementer plans, then it is treated as data and noted in Research |
