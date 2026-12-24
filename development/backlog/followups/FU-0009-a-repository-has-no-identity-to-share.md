---
id: FU-0009
picked_up_by: ""
status: "open"
---

D-52 tells Repositories apart by a hash of the checkout's path on one machine. Two people with the same Repository, or one person with two checkouts, get two keys, and a moved checkout gets a new one. That is enough while the app opens one Repository at a time. It is not once a map covers several Repositories that depend on each other, or is shared by a team. It waits because no milestone has that yet. What would settle it: an identity that is the same on every machine, a rule for a Repository without a remote, and a migration for the slots and marks already stored.
