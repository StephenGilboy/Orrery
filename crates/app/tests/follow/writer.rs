//! A second writer of the card, which has D-184's table and D-190 for its rules and goes by the tree
//! of one Commit alone. Only what became of a step, and which steps use the value, are of the list.

use std::collections::BTreeMap;

use super::*;

/// A step of a tree with the numbers of those around it.
struct Placed<'a> {
    step: &'a InnerStep,
    around: Vec<InnerNumber>,
}

pub struct Writer<'a> {
    list: &'a ComparedInside,
    side: Side,
    parts: &'a InsideParts,
    placed: BTreeMap<InnerNumber, Placed<'a>>,
    listed: BTreeMap<ListedStep, &'a ComparedStep>,
    is_in_part: bool,
}

impl<'a> Writer<'a> {
    pub fn new(opened: &'a Opened, side: Side, parts: &'a InsideParts) -> Self {
        let mut placed = BTreeMap::new();
        let mut left: Vec<_> = parts.steps.iter().map(|step| (step, vec![])).collect();
        while let Some((step, around)) = left.pop() {
            let within = [&around[..], &[step.number]].concat();
            left.extend(inner(step).map(|it| (it, within.clone())));
            placed.insert(step.number, Placed { step, around });
        }
        let list = opened.list();
        let steps = all_steps(list).into_iter();
        let steps = steps.map(|id| list.step_at(&at(&id)).unwrap());
        Self {
            list,
            listed: steps.map(|step| (step.number, step)).collect(),
            side,
            parts,
            placed,
            is_in_part: matches!(opened.function, OpenedFunction::InPart { .. }),
        }
    }

    /// The input of this Commit's tree that this number of the list stands for.
    fn input(&self, input: ListedInput) -> Option<&str> {
        let sides = self.list.takes[input.get() as usize - 1].sides();
        of(self.side, sides).map(|input| input.name.as_str())
    }

