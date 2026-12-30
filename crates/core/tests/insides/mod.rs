//! Insides of Functions for the tests: one written by hand from real code, and generated ones.

use std::collections::BTreeSet;

use core_rules::inside::{
    Call, Called, CodeText, Column, Each, InnerNumber, InnerStep, Input, InputNumber, InsideParts,
    Leaves, Place, Source, Symbol, Way,
};
use core_rules::model::{LineNumber, LineRange, QualifiedName};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

pub fn text(text: &str) -> CodeText {
    CodeText::new(text)
}

pub fn lines(first: u32, last: u32) -> LineRange {
    LineRange::new(first, last).unwrap()
}

pub fn input(number: u32) -> Source {
    Source::Input(InputNumber::new(number).unwrap())
}

pub fn from_step(number: u32) -> Source {
    Source::Step(InnerNumber::new(number).unwrap())
}

/// A step on one line that is called what its code says and has nothing else.
pub fn step(number: u32, symbol: Symbol, name: &str, line: u32) -> InnerStep {
    InnerStep {
        number: InnerNumber::new(number).unwrap(),
        symbol,
        name: text(name),
        bound_to: None,
        text: text(name),
        lines: lines(line, line),
        may_leave: None,
        only_in_closures: BTreeSet::new(),
        calls: vec![],
        called: None,
        uses: BTreeSet::new(),
        ways: vec![],
        inside: vec![],
    }
}

/// The first line of `claims_for_routed` before #565.
pub const FIRST: u32 = 461;

/// `claims_for_routed` of Polyphony before #565, at ca7b004.
pub const CLAIMS_FOR_ROUTED: &str = "\
fn claims_for_routed(
    ctx: &CallContext,
    spec: &ToolSpec,
    now: UnixSeconds,
) -> Result<ScopeClaims, CounterpointError> {
    let required = spec.required_scope();
    if !ctx.token_scopes.allows(required) {
        return Err(missing_scope(spec));
    }
    let audience = spec.name().motif();
    let scopes: ScopeSet = ctx
        .token_scopes
        .iter()
        .filter(|scope| scope.motif() == audience)
        .cloned()
        .collect();
    let expires_at = now
        .get()
        .checked_add(CLAIM_LIFETIME_SECS)
        .ok_or(CounterpointError::TimeOutOfRange)
        .and_then(UnixSeconds::try_from)?;
    ScopeClaims::new(ClaimsFields {
        issuer: ctx.issuer.clone(),
        audience: audience.clone(),
        subject: ctx.subject.clone(),
        grant: ctx.grant.clone(),
        scopes,
        issued_at: now,
        expires_at,
        request: ctx.request.clone(),
    })
}
";

/// The call of this name on this line of a source that starts on line `first`. Its text is the
/// part of `of` that `chain` is.
pub fn call_in(
    (first, source): (u32, &str),
    line: u32,
    name: &str,
    of: &CodeText,
    chain: &str,
) -> Call {
    let row = source.lines().nth((line - first) as usize);
    let column = row.unwrap().find(&format!("{name}(")).unwrap();
    let start = of.as_str().find(chain).unwrap();
    Call {
        place: Place {
            line: LineNumber::new(line).unwrap(),
            column: Column::new(column as u32),
        },
        name: text(name),
        text: of.part(start..start + chain.len()).unwrap(),
        called: Called::NotKnown,
    }
}

