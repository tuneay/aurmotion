//! Frame purity: a module's output is a function of its input alone.

use atelier_code::{ChannelValue, LIMITS, run};
use atelier_doc::Id;

use crate::input;

/// Module state does not survive a call: every call starts from a fresh runtime, so the order
/// frames are evaluated in cannot change a frame.
#[test]
fn module_state_does_not_leak_between_frames() {
    let js = "let calls = 0;
        export function evaluate(input) { calls += 1; return { opacity: 1 / calls }; }";
    let at = |frame| run(js.as_bytes(), "evaluate", &input(frame, None), LIMITS).unwrap();
    let first = at(5);
    for frame in [0, 1, 2, 3, 4, 5] {
        at(frame);
    }
    assert_eq!(at(5), first);
    assert_eq!(
        first[&Id::new("opacity").unwrap()],
        ChannelValue::Number(1.0)
    );
}

/// The same input gives the same bits, run after run; floats cross the boundary exactly.
#[test]
fn the_same_input_gives_the_same_bits() {
    let js = "export function evaluate(input) {
        const t = input.frame / 30;
        return { opacity: Math.sin(t) * 0.5 + 0.5, offset: [Math.cos(t * 7) * 1e-9, 0.1 + 0.2] };
    }";
    let runs: Vec<_> = (0..5)
        .map(|_| run(js.as_bytes(), "evaluate", &input(17, None), LIMITS).unwrap())
        .collect();
    for r in &runs[1..] {
        assert_eq!(r, &runs[0]);
    }
    let ChannelValue::Pair([_, y]) = runs[0][&Id::new("offset").unwrap()] else {
        panic!("a pair");
    };
    assert_eq!(y.to_bits(), (0.1f64 + 0.2).to_bits());
}
