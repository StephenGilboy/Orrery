---
id: FU-0176
picked_up_by: "SVC-0015"
status: "done: SVC-0015"
---

The tests of `Service::touched` go from every File and Function change to its row, to the map and back (`agree` in `crates/service/tests/touched.rs`). None of their Repositories has a deleted File, or a Package that only one Commit has, so a `TouchedAnswer::files` that skipped those rows would pass. The code review of SVC-0014 found that. It ran the same on 230 merged pull requests of Orrery, where all 61 deleted Files were found with their Functions. None of those had a Package that came or went.

A Repository whose head deletes a File of code and adds a Package, given to `agree`, closes it. It was meant for APP-0031, which has no path into `crates/service`. SVC-0015 changes these answers and has the tests among its paths.
