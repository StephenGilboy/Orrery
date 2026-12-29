//! How the time grows with the File.

use std::time::{Duration, Instant};

use super::file::{File, function, read};

/// How the new Functions stand to the old ones.
#[derive(Debug, Clone, Copy)]
enum Shape {
    /// All come from one, which is still there.
    FromOne,
    /// Each comes from one of its own.
    EachFromItsOwn,
    /// One is in another, all the way in.
    Within,
}

/// A File with this many new Functions of ten lines each. Every line is unchanged, but for the
/// last one.
fn large(shape: Shape, functions: u32) -> File {
    let lines = functions * 10;
    let texts: Vec<_> = (0..lines)
        .map(|line| format!("line {}", line % 500))
        .collect();
    let texts = texts.iter().map(|text| ('=', text.as_str()));
    let mut file = File::of_lines(texts.chain([('+', "last")]));
    let ten = |name: &str, at: u32| {
        let first = at * 10 + 1;
        function(name, [None, None, Some((first, first + 9))])
    };
    let whole = |name: &str| function(name, [None, None, Some((1, lines))]);
    let each = |name: &str| {
        (0..functions)
            .map(|at| ten(&format!("{name}{at}"), at))
            .collect()
    };
    (file.base.functions, file.head.functions) = match shape {
        Shape::FromOne => (vec![whole("old")], each("new")),
        Shape::EachFromItsOwn => (each("old"), each("new")),
        Shape::Within => {
            let within = |at| {
                function(
                    &format!("new{at}"),
                    [None, None, Some((at * 5 + 1, lines - at * 5))],
                )
            };
            (vec![whole("old")], (0..functions).map(within).collect())
        }
    };
    file
}

/// With `--release` and `--nocapture` it says how long the larger one takes.
fn grows_no_faster_than_n_log_n(shape: Shape) {
    let (few, many) = (large(shape, 1_250), large(shape, 10_000));
    let time = |file: &File, found: usize| -> Duration {
        let start = Instant::now();
        let origins = read(file).unwrap();
        let time = start.elapsed();
        assert_eq!(origins.len(), found);
        time
    };
    // Four runs of the few right before one of the many, so that a busy machine slows both. The
    // middle one of the ratios leaves out the odd ones.
    let mut longest = Duration::ZERO;
    let ratio = |_| {
        let four_times_few: Duration = (0..4).map(|_| time(&few, 1_250)).sum();
        let once_many = time(&many, 10_000);
        longest = longest.max(once_many);
        4.0 * once_many.as_secs_f64() / four_times_few.as_secs_f64()
    };
    let mut ratios: Vec<f64> = (0..7).map(ratio).collect();
    ratios.sort_by(f64::total_cmp);
    println!("{shape:?}, 100,000 lines: {longest:?} at most, ratios {ratios:.1?}");
    // n log n is 10 times as long, n squared 64.
    let times = ratios[3];
    assert!(times < 20.0, "{shape:?}: {times:.1} times as long");
}

#[test]
fn eight_times_the_lines_from_one_function_take_less_than_twenty_times_as_long() {
    grows_no_faster_than_n_log_n(Shape::FromOne);
}

#[test]
fn eight_times_the_lines_each_from_its_own_take_less_than_twenty_times_as_long() {
    grows_no_faster_than_n_log_n(Shape::EachFromItsOwn);
}

#[test]
fn eight_times_the_functions_in_one_another_take_less_than_twenty_times_as_long() {
    grows_no_faster_than_n_log_n(Shape::Within);
}
