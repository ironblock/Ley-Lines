# Ley Lines

[![ci](https://github.com/ironblock/Ley-Lines/actions/workflows/ci.yml/badge.svg)](https://github.com/ironblock/Ley-Lines/actions/workflows/ci.yml)

Ley Lines is a glossary of facts about one place: a repository, an organization, a pipeline.

Ley Lines is written for a reader who was never in the room. That reader may be a new colleague. More often it is an agent that starts every session knowing nothing about the place.

Each fact is a row. A row says what a thing is and who said so, or it gives a command:

> If you run X, it will show you Y.

The row stores the command. It never stores what the command printed. So what a reader sees is the place as it is now, not as it was when the row was written. When a command stops showing what its row says, `ley check` reports the row.

## An example

[`examples/pipeline`](examples/pipeline) is a small invented place. It holds a nightly billing run with three stages and the config keys it declares. It also holds a glossary page in `docs`, two package manifests and one test. Three rows of [its `GLOSSARY.toml`](examples/pipeline/GLOSSARY.toml):

```toml
[[row]]
name = "Quillon"
is = "the codename for the nightly billing run"
said = [{ by = "maintainer", on = 2026-11-10 }]

[[row]]
name = "Quillon"
run = "rg -n -F Quillon docs/glossary.md"
shows = "the line of the glossary page that defines Quillon"

[[row]]
name = "stage"
run = "rg -n -F '[stage.' pipeline.toml"
shows = "the name of each stage of the billing run, in the order they run"
count = "some"
```

A reader asks what the glossary holds, then asks about one name:

```console
$ cd examples/pipeline
$ ley show
Quillon          what it is, how to see it
Brimstone        what it is
stage            how to see it
platform         how to see it
ingest           how to see it
reconcile        how to see it
publish          how to see it
QUILLON-409      how to see it
package manager  how to see it
cutoff_hour      how to see it
stage failure    what it is, how to see it

$ ley show quillon
Quillon is the codename for the nightly billing run.
  Said by maintainer on 2026-11-10.

If you run
    rg -n -F Quillon docs/glossary.md
it will show you the line of the glossary page that defines Quillon: 1 result.
```

Nothing was run. The reader now knows what Quillon is, who said so, and where to look. Whether to look is the reader's decision.

Whoever keeps the place runs the commands:

```console
$ cd examples/pipeline
$ ley check
15 rows: 12 hold, 3 have no command.
```

Then someone removes the `publish` stage from `pipeline.toml`, and tells nobody:

```text
$ ley check
GLOSSARY.toml:47: differs: "publish": the row says 1 result, the command showed 0
    rg -n -F -x '[stage.publish]' pipeline.toml
15 rows: 11 hold, 1 differs, 3 have no command.
```

A paragraph of documentation would still say three stages. A reader who runs the command of "stage" sees two. If someone adds a stage instead, every row holds.

## What `ley check` catches

For a row with `shows`, `ley check` compares how many results a command shows: none, one, or some. So a row that names one thing catches that thing when it is removed, renamed or duplicated. A row that lists a set holds until nothing is left of it. [How many results](docs/writing.md#how-many-results) says how to write a row for each.

`ley check` does not catch a thing that changed inside. A definition has no command, so `ley check` cannot check it. [The page on `ley check`](docs/check.md#moving-a-file-changing-a-thing-and-a-definition) gives an example of each.

## What belongs in a glossary

A fact belongs in a glossary if it is about one particular place and would be false, or mean nothing, anywhere else. Examples are what a codename refers to, where an interface is defined, which stages a pipeline has, and which line raises an error. [Which facts are worth a row](docs/writing.md#which-facts-are-worth-a-row) says when to leave such a fact out.

How to use a tool is a different kind of fact. Such a fact is true wherever the tool is installed. Such facts are the subject of a sibling project, [Kung Fu](https://github.com/ironblock/Kung-Fu).

## Install

```sh
cargo install --locked --path .
```

Run this command in a clone of this repository. The command needs Rust 1.85 or later, and installs one program, `ley`. `ley` is not on crates.io yet. `--locked` builds with the versions in `Cargo.lock`, as CI does.

`ley check` and `ley since` start the programs that the rows name. So they need [ripgrep](https://github.com/BurntSushi/ripgrep) and [ast-grep](https://ast-grep.github.io).

## Start a glossary

Write a file named `GLOSSARY.toml`. Give it a definition row and a command row, like the first two rows of the example. Then run `ley check` in its directory. [Writing a glossary](docs/writing.md) says what a row may hold.

## The commands

| command | what it does |
|---|---|
| `ley show` | Lists every name in the glossary. |
| [`ley show <name>`](docs/show.md) | Prints the rows with that name. |
| [`ley terms <path>`](docs/terms.md) | Prints the definitions whose names appear in a file. `ley terms` is for a hook. |
| [`ley check`](docs/check.md) | Runs each row's command and compares what it shows with what the row says. |
| [`ley since`](docs/since.md) | Walks back through git history, and may fill in the `since` and `sha` of a row with a command: a date, and a commit where the row held. |
| [`ley shapes`](docs/check.md#what-ley-check-will-run) | Lists the commands `ley check` will run. |
| [`ley rules`](docs/rules.md) | Prints the rules a glossary follows. |

`ley --help` describes the file. So a reader who has only the program can still learn the format.

## Read more

- [Writing a glossary](docs/writing.md): what a row holds, how to choose a name, and names that live in code.
- [The rules](docs/rules.md) that a glossary follows.
- [`ley show`](docs/show.md): what it prints for a name, and for part of a name.
- [`ley terms`](docs/terms.md): the definitions that a hook can pass to an agent.
- [`ley check`](docs/check.md): the states of a row, and which commands it runs.
- [`ley since`](docs/since.md): how it dates a row.
- [A command its program rejects](docs/rejects.md), and a row that says so with `rejects`.
- [Where `ley` looks for the glossary](docs/where-ley-looks.md), and what it will not read.
- [Status](docs/status.md): what is built, what is parked, and what was found.

## Status

Ley Lines is an early version, with the file format, the rules and six commands. `ley` does not put a row into an agent's session, choose which rows a reader needs, or follow one fact across several repositories.

When `ley check` passes, the text of a row can still be wrong. Whether a glossary helps a reader is an open question. [Status](docs/status.md) gives the evidence. `ley since` has been tried least, so run it in a clone that you can throw away.

## License

Apache-2.0. See [LICENSE](LICENSE).
