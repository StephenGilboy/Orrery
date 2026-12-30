//! The walk against a second reading of its rules, which keeps one stop for each floor around you and
//! asks for the stops anew each time.

use super::*;

/// What you can do.
#[derive(Debug, Clone)]
enum Press {
    Next,
    Back,
    BackOut,
    /// Goes to the floor of this step, or to that of the Function.
    Floor(Index),
    Click(Index),
    Return(Index),
    Version,
}

fn any_press() -> impl Strategy<Value = Press> {
    prop_oneof![
        4 => Just(Press::Next),
        2 => Just(Press::Back),
        1 => Just(Press::BackOut),
        1 => any::<Index>().prop_map(Press::Floor),
        3 => any::<Index>().prop_map(Press::Click),
        3 => any::<Index>().prop_map(Press::Return),
        3 => Just(Press::Version),
    ]
}

#[derive(Debug, Clone)]
struct Plain<'a> {
    opened: &'a Opened,
    value: Option<ListedInput>,
    side: Side,
    floor: Vec<u32>,
    /// The stop on each floor from that of the Function to this one. None if you weren't on it.
    stops: Vec<Option<Vec<u32>>>,
    beside: Option<Vec<u32>>,
    /// Where a second press of the version leads.
    back: Option<Box<Plain<'a>>>,
}

impl<'a> Plain<'a> {
    fn new(opened: &'a Opened, value: Option<ListedInput>, side: Side) -> Self {
        let mut plain = Self {
            opened,
            value,
            side,
            floor: vec![],
            stops: vec![None],
            beside: None,
            back: None,
        };
        plain.stops = vec![plain.on(&[]).first().cloned()];
        plain
    }

    /// The stops of a floor.
    fn on(&self, floor: &[u32]) -> Vec<Vec<u32>> {
        let list = self.opened.list();
        let stops = list.follow(self.value, self.side, path(floor).as_ref());
        stops.iter().map(|stop| numbers(Some(&stop.id))).collect()
    }

    fn stop(&self) -> Option<&Vec<u32>> {
        self.stops.last().unwrap().as_ref()
    }

    fn step(&self) -> Option<&Vec<u32>> {
        self.beside.as_ref().or(self.stop())
    }

    fn position(&self) -> Option<usize> {
        let stop = self.stop()?;
        self.on(&self.floor).iter().position(|it| it == stop)
    }

    fn has_floor(&self, step: &[u32]) -> bool {
        let placed = self.opened.inside().placed.step_at(&at(step));
        placed.unwrap().floor.is_some()
    }

    fn lacks_all(&self) -> bool {
        let is_missing = match &self.opened.function {
            OpenedFunction::InPart { missing, .. } => *missing == self.side,
            _ => false,
        };
        let is_gone = match self.side {
            Side::Base => self.opened.presence == Presence::OnlyHead,
            Side::Head => self.opened.presence == Presence::OnlyBase,
        };
        is_missing || is_gone
    }

    fn set(&mut self, stop: Vec<u32>) {
        *self.stops.last_mut().unwrap() = Some(stop);
    }

    fn goes_to(&mut self, floor: &[u32]) {
        self.back = None;
        self.beside = None;
        let was = std::mem::replace(&mut self.floor, floor.to_vec());
        if was == floor {
            return;
        }
        let common = was.iter().zip(floor).take_while(|(a, b)| a == b).count();
        self.stops.truncate(common + 1);
        self.stops.resize(floor.len() + 1, None);
        let stops = self.on(floor);
        if common < floor.len() {
            *self.stops.last_mut().unwrap() = stops.first().cloned();
        } else if self.stop().is_none() {
            // Out of a floor that you came into from further out.
            let list = self.opened.list();
            let place = |step: &[u32]| {
                let step = on(self.side, list.step_at(&at(step)).unwrap());
                step.map(|step| step.number)
            };
            let from = place(&was[..=floor.len()]);
            let mut nearest = stops.first();
            for stop in &stops {
                if from.is_some_and(|from| place(stop).unwrap() <= from) {
                    nearest = Some(stop);
                }
            }
            *self.stops.last_mut().unwrap() = nearest.cloned();
        }
    }

