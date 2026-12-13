# `ley show`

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
