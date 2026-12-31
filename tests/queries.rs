// ABOUTME: Runs the queries in languages/blood against the pinned grammar.
// ABOUTME: The grammar is cloned and compiled once into target/grammar.
use std::{fs, path::PathBuf, process::Command, sync::LazyLock};
use tree_sitter::{Language, Parser, Query, QueryCursor, StreamingIterator, Tree};

const SHAPES: &str = include_str!("fixtures/shapes.blood");

static BLOOD: LazyLock<Language> = LazyLock::new(load_grammar);

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(command: &mut Command) {
    let status = command.status().unwrap();
    assert!(status.success(), "{command:?} failed");
}

fn load_grammar() -> Language {
    let manifest: toml::Table = fs::read_to_string(root().join("extension.toml"))
        .unwrap()
        .parse()
        .unwrap();
    let grammar = &manifest["grammars"]["blood"];
    let rev = grammar["rev"].as_str().unwrap();
    let dir = root().join("target/grammar").join(rev);
    let library = dir.join("blood.dylib");
    if !library.exists() {
        fs::create_dir_all(&dir).unwrap();
        let git = || {
            let mut git = Command::new("git");
            git.arg("-C").arg(&dir);
            git
        };
        run(git().args(["init", "-q"]));
        run(git().args([
            "fetch",
            "-q",
            "--depth=1",
            grammar["repository"].as_str().unwrap(),
            rev,
        ]));
        run(git().args([
            "-c",
            "advice.detachedHead=false",
            "checkout",
            "-q",
            "FETCH_HEAD",
        ]));
        let unfinished = dir.join("blood.dylib.part");
        run(Command::new("cc")
            .args([
                "-shared",
                "-fPIC",
                "-O1",
                "-w",
                "-I",
                "src",
                "src/parser.c",
                "src/scanner.c",
                "-o",
            ])
            .arg(&unfinished)
            .current_dir(&dir));
        fs::rename(unfinished, &library).unwrap();
    }
    unsafe {
        let library = Box::leak(Box::new(libloading::Library::new(library).unwrap()));
        let grammar: libloading::Symbol<unsafe extern "C" fn() -> *const ()> =
            library.get(b"tree_sitter_blood").unwrap();
        tree_sitter_language::LanguageFn::from_raw(*grammar).into()
    }
}

fn parse(source: &str) -> Tree {
    let mut parser = Parser::new();
    parser.set_language(&BLOOD).unwrap();
    parser.parse(source, None).unwrap()
}

fn query(name: &str) -> Query {
    let path = root().join("languages/blood").join(name);
    let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
    Query::new(&BLOOD, &text).unwrap_or_else(|error| panic!("{name}: {error}"))
}

/// The tag of a match and its captures, each as (capture name, text).
type Match = (Option<String>, Vec<(String, String)>);

/// Every match of a query in a source.
fn matches(name: &str, source: &str) -> Vec<Match> {
    let query = query(name);
    let tree = parse(source);
    let mut cursor = QueryCursor::new();
    let mut found = cursor.matches(&query, tree.root_node(), source.as_bytes());
    let mut out = vec![];
    while let Some(one) = found.next() {
        let tag = query
            .property_settings(one.pattern_index)
            .iter()
            .find(|setting| &*setting.key == "tag");
        let captures = one.captures().iter().map(|capture| {
            let name = query.capture_names()[capture.index as usize].to_string();
            (name, source[capture.node.byte_range()].to_string())
        });
        out.push((
            tag.and_then(|setting| setting.value.as_deref().map(str::to_string)),
            captures.collect(),
        ));
    }
    out
}

/// The texts of one capture, in the order of the source.
fn texts(name: &str, capture: &str, source: &str) -> Vec<String> {
    let all = matches(name, source)
        .into_iter()
        .flat_map(|(_, captures)| captures);
    all.filter(|(name, _)| name == capture)
        .map(|(_, text)| text)
        .collect()
}

#[test]
fn fixture_parses_without_errors() {
    assert!(!parse(SHAPES).root_node().has_error());
}

#[test]
fn every_query_fits_the_grammar() {
    for name in [
        "highlights",
        "injections",
        "brackets",
        "indents",
        "outline",
        "overrides",
        "runnables",
        "textobjects",
    ] {
        query(&format!("{name}.scm"));
    }
}

#[test]
fn highlights_tell_roles_apart() {
    let of = |capture| texts("highlights.scm", capture, SHAPES);
    assert!(of("keyword").contains(&"trait".to_string()));
    assert!(of("function").contains(&"size".to_string()));
    assert!(of("comment.doc").contains(&"/// A shape with an area.".to_string()));
    assert!(of("variant").contains(&"Small".to_string()));
    assert!(of("string").contains(&"\"a (string)\"".to_string()));
}

