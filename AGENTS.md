# For agents working in this repository

## Read in first

This repository keeps a glossary of its own words, rules and places, in `GLOSSARY.toml`.

```sh
cargo build
target/debug/ley show            # every name
target/debug/ley show shape      # what one name means, and where it lives
target/debug/ley rules           # the rules a glossary follows
```

`README.md` says what the project is for. The pages in `docs/` say how each part of `ley` works.

The issues with the label [`parked`](https://github.com/ironblock/Ley-Lines/issues?q=is%3Aissue+is%3Aopen+label%3Aparked) say what is parked, and what would bring each back. Without a browser, `gh api 'repos/ironblock/Ley-Lines/issues?labels=parked&state=open&per_page=100' --jq '.[] | "\(.number) \(.title)"'` lists them. `design/` holds proposals that are not built yet.

## Before you commit

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
target/debug/ley check --strict
```

The tests start `rg`, `ast-grep` and `git`. A test that needs a missing program skips itself and says so. A test that needs the shell to limit a program's memory also skips itself and says so, when the shell cannot. Set `LEY_TEST_REQUIRE_TOOLS=1` to make either a failure.

## Before you publish text

Run each issue, and each page of docs, through the plain English skill before you publish it. The skill is [`writing-plain-english`](https://github.com/ironblock/skills/tree/main/skills/writing-plain-english), in the public repository `ironblock/skills`. Use the newest version on its `main`.

- For new text: `python3 <skill>/check.py NEW.md`
- For a rewrite of a page: `python3 <skill>/check.py OLD.md NEW.md`

`<skill>` is the folder `skills/writing-plain-english` in a clone of `ironblock/skills`. To check an issue, save its text to a file first.

Do what each "fix" line says, and read each "check" line. Then follow the rest of the skill's `SKILL.md`, because the check finds only some of what it asks. In a page that you change only in part, the lines that you write must pass. The findings in the rest of that page are not yours to fix in that change.

## When you change something

- **A refusal**, a reason `ley` refuses a glossary.
  - Add its name to `REFUSALS`.
  - Add a file to `fixtures/invalid` that earns only that refusal. The file's first line is `# refused: <refusal>`. Its second line says why, in plain words.
- **A rule**, one of the rules a glossary follows.
  - Add it to `GLOSSARY.toml` and to the list in `docs/rules.md`. A test compares the two lists.
  - `ley rules` prints the rows of `GLOSSARY.toml` whose `is` starts with "the rule that".
  - If a program can keep the rule, say in `docs/rules.md` how. A program keeps a rule in one of two ways:
    - by a refusal, when a glossary that breaks the rule cannot be read as its author meant.
    - by a state of `ley check`, when the rule is about what a row's command does.
- **A flag or a shape.** Add it to `src/shapes.toml` and add a case to `fixtures/commands.toml`. Leave out any flag that writes files, runs another program, or changes what one result means.
- **A shape's `rejection`.** Add one only after two runs of the version of the program that CI installs. One run is on a command that it rejects, and one is on a command that it fails for another reason. Add a test that runs each.
- **A test.** Test by attribute, never by wording, wherever an attribute shows the fact. An attribute is an exit status, the state of a row, the name of a refusal, or how many results a command shows.
  - The maintainer's comparison is feature detection in a browser, and not user agent sniffing. Ask what `ley` does. Do not read how it describes itself.
  - Compare the words that `ley` prints only when the words are what is tested, as in the output that the docs quote.
  - Many tests here compare more words than that. The maintainer left them on 2026-12-31, and called it a smell. For a new test, look for an attribute first.
- **What `ley` prints.** `README.md` and the pages in `docs/` quote real output, and a test compares it. Change the page in the same commit.
- **The docs.** `README.md` is for a person who is deciding whether to use `ley`, and then for a new user. The pages in `docs/` hold the rest.
  - A fact lives on one page, and other pages link to it.
  - A detail or an edge case goes on the page in `docs/` that it belongs to, never in the README.
  - A test checks that each link between the pages leads to a file, and to a heading when it names one.
  - A test fails when `README.md` has more than 1,200 words, as `wc -w` counts them. Move a detail to its page before you raise the limit.
  - A page in `docs/` starts with the common case and an example. Edge cases go under its heading `Details`.
- **What a user can see.** A change to what `ley` reads, does or prints, or to its docs, gets a line in `CHANGELOG.md`, under `## [Unreleased]`. `CONTRIBUTING.md` says how a release is made.
- **Where something lives.** If you move or rename a thing that a row in `GLOSSARY.toml` points at, `ley check` will say so. Change the row. After that commit, run `target/debug/ley since` and commit what it records.

## How to write here

- Write for a reader who was never in the room. Use short sentences, one idea in each, and plain words.
- Before you name a new thing, look for the word. `git grep -l -i -w -e WORD -e WORDs` should find no file, or almost none. Add `-e` for each plural form that `ley terms` finds. A word that is already common here would make each use of the name unclear.
- Use one term for one thing. A program rejects a command. `ley` refuses a glossary.
- Ley Lines is meant to be useful at your job. Nothing from your job goes into this repository, as an example or as something to test on. Leave out code, codenames, stage names and error strings from your job.
  - A public project is fine: name it with its version or commit.
  - Other examples use invented names.
- A row says only what its command can show, or it names who said it. If you are the one saying it, name yourself in `said`.
- A person's name in `said` means that person approved the row. Add your own name to what you write. Add another person's name only after they have told you they approve that row, and say in the commit that they did. Never add it because you think they would agree.
- Do not write a row or a note that is only what a command printed. Store the command, and let the reader run it. A note may keep a number it measured beside the command that made it. A test may hold the output it expects when the words are what is tested.