    fn is_stop(&self, step: &[u32]) -> bool {
        self.on(&step[..step.len() - 1]).iter().any(|it| it == step)
    }

    fn returns_at(&mut self, step: &[u32]) {
        let is_stop = self.is_stop(step);
        if is_stop {
            self.goes_to(&step[..step.len() - 1]);
            self.set(step.to_vec());
        }
        if self.has_floor(step) {
            self.goes_to(step);
        }
    }

    fn does(&mut self, press: &Press, steps: &[Vec<u32>]) {
        let stops = self.on(&self.floor);
        let at = self.position();
        match press {
            Press::Next => match at {
                Some(at) if at + 1 < stops.len() => {
                    (self.back, self.beside) = (None, None);
                    self.set(stops[at + 1].clone());
                }
                _ if !self.floor.is_empty() => self.does(&Press::BackOut, steps),
                Some(_) if stops.len() > 1 => {
                    (self.back, self.beside) = (None, None);
                    self.set(stops[0].clone());
                }
                _ => {}
            },
            Press::Back => {
                if let Some(before) = at.and_then(|at| at.checked_sub(1)) {
                    (self.back, self.beside) = (None, None);
                    self.set(stops[before].clone());
                }
            }
            Press::BackOut => {
                if let [out @ .., _] = &self.floor.clone()[..] {
                    self.goes_to(out);
                }
            }
            Press::Floor(index) => {
                let mut floors = vec![&[][..]];
                floors.extend(steps.iter().map(Vec::as_slice));
                self.goes_to(index.get(&floors));
            }
            Press::Click(index) if !steps.is_empty() => {
                let step = index.get(steps);
                if self.step() == Some(step) {
                    self.returns_at(step);
                    return;
                }
                self.goes_to(&step[..step.len() - 1]);
                if self.is_stop(step) {
                    self.set(step.clone());
                } else {
                    self.beside = Some(step.clone());
                }
            }
            Press::Return(index) if !steps.is_empty() => self.returns_at(index.get(steps)),
            Press::Click(_) | Press::Return(_) => {}
            Press::Version => self.shows_the_other(),
        }
    }

    fn shows_the_other(&mut self) {
        if let Some(back) = self.back.take() {
            *self = *back;
            return;
        }
        let old = self.clone();
        self.side = other(self.side);
        self.beside = None;
        self.back = Some(Box::new(old.clone()));
        if self.lacks_all() {
            self.floor = vec![];
            self.stops = vec![None];
            return;
        }
        let last = self.floor.len();
        for depth in 0..=last {
            let floor = &old.floor[..depth];
            let stops = self.on(floor);
            self.stops[depth] = match &old.stops[depth] {
                None if depth < last => None,
                None => stops.first().cloned(),
                Some(was) => {
                    let mut stays = stops.first();
                    for before in old.on(floor) {
                        stays = stops.iter().find(|it| **it == before).or(stays);
                        if before == *was {
                            break;
                        }
                    }
                    stays.cloned()
                }
            };
        }
    }
}

fn press(walk: &mut Walk, press: &Press, steps: &[Vec<u32>]) {
    match press {
        Press::Next => walk.goes_on(),
        Press::Back => walk.goes_back(),
        Press::BackOut => walk.goes_out(),
        Press::Floor(index) => {
            let mut floors = vec![None];
            floors.extend(steps.iter().map(|step| path(step)));
            walk.goes_to(index.get(&floors).clone());
        }
        Press::Click(index) if !steps.is_empty() => walk.is_clicked(&at(index.get(steps))),
        Press::Return(index) if !steps.is_empty() => walk.goes_into(&at(index.get(steps))),
        Press::Click(_) | Press::Return(_) => {}
        Press::Version => walk.shows(other(walk.side())),
    }
}

/// All that can be seen of where you are.
fn seen(walk: &Walk) -> impl PartialEq + std::fmt::Debug {
    let card = written(&Card::of(walk, None));
    let path = [walk.floor(), walk.step()].map(numbers);
    (walk.side(), path, walk.is_beside(), walk.number(), card)
}

