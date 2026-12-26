### D-110 How a review is read and the squash message built [ENGINEERING 2026-12-26]

**A verdict** is a `###` heading at the start of its line, in the section of its review, in the form of `development/review/reviewer-brief.md`. The last one counts. `development/scripts/lib/verdicts.py` reads it, for the message and for the merge script. Whatever looks like a verdict and isn't in that form or place is refused, and so is a file that a reader could see in another way than the script does: a comment or code block that is never closed, or HTML other than a comment.

**The message** is built by `development/scripts/build-merge-message.py` from the story, the plan and the notes, by `development/merge-message-template.md`. It is refused as a whole when a part is missing, when a review doesn't end with an APPROVE, or when one of these files holds an email address or a session link. The attribution trailers of the commits stay as they are.

**A story in several pull requests** has one notes file that grows. The message leaves out each paragraph and list item that the notes on `main` have word for word under the same heading. The code reviews that `main` has must stand first and unchanged, and at least one must follow, so an earlier part's APPROVE never counts for a later part. The message says that it is a part and whether the story is done.

*Why:* 28 of the first 39 stories came in several pull requests, and their authors mark the parts in many ways, so comparing with `main` is the one rule that fits them all. A verdict that is passed over could be a CHANGES. Tried on the 84 pull requests of stories merged up to #113, it builds 83 messages. It refuses #55, whose notes record neither the change nor its review.

*Way back:* Tell the whole notes in every message, and keep the check that the review is new.
