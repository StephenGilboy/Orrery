---
id: FU-0078
picked_up_by: ""
status: "open"
---

From the code review of PLAT-0008. `development/scripts/tests/gate/workflow_rules.py` lets three changes to `macos.yml` through:

- any `timeout-minutes`, such as 1440. It only asks that there is one;
- a job without the checkout, which would fail by itself in its first command;
- its steps in another order, which does no harm.

Today the first two would still fail the suite, but only because the test no longer finds the text it wants to spoil. Comparing the list of steps whole, and the limit with 30, closes all three. It goes with the next change to that file, such as FU-0076. Stephen merges it.
