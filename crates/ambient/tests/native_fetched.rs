//! A native bundle named by its digest: fetched when a program first
//! reaches it, and held to the digest. See "Fetching" in
//! `docs/spec/releases.md` and "Layout" in `docs/spec/packages.md`.

#![allow(clippy::unwrap_used)]

use crate::support;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;

use ambient::backend::native::MACHINE;
use ambient::cli::{Chosen, Command, Link, Linker};
use ambient::hash::Hash;
use ambient::project::{Commit, OFFLINE, Offline, Snapshots, Source, digest};
use ambient::store::MemoryStore;
use support::packages::Files;
use support::scripted::Scripted;

const URL: &str = "https://example.test/app.o";
const BUNDLE: &[u8] = b"an object";

const SOURCE: &str = "use system.{os};

pub ability double(n: int): int;
extern handler double in os;

pub fn main(): int with double => double!(21);

pub fn idle(): int => 1;
";

/// A machine that keeps files by digest, and a network that serves
/// one file.
#[derive(Default)]
struct Mirror {
    served: Vec<u8>,
    kept: RefCell<BTreeMap<String, Vec<u8>>>,
    /// Each URL that was asked for.
    asked: RefCell<Vec<String>>,
}

impl Snapshots for Mirror {
    fn held(&self, _: &Hash) -> Option<PathBuf> {
        None
    }

    fn resolve(&self, source: &Source) -> Result<String, String> {
        Err(format!("nothing reaches {}", source.git))
    }

    fn fetch(&self, commit: Commit) -> Result<Hash, String> {
        Err(format!("nothing reaches {}", commit.git))
    }

    fn bytes(&self, url: &str) -> Result<Vec<u8>, String> {
        self.asked.borrow_mut().push(url.to_owned());
        Ok(self.served.clone())
    }

    fn kept(&self, digest: &str) -> Option<PathBuf> {
        let kept = self.kept.borrow().contains_key(digest);
        kept.then(|| PathBuf::from("kept").join(digest))
    }

    fn keep(&self, digest: &str, bytes: &[u8]) -> Result<PathBuf, String> {
        self.kept
            .borrow_mut()
            .insert(digest.to_owned(), bytes.to_vec());
        Ok(PathBuf::from("kept").join(digest))
    }
}

/// A linker that joins nothing, and keeps what it was asked to.
#[derive(Default)]
struct Asked(RefCell<Vec<Link>>);

impl Linker for Asked {
    fn link(&self, link: &Link) -> Result<Vec<u8>, String> {
        self.0.borrow_mut().push(link.clone());
        Ok(b"linked".to_vec())
    }

    fn run(&self, _: &[u8], _: &[String]) -> Result<i32, String> {
        Ok(0)
    }
}

/// A package whose bundle for this machine is `bundle`, as its
/// manifest says it.
fn package(bundle: &str) -> Files {
    let manifest = format!(
        "[package]\nname = \"app\"\nid = \"00000000000000000000000000000001\"\nversion = \"1.0.0\"\n\n[bin.idle]\n\n\
         [native.{MACHINE}]\n{bundle}\n"
    );
    let files = [
        ("app/ambient.toml", manifest.as_str()),
        ("app/src/main.ab", SOURCE),
    ];
    files
        .into_iter()
        .map(|(path, text)| (PathBuf::from(path), text.to_owned()))
        .collect()
}

/// A package whose bundle is the file of [`BUNDLE`]'s digest at [`URL`].
fn listed() -> Files {
    package(&format!("digest = \"{}\"\nurl = \"{URL}\"", digest(BUNDLE)))
}

/// What building the binary `bin` of `files` on `mirror` exits with, the
/// bundles the linker was handed, and what was said went wrong.
fn built(files: &Files, mirror: &dyn Snapshots, bin: &str) -> (i32, Vec<PathBuf>, String) {
    built_in("app", files, mirror, bin)
}

/// [`built`], of the package in the directory `within`.
fn built_in(
    within: &str,
    files: &Files,
    mirror: &dyn Snapshots,
    bin: &str,
) -> (i32, Vec<PathBuf>, String) {
    let build = Command::Build {
        at: Chosen::default(),
        bin: Some(bin.to_owned()),
        output: None,
    };
    let linker = Asked::default();
    let (code, world) = Scripted::within(within).execute_linked(
        files,
        &MemoryStore::new(),
        mirror,
        &linker,
        &build,
    );
    let bundles = linker
        .0
        .borrow()
        .iter()
        .flat_map(|link| link.bundles.clone())
        .collect();
    (code, bundles, world.err)
}

fn serving(served: &[u8]) -> Mirror {
    Mirror {
        served: served.to_vec(),
        ..Mirror::default()
    }
}

#[test]
fn a_bundle_a_program_reaches_is_fetched_and_kept_by_its_digest() {
    let mirror = serving(BUNDLE);
    let kept = PathBuf::from("kept").join(digest(BUNDLE));

    assert_eq!(
        built(&listed(), &mirror, "main"),
        (0, vec![kept.clone()], String::new())
    );
    assert_eq!(
        built(&listed(), &mirror, "main"),
        (0, vec![kept], String::new())
    );
    assert_eq!(*mirror.asked.borrow(), [URL]);
}

