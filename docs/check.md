# `ley check`

`ley check` runs the command of each row and compares what the command shows with what the row says. You can run it from any directory of the repository, and each command runs in the directory of the glossary. A row with no command is not run.

```console
$ cd examples/pipeline
$ ley check
13 rows: 11 hold, 2 have no command.
```

Here the eleven rows with a command hold. When a command does not show as many results as its row says, `ley check` lists the row and its command, as [the README](../README.md#an-example) shows.

`ley check -v` also lists the rows that hold. The section Details gives the five states of a row, the exit statuses, and which commands `ley check` will run.

## Details

`ley check` leaves each row with a command in one of five states:

| state | what it means |
|---|---|
| holds | The command showed as many results as the row says: none, one, or some. For `rejects`, the program rejected the command as its shape says a rejection looks. |
| differs | The command showed more results than the row says, or fewer. For `rejects`, the command ran. |
| restates | The command showed the right number, and the row's `shows` repeats part of what it printed. Or `rejects` repeats part of what the program said. |
| could not run | The program is missing or could not start, or is too old, or said it failed. Or it was stopped by a signal, or did not finish within 60 seconds, or printed what `ley` cannot count. Or it printed more than 16 MiB, or its output stayed open after the program ended. Or a path the row names is not there, or leads out of the glossary's directory or into `.git`. For `rejects`, any failure but a rejection, such as a program too old for the command or a configuration file it cannot read or parse. |
| not checked | The command fits no shape, so `ley` did not run it. Or the row has `rejects`, and its shape does not say what a rejection looks like. |

Each command may run for 60 seconds. Then `ley` stops it, and reports that the program did not finish within 60 seconds.

`ley` keeps what a command prints in memory, to count it and to compare it with the row. So `ley` reads at most 16 MiB of what the command prints on standard output, and 16 MiB of what it prints on standard error. When the command prints more, `ley` stops it, and reports that the program printed more than 16 MiB. A person checks a row by reading what its command prints, and 16 MiB is more than 150,000 lines of 100 characters.

When the program ends and its output stays open, `ley` waits 2 seconds for the output to end. Then `ley` reports that the output did not end.

`ley check` exits with 0 when every command that ran holds. `ley check` exits with 1 when a row differs, restates or could not run, so a path that is not there gives 1. With `--strict`, a row that was not checked also counts against it. A row with no command has nothing to run, and never fails.

When `ley` refuses the glossary, `ley check` lists each problem, runs nothing, and exits with 1. When `ley check` finds no glossary, or cannot read it, it exits with 2. `ley check` exits with 2 too when it finds both `GLOSSARY.toml` and `ley.toml` in one directory.

### What `ley check` will run

`ley check` runs commands that it reads from a file. So it runs only the commands that fit a *shape*: a program, and the flags a row may pass to it. The shapes are data, in [`src/shapes.toml`](../src/shapes.toml).

```console
$ ley shapes
rg
    search text; each line printed is one result
    needs a path
    `ley` adds: --no-config --no-ignore-global --no-ignore-exclude
        --glob=![.][gG][iI][tT]
    flags: -n --line-number -N --no-line-number -i --ignore-case -s
        --case-sensitive -S --smart-case -w --word-regexp -x --line-regexp -F
        --fixed-strings -o --only-matching -l --files-with-matches --files
    options, each with a value: -e --regexp -g --glob -t --type -T --type-not
    a glob may only leave files out, as '!*.md': -g --glob

ast-grep run
    match a code pattern; each match is one result
    `ley` adds: --no-ignore global --no-ignore exclude --globs=![.][gG][iI][tT]
        --json=stream
    needs one of: -p --pattern -k --kind
    options, each with a value: -p --pattern -k --kind -l --lang --selector
        --strictness --globs
    a glob may only leave files out, as '!*.md': --globs

ast-grep scan
    match a rule; each match is one result
    `ley` adds: --no-ignore global --no-ignore exclude --globs=![.][gG][iI][tT]
        --json=stream
    needs one of: --inline-rules -r --rule
    options, each with a value: --inline-rules -r --rule --globs
    a glob may only leave files out, as '!*.md': --globs
    a rejection: exit status 8, nothing printed but white space, and a first
        line on standard error that starts "Error: Cannot parse rule "

ast-grep outline
    list the symbols in files; each top-level symbol is one result
    `ley` adds: --no-ignore global --no-ignore exclude --globs=![.][gG][iI][tT]
        --json=stream
    options, each with a value: -l --lang --items --type --match --view --globs
    a glob may only leave files out, as '!*.md': --globs

Paths are relative and stay inside the glossary's directory, and out of `.git`.
A command that fits no shape is shown to readers but never run.
```

A list of allowed programs would not be enough. `rg --pre` makes `rg` run another program on every file. So a shape lists flags, and a command with a flag its shape does not list is not checked. `--hidden` and `--no-ignore` are left out for a different reason: they search `.git` and build output, which differ from one clone to the next.

A command that fits no shape is still a valid row. `ley check` reports it as "not checked". `ley show` prints one more line under it. The line says that `ley check` does not run the command, and gives the reason, as [`ley show`](show.md#a-command-that-ley-check-does-not-run) shows.

[`fixtures/commands.toml`](../fixtures/commands.toml) lists commands that run and commands that are not checked, each with its reason. A command that is not checked is not a refusal: the glossary is still read, and the other rows are checked.

`ley` starts each program directly, with no shell, in the glossary's directory, with nothing on standard input. `ley` adds flags to each program so that a count depends on the repository and not on the machine. That means no personal ripgrep configuration file, no personal list of ignored files, and no search inside `.git`. The row itself never carries those flags.

One gap is known: a personal `.ignore` file in a directory above the repository still applies. A test compares how `ley` and a real `sh` split each fixture command into words. The two splits must agree.

Before it starts a program, `ley` looks at each path the row names. A path that is not there is reported. So is a path that a link leads out of the glossary's directory: what is there is not the same for every reader.

`ley` keeps a row out of `.git` for the same reason. A row may not name a path inside it, and a link may not lead into it. The same holds in any mix of capitals: on many machines `.GIT` is `.git`.

A search does not enter `.git` either, at any depth. An ignore file, such as `.ignore`, can name `.git` as a path to search. `ley` adds a glob that leaves out each entry named `.git`, in any mix of capitals. That glob outranks every ignore file.

The glob leaves out nothing else. Where an ignore file names `.git`, the row's command, run by hand, may find more than `ley` counts.

A row's glob may only leave files out, as in `-g '!*.md'`. A glob that includes files, even one as plain as `*`, makes both programs search what git ignores and what is hidden, `.git` among it. `ley` does not run such a row.

`ley` does not mend such a row with a glob of its own. `ley` would then be checking another search than the one the row shows.

A row that uses `ast-grep outline` needs ast-grep 0.44 or later. With an older one, the row is reported as "could not run". The tests here ran with ripgrep 14.1 and ast-grep 0.51.

A type or a language names a kind of file, as `-t toml` and `-l js` do. Each also reads hidden files of that kind. Neither enters a hidden directory, `.git` among them, and neither reads what git ignores.

Running `ley check` in a repository trusts that repository as much as running `rg` or `ast-grep` there yourself does. `ley check` does not trust the repository more. Without `--glossary`, `ley` looks for a glossary only from the current directory up to the repository root. A link can still lead the search out of the repository: [Where `ley` looks for the glossary](where-ley-looks.md) says how.

### Moving a file, changing a thing, and a definition

This part is about the row for `interface Stage` in [the example's glossary](../examples/pipeline/GLOSSARY.toml).

Moving the file that holds `interface Stage` changes nothing, with two limits. The file must stay under `services`. Neither the file nor a directory above it may be hidden or ignored.

The row that finds the interface runs `ast-grep outline`, which lists the interfaces that the files under `services` export. The row keeps the one named `Stage`.

If a field of `Stage` changes its type, the row still holds, and its command shows the new type. A row points at a thing. A row does not describe it.

A definition is different. No command stands behind "Quillon is the codename for the nightly billing run", so nothing can check it. For this reason, a definition carries its sources and their dates.
