# Ley Lines

[![ci](https://github.com/ironblock/Ley-Lines/actions/workflows/ci.yml/badge.svg)](https://github.com/ironblock/Ley-Lines/actions/workflows/ci.yml)

Ley Lines is a glossary of facts about one place: a repository, an organization, a pipeline.

Ley Lines is written for a reader who was never in the room. That reader may be a new colleague. More often it is an agent that starts every session knowing nothing about the place.

Each fact is a row. A row says what a thing is and who said so, or it gives a command:

> If you run X, it will show you Y.

Or the program rejects the command, and the row says so with `rejects` (see [A command its program rejects](docs/rejects.md)).

The row stores the command. It never stores what the command printed. So what a reader sees is the place as it is now, not as it was when the row was written. When a command stops showing what its row says, `ley check` reports the row.

To install `ley`, see [Building](#building). To start a glossary, write rows like the ones in the section "An example" in a file named `GLOSSARY.toml`, and run `ley check` in its directory. The section [The file](docs/writing.md#the-file) says what a row may hold.

## An example

[`examples/pipeline`](examples/pipeline) is a small invented place. It holds a nightly billing run with three stages and the config keys it declares, a glossary page in `docs`, and two package manifests. Three rows of [its `GLOSSARY.toml`](examples/pipeline/GLOSSARY.toml):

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
count = 3
```

A reader asks what the glossary holds, then asks about one name:

```console
$ cd examples/pipeline
$ ley show
Quillon          what it is, how to see it
Brimstone        what it is
stage            how to see it
platform         how to see it
QUILLON-409      how to see it
package manager  how to see it
cutoff_hour      how to see it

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
9 rows: 7 hold, 2 have no command.
```

Then someone removes the `publish` stage from `pipeline.toml`, and tells nobody:

```text
$ ley check
GLOSSARY.toml:20: differs: "stage": the row says 3 results, the command showed 2
    rg -n -F '[stage.' pipeline.toml
GLOSSARY.toml:31: differs: "platform": the row says 3 results, the command showed 2
    rg -n '^platform' pipeline.toml
9 rows: 5 hold, 2 differ, 2 have no command.
```

A paragraph of documentation would still say three stages. A reader who runs the row's command sees two.

Moving the file that holds `interface Stage` changes nothing, with two limits. The file must stay under `services`. Neither the file nor a directory above it may be hidden or ignored.

The row that finds the interface runs `ast-grep outline`, which lists the interfaces that the files under `services` export. The row keeps the one named `Stage`.

For a row with `shows`, `ley check` compares one number: how many results a command shows. So `ley check` catches a thing that was removed, renamed or duplicated. `ley check` does not catch a thing that changed inside.

If a field of `Stage` changes its type, the row still holds, and its command shows the new type. A row points at a thing. A row does not describe it.

A definition is different. No command stands behind "Quillon is the codename for the nightly billing run", so nothing can check it. For this reason, a definition carries its sources and their dates.

## What belongs in a glossary

A fact belongs in a glossary if it is about one particular place and would be false, or mean nothing, anywhere else. Examples are what a codename refers to, where an interface is defined, which stages a pipeline has, and which line raises an error.

How to use a tool is a different kind of fact. Such a fact is true wherever the tool is installed. Such facts are the subject of a sibling project, [Kung Fu](https://github.com/ironblock/Kung-Fu).

## The commands

| command | what it does |
|---|---|
| `ley show` | Lists every name in the glossary. |
| [`ley show <name>`](docs/show.md) | Prints the rows with that name. If no row has exactly that name, see [what it prints then](docs/show.md). Letter case is ignored. A name of several words needs no quotes. Runs nothing. |
| [`ley terms <path>`](docs/terms.md) | Prints the definitions whose names appear in a file, or in standard input when `<path>` is `-`. `ley terms` is for a hook. Runs nothing. |
| [`ley check`](docs/check.md) | Runs each row's command and compares what it shows with what the row says. |
| [`ley since`](docs/since.md) | Walks back through git history and records, for each row, a commit at which it held, and a date, as [rule 10](docs/since.md#rule-10-what-a-row-records) says. `ley since` removes the date of a row that does not hold now. |
| [`ley shapes`](docs/check.md#what-ley-check-will-run) | Lists the commands `ley check` will run. |
| [`ley rules`](docs/rules.md) | Prints the rules a glossary follows. |

`ley --help` describes the file. So a reader who has only the program can still learn the format.

## Read more

- [Writing a glossary](docs/writing.md): what a row holds, a count of 0, how to choose a name, and names that live in code.
- [The rules](docs/rules.md) that a glossary follows.
- [A command its program rejects](docs/rejects.md), and a row that says so.
- [Where `ley` looks for the glossary](docs/where-ley-looks.md), and what it will not read.
- What [`ley show`](docs/show.md) prints when no row has exactly the name asked for.
- [`ley terms`](docs/terms.md), [`ley check`](docs/check.md) and [`ley since`](docs/since.md), each on a page of its own.

## Status

This is an early version. The version has the file format, the rules, and six commands.

`ley` itself delivers no row into an agent's session. `ley terms` prints the definitions whose names appear in a text, and a hook that a harness runs must pass them on. `ley` does not choose which rows a reader needs, beyond the names that appear in a text. And `ley` does not follow one fact across several repositories.

What is parked is in the issues with the label [`parked`](https://github.com/ironblock/Ley-Lines/issues?q=is%3Aissue+is%3Aopen+label%3Aparked). Each issue says what would bring its item back.

[`design`](design) holds proposals that are not built yet. The first is [rows for a working tree](design/working-tree.md), which waits on the maintainer's read. Its numbers measure how large such rows would be, not whether they help.

The second is [layers](design/layers.md): how to write facts about several versions of another project, without writing each fact again at every version. The maintainer replied to its three choices on 2026-12-06: yes to the first, with questions, and the other two are open. The note holds an account of the replies. The maintainer expects Kung Fu to build it first, and it adds nothing to `ley`.

[Kung Fu](https://github.com/ironblock/Kung-Fu) had six sessions write [glossaries for one directory of a real library](https://github.com/ironblock/Kung-Fu/tree/main/runs/babylon-lite/camera/2026-11-14-map-camera): `ley check` passed all 204 of their rows, and "46 sentences of 204 hold something the code shows is not so". For [one reader with that library's code in hand](https://github.com/ironblock/Kung-Fu/tree/main/runs/babylon-lite/camera/2026-11-15-reader), a glossary of that directory, read first, "did not help it pass and did not save reading", and in [a study of one tool](https://github.com/ironblock/Kung-Fu/blob/main/runs/ast-grep/outline/2026-11-13-fourth-a/STUDY.md) "The rows were not shown to save". Whether a glossary makes a reader faster, or right more often, is an open question.

`ley since` is the part that has been tried least. `ley since` has walked a made-up history of 401 commits, with one row. Until it has met longer ones, run it in a clone that you can throw away.

## Building

```sh
cargo install --locked --path .
```

This command needs Rust 1.85 or later, and installs one program, `ley`. `ley` is not on crates.io yet. `--locked` builds with the versions in `Cargo.lock`, as CI does.

`ley check` and `ley since` start the programs that the rows name. So they need [ripgrep](https://github.com/BurntSushi/ripgrep) and [ast-grep](https://ast-grep.github.io).

A row that uses `ast-grep outline` needs ast-grep 0.44 or later. With an older one, the row is reported as "could not run". The tests here ran with ripgrep 14.1 and ast-grep 0.51.

## License

Apache-2.0. See [LICENSE](LICENSE).
