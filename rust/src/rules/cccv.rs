//! Counterpart of `MpsLint/Rules/Cccv.lean`.

use super::fields::{Checks, flag, line_of, natural, number_cell, report, required_cell};
use super::sequences::sequence_target;
use crate::model::Technique;

fn check_cccv_slots(c: &mut Checks, t: &Technique, col: usize, count_key: &str, stem: &str, limit: bool) {
    let Some(n) = natural(c, t, count_key, col) else { return };
    if n > 4 {
        report(c, line_of(t, count_key), "CCCV-SLOTS", format!("{count_key} exceeds four at Ns {col}"));
        return;
    }
    let n: usize = n.digits().parse().expect("at most four");
    for i in 1..=n {
        let slot = format!("{stem}{i}");
        let ty = required_cell(c, t, &format!("{slot}_Typ"), col);
        number_cell(c, t, &format!("{slot}_Val"), col, false);
        if ty.is_some_and(|ty| ["Time", "Ewe", "Ece", "I", "Q"].contains(&ty)) {
            required_cell(c, t, &format!("{slot}_Unit"), col);
        }
        if limit {
            required_cell(c, t, &format!("{slot}_Comp"), col);
        }
    }
}

pub fn check_cccv(c: &mut Checks, t: &Technique, col: usize) {
    for (switch, limits, records, stem) in [
        ("Apply", "App_NbL", "App_Nb_R", "App"),
        ("Hold", "Hold_Nb_L", "Hold_Nb_R", "Hold"),
        ("Rest", "Rest_Nb_L", "Rest_Nb_R", "Rest"),
    ] {
        if flag(c, t, switch, col) == Some(true) {
            check_cccv_slots(c, t, col, limits, &format!("{stem}_L"), true);
            check_cccv_slots(c, t, col, records, &format!("{stem}_R"), false);
        }
    }
    check_cccv_slots(c, t, col, "Glob_Nb_L", "Glob_L", true);
    if flag(c, t, "go back", col) == Some(true) && natural(c, t, "nc", col).is_some_and(|n| n > 0) {
        // Return to the current or an earlier sequence.
        sequence_target(c, t, "Ns'", col, col + 1, false, false);
    }
}