#[test]
fn a_method_call_is_coloured_as_a_function() {
    let source = "fn f(s: S) -> u8 { s.area() }";
    let query = query("highlights.scm");
    let tree = parse(source);
    let mut cursor = QueryCursor::new();
    let mut captures = cursor.captures(&query, tree.root_node(), source.as_bytes());
    let mut colour = None;
    // Zed takes the last capture of a node, in this order.
    while let Some((found, index)) = captures.next() {
        let capture = found.captures()[*index];
        if &source[capture.node.byte_range()] == "area" {
            colour = Some(query.capture_names()[capture.index as usize]);
        }
    }
    assert_eq!(colour, Some("function.call"));
}

#[test]
fn outline_names_every_item() {
    let names = texts("outline.scm", "name", SHAPES);
    let expected = [
        "Shape",
        "area",
        "Square",
        "side",
        "Shape",
        "Square",
        "area",
        "Size",
        "Small",
        "Large",
        "LIMIT",
        "size",
        "main",
        "\"a square's area\"",
        "\"runs `nothing` in a shell\"",
        "\"has an \\\"escape\\\"\"",
    ];
    assert_eq!(names, expected);
}

#[test]
fn brackets_in_strings_and_comments_do_not_count() {
    let opened = texts("brackets.scm", "open", SHAPES);
    let parens = opened.iter().filter(|text| *text == "(").count();
    let in_code = SHAPES.matches('(').count() - 2;
    assert_eq!(parens, in_code);
}

#[test]
fn indents_cover_fields_arguments_and_blocks() {
    let source = "struct A {\n    b: u8,\n}\n\nfn f() {\n    g(\n        1,\n    )\n    let x = [\n        1,\n    ]\n}\n";
    let mut indented = texts("indents.scm", "indent", source);
    indented.retain(|text| text.contains('\n'));
    let starts: Vec<_> = indented
        .iter()
        .map(|text| text.split('\n').next().unwrap())
        .collect();
    for start in ["struct A {", "{", "(", "["] {
        assert!(
            starts.iter().any(|line| line.ends_with(start)),
            "nothing indents after {start:?}: {starts:?}"
        );
    }
}

#[test]
fn run_buttons_are_only_beside_names_that_are_safe_in_a_shell() {
    let found = matches("runnables.scm", SHAPES);
    let run = |tag: &str| {
        let tagged = found.iter().filter(|(one, _)| one.as_deref() == Some(tag));
        let captures = tagged.flat_map(|(_, captures)| captures);
        captures
            .filter(|(name, _)| name == "run")
            .map(|(_, text)| text.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(run("blood-test"), ["a square's area"]);
    assert_eq!(run("blood-main"), ["main"]);
}

#[test]
fn doc_comments_are_read_as_markdown() {
    let source =
        "/// Adds a *small* `Square` to [these](https://example.com).\n// Not `here`.\nfn f() {}\n";
    let query = query("injections.scm");
    assert_eq!(
        query.property_settings(0)[0].value.as_deref(),
        Some("markdown-inline")
    );
    let docs = texts("injections.scm", "injection.content", source);
    assert_eq!(docs, [source.lines().next().unwrap()]);

    let mut markdown = Parser::new();
    let inline = tree_sitter_md::INLINE_LANGUAGE.into();
    markdown.set_language(&inline).unwrap();
    let tree = markdown.parse(&docs[0], None).unwrap();
    let root = tree.root_node();
    let found: Vec<_> = (0..root.named_child_count())
        .filter_map(|at| root.named_child(at as _))
        .map(|node| (node.kind(), &docs[0][node.byte_range()]))
        .collect();
    let expected = [
        ("emphasis", "*small*"),
        ("code_span", "`Square`"),
        ("inline_link", "[these](https://example.com)"),
    ];
    assert_eq!(found, expected);
}

#[test]
fn text_objects_select_bodies() {
    let bodies = texts("textobjects.scm", "function.inside", SHAPES);
    assert!(
        bodies.contains(&"s.side * s.side".to_string()),
        "{bodies:?}"
    );
    let types = texts("textobjects.scm", "class.around", SHAPES);
    assert_eq!(types.len(), 4, "{types:#?}");
    let variants = texts(
        "textobjects.scm",
        "class.inside",
        "enum Size { Small, Large }",
    );
    assert_eq!(variants, ["Small", ",", "Large"]);
    assert_eq!(
        matches("textobjects.scm", "enum Size { Small, Large }").len(),
        1
    );
}