    fn own(&self, step: &ComparedStep) -> &Placed<'a> {
        &self.placed[&on(self.side, step).unwrap().number]
    }

    /// At this stop, with the value of this name.
    pub fn at_stop(&self, stop: &Followed, value: Option<&str>, is_last: bool) -> Vec<String> {
        let step = self.list.step_at(&stop.id).unwrap();
        let own = self.own(step);
        let mut rows = vec![self.title(step)];
        for (at, giver) in stop.uses.iter().enumerate() {
            let label = if at == 0 { "Uses " } else { "" };
            rows.push(format!("{label}{}", self.giver(*giver, own, value)));
        }
        rows.extend(self.does(own.step));
        if let Some(value) = value.filter(|_| is_last) {
            rows.push(format!("No step after this uses `{value}` by name."));
        }
        if stop.further_in > 0 {
            let s = if stop.further_in == 1 { "" } else { "s" };
            let with = value.map(|value| format!(" with `{value}`"));
            let with = with.unwrap_or_default();
            rows.push(format!("[Go into it: {} step{s}{with}]", stop.further_in));
        }
        rows
    }

    /// At a step that is no stop.
    pub fn beside(&self, step: &ComparedStep, value: &str) -> Vec<String> {
        let own = self.own(step).step;
        let words = if own.ways.is_empty() && own.symbol != Symbol::Hexagon(Each::Loop) {
            "doesn't use"
        } else {
            "no step in it uses"
        };
        let mut rows = vec![self.title(step), format!("{words} `{value}`")];
        rows.extend(self.does(own));
        rows
    }

    fn title(&self, step: &ComparedStep) -> String {
        let own = self.own(step).step;
        let became = match step.step.change() {
            Change::Same => "",
            _ if self.is_in_part => "",
            Change::Changed => ", changed",
            Change::OnlyBase => ", removed",
            Change::OnlyHead => ", new",
        };
        let kind = match own.symbol {
            Symbol::Cube => "step",
            other => kind(other),
        };
        let end = match self.end(step) {
            Some(CanEnd::Here) => ", can end here",
            Some(CanEnd::Inside) => ", can end inside",
            None => "",
        };
        format!("{kind} `{}`{became}{end}", own.name.as_str())
    }

    fn giver(&self, giver: Giver, user: &Placed, value: Option<&str>) -> String {
        let giver = match giver {
            Giver::Input(input) => return format!("`{}`, goes in", self.input(input).unwrap()),
            Giver::Step(number) => self.own(self.listed[&number]).step,
        };
        let name = giver.name.as_str();
        let from = value.map(|value| format!(", from `{value}`"));
        let from = from.unwrap_or_default();
        if user.around.contains(&giver.number) {
            let kind = match giver.symbol {
                Symbol::Cube => "call",
                other => kind(other),
            };
            return format!("handed in by the {kind} `{name}`{from}");
        }
        let what = match giver.symbol {
            Symbol::Cube => format!("`{name}`"),
            other => format!("the {} `{name}`", kind(other)),
        };
        match &giver.bound_to {
            Some(bound) => format!("`{}`, made by {what}{from}", bound.as_str()),
            None => format!("the result of {what}{from}"),
        }
    }

    /// What it calls and gives, whether a `?` in it can leave a callback, and its ways.
    fn does(&self, step: &InnerStep) -> Vec<String> {
        let calls = step.called.as_ref().map(|called| match called {
            Called::InFile(name) => format!("Calls `{name}`, in this file"),
            Called::InFunction => "Calls in this function".to_owned(),
            Called::Imported => "Calls imported. Orrery doesn't know where it leads.".to_owned(),
            Called::NotKnown if step.calls.len() > 1 => {
                let count = step.calls.len();
                format!("Calls {count} calls. Orrery doesn't know where their code is.")
            }
            Called::NotKnown => "Calls Orrery doesn't know where its code is.".to_owned(),
        });
        let mut rows: Vec<_> = calls.into_iter().collect();
        let gives = step.bound_to.iter();
        rows.extend(gives.map(|it| format!("Gives `{}`", it.as_str())));
        if step.may_leave.is_some_and(|leaves| leaves != Leaves::Call) {
            rows.push("can end this callback".to_owned());
        }
        for way in &step.ways {
            let names = way
                .steps
                .iter()
                .map(|step| format!("`{}`", step.name.as_str()));
            let names = names.collect::<Vec<_>>().join(", ");
            let can_end = way.steps.iter().any(can_end);
            let does = match way.leaves {
                Some(Leaves::Call) => "ends the call",
                Some(Leaves::Callback) => "ends this callback",
                Some(Leaves::Round) => "goes on with the next round",
                Some(Leaves::Loop) => "leaves the loop",
                Some(Leaves::Switch) => "leaves the switch",
                Some(Leaves::Block) => "leaves this block",
                Some(Leaves::Catch) => "goes to the catch",
                None if can_end => "can end inside",
                None => "",
            };
            let words = match (does, names.as_str()) {
                ("", "") => "no steps".to_owned(),
                ("", names) => names.to_owned(),
                (does, "") => does.to_owned(),
                (does, names) => format!("{does}, with {names}"),
            };
            rows.push(format!("`{}`: {words}", way.answer.as_str()));
        }
        rows
    }

    /// Whether the call can end here, or inside.
    fn end(&self, step: &ComparedStep) -> Option<CanEnd> {
        let own = self.own(step).step;
        match ends_itself(own) {
            true => Some(CanEnd::Here),
            false => can_end(own).then_some(CanEnd::Inside),
        }
    }

    pub fn has_input(&self, name: &str) -> bool {
        self.parts.takes.iter().any(|it| it.name.as_str() == name)
    }
}

fn kind(symbol: Symbol) -> &'static str {
    match symbol {
        Symbol::Diamond => "decision",
        Symbol::Funnel => "filter step",
        Symbol::Hexagon(Each::ListCall) => "map step",
        Symbol::Hexagon(Each::Loop) => "loop",
        Symbol::Wedge => "reduce step",
        Symbol::Cube => panic!("a cube has no word of its own"),
    }
}

