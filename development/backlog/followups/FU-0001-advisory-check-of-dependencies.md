---
id: FU-0001
picked_up_by: ""
status: "open"
---

The gate pins every dependency to an exact version and does not check them against published advisories. Polyphony's gate does, with cargo-deny. PLAT-0009 leaves it out to stay one story. Add it as a step of `check.sh` before MCP-0001 merges, because that story brings in the server library an outside program talks to. It changes an owner path, so Stephen merges it.
