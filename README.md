# Orrery

A desktop app for understanding a codebase: a 3D map you can move through, and a walkthrough of one change at a time.

**Status:** the first milestone is nearly built. You can open a merged pull request and walk it, one step at a time.

## Start it

On a Mac with Apple silicon, with [Rust](https://rustup.rs) and Apple's command line tools:

```sh
./run.sh
```

It builds Orrery and opens its window, where you choose a git checkout. Orrery only reads the checkout. It keeps what it needs in `~/Library/Application Support/Orrery`.

## The vision

Understanding a codebase used to mean holding it in your head: its state, its pieces, how they connect, and being able to walk through it. Agents now write code faster than anyone can build that picture. Orrery is meant to give the picture back, as something you can see.

**One map that holds still.** The map is a 3D space made of abstract shapes, not a picture of buildings. You zoom in one continuous move, from the whole codebase to an application, an entry point, a function and a type. Nothing jumps on the way, so you keep your place.

**Big things made of small things.** Functional programming builds a program by composing small functions. On the map you will see it happen: small functions fit together into larger ones, each step drawn as a flowchart symbol for what it does.

**One path at a time.** You walk one change, or one path through the code. Fixed rules decide what you see. Claude explains it. Only you say when you understand it.

**Nothing is decoration.** Every part of the picture is there to help you understand. If it doesn't, it doesn't belong.

## Where it is now

The vision is where Orrery is heading. The first milestone is smaller: open one pull request, see what it changed on the map, and walk it step by step. The continuous zoom comes in the milestones after it.

- [What Orrery is, what it isn't, and its milestones](requirements/product.md)
- [What the words mean](GLOSSARY.md)
- [Where the work stands](development/orchestrator.md#state)
- [How it gets built](AGENTS.md)

## Licence

[PolyForm Noncommercial 1.0.0](LICENSE)
