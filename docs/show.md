# `ley show`

`ley show` lists every name in the glossary. `ley show <name>` prints the rows with that name. Neither runs anything. Letter case is ignored, and a name of several words needs no quotes:

```console
$ cd examples/pipeline
$ ley show Package Manager
If you run
    rg -n -F packageManager shell/package.json
it will show you the package manager that the shell repository declares: 1 result.

If you run
    rg -n -F packageManager extensions/package.json
it will show you the package manager that the extensions repository declares: 1 result.
```

`ley show` prints what the row says, and does not run the command. To see what the command shows now, run the command, or run `ley check`.

Details covers a command that `ley check` does not run, who saw a command work, and a name that no row has exactly.

## Details

When no row has exactly the name asked for, `ley show` prints each row whose name contains it. A row with only a command never says its name. So when the rows carry more than one name, `ley` puts each name's rows under a sentence that names it. The names come in the order they first appear in the glossary:

```console
$ cd examples/pipeline
$ ley show quil
Rows named "Quillon":
Quillon is the codename for the nightly billing run.
  Said by maintainer on 2026-11-10.

If you run
    rg -n -F Quillon docs/glossary.md
it will show you the line of the glossary page that defines Quillon: 1 result.

Rows named "QUILLON-409":
If you run
    rg -n -F QUILLON-409 services
it will show you the line that raises error QUILLON-409: 1 result.
```

### A command that `ley check` does not run

`ley check` does not run a command that fits no shape, as [`ley check`](check.md#what-ley-check-will-run) says. `ley check` does not run a row with `rejects` either when the shape does not say what a rejection looks like. `ley show` prints such a row with one more line. The line names the key that nothing checks, `shows` or `rejects`, and gives the reason that `ley check` gives for "not checked":

```console
$ cd fixtures/valid
$ ley --glossary command-with-no-shape.toml show stage count
If you run
    rg -c -F '[stage.' pipeline.toml | sort
it will show you how many stages each file declares: 1 result.
  `ley check` does not run this command, so it never checks `shows`. The reason: `|` needs a shell, and `ley` starts none.
```

When such a row has `since`, `ley show` does not print "True since at least". It prints the date, and says that `ley check` did not check it.

### Who saw a command work

A row with `run` and no `is` may carry `said`: who saw the command show what the row says, and when. `ley show` prints each source under the command, as it prints the sources of a definition:

```console
$ cd fixtures/valid
$ ley --glossary command-with-a-source.toml show stage count
If you run
    rg -c -F '[stage.' pipeline.toml | sort
it will show you how many stages each file declares: 1 result.
  `ley check` does not run this command, so it never checks `shows`. The reason: `|` needs a shell, and `ley` starts none.
  Said by maintainer on 2026-11-10.
```

`ley check` does not read `said`. A row that `ley check` does not run is still "not checked", and `ley check --strict` still counts it.
