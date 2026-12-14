# `ley show`

`ley show` lists every name in the glossary. `ley show <name>` prints the rows with that name. Neither runs anything. Letter case is ignored, and a name of several words needs no quotes:

```console
$ cd examples/pipeline
$ ley show Package Manager
If you run
    rg -n -F packageManager shell/package.json extensions/package.json
it will show you the package manager each of the two repositories declares: 2 results.
```

`ley show` prints what the row says, and does not run the command. To see what the command shows now, run the command, or run `ley check`.

When no row has exactly the name that you ask for, see Details.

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