#[test]
fn a_bundle_no_program_reaches_is_not_fetched() {
    let mirror = serving(BUNDLE);

    assert_eq!(
        built(&listed(), &mirror, "idle"),
        (0, vec![], String::new())
    );
    assert!(mirror.asked.borrow().is_empty());
}

#[test]
fn a_file_that_is_not_of_the_digest_is_refused() {
    let mirror = serving(b"some other object");
    let (code, bundles, said) = built(&listed(), &mirror, "main");

    assert_eq!((code, bundles), (1, vec![]));
    assert!(said.contains(&format!("not {}", digest(BUNDLE))), "{said}");
    assert!(mirror.kept.borrow().is_empty());
}

#[test]
fn what_a_member_keeps_in_its_directory_is_used_as_it_is() {
    let bundle = format!(
        "digest = \"{}\"\nurl = \"{URL}\"\npath = \"native/app.o\"",
        digest(BUNDLE)
    );
    let mut files = package(&bundle);
    files.insert(
        PathBuf::from("app/native/app.o"),
        "being worked on".to_owned(),
    );
    let mirror = serving(BUNDLE);

    let there = vec![PathBuf::from("app/native/app.o")];
    assert_eq!(built(&files, &mirror, "main"), (0, there, String::new()));
    assert!(mirror.asked.borrow().is_empty());
}

#[test]
fn a_bundle_with_nowhere_to_fetch_it_from_is_said_to_have_none() {
    let files = package(&format!("digest = \"{}\"", digest(BUNDLE)));
    let (code, _, said) = built(&files, &serving(BUNDLE), "main");

    assert_eq!(code, 1);
    assert!(said.contains("nothing says where to fetch"), "{said}");
}

#[test]
fn what_was_fetched_beforehand_is_built_with_no_network() {
    let mirror = serving(BUNDLE);
    let fetch = Command::Fetch {
        at: Chosen::default(),
        bin: None,
    };
    let store = MemoryStore::new();
    let fetched = Scripted::within("app").execute_from(&listed(), &store, &mirror, &fetch);

    assert_eq!((fetched.0, fetched.1.err.as_str()), (0, ""));
    assert_eq!(built(&listed(), &Offline(&mirror), "main").0, 0);
    assert_eq!(*mirror.asked.borrow(), [URL]);
}

#[test]
fn a_build_with_no_network_fails_where_it_would_fetch() {
    let mirror = serving(BUNDLE);
    let (code, _, said) = built(&listed(), &Offline(&mirror), "main");

    assert_eq!(code, 1);
    assert!(said.contains(OFFLINE), "{said}");
    assert!(mirror.asked.borrow().is_empty());
}

/// A workspace of a package that was vendored, whose library calls
/// into its bundle, and a program over it that declares it with
/// `allowed` after where it is.
fn vendored(allowed: &str) -> Files {
    let manifest = |name: &str, rest: &str| {
        format!("[package]\nname = \"{name}\"\nid = \"{name}\"\nversion = \"1.0.0\"\n{rest}")
    };
    let bundle = format!(
        "[native.{MACHINE}]\ndigest = \"{}\"\nurl = \"{URL}\"",
        digest(BUNDLE)
    );
    let declared =
        format!("[dependencies]\ndep = {{ id = \"dep\", version = \"1.0.0\"{allowed} }}");
    let listed = "[workspace]\nmembers = [\"user\", \"dep\"]\n[workspace.vendored]\ndep = \"\"";
    let files = [
        ("ambient.toml", listed.to_owned()),
        ("dep/ambient.toml", manifest("dep", &bundle)),
        (
            "dep/src/lib.ab",
            "use system.{os};\npub ability double(n: int): int;\nextern handler double in os;\n\
             pub fn twice(n: int): int with double => double!(n);"
                .to_owned(),
        ),
        ("user/ambient.toml", manifest("user", &declared)),
        (
            "user/src/main.ab",
            "use dep;\npub fn main(): int with dep.double => dep.twice(21);".to_owned(),
        ),
    ];
    files
        .into_iter()
        .map(|(path, text)| (path.into(), text))
        .collect()
}

#[test]
fn a_dependency_brings_native_code_only_where_its_declaration_says_it_may() {
    let mirror = serving(BUNDLE);
    let (code, bundles, said) = built_in("user", &vendored(""), &mirror, "main");

    assert_eq!((code, bundles), (1, Vec::new()));
    let barred = "error: the program reaches native code of the package `dep`, which nothing that \
                  declares it allows. Native code is held to no grant: allowing it trusts the \
                  package with the machine.\n  \
                  where `user` declares `dep`, allow it: native = true\n";
    assert_eq!(said, barred);
    // What may not be linked is not fetched either.
    assert!(mirror.asked.borrow().is_empty());

    let allowed = built_in("user", &vendored(", native = true"), &mirror, "main");
    assert_eq!((allowed.0, allowed.2), (0, String::new()));
}
