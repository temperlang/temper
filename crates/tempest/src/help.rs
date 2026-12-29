//! What `temper help` prints: the commands, each with a line, as Kotlin
//! Temper's `temper help` lists them, and each command's options, with
//! Kotlin's names, short forms, and defaults.

/// Each command, alphabetically, with its line in `temper help`, and
/// whether tempest has it yet.
pub const COMMANDS: &[(&str, &str, bool)] = &[
    (
        "build",
        "Brings Temper libraries under the work root up to date.",
        true,
    ),
    (
        "bump",
        "Changes libraries' versions in their configs, by bump specifiers.",
        true,
    ),
    (
        "bundle",
        "Builds the work root, then makes its libraries' bundles for publishing.",
        true,
    ),
    (
        "doc",
        "Generates documentation for Temper libraries (not available yet).",
        false,
    ),
    (
        "fmt",
        "Lays out Temper source files in the standard style.",
        true,
    ),
    ("help", "Prints help text for a command and exits.", true),
    (
        "init",
        "Generates initial contents for a Temper project.",
        true,
    ),
    (
        "license",
        "Displays the copyright and license attributions for the Temper toolchain and documentation.",
        true,
    ),
    (
        "licenses",
        "Displays dependencies and licenses bundled with them.",
        true,
    ),
    (
        "lsp",
        "Starts the language server over standard input and output (as serve).",
        true,
    ),
    ("repl", "Interactive shell for Temper code.", true),
    (
        "run",
        "Loads the named Temper-built library after processing libraries in the work root.",
        true,
    ),
    (
        "serve",
        "Starts the Temper language server, expecting to be called from a language client.",
        true,
    ),
    ("test", "Runs the tests with the configured backends.", true),
    ("version", "Reports Temper's version.", true),
    (
        "watch",
        "Like build, but keeps running, rebuilding as files change (not available yet).",
        false,
    ),
];

/// `temper help`, without a command.
pub fn overview() -> String {
    let mut out = String::from(
        "temper, Temper's command line tool.\n\
         \n\
         usage: temper COMMAND [OPTION]...\n\
         \n\
         Commands:\n",
    );
    for (name, line, _) in COMMANDS {
        out.push_str(&format!("    {name} - {line}\n"));
    }
    out.push_str("\n`temper help COMMAND` or `temper COMMAND --help` shows a command's options.\n");
    out
}

const WORKROOT: &str = "    -w, --workroot DIR
            Root directory to scan for Temper libraries; each
            config.temper.md under it starts one. By default, found by
            searching up from the current directory for the nearest
            directory holding a temper.out directory, or else the
            farthest holding a config.temper.md.
";

const IGNOREFILE: &str = "    -ign, --ignorefile FILE
            A file like .gitignore whose patterns, relative to its own
            directory, say what isn't a source file, with the last word
            over the .gitignore and .temperignore files that temper
            always reads.
";

const BACKEND: &str = "    -b, --backend BACKEND
            A backend; may be given more than once: cpp, csharp, java,
            js, lua, py, or rust.
";

const NO_CONNECTED: &str = "    --no-connected
            Use @connected functions' Temper bodies, where they have
            one, instead of connected code.
";

const VERBOSE: &str = "    -v, --verbose
            Say more, including hints: advice about correct code, such
            as an unnecessary type check, which editors show anyway.
";

const LOGFORMAT: &str = "    --logformat text|json
            text (the default) for people; json for one JSON record
            per line, as Kotlin's.
";

const TIMEOUT: &str = "    --timeout S|none
            On a backend, the seconds each command its tools start (a
            tests file, a build) may take, killed with what it started
            if it runs over; as TEMPER_TIMEOUT. none for no limit.
";