/// Whether the walk is where the plain one is, and offers what it does.
fn compare_with(walk: &mut Walk, plain: &Plain) -> Result<(), TestCaseError> {
    let stops = plain.on(&plain.floor);
    prop_assert_eq!(walk.side(), plain.side);
    prop_assert_eq!(numbers(walk.floor()), plain.floor.clone());
    prop_assert_eq!(
        walk.step().map(|it| numbers(Some(it))),
        plain.step().cloned()
    );
    prop_assert_eq!(walk.is_beside(), plain.beside.is_some());
    let stop = walk.stop().map(|stop| numbers(Some(&stop.id)));
    prop_assert_eq!(stop, plain.stop().cloned());
    prop_assert_eq!(plain.stop().is_some(), !stops.is_empty());
    let number = plain.position().map(|at| (at + 1, stops.len()));
    prop_assert_eq!(walk.number(), number);
    prop_assert_eq!(walk.can_go_back(), number.is_some_and(|(at, _)| at > 1));
    let main = match (number, plain.floor.is_empty()) {
        (Some((at, all)), _) if at < all => (Main::Next, true),
        (_, false) => (Main::BackOut, true),
        (Some((_, all)), true) => (Main::FromTheStart, all > 1),
        (None, true) => (Main::Next, false),
    };
    prop_assert_eq!(walk.main(), main);
    prop_assert_eq!(walk.no_stop().is_some(), stops.is_empty());
    let list = plain.opened.list();
    let of_step = plain
        .step()
        .and_then(|step| on(plain.side, list.step_at(&at(step))?));
    prop_assert_eq!(walk.lines(), of_step.map(|step| step.lines));
    for step in all_steps(list) {
        let stops = plain.on(&step[..step.len() - 1]);
        let belongs = stops.is_empty() || stops.contains(&step);
        prop_assert_eq!(walk.belongs(&at(&step)), belongs, "{:?}", step);
        prop_assert_eq!(walk.has_floor(&at(&step)), plain.has_floor(&step));
    }
    Ok(())
}

proptest! {
    #[test]
    fn wherever_you_press_you_are_where_the_rules_lead(
        (opened, _) in any_opened(),
        value in 0..5_u32,
        is_head: bool,
        presses in prop::collection::vec(any_press(), 0..12),
    ) {
        let value = ListedInput::new(value);
        let side = if is_head { Side::Head } else { Side::Base };
        let has_value = value.is_none_or(|it| it.get() as usize <= opened.list().takes.len());
        let walk = Walk::new(&opened.function, opened.presence, value, side);
        prop_assert_eq!(walk.is_some(), has_value);
        let Some(mut walk) = walk else {
            return Ok(());
        };
        let mut plain = Plain::new(&opened, value, side);
        prop_assert_eq!(walk.value(), value);
        compare_with(&mut walk, &plain)?;
        for it in &presses {
            // Only what the shown version has can be pressed.
            let mut steps = all_steps(opened.list());
            let list = opened.list();
            steps.retain(|step| on(plain.side, list.step_at(&at(step)).unwrap()).is_some());
            press(&mut walk, it, &steps);
            plain.does(it, &steps);
            compare_with(&mut walk, &plain)?;
        }

        let mut again = walk.clone();
        again.shows(other(walk.side()));
        again.shows(walk.side());
        prop_assert_eq!(seen(&again), seen(&walk), "the other version and back");

        if let Some(stop) = walk.stop().map(|stop| stop.id.clone()) {
            let mut again = walk.clone();
            again.goes_into(&stop);
            if walk.has_floor(&stop) {
                prop_assert_eq!(again.floor(), Some(&stop));
                again.goes_out();
            }
            prop_assert_eq!(again.stop(), walk.stop(), "into it and out");

            let (at, all) = walk.number().unwrap();
            let mut again = walk.clone();
            again.goes_on();
            if at < all {
                again.goes_back();
                prop_assert_eq!(again.stop(), walk.stop(), "Next and Back");
            }
        }
    }
}
