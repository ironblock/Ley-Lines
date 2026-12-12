# Security

To report a security problem in `ley`, please do not open a public issue. Report it in private, through [GitHub's form for a vulnerability](https://github.com/ironblock/Ley-Lines/security/advisories/new). The form needs a GitHub account. Only the maintainer can read a report sent there.

## What counts

Running `ley check` in a repository is meant to trust that repository as much as running `rg` or `ast-grep` there yourself does, and no more. The docs say how, under [What `ley check` will run](docs/check.md#what-ley-check-will-run). The docs are `README.md` and the pages in `docs/`. Where the docs promise more than the program alone would give, such as refusing a glob that includes files, that promise counts too.

A security problem is a way past that line, or a way for a glossary to mislead its reader. For example:

- a glossary that makes `ley` start a program, or pass a flag, that no shape allows.
- a command that `ley` reads in another way than `sh` would split it into words.
- a row that makes a program read a path that the docs say `ley` keeps it out of.
- a glossary that makes `ley` write a file that the docs do not name. `ley since` writes the glossary and temporary files of its own. Git may also fetch objects into the repository, as the docs say.
- a glossary, or a link, that makes `ley` wait, read or use memory without end.
- text in a glossary that shows a reader something other than what it holds, in what `ley show` or `ley terms` prints.
- a search that reads a glossary from outside the repository, in a way that the docs do not name.

Issues #41 and #38 are known problems. Issue [#41](https://github.com/ironblock/Ley-Lines/issues/41) is a link that can make `ley` wait. Issue [#38](https://github.com/ironblock/Ley-Lines/issues/38) is about the configuration files that ast-grep reads.

## Versions

Only the newest release gets fixes.
