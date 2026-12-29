### D-190 How the walk behaves at its edges [ENGINEERING 2026-12-29]

D-184 says how a value is followed. This settles what it leaves open.

1. **Where a walk begins.** Always on the Function's own floor, at the first stop there, wherever you are, and also if another input is picked in the middle of a walk: you follow it from where it goes in. It is through the version that is shown. If that lacks the value, or no step uses it there, there is no stop, nothing is faint, and the card says so in D-184's words. `B` leads to the first stop of the other version then.
2. **`B`.** You stay at your step if it is a stop in the other version too. If not, you are at the last stop before it, in the order of the version you come from, that is one in both, or else at the first. So you always stand at a stop of the version shown, if the floor has any. The walk remembers the stop until you move by yourself, and a second `B` goes back there.
3. **A floor that the other version lacks** has no stops, nothing is faint, and the card says `This step isn't in the version before.` or `… after.` If the floor is there and nothing on it uses the value: `Nothing in here uses slug in the version before.` In a version that lacks the Function the card says `This function isn't in the version before.` In one that can't be taken apart the floor says why (D-176). There D-177 leads you to the front of the Function, and the second `B` leads back to the floor and the stop.
4. **A faint step that you click** is selected, and the card is about it, with `doesn't use slug` in place of what it uses. Its lines are lit. The number stays, `Next` goes on from the stop, and `Back` goes to the one before that.
5. **A faint step with a floor** can be gone into. Nothing there is a stop, so nothing is faint, the card says `Nothing in here uses slug.`, and the main button is `Back out`. On any floor without a stop there is no number, and `Back` and `Next` are dim.
6. **The buttons.** `Back` is dim at the first stop of a floor, and `From the start` if there is no other. Further in `Back out` stands beside the main button from the first stop on. `Go into it` has a row of its own in the card. Where the buttons have too little room the number goes to the top of the card.
7. **More than fits.** The card names 20 givers, 50 ways and 10 steps of a way at most, and then `and 12 more`. A picked input that is in the list behind `4 more` stands last in the two rows. A picked input that the version shown lacks stays in its place among the buttons, so that it can be pressed to end following.
8. **What gives the value** is called by its kind if it isn't a plain step: `t, made by the decision draft, from slug`, and without a name in the code `the result of the decision draft, from slug`. A giver that the stop stands inside of has no result yet: `handed in by the map step rows, from slug`, and the same with `the loop …`, `the decision …` and, for any other call with a closure, `the call …`. For `Every step` `, from slug` is left out everywhere.
9. **When the map moves.** Going somewhere on purpose takes the walk along: Return, a second click, a click on a step of another floor, a press in the row above the map, Escape, and `0` once it leads to the Function (D-182). On the floor that you come to you are at the step you clicked if it is a stop. If not, coming out, you are at the stop you were at there, or else at the step you come from if it is a stop, or the last stop before it, or the first. Coming in, you are always at the first, also the second time. `Back out` goes out of the floor of the walk and Escape out of the one that the map shows, which can be another after you looked around.
10. **Looking around** leaves the walk where it is: the wheel, two fingers, dragging, `+` and `-`. The steps of whichever floor you see are faint if they don't belong to the value, the card stays at the stop, and `Next` brings the map back.
11. **Return at a step that the arrows selected** goes into it if it has a floor. If not, it goes to it if it is a stop, and else does nothing. Space, which folds the change in the diff, does nothing while a value is followed.
12. **What ends following:** the picked input again; going, not zooming, out of the Function or into another; and what you press in the pane of the Steps that leads the diff somewhere: a Step, `Understood` where it moves the Marker, `Go through the code`. The code takes the whole place of the diff, with its bar and its notes. If Claude moves the Marker, following goes on, and afterwards the diff is that of the Step you are in then.
13. **Without code.** `This function isn't in the version before.` or `The code of this function can't be read.` stands in its pane, and the walk goes on.

It amends D-184, whose table has `made by` and `the result of` for every giver, and D-177 for `B` in a version that can't be taken apart.

*Why:* The words are read as facts. At a step in a loop “the result of the loop” would be wrong, and most stops further in are such. The rest follows from two rules: you always stand at a stop of what you see, and only what you do on purpose moves the walk.

*Way back:* One module of `app`, and nothing is stored.

**Amended by D-194** (2026-12-29): the card speaks of steps where a value isn't used.

**Amended by D-196** (2026-12-29): the button `What was touched` above the map ends following too.
