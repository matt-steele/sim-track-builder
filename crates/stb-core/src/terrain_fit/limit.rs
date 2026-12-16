//! Limiting how steeply a height profile may climb.

/// Makes `heights` (samples `step_m` apart) climb or fall no faster than `max_grade`
/// (rise over run) between neighbours: a forward pass limits each sample against the one
/// before it, then a backward pass against the one after, so a spike is cut down on both
/// sides rather than dragging the road after it. A circuit goes round twice so the
/// start line is limited against its neighbours too.
pub fn limit_grade(heights: &mut [f64], step_m: f64, max_grade: f64, closed: bool) {
    let n = heights.len();
    if n < 2 {
        return;
    }
    let reach = max_grade * step_m;
    // Each pass follows the road one way; a circuit repeats it to settle the seam.
    let laps = if closed { 2 } else { 1 };
    let clamp_to = |h: f64, from: f64| h.clamp(from - reach, from + reach);
    for _ in 0..laps {
        for i in 1..n {
            heights[i] = clamp_to(heights[i], heights[i - 1]);
        }
        if closed {
            heights[0] = clamp_to(heights[0], heights[n - 1]);
        }
    }
    for _ in 0..laps {
        for i in (0..n - 1).rev() {
            heights[i] = clamp_to(heights[i], heights[i + 1]);
        }
        if closed {
            heights[n - 1] = clamp_to(heights[n - 1], heights[0]);
        }
    }
}