/// `claims_for_routed` before #565, as D-119 and IDX-0006 have it.
pub fn claims_for_routed() -> InsideParts {
    let (ctx, spec, now) = (input(1), input(2), input(3));
    let call = |line, name, of: &CodeText, chain: &str| {
        call_in((FIRST, CLAIMS_FOR_ROUTED), line, name, of, chain)
    };

    let allows = text("! ctx . token_scopes . allows ( required )");
    let missing_scope = text("missing_scope ( spec )");
    let motif = text("scope . motif ( ) == audience");
    let filter =
        "ctx . token_scopes . iter ( ) . filter ( | scope | … ) . cloned ( ) . collect ( )";
    let filter = text(filter);
    let checked_add = "now . get ( ) . checked_add ( CLAIM_LIFETIME_SECS ) \
         . ok_or ( CounterpointError :: TimeOutOfRange ) \
         . and_then ( UnixSeconds :: try_from ) ?";
    let checked_add = text(checked_add);
    let new = "ScopeClaims :: new ( ClaimsFields { issuer : ctx . issuer . clone ( ) , \
         audience : audience . clone ( ) , subject : ctx . subject . clone ( ) , \
         grant : ctx . grant . clone ( ) , scopes , issued_at : now , expires_at , \
         request : ctx . request . clone ( ) } )";
    let new = text(new);

    let chain = |line, name, of: &CodeText, end: &str| {
        let end = of.as_str().find(end).unwrap() + end.len();
        call(line, name, of, &of.as_str()[..end])
    };
    let steps = vec![
        InnerStep {
            text: allows.clone(),
            calls: vec![chain(467, "allows", &allows, "allows ( required )")],
            uses: [ctx, spec].into(),
            ways: vec![
                Way {
                    answer: text("yes"),
                    leaves: Some(Leaves::Call),
                    steps: vec![InnerStep {
                        text: missing_scope.clone(),
                        calls: vec![Call {
                            called: Called::InFile(QualifiedName::new("missing_scope").unwrap()),
                            ..chain(468, "missing_scope", &missing_scope, "( spec )")
                        }],
                        called: Some(Called::InFile(QualifiedName::new("missing_scope").unwrap())),
                        uses: [spec].into(),
                        ..step(2, Symbol::Cube, "missing_scope", 468)
                    }],
                },
                Way {
                    answer: text("no"),
                    leaves: None,
                    steps: vec![],
                },
            ],
            ..step(
                1,
                Symbol::Diamond,
                "!ctx.token_scopes.allows(required)",
                467,
            )
        },
        InnerStep {
            bound_to: Some(text("scopes")),
            text: filter.clone(),
            lines: lines(471, 476),
            calls: vec![
                chain(473, "iter", &filter, "iter ( )"),
                chain(474, "filter", &filter, "( | scope | … )"),
                chain(475, "cloned", &filter, "cloned ( )"),
                chain(476, "collect", &filter, "collect ( )"),
            ],
            uses: [ctx, spec].into(),
            only_in_closures: [spec].into(),
            inside: vec![InnerStep {
                text: motif.clone(),
                calls: vec![chain(474, "motif", &motif, "motif ( )")],
                called: Some(Called::NotKnown),
                uses: [spec, from_step(3)].into(),
                ..step(4, Symbol::Cube, "scope.motif() == audience", 474)
            }],
            ..step(3, Symbol::Funnel, "filter", 471)
        },
        InnerStep {
            bound_to: Some(text("expires_at")),
            text: checked_add.clone(),
            lines: lines(477, 481),
            may_leave: Some(Leaves::Call),
            calls: vec![
                chain(478, "get", &checked_add, "get ( )"),
                chain(479, "checked_add", &checked_add, "( CLAIM_LIFETIME_SECS )"),
                chain(480, "ok_or", &checked_add, "TimeOutOfRange )"),
                chain(481, "and_then", &checked_add, "try_from )"),
            ],
            called: Some(Called::NotKnown),
            uses: [now].into(),
            ..step(5, Symbol::Cube, "checked_add · and_then", 477)
        },
        InnerStep {
            text: new.clone(),
            lines: lines(482, 491),
            calls: vec![Call {
                called: Called::Imported,
                ..call(482, "ScopeClaims::new", &new, new.as_str())
            }],
            called: Some(Called::Imported),
            uses: [ctx, spec, now, from_step(3), from_step(5)].into(),
            ..step(6, Symbol::Cube, "ScopeClaims::new", 482)
        },
    ];

    let required = text("spec . required_scope ( )");
    let err = text("Err ( … )");
    let audience = text("spec . name ( ) . motif ( )");
    let body = format!(
        "{{ let required = {required} ; \
         if {allows} {{ return Err ( {missing_scope} ) ; }} \
         let audience = {audience} ; \
         let scopes : ScopeSet = {} ; \
         let expires_at = {checked_add} ; {new} }}",
        filter.as_str().replace('…', motif.as_str()),
    );
    InsideParts {
        takes: [
            ("ctx", "&CallContext"),
            ("spec", "&ToolSpec"),
            ("now", "UnixSeconds"),
        ]
        .map(|(name, written)| Input {
            name: text(name),
            written_type: Some(text(written)),
        })
        .into(),
        gives: Some(text("Result<ScopeClaims, CounterpointError>")),
        steps,
        left_out: vec![
            call(466, "required_scope", &required, required.as_str()),
            call(468, "Err", &err, err.as_str()),
            call(470, "name", &audience, "spec . name ( )"),
            call(470, "motif", &audience, audience.as_str()),
            call(483, "clone", &new, "ctx . issuer . clone ( )"),
            call(484, "clone", &new, "audience . clone ( )"),
            call(485, "clone", &new, "ctx . subject . clone ( )"),
            call(486, "clone", &new, "ctx . grant . clone ( )"),
            call(490, "clone", &new, "ctx . request . clone ( )"),
        ],
        text: text(&body),
    }
}

/// A step before it has its number, its calls' places and what it uses.
#[derive(Debug, Clone)]
struct Draft {
    symbol: Symbol,
    name: &'static str,
    text: &'static str,
    bound: bool,
    may_leave: Option<Leaves>,
    calls: usize,
    /// And whether only its closures name it.
    uses: Vec<(Index, bool)>,
    ways: Vec<(&'static str, Option<Leaves>, Vec<Draft>)>,
    inside: Vec<Draft>,
}

/// Counts through a Function while its steps are written down, each on a line of its own.
#[derive(Default)]
struct Counted {
    takes: usize,
    steps: u32,
    calls: u32,
}

impl Counted {
    fn call(&mut self, line: u32, name: &str) -> Call {
        self.calls += 1;
        Call {
            place: Place {
                line: LineNumber::new(line).unwrap(),
                column: Column::new(self.calls),
            },
            name: text(name),
            text: text(&format!("{name} ( )")),
            called: Called::NotKnown,
        }
    }

