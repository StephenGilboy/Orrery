---
id: FU-0059
picked_up_by: "SVC-0004"
status: "done: SVC-0004, D-96"
---

`service::folder` looks at the mode of a folder and not at who owns it. A data folder that belongs to somebody else and has mode 0700 already passes `DataFolder::at`, and fails only when something is made in it, unless its owner opens it up in between. It takes an `ORRERY_DATA_FOLDER` that points into a place others can write to, such as `/tmp`. Found by the code review of SVC-0003, by reading.

SVC-0004 checks the owner before it binds the socket. If it does so in `crates/service/src/folder/`, the state file is covered too. That folder isn't in its `paths`.
