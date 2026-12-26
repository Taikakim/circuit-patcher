//! Two flip-flops of a CMOS 4013 in a row, each connected so that it changes over at every rising edge: the clock's pitch one and two octaves down.
//! The clock's edge is found between two samples by a straight line; the outputs are a weighted mean over two samples, as in `vco3340`.
//! ASSUMED: the threshold in the middle of the supply, and the resistance of the outputs. Left out: the 0.1 microseconds each one takes to change.
//! But the order is kept: the first output has risen before the second falls. So the second comes two samples late; at the same time, the two
//! diodes behind them (SH-101) would let through a dip of 4 volts that the machine does not have.
use super::chip::{Out, STATE};

/// clock, first output, second output, supply, ground
pub(super) const PINS: usize = 5;
pub(super) const NAMES: &[&str] = &["4013"];
pub(super) const INSIDE: [(usize, usize, f64); 2] = [(1, 4, OUT), (2, 4, OUT)];
const OUT: f64 = 300.0;

/// Memory: the clock pin of the sample before, both outputs (0 or 1), their share in the next sample, and the second output of the last two samples.
pub(super) fn run(v: &[f64; 16], s: [f64; STATE], h: f64, power: f64) -> Out {
    let (now, high) = (v[0] - v[4], v[3] - v[4]);
    let half = 0.5 * high;
    let (mut sum, next);
    if h > 0.0 {
        let (mut q, mut on, mut late) = ([s[1], s[2]], [s[1], s[2]], [0.5 * s[1], 0.5 * s[2]]);
        if s[0] < half && now >= half {
            let at = (half - s[0]) / (now - s[0]); // where in the sample
            let was = q;
            q[0] = 1.0 - q[0];
            if q[0] > 0.5 {
                q[1] = 1.0 - q[1];
            }
            for k in 0..2 {
                on[k] = was[k] * at + q[k] * (1.0 - at);
                late[k] = 0.5 * (was[k] * at * at + q[k] * (1.0 - at * at));
            }
        }
        sum = [on[0] - late[0] + s[3], on[1] - late[1] + s[4]];
        next = [now, q[0], q[1], late[0], late[1], sum[1], s[5]];
        sum[1] = s[6];
    } else {
        sum = [0.5, 0.5];
        next = [now, 1.0, 1.0, 0.25, 0.25, 0.5, 0.5];
    }
    let mut src = [0.0; 16];
    (src[1], src[2]) = (sum[0] * high / OUT * power, sum[1] * high / OUT * power);
    (src, next)
}