fn inner(step: &InnerStep) -> impl Iterator<Item = &InnerStep> {
    let of_ways = step.ways.iter().flat_map(|way| &way.steps);
    step.inside.iter().chain(of_ways)
}

fn ends_itself(step: &InnerStep) -> bool {
    let mut ways = step.ways.iter();
    step.may_leave == Some(Leaves::Call) || ways.any(|way| way.leaves == Some(Leaves::Call))
}

fn can_end(step: &InnerStep) -> bool {
    ends_itself(step) || inner(step).any(can_end)
}

proptest! {
    #[test]
    fn at_each_step_the_card_is_what_the_tree_says((opened, trees) in any_opened()) {
        check(&opened, &trees)?;
    }
}

#[test]
fn on_the_two_real_functions_too() {
    for (takes, rows) in [PUBLISHING, READ_R2] {
        let parts = function(takes, rows);
        let new = Opened::new(parts.clone());
        check(&new, &[None, Some(parts)]).unwrap();
    }
}

/// The list has the ways in the order of the head, which one Commit's tree can't know.
fn with_sorted_ways(mut rows: Vec<String>) -> Vec<String> {
    for ways in rows.chunk_by_mut(|a, b| a.contains("`: ") && b.contains("`: ")) {
        ways.sort();
    }
    rows
}

/// Goes to each step of each floor with each value and each version.
fn check(opened: &Opened, trees: &[Option<InsideParts>; 2]) -> Result<(), TestCaseError> {
    let list = opened.list();
    let values = (0..=list.takes.len() as u32).map(ListedInput::new);
    let values: Vec<_> = values.collect();
    for (side, parts) in SIDES.into_iter().zip(trees) {
        let Some(parts) = parts else {
            continue;
        };
        let writer = Writer::new(opened, side, parts);
        for value in &values {
            let name = value.and_then(|value| {
                let sides = list.takes[value.get() as usize - 1].sides();
                let both = [side, other(side)].into_iter();
                let mut names = both.filter_map(|side| of(side, sides));
                names.next().map(|input| input.name.as_str())
            });
            let has_value = name.is_none_or(|name| writer.has_input(name));
            for id in all_steps(list) {
                let step = list.step_at(&at(&id)).unwrap();
                if on(side, step).is_none() {
                    continue;
                }
                let mut walk = Walk::new(&opened.function, opened.presence, *value, side).unwrap();
                if walk.step().map(|it| numbers(Some(it))) != Some(id.clone()) {
                    walk.is_clicked(&at(&id));
                }
                let card = Card::of(&walk, None);
                let floor = &id[..id.len() - 1];
                let stops = list.follow(*value, side, path(floor).as_ref());
                prop_assert!(has_value || stops.is_empty());
                let stop = stops.iter().position(|stop| stop.id == at(&id));
                let is_last = stop.is_some_and(|stop| stop + 1 == stops.len());
                let rows = match (stop, name) {
                    (Some(stop), _) => {
                        let is_last = is_last && floor.is_empty();
                        writer.at_stop(&stops[stop], name, is_last)
                    }
                    (None, Some(name)) => writer.beside(step, name),
                    (None, None) => panic!("every step is a stop"),
                };
                let [card_rows, rows] = [written(&card), rows].map(with_sorted_ways);
                prop_assert_eq!(card_rows, rows, "{:?} {:?}", side, id);

                let number = walk.number();
                let number = number.map(|(at, all)| format!("{at} of {all}, "));
                let title = writer.title(step).replace('`', "");
                let start = format!("{}{title}.", number.unwrap_or_default());
                prop_assert!(card.told().starts_with(&start), "{} {}", card.told(), start);
                let ends = ["can end here", ", can end inside"]
                    .map(|end| card.told().matches(end).count());
                let ends = ends[0] + ends[1];
                prop_assert!(ends <= 1, "{}", card.told());
            }
        }
    }
    Ok(())
}
