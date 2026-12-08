//! Counterpart of `MpsLint/Lint.lean`.

use crate::model::{Diagnostic, Document, Technique, is_modular_control};
use crate::rules::cccv::check_cccv;
use crate::rules::device::{check_device_rows, device_profile};
use crate::rules::ec_lab_layout::check_ec_lab_layout;
use crate::rules::fields::Checks;
use crate::rules::linked::{check_loop, check_wait};
use crate::rules::modular_control::check_modular_control;
use crate::rules::modulo_bat::check_modulo_bat;
use crate::rules::native_rows::{check_native_rows, check_technique_references};
use crate::rules::sequences::check_sequence_table;
use crate::rules::standard::check_standard;
use crate::text::Nat;

fn check_technique(c: &mut Checks, t: &Technique, previous: &[Nat], doc: &Document) {
    check_sequence_table(c, t);
    check_ec_lab_layout(c, t, doc.ec_lab_release.as_ref(), doc.software);
    let native = doc.native_release();
    let native = native.as_deref();
    if let Some(release) = native {
        check_native_rows(c, t, release);
        check_technique_references(c, t, release);
    }
    let limit = device_profile(doc.device.as_deref(), doc.ec_lab_release.as_ref());
    let limit = limit.as_ref();
    check_device_rows(c, limit, t);
    let size = t.sequence_count().unwrap_or(1);
    match t.name.as_str() {
        "Loop" => check_loop(c, t, previous, native.is_some()),
        "Wait" => (0..size).for_each(|col| check_wait(c, t, col, previous)),
        "CCCV cycling" => (0..size).for_each(|col| check_cccv(c, t, col)),
        "Modulo Bat" => check_modulo_bat(c, t, native, limit),
        name if is_modular_control(name) => check_modular_control(c, t),
        _ => check_standard(c, t, size, native, limit),
    }
}

/// The parser's diagnostics followed by those of every technique, in file order.
pub fn lint(doc: &Document) -> Vec<Diagnostic> {
    let mut result = doc.diagnostics.clone();
    let mut previous = Vec::new();
    for t in &doc.techniques {
        check_technique(&mut result, t, &previous, doc);
        if let Some(n) = &t.number {
            previous.push(n.clone());
        }
    }
    result
}
