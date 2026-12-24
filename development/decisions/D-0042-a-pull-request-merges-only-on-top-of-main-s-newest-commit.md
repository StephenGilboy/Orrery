### D-42 A pull request merges only on top of main's newest commit [ENGINEERING 2026-12-23]

The merge script refuses a branch that does not contain the newest commit of `main`, and says to merge `main` in. The check that CI then runs on the head is the gate on the merged tree. A Code review APPROVE still covers the head if the only commits after the one it names are the commit that records the verdict and merges of `main` that add nothing of their own. The script reads `main` again just before it merges. It does not rebase and does not run the gate itself.

*Why:* The plan's loop says the script rebases and runs the gate on the merged tree. Rebasing rewrites the commit a review names, and running the gate twice costs minutes. With two builders at a time, catching up is rare and cheap.

*Way back:* Port Polyphony's merge lane, which queues pull requests.
