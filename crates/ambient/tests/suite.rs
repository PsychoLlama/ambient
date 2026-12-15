//! Every test of the compiler, as one program: each file beside this one
//! is a module of it.
//!
//! A file of `tests/` that is a program of its own links the compiler, the
//! native backend, and wasmtime again, which at a hundred files is more
//! disk than a build machine has. `autotests` is off in the manifest, so a
//! file is a test only by being named here; `every_file_is_a_module` fails
//! for one that is not.

#![allow(clippy::unwrap_used)]

mod abilities;
mod annotations;
mod binaries;
mod boundaries;
mod bounds;
mod brands;
mod build;
mod builders;
mod bundles;
mod bytes;
mod callbacks;
mod casts;
mod cells;
mod checking;
mod cleanup;
mod cli;
mod code;
mod comptime;
mod constants;
mod contracts;
mod crypto;
mod defaults;
mod depth;
mod disk;
mod encodings;
mod examples;
mod exchange;
mod fanout;
mod fetched;
mod finding;
mod footprint;
mod generated;
mod generated_modules;
mod generic_abilities;
mod generic_values;
mod generics;
mod grants;
mod groups;
mod guide;
mod handles;
mod hashing;
mod incremental;
mod intersections;
mod intrinsics;
mod iteration;
mod json;
mod lambdas;
mod library;
mod linked;
mod lints;
mod loading;
mod maps;
mod memo;
mod methods;
mod modules;
mod narrowing;
mod native_bundles;
mod native_fetched;
mod nesting;
mod network;
mod opaque;
mod operations;
mod packs;
mod parts;
mod paths;
mod performing;
mod pieces;
mod random;
mod recording;
mod reflect;
mod repositories;
mod rows;
mod runners;
mod running;
mod sets;
mod signals;
mod size;
mod snapshots;
mod sockets;
mod stdlib;
mod steps;
mod streaming;
mod support;
mod syntax;
mod syntax_runs;
mod tags;
mod tail;
mod targets;
mod task_programs;
mod tasks;
mod time;
mod tools;
mod traces;
mod trees;
mod type_matches;
mod unloading;
mod urls;
mod values_as_bytes;
mod vendoring;
mod verify;
mod waiting;
mod watching;
mod workspaces;
mod world;

/// The names of the `.rs` files beside this one, without it.
fn files() -> Vec<String> {
    let tests = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut names: Vec<String> = std::fs::read_dir(tests)
        .unwrap()
        .filter_map(|entry| entry.unwrap().file_name().into_string().ok())
        .filter_map(|name| name.strip_suffix(".rs").map(str::to_owned))
        .filter(|name| name != "suite")
        .collect();
    names.sort();
    names
}

#[test]
fn every_file_is_a_module() {
    let declared: Vec<&str> = include_str!("suite.rs")
        .lines()
        .filter_map(|line| line.strip_prefix("mod ")?.strip_suffix(';'))
        .filter(|name| *name != "support")
        .collect();
    assert_eq!(files(), declared);
}
