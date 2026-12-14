# Where `ley` looks for the glossary

`ley` looks for `GLOSSARY.toml` in the current directory. If it is not there, `ley` looks in the parent directory, and so on, up to the root of the git repository. The nearest one is the glossary.

So you can run `ley` from any directory of the repository. In this example, `ley check` in `repo/docs` reads `repo/GLOSSARY.toml`:

```text
repo/
  .git
  GLOSSARY.toml
  docs/
```

To name the file yourself, pass `--glossary FILE`. Details says what else counts as a glossary, and what `ley` will not read.

## Details

`ley` looks for a glossary in the current directory, then in each directory above it, up to and including the root of the git repository. The root is the nearest directory that holds an entry named `.git`. That entry is usually a directory. A linked worktree and a submodule have a `.git` file.

Any other kind of entry counts too, even a link that leads nowhere. `ley` never looks above the root. Where no directory at or above the current one holds `.git`, `ley` looks in the current directory only. `--glossary FILE` names the glossary, and then no search is made.

In each directory, `ley` looks for an entry named `GLOSSARY.toml` and one named `ley.toml`. `GLOSSARY.toml` is the name to give a glossary. `ley.toml` is its older name, and `ley` still reads it.

On a file system that ignores letter case, a file named `glossary.toml` or `Ley.toml` counts too. The reason is that `ley` asks for the name and the file system answers.

The nearest directory that holds either name stops the search. So a `ley.toml` in the current directory is read, and a `GLOSSARY.toml` above it is not. The same holds the other way round. A directory that holds both is not read, whatever kind of entry each one is.

`ley` does not choose between them. `ley` names the directory and both names, and reads no glossary. When one or both are symbolic links, it says so, and calls each a link.

Both may then lead to one file, and `ley` still reads neither. Two hard links to one file are two names as well, and neither is read.

The entry that stops the search may be of any kind. The entry is the glossary when it is a file, or a link to a file. `ley` reads no other kind of entry: a pipe or a device could make it wait, or read without end. When the entry is any other kind, `ley` says what it is and reads no glossary above it.

A directory is one such kind, and so is a link that leads nowhere. When `ley` cannot read the file, it says so, and reads no other.

Even a file can have no end. Some files under `/proc` on Linux never end, such as `/proc/self/pagemap`. So `ley` reads at most 1 MiB of a glossary. When a glossary holds more, `ley` says so, reads no other, and exits with 2.

The search looks at the entry before `ley` opens it, and the entry may change in between. So once the entry is open, `ley` reads it only if it is still a file. Otherwise `ley` says that it changed.

Some things can still make `ley` wait. Opening a pipe that was put in place of the entry waits for something to write to it. Reading some files waits too, as reading `/proc/kmsg` on Linux does when root runs `ley`. `ley` does not guard against these waits ([#41](https://github.com/ironblock/Ley-Lines/issues/41)).

`ley` reads what `--glossary` names, whatever kind of entry it is, up to the same 1 MiB. So a pipe or a device can make `ley` wait, but not read without end. When the file system cannot say whether a directory holds `.git`, `GLOSSARY.toml` or `ley.toml`, the search stops there, and `ley` says why. This happens, for example, when the user running `ley` may not look inside that directory.

`ley show` and `ley terms` print a glossary's text to whoever runs them, often an agent, and a glossary is read as the project's own words. A file above the repository is not the project's. Anyone who can write there could put words in front of every reader. Places like that include a shared directory, a parent checkout or a home directory.

So the search stops at the root. Three things can still lead it to a file that is not the project's:

- Where no directory at or above the current one holds `.git`, anyone who can write to a directory above can put a `.git` there. `ley` cannot tell that from a real repository. So that directory becomes the root, and `ley` reads a `GLOSSARY.toml` or `ley.toml` there when it finds none nearer.
- A `GLOSSARY.toml` or `ley.toml` in the repository may be a link that leads out of it. `ley` then reads the file that the link leads to. `ley since` does not write that file.
- You may reach the current directory through a link that leads out of the repository. The current directory is then where the link leads, and the search starts there.