    fn all(&mut self, drafts: Vec<Draft>) -> Vec<InnerStep> {
        drafts.into_iter().map(|draft| self.step(draft)).collect()
    }

    fn step(&mut self, draft: Draft) -> InnerStep {
        self.steps += 1;
        let number = self.steps;
        let above = self.takes + number as usize - 1;
        let source = |index: &Index| {
            let at = index.index(above);
            match at.checked_sub(self.takes) {
                None => input(at as u32 + 1),
                Some(step) => from_step(step as u32 + 1),
            }
        };
        let (mut uses, mut only_in_closures) = (BTreeSet::new(), BTreeSet::new());
        if above > 0 {
            uses.extend(draft.uses.iter().map(|(index, _)| source(index)));
            let only = draft.uses.iter().filter(|(_, is_only)| *is_only);
            only_in_closures.extend(only.map(|(index, _)| source(index)));
        }
        let called = match (draft.symbol, draft.calls) {
            (Symbol::Cube, 1) => Some(Called::Imported),
            (Symbol::Cube, 2..) => Some(Called::NotKnown),
            _ => None,
        };
        InnerStep {
            called,
            text: text(draft.text),
            bound_to: draft.bound.then(|| text("x")),
            may_leave: draft.may_leave,
            calls: (0..draft.calls).map(|_| self.call(number, "f")).collect(),
            uses,
            only_in_closures,
            inside: self.all(draft.inside),
            ways: draft
                .ways
                .into_iter()
                .map(|(answer, leaves, steps)| Way {
                    answer: text(answer),
                    leaves,
                    steps: self.all(steps),
                })
                .collect(),
            ..step(number, draft.symbol, draft.name, number)
        }
    }
}

/// What a way can leave, half of the time nothing.
pub fn any_leaves() -> impl Strategy<Value = Option<Leaves>> + Clone {
    prop::option::of(prop::sample::select(vec![
        Leaves::Call,
        Leaves::Callback,
        Leaves::Round,
        Leaves::Loop,
        Leaves::Switch,
        Leaves::Block,
        Leaves::Catch,
    ]))
}

fn draft(steps: BoxedStrategy<Vec<Draft>>) -> impl Strategy<Value = Draft> {
    let symbols = prop::sample::select(vec![
        Symbol::Diamond,
        Symbol::Funnel,
        Symbol::Hexagon(Each::ListCall),
        Symbol::Hexagon(Each::Loop),
        Symbol::Wedge,
        Symbol::Cube,
    ]);
    let names = prop::sample::select(vec!["a", "b", "c"]);
    // Each step has one of a few names and one of a few texts, so that in two insides some steps
    // are the same, some share only their name or their text, and some nothing.
    let may_leave = prop::sample::select(vec![None, Some(Leaves::Call), Some(Leaves::Callback)]);
    let what = (symbols, names.clone(), names, any::<bool>(), may_leave);
    let answers = prop::sample::select(vec!["yes", "no", "Some(x)"]);
    let ways = vec((answers, any_leaves(), steps.clone()), 1..4);
    let uses = vec(any::<(Index, bool)>(), 0..3);
    (what, 0..3_usize, uses, ways, steps).prop_map(
        |((symbol, name, text, bound, may_leave), calls, uses, ways, inside)| Draft {
            symbol,
            name,
            text,
            bound,
            may_leave,
            calls,
            uses,
            ways: match symbol {
                Symbol::Diamond => ways,
                _ => vec![],
            },
            inside,
        },
    )
}

/// The lines of every generated Function.
pub fn generated_lines() -> LineRange {
    lines(1, 10_000)
}

/// Any inside that is right, up to four levels deep, with names that come up again and again.
pub fn any_inside() -> impl Strategy<Value = InsideParts> {
    let none = Just(vec![]).boxed();
    let steps = (0..3).fold(none, |deeper, _| vec(draft(deeper), 0..4).boxed());
    let steps = vec(draft(steps), 0..6);
    let names = prop::sample::select(vec!["_", "a", "b"]);
    let types = prop::option::of(prop::sample::select(vec!["T", "U"]));
    let takes = vec((names.clone(), types.clone()), 0..4);
    (takes, types, steps, vec(names, 0..4)).prop_map(|(takes, gives, steps, left_out)| {
        let mut counted = Counted {
            takes: takes.len(),
            ..Counted::default()
        };
        let input = |(name, written_type): (&str, Option<&str>)| Input {
            name: text(name),
            written_type: written_type.map(text),
        };
        InsideParts {
            takes: takes.into_iter().map(input).collect(),
            gives: gives.map(text),
            steps: counted.all(steps),
            left_out: left_out.iter().map(|name| counted.call(1, name)).collect(),
            text: text("{ }"),
        }
    })
}