const CLEAN: &str = "    --clean
            On a backend, build everything afresh: remove its build
            directories (CMake's, Cargo's target, MSBuild's bin and obj,
            javac's classes) first, rather than rebuilding only what
            changed.
";

const PROD: &str = "    --prod
            Build for production, leaving out test code (Temper RFC
            685; for now, this changes nothing).
";

const STD: &str = "    --std DIR
            Read std from DIR instead of the copy built in.
";

const TIMINGS: &str = "    --timings
            At the end, print to stderr the time each phase took, per
            library: loading its files, the settle loop's rounds with
            their steps, checks, tmpl, and each backend's translation.
";

use temper_frontend::interp::TEST_FUEL;

/// A command's help, or `None` for a command there isn't.
pub fn command(name: &str) -> Option<String> {
    let text = match name {
        "build" => format!(
            "usage: temper build [OPTION]...\n\
             \n\
             Brings Temper libraries under the work root up to date, writing\n\
             temper.out/BACKEND/LIBRARY for each backend.\n\
             \n\
             Options:\n\
             {WORKROOT}{IGNOREFILE}\
             \x20   -o, --output-directory DIR\n\
             \x20           Write each backend's directory under DIR instead of the\n\
             \x20           work root's temper.out.\n\
             {BACKEND}\
             \x20           Defaults to csharp, java, js, lua, py, and rust.\n\
             {NO_CONNECTED}{PROD}{VERBOSE}{LOGFORMAT}{STD}{TIMINGS}"
        ),
        "bump" => format!(
            "usage: temper bump [OPTION]... NAME@SPEC...\n\
             \n\
             Changes each library's version, in its config.temper.md, by a bump\n\
             specifier: NAME is the library's dashed name, and SPEC changes\n\
             separated by commas, as my-lib@patch or 'my-lib@major, pre=wip'.\n\
             It changes only the version's string literal; a version that is\n\
             computed, or a config with none, is refused, saying where. It\n\
             prints each version's line as it was and as it is. If any library\n\
             can't be bumped, it says why for each, and changes nothing.\n\
             \n\
             Options:\n\
             \x20   --dry-run\n\
             \x20           Check everything and print what would change, but\n\
             \x20           write nothing.\n\
             {WORKROOT}{LOGFORMAT}{STD}{TIMINGS}"
        ),
        "bundle" => format!(
            "usage: temper bundle -o DIR [OPTION]...\n\
             \n\
             Builds the work root, then makes NAME-VERSION.tar.gz for each library\n\
             in it, a bundle for publishing; --library or --exclude-library may\n\
             narrow which. VERSION is its config's, or 0.0.0-unversioned where it\n\
             gives none, without any build identifiers (+...). A bundle holds its\n\
             translation for each backend; in workroot-snapshot, the files the\n\
             build read for it and the libraries it uses; in readmes and legalese,\n\
             any READMEs and license files its extras give; and in .tempermeta,\n\
             each file's SHA-256, dirHashes, the compiler, the Git commit checked\n\
             out, and any files that aren't as that commit has them, which keep\n\
             the bundle from being published, quietly unless --strict-rev is\n\
             given. It doesn't run the tests; run temper test first. It prints\n\
             each bundle's SHA-256 and path. If any library can't be bundled,\n\
             it says why for each, and writes no bundle.\n\
             \n\
             Options:\n\
             {WORKROOT}\
             \x20   --library NAME\n\
             \x20           A library to bundle, by its dashed name, and not the\n\
             \x20           others. May be given more than once.\n\
             \x20   --exclude-library NAME\n\
             \x20           A library not to bundle, by its dashed name, as an\n\
             \x20           example or a tool that isn't published, the others\n\
             \x20           being bundled. May be given more than once, but not\n\
             \x20           with --library.\n\
             \x20   --bundle-extras JSON\n\
             \x20           What goes in bundles that isn't source, and may be\n\
             \x20           outside the work root: legalese, as LICENSE and\n\
             \x20           NOTICE files, in every bundle's legalese directory;\n\
             \x20           and by library, READMEs, in its bundle's readmes\n\
             \x20           directory, as {{\"legalese\": [\"LICENSE\"], \"libraries\":\n\
             \x20           {{\"foo\": {{\"readmes\": [\"README.md\"]}}}}}}. Paths are from\n\
             \x20           the current directory. In the bundle, each is named\n\
             \x20           by its path from the deepest directory holding it,\n\
             \x20           the others, and the work root.\n\
             \x20   --strict-rev\n\
             \x20           Abort unless a locally installed git shows that no\n\
             \x20           file the build read is untracked or unstaged: each\n\
             \x20           is as the commit checked out has it.\n\
             {BACKEND}\
             \x20           Defaults to csharp, java, js, lua, py, and rust.\n\
             \x20   -o, --output-directory DIR\n\
             \x20           Where to write the bundles. Required: the current\n\
             \x20           directory is often the work root, where the next\n\
             \x20           temper bundle would scan them.\n\
             {PROD}\
             {LOGFORMAT}{STD}{TIMINGS}"
        ),
        "test" => format!(
            "usage: temper test [OPTION]... [DIR]\n\
             \n\
             Runs the libraries' tests on each backend given, in turn, or on the\n\
             interpreter. DIR, if given, is where the work root's search starts.\n\
             \n\
             Options:\n\
             {WORKROOT}{IGNOREFILE}\
             \x20   --library NAME\n\
             \x20           Only this library's tests, by its dashed name, as foo-bar.\n\
             \x20   -b, --backend BACKEND\n\
             \x20           A backend, or interp for the interpreter; may be given\n\
             \x20           more than once. Defaults to interp.\n\
             \x20   --fuel N|none\n\
             \x20           On the interpreter, the steps each test may take, and the\n\
             \x20           top-level code before them (default {TEST_FUEL}); a test\n\
             \x20           that runs out fails alone. none for no limit.\n\
             {TIMEOUT}\
             \x20           Default 600.\n\
             {CLEAN}{NO_CONNECTED}{VERBOSE}{LOGFORMAT}{STD}{TIMINGS}"
        ),
        "run" => format!(
            "usage: temper run --library NAME -b BACKEND [OPTION]...\n\
             \n\
             Builds the work root's libraries for the backend, then runs the named\n\
             library's top level with the backend's language, or on the interpreter\n\
             with -b interp.\n\
             \n\
             Options:\n\
             \x20   --library NAME\n\
             \x20           The library to run, by its dashed name (required).\n\
             \x20   -b, --backend BACKEND\n\
             \x20           cpp, csharp, java, js, lua, py, rust, or interp (required).\n\
             {WORKROOT}{IGNOREFILE}\
             \x20   -o, --output-directory DIR\n\
             \x20           As for build.\n\
             {TIMEOUT}\
             \x20           The program itself has none by default; each step that\n\
             \x20           builds it, 600.\n\
             {CLEAN}{NO_CONNECTED}{VERBOSE}{LOGFORMAT}{STD}{TIMINGS}"
        ),
        "init" => "usage: temper init [-o DIR]\n\
             \n\
             Generates a new project: DIR/src/config.temper.md and a first source\n\
             file, DIR/src/NAME.temper.md, where NAME is DIR's name, dashed.\n\
             \n\
             Options:\n\
             \x20   -o, --output-directory DIR\n\
             \x20           New or empty directory in which to create the project;\n\
             \x20           defaults to the current directory.\n"
            .to_string(),
        "serve" | "lsp" => format!(
            "usage: temper {name} [--std DIR]\n\
             \n\
             Starts the Temper language server, talking to its client over standard\n\
             input and output. `serve` and `lsp` are the same.\n\
             \n\
             Options:\n\
             \x20   --port N\n\
             \x20           A TCP port to serve on; not available yet: the server talks\n\
             \x20           over standard input and output only, so it says so and stops.\n\
             \x20   --tokens add|full|none\n\
             \x20           Semantic tokens; none are sent yet, so all\n\
             \x20           three are as none.\n\
             {STD}"
        ),
        "fmt" => format!(
            "usage: temper fmt [--check] [-ign FILE] [PATH]...\n\
             \n\
             Lays out Temper source in the standard style, rewriting each .temper\n\
             and .temper.md file that needs it; in .temper.md files, only Temper\n\
             code blocks. A directory means the files under it, skipping\n\
             temper.out, temper.keep, hidden directories, symbolic links and\n\
             other entries that aren't regular files, and what .gitignore and\n\
             .temperignore files (those above it too, up to its git repository's\n\
             root), and --ignorefile's, list; no PATH means the current\n\
             directory. Files and links named are formatted all the same.\n\
             Each file is written whole or not at all.\n\
             \n\
             It sets spacing, indentation, and blank lines, and keeps line breaks\n\
             as written except in bracketed lists, which its trailing commas and\n\
             line breaks lay out, and blocks over several lines, which get one\n\
             statement per line. Strings never change, and comments' text only\n\
             loses trailing space and moves with its lines (a doc comment gets a\n\
             `*` gutter, lined up). Code that doesn't parse, has a carriage return\n\
             without a line feed, or that formatting would change the meaning of,\n\
             is left as written, with an error. Exits with 1 if a file couldn't\n\
             be formatted.\n\
             \n\
             Options:\n\
             \x20   --check\n\
             \x20           Change nothing; list the files that need formatting,\n\
             \x20           and exit with 1 if there are any.\n\
             {IGNOREFILE}"
        ),
        "help" => "usage: temper help [COMMAND]\n\
             \n\
             Prints the commands, or a command's options.\n"
            .to_string(),
        "version" => "usage: temper version\n\nReports Temper's version, the commit it was built from, and whether\nthat commit's files had changes, as in 1.2.0-alpha.0.34 (3f2b063, modified).\n".to_string(),
        "license" => "usage: temper license\n\n\
             Displays the copyright and license attributions for the Temper\n\
             toolchain and documentation.\n"
            .to_string(),
        "licenses" => "usage: temper licenses\n\n\
             Displays the third-party crates built into temper and their licenses.\n"
            .to_string(),
        "repl" => format!(
            "usage: temper repl [OPTION]...\n\
             \n\
             Reads Temper a line at a time, running each complete input on the\n\
             interpreter against what earlier inputs declared, and printing its\n\
             result as interactive#N: value. A line ends an input unless a\n\
             bracket, a multi-quoted string, or a block comment is still open.\n\
             Ctrl-C stops the input running; Ctrl-D ends the session.\n\
             \n\
             On a terminal, lines are edited, with history, Tab completion,\n\
             a signature hint, and highlighting. The REPL's own functions:\n\
             help() says what it offers, and help(\"name\") a declaration's\n\
             docs; describe(n, step) shows input n at one of the compiler's steps;\n\
             translate(n, lang) prints it translated; runTests() runs input\n\
             0's tests again, against the newest declarations\n\
             (docs/tools/repl.md).\n\
             \n\
             Inputs import std, the work root's libraries by name, and\n\
             directories relative to the current one, as import(\"./shapes\");\n\
             importing runs that code's top level. On a terminal, what's\n\
             logged is shown with control characters escaped.\n\
             \n\
             Options:\n\
             \x20   -w, --workroot DIR\n\
             \x20           The work root whose libraries inputs can import, by name.\n\
             \x20           By default, the work root around the current directory, as\n\
             \x20           for build, if there is one.\n\
             \x20   --no-workroot\n\
             \x20           No work root: inputs import only std, and paths relative to\n\
             \x20           the current directory.\n\
             {IGNOREFILE}\
             \x20   -e, --exec-before CODE\n\
             \x20           An input to run before reading any; may be given more than\n\
             \x20           once.\n\
             \x20   --separator newline|semisemi|eof\n\
             \x20           What ends an input: a line break outside brackets and strings\n\
             \x20           (the default), ;; at the end of a line, or the end of all\n\
             \x20           input.\n\
             \x20   --prompt normal|hide\n\
             \x20           Whether to prompt with $; by default, only when standard\n\
             \x20           input is a terminal.\n\
             \x20   --color auto|always|never\n\
             \x20           Whether to color output: by default, only on a terminal,\n\
             \x20           unless NO_COLOR is set, TERM is dumb, or CI is set.\n\
             \x20   --no-history\n\
             \x20           Neither read nor keep the history of what's typed, which\n\
             \x20           is otherwise kept, owner-only, in the platform's data\n\
             \x20           directory (temper/repl-history.txt).\n\
             \x20   --fuel N|none\n\
             \x20           The steps each input may take (default none).\n\
             \x20   -b, --backend BACKEND\n\
             \x20           A backend language's own REPL, with the work root's\n\
             \x20           libraries loaded; not available yet.\n\
             {VERBOSE}{STD}"
        ),
        "watch" | "doc" => format!("{}\n", crate::not_yet_command(name)),
        _ => return None,
    };
    Some(text)
}
