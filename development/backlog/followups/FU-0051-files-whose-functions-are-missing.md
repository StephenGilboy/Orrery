---
id: FU-0051
picked_up_by: "SVC-0001"
status: "done: SVC-0001, D-89"
---

A Snapshot can lack the Functions of a File that has some: its Indexer had no answer, or the Functions of all Files were too many (D-88). `function_changes` takes a File without Functions for one that has none. If only one of the two Snapshots lacks them, every Function of the other side comes out as added or removed, which is wrong.

`read_snapshot` names such Files in `without_functions`. SVC-0001 has to leave out the Function changes of a File that either Snapshot names, on both of its paths if it was renamed. The fields of `FileFunctions` are private, so it can't take them out of an answer. What would work: hand `function_changes` two Snapshots in which such a File has no Functions on either side. Its Hunks are then shown outside any Function, and the problem in the Snapshot says why.
