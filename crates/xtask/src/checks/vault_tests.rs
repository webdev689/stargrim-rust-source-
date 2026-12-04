use super::*;

fn files(list: &[&str]) -> Vec<String> {
    list.iter().map(|path| (*path).to_owned()).collect()
}

fn note(path: &str, text: &str) -> Vec<(String, String)> {
    vec![(path.to_owned(), text.to_owned())]
}

#[test]
fn links_name_their_target_before_alias_heading_or_block() {
    let text = "See [[Movement]], [[Movement|moving]], [[Movement#Engine]] and ![[ship.png]].";
    let targets: Vec<String> = wikilinks_of(text).into_iter().map(|link| link.target).collect();
    assert_eq!(targets, ["Movement", "Movement", "Movement", "ship.png"]);
}

#[test]
fn links_in_code_are_not_links() {
    let text = "`[[Not a link]]`\n```\n[[Also not]]\n```\n[[Real]]\n";
    let links = wikilinks_of(text);
    assert_eq!(links, vec![Link { target: "Real".to_owned(), line: 5, split: false }]);
}

#[test]
fn links_resolve_by_name_by_path_and_attachments_by_file_name() {
    let vault = files(&["bible/01-Game/Movement.md", "bible/Attachments/ship.png", "bible/Home.md"]);
    let text = "[[Movement]] [[01-Game/Movement]] ![[ship.png]] [[Home]]";
    assert!(check(&note("bible/Home.md", text), &vault, |_| None).is_empty());
}

#[test]
fn a_link_to_no_note_is_a_problem() {
    let vault = files(&["bible/Home.md"]);
    let problems = check(&note("bible/Home.md", "line one\n[[Missing]]\n"), &vault, |_| None);
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].line, Some(2));
    assert!(problems[0].message.contains("[[Missing]]"));
}

#[test]
fn code_refs_are_read_from_the_front_matter_only() {
    let text = "---\ntype: system\ncode:\n  - crates/core/src/engine.rs#boost\n  - \"crates/core/src/lib.rs\"\nstatus: live\n---\ncode:\n  - not/front/matter.rs\n";
    let refs: Vec<String> = code_refs_of(text).into_iter().map(|link| link.target).collect();
    assert_eq!(refs, ["crates/core/src/engine.rs#boost", "crates/core/src/lib.rs"]);
}

#[test]
fn code_refs_must_exist_and_hold_their_symbol() {
    let text = "---\ncode:\n  - crates/core/src/engine.rs#boost\n  - crates/core/src/engine.rs#idle\n  - crates/core/src/gone.rs\n---\n";
    let read = |path: &str| {
        (path == "crates/core/src/engine.rs").then(|| "pub fn boost_strength() {}\npub fn boost() {}".to_owned())
    };
    let problems = check(&note("bible/Home.md", text), &files(&["bible/Home.md"]), read);
    let messages: Vec<&str> = problems.iter().map(|problem| problem.message.as_str()).collect();
    assert_eq!(
        messages,
        ["code: crates/core/src/engine.rs defines no \"idle\"", "code: crates/core/src/gone.rs does not exist"]
    );
}

#[test]
fn a_symbol_matches_only_as_a_whole_name() {
    assert!(contains_word("fn boost() {}", "boost"));
    assert!(!contains_word("fn boost_strength() {}", "boost"));
}

#[test]
fn a_link_broken_across_two_lines_is_a_problem_obsidian_resolves_none() {
    let vault = files(&["bible/01-Game/Movement.md", "bible/Home.md"]);
    let text = "As the [[Movement]] note says ([[A Note Broken\nAcross Lines]]), and `[[not code\n`.";
    let problems = check(&note("bible/Home.md", text), &vault, |_| None);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].line, Some(1));
    assert!(problems[0].message.contains("breaks across lines"), "{}", problems[0].message);
}

