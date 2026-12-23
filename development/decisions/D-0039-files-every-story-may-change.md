### D-39 Files every story may change [ENGINEERING 2026-12-23]

Besides its `paths:`, a story may always change its own story file, plan and notes; decision files under `development/decisions/` and follow-up files; `GLOSSARY.md` and `development/threat-model.md`; the generated readiness table when its story file changed; and `Cargo.lock` and the workspace `Cargo.toml` when a crate manifest inside its paths changed. The list is in `AGENTS.md`. The merge script (PLAT-0004) applies it. Owner paths are never on it.

*Why:* The process itself makes every story write these files. Without the list, the rule against files outside `paths:` refuses every pull request. Polyphony's merge script has the same rule. The Glossary and the threat model are added because Orrery's own rules ask a story to update them in the same pull request.

*Way back:* Shorten the list, and name the file in each story's `paths:` instead.
