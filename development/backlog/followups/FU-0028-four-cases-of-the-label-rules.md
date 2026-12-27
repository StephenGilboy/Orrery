---
id: FU-0028
picked_up_by: "APP-0021"
status: "done: APP-0021"
---

Four corners of the rules for names on the map (D-70, D-76) have no test. The code in `crates/core/src/map/label.rs` is right in each, but a change that breaks one passes every test. The last review of CORE-0008 found them, and saw each case below pass on the code and fail with the slip it is meant for.

They wait because each needs an odd slip. For the next story that changes `crates/core/src/map/`: add these to `mod labels` in `crates/core/tests/map.rs`. Here `|` parts the two lines.

- Three Packages that would read alike, where the tests have two at most: npm `@a/x`, `@a/y`, `@b/x`, `@b/z` and a crate `x` are `@a/|x`, `y`, `@b/|x`, `z` and `x`.
- Two joints side by side in a second line that is cut. Only the first goes: `abc-defghijklmno__pqrstu` is `abc-|…_pqrstu`.
- A joint that is the first character and the only one that fits: `-bcdefghijklmno` is `-|bcdefghijklmno`.
- A cut name that ends in two dots or two slashes, where the tests have only `_` and `-`: `abc-defghijklmnopqrst..` is `abc-|…jklmnopqrst..`, and the same with `//`.

`map/label.rs` and its tests went with Strata, and so did the four corners.
