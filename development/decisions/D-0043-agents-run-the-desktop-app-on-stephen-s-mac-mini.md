### D-43 Agents run the desktop app on Stephen's Mac mini [ENGINEERING 2026-12-23]

The repository is checked out on Stephen's Mac mini so that agents can run the desktop app there. HUMAN-02, the spike's frame time, is retired: the builder of APP-0001 runs it on the Mac mini. The first native run of APP-0005 is an agent's too, before HUMAN-03, and so is the first run of the real server against it (MCP-0003). An agent runs only this repository's own code there, from a pushed branch, and changes nothing else on the machine. If something must be installed, such as the Rust toolchain, it checks first whether it is there, and only if it is missing asks Stephen (HUMAN-07). HUMAN-03 and HUMAN-04 stay Stephen's.

*Why:* Stephen offered the machine on Dec 23, 2026. It takes one task off him and lets the frame time be measured again whenever the map changes.

*Way back:* Give HUMAN-02 back to Stephen, with its one command.
