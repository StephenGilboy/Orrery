//! `claims_for_routed` after #565 of Polyphony, for the tests that compare it with what it was.

use core_rules::inside::{Call, Called, CodeText, InnerStep, InsideParts, Leaves, Symbol, Way};
use core_rules::model::QualifiedName;

use super::insides::{call_in, claims_for_routed, from_step, input, lines, step, text};

/// Its first line in the head.
pub const FIRST_AFTER: u32 = 463;

/// Its source in the head.
pub const CLAIMS_AFTER_565: &str = "\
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
        scopes: std::iter::once(required.clone()).collect(),
        issued_at: now,
        expires_at,
        request: ctx.request.clone(),
    })
}
";

/// `claims_for_routed` after #565, as D-119 has it. What goes in and out is as it was.
pub fn claims_after_565() -> InsideParts {
    let (ctx, spec, now) = (input(1), input(2), input(3));
    let call = |line, name, of: &CodeText, chain: &str| {
        call_in((FIRST_AFTER, CLAIMS_AFTER_565), line, name, of, chain)
    };
    let up_to = |line, name, of: &CodeText, end: &str| {
        let end = of.as_str().find(end).unwrap() + end.len();
        call(line, name, of, &of.as_str()[..end])
    };

    let allows = text("! ctx . token_scopes . allows ( required )");
    let missing_scope = text("missing_scope ( spec )");
    let checked_add = text(
        "now . get ( ) . checked_add ( CLAIM_LIFETIME_SECS ) \
         . ok_or ( CounterpointError :: TimeOutOfRange ) \
         . and_then ( UnixSeconds :: try_from ) ?",
    );
    let once = text("std :: iter :: once ( required . clone ( ) ) . collect ( )");
    let new = text(
        "ScopeClaims :: new ( ClaimsFields { issuer : ctx . issuer . clone ( ) , \
         audience : audience . clone ( ) , subject : ctx . subject . clone ( ) , \
         grant : ctx . grant . clone ( ) , scopes : … , issued_at : now , expires_at , \
         request : ctx . request . clone ( ) } )",
    );
    let way = |answer, leaves, steps| Way {
        answer: text(answer),
        leaves,
        steps,
    };
    let missing = InnerStep {
        text: missing_scope.clone(),
        calls: vec![Call {
            called: Called::InFile(QualifiedName::new("missing_scope").unwrap()),
            ..up_to(470, "missing_scope", &missing_scope, "( spec )")
        }],
        called: Some(Called::InFile(QualifiedName::new("missing_scope").unwrap())),
        uses: [spec].into(),
        ..step(2, Symbol::Cube, "missing_scope", 470)
    };
    let steps = vec![
        InnerStep {
            text: allows.clone(),
            calls: vec![up_to(469, "allows", &allows, "allows ( required )")],
            uses: [ctx, spec].into(),
            ways: vec![
                way("yes", Some(Leaves::Call), vec![missing]),
                way("no", None, vec![]),
            ],
            ..step(
                1,
                Symbol::Diamond,
                "!ctx.token_scopes.allows(required)",
                469,
            )
        },
        InnerStep {
            bound_to: Some(text("expires_at")),
            text: checked_add.clone(),
            lines: lines(473, 477),
            may_leave: Some(Leaves::Call),
            calls: vec![
                up_to(474, "get", &checked_add, "get ( )"),
                up_to(475, "checked_add", &checked_add, "( CLAIM_LIFETIME_SECS )"),
                up_to(476, "ok_or", &checked_add, "TimeOutOfRange )"),
                up_to(477, "and_then", &checked_add, "try_from )"),
            ],
            called: Some(Called::NotKnown),
            uses: [now].into(),
            ..step(3, Symbol::Cube, "checked_add · and_then", 473)
        },
        InnerStep {
            text: once.clone(),
            calls: vec![
                up_to(483, "std::iter::once", &once, "clone ( ) )"),
                up_to(483, "collect", &once, "collect ( )"),
            ],
            called: Some(Called::NotKnown),
            uses: [spec].into(),
            ..step(4, Symbol::Cube, "std::iter::once", 483)
        },
        InnerStep {
            text: new.clone(),
            lines: lines(478, 487),
            calls: vec![Call {
                called: Called::Imported,
                ..call(478, "ScopeClaims::new", &new, new.as_str())
            }],
            called: Some(Called::Imported),
            uses: [ctx, spec, now, from_step(3), from_step(4)].into(),
            ..step(5, Symbol::Cube, "ScopeClaims::new", 478)
        },
    ];

    let required = text("spec . required_scope ( )");
    let err = text("Err ( … )");
    let audience = text("spec . name ( ) . motif ( )");
    let body = format!(
        "{{ let required = {required} ; \
         if {allows} {{ return Err ( {missing_scope} ) ; }} \
         let audience = {audience} ; \
         let expires_at = {checked_add} ; {} }}",
        new.as_str().replace('…', once.as_str()),
    );
    InsideParts {
        steps,
        left_out: vec![
            call(468, "required_scope", &required, required.as_str()),
            call(470, "Err", &err, err.as_str()),
            call(472, "name", &audience, "spec . name ( )"),
            call(472, "motif", &audience, audience.as_str()),
            call(479, "clone", &new, "ctx . issuer . clone ( )"),
            call(480, "clone", &new, "audience . clone ( )"),
            call(481, "clone", &new, "ctx . subject . clone ( )"),
            call(482, "clone", &new, "ctx . grant . clone ( )"),
            call(483, "clone", &once, "required . clone ( )"),
            call(486, "clone", &new, "ctx . request . clone ( )"),
        ],
        text: text(&body),
        ..claims_for_routed()
    }
}
