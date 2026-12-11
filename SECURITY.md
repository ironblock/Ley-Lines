# Security

To report a security problem in `ley`, please do not open a public issue. Report it in private, through [GitHub's form for a vulnerability](https://github.com/ironblock/Ley-Lines/security/advisories/new). Only the maintainer can read a report sent there.

## What counts

Running `ley check` in a repository is meant to trust that repository as much as running `rg` or `ast-grep` there yourself does, and no more. The README says how, under [What `ley check` will run](README.md#what-ley-check-will-run). A security problem is a way past that line, such as:

- a glossary that makes `ley` start a program, or pass a flag, that no shape allows.
- a command that `ley` reads in another way than `sh` would split it into words.
- a row that makes a program read a path outside the glossary's directory, or inside `.git`.
- a glossary that makes `ley` write a file. Only `ley since` writes, and it writes only the glossary.
- a glossary, or a link, that makes `ley` wait or read without end.

Issue [#41](https://github.com/ironblock/Ley-Lines/issues/41) is a known problem of the last kind, and it is public.

## Versions

Only the newest release gets fixes.
