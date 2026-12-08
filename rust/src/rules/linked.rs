//! Counterpart of `MpsLint/Rules/Linked.lean`.

use super::fields::{Checks, duration, flag, line_of, natural, natural_plus, report};
use crate::model::Technique;
use crate::text::Nat;

/// `allow_plus`: natively checked releases keep a "+12" target.
pub fn check_loop(c: &mut Checks, t: &Technique, previous: &[Nat], allow_plus: bool) {
    if let Some(n) = natural_plus(c, t, "goto Ne", 0, allow_plus)
        && !previous.contains(&n)
    {
        report(c, line_of(t, "goto Ne"), "MPS-TECH-TARGET", "goto Ne must identify an earlier technique");
    }
    natural(c, t, "nt times", 0);
}

pub fn check_wait(c: &mut Checks, t: &Technique, col: usize, previous: &[Nat]) {
    if natural(c, t, "select", col).is_some_and(|n| n == 1) {
        duration(c, t, "td (h:m:s)", col);
        if flag(c, t, "from", col) == Some(true)
            && let Some(n) = natural(c, t, "tech. num.", col)
            && !previous.contains(&n)
        {
            report(c, line_of(t, "tech. num."), "MPS-TECH-TARGET", "Wait must reference an earlier technique");
        }
    }
}
