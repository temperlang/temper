//! The Rust variant's tables: every operator spelled, and every
//! connection keyed by a connected declaration of core, and every type
//! connection by a type of core.

use std::fs;
use std::path::PathBuf;
use temper_be_rust::{connected, ops};
use temper_tmpl::{DeclKind, Facts, Program, QNames, text};

#[test]
fn every_operator_is_spelled() {
    assert_eq!(ops::unspelled(), Vec::<&str>::new());
}

/// temper-tmpl's core fixture, checked against core there.
fn core() -> Program {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../temper-tmpl/tests/fixtures/core.tmpl");
    text::read(&fs::read_to_string(path).unwrap()).unwrap()
}

fn sorted_and_unique(keys: &[&str]) {
    let mut sorted = keys.to_vec();
    sorted.sort();
    sorted.dedup();
    assert_eq!(keys, sorted, "sorted and unique, for lookup");
}

#[test]
fn connections_name_core_connected_declarations() {
    let keys: Vec<&str> = connected::TABLE.iter().map(|(k, _)| *k).collect();
    sorted_and_unique(&keys);
    let p = core();
    let qnames = QNames::derive(&p);
    let connected: Vec<String> = p
        .decls
        .ids()
        .filter(|&d| p.decls.contains(d) && p.decls.get(d).facts.contains(Facts::CONNECTED))
        .filter_map(|d| qnames.get(d).map(|q| q.to_string()))
        .collect();
    for key in keys {
        // std's members this backend connects, by their keys.
        if key.starts_with("std/") {
            assert!(connected::connects_std(key), "{key} isn't in STD");
            continue;
        }
        assert!(
            connected.iter().any(|q| q == key),
            "{key} isn't connected in core"
        );
    }
}

#[test]
fn type_connections_name_core_types() {
    let keys: Vec<&str> = connected::TYPES.iter().map(|(k, _)| *k).collect();
    sorted_and_unique(&keys);
    let p = core();
    let qnames = QNames::derive(&p);
    let types: Vec<String> = p
        .decls
        .ids()
        .filter(|&d| {
            p.decls.contains(d)
                && matches!(p.decls.get(d).kind, DeclKind::Class | DeclKind::Interface)
        })
        .filter_map(|d| qnames.get(d).map(|q| q.to_string()))
        .collect();
    for key in keys {
        assert!(types.iter().any(|q| q == key), "{key} isn't a type of core");
    }
}

/// Each of core's connected members that a callback's error parameter
/// makes fail (RFC 164) has a runtime function for calls whose callback
/// may fail ([`connected::lookup_try`]), which the runtime defines.
#[test]
fn members_with_error_parameters_have_try_forms() {
    let p = core();
    let qnames = QNames::derive(&p);
    let runtime: String = (temper_be_rust::runtime::FILES.iter())
        .map(|(_, text)| *text)
        .collect();
    let generic = (p.decls.ids())
        .filter(|&d| p.decls.contains(d) && p.decls.get(d).facts.contains(Facts::CONNECTED))
        .filter(|&d| {
            (p.decls.type_params(d).iter())
                .any(|&t| temper_tmpl::declared_errors::is_error_param(&p, t))
        })
        .filter_map(|d| qnames.get(d).map(|q| q.to_string()))
        .filter(|q| connected::lookup(q).is_some());
    let mut count = 0;
    for qname in generic {
        let path = connected::lookup_try(&qname).unwrap_or_else(|| panic!("{qname}"));
        let name = path.rsplit("::").next().unwrap();
        assert!(
            runtime.contains(&format!("pub fn {name}<")),
            "{qname}: {path}"
        );
        count += 1;
    }
    assert!(count >= 10, "{count}");
}