#[test]
fn a_symbol_is_found_where_each_language_defines_it() {
    let rust = "pub(crate) fn boost() {}\nstruct Idle;\npub const WARP: u8 = 1;\nenum Engine {\n    Burst,\n    Drift(f32),\n}\nstruct Ship {\n    pub fuel: u8,\n}\nmacro_rules! fire { () => {} }\n";
    for symbol in ["boost", "Idle", "WARP", "Engine", "Burst", "Drift", "fuel", "fire"] {
        assert!(holds_symbol("crates/core/src/engine.rs", rust, symbol), "{symbol}");
    }
    let script = "export async function boost() {}\nexport const WARP = 1;\nexport interface Idle {\n  readonly fuel?: number;\n}\nclass Ship {\n  private aim(panel: (to: number) => void): this {\n    return this;\n  }\n  get heading(): number {\n    return 0;\n  }\n  static launch<T>(\n    ship: T,\n  ) {}\n}\n";
    for symbol in ["boost", "WARP", "Idle", "fuel", "aim", "heading", "launch"] {
        assert!(holds_symbol("tools/engine.ts", script, symbol), "{symbol}");
    }
    let python = "def boost():\n    pass\nclass Idle:\n    fuel = 1\nWARP: int = 2\n";
    for symbol in ["boost", "Idle", "fuel", "WARP"] {
        assert!(holds_symbol("tools/engine.py", python, symbol), "{symbol}");
    }
    assert!(holds_symbol("tools/engine.json", "{ \"boost\": 1 }", "boost"), "a file of no language: named anywhere");
}

#[test]
fn a_symbol_only_imported_called_or_commented_on_is_not_defined() {
    let rust = "use crate::engine::{\n    boost,\n    Idle,\n};\n// WARP is the ship's.\nfn ship() {\n    boost();\n    let fuel = Idle::new();\n}\n";
    for symbol in ["boost", "Idle", "WARP", "new"] {
        assert!(!holds_symbol("crates/core/src/ship.rs", rust, symbol), "{symbol}");
    }
    let script = "import {\n  boost,\n  type Idle,\n} from './engine.ts';\nimport { WARP } from './warp.ts';\nexport { fuel } from './fuel.ts';\n/** aim is the panel's. */\ntest('a ship', () => {\n  boost(1);\n});\n";
    for symbol in ["boost", "Idle", "WARP", "fuel", "aim", "test"] {
        assert!(!holds_symbol("tools/ship.ts", script, symbol), "{symbol}");
    }
    let python = "from engine import (\n    boost,\n    Idle,\n)\nimport warp  # fuel\nboost()\n";
    for symbol in ["boost", "Idle", "warp", "fuel"] {
        assert!(!holds_symbol("tools/ship.py", python, symbol), "{symbol}");
    }
}

#[test]
fn a_rust_name_on_a_line_of_its_own_defines_only_in_a_types_body() {
    let rust = "fn ship() {\n    launch(\n        boost,\n        fuel(1, 2),\n    );\n    let panel = Panel {\n        heading: 1,\n    };\n}\n";
    for symbol in ["boost", "fuel", "heading"] {
        assert!(!holds_symbol("crates/core/src/ship.rs", rust, symbol), "a call's argument or a literal's field");
    }
    let typed = "pub struct Panel<T>\nwhere\n    T: Copy,\n{\n    pub heading: T,\n}\nenum Engine {\n    Burst { boost: u8 },\n    Warp {\n        fuel: u8,\n    },\n    Idle = 3,\n}\n";
    for symbol in ["heading", "Burst", "Warp", "fuel", "Idle"] {
        assert!(holds_symbol("crates/core/src/engine.rs", typed, symbol), "{symbol}");
    }
    let hidden = "const OPEN: &str = \"{ // }\";\nconst SHUT: char = '}';\n/* { */\nfn ship() {\n    let raw = r#\"\" }\"#;\n    launch(\n        boost,\n    );\n}\nstruct Ship {\n    fuel: u8,\n}\n";
    assert!(!holds_symbol("crates/core/src/ship.rs", hidden, "boost"), "braces in literals and comments open nothing");
    assert!(holds_symbol("crates/core/src/ship.rs", hidden, "fuel"), "nor shut the body after them");
}

#[test]
fn a_note_line_past_the_width_is_refused_but_front_matter_code_and_tables_are_not() {
    let long = "word ".repeat(30);
    let text = format!("---\ntags: [{long}]\n---\n{long}\n```\n{long}\n```\n| {long} |\n- {long}\n# {long}\n");
    let lines: Vec<usize> = wide_lines(&text).into_iter().map(|(line, _)| line).collect();
    assert_eq!(lines, vec![4, 9]);
    let problems = check(&note("bible/Space.md", &text), &files(&["bible/Space.md"]), |_| None);
    assert_eq!(problems.len(), 2);
    assert!(problems[0].message.contains("150-character"), "{}", problems[0].message);
}
