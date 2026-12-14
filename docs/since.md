# `ley since`

For each row with a command, `ley since` walks back through git history. `ley since` may fill in two keys of the row: `since`, a date, and `sha`, a commit where the row held. `ley since` removes both keys from a row that does not hold at the current commit. Here is a row of this repository's `GLOSSARY.toml` after a run:

```toml
[[row]]
name = "glossary"
run = "ast-grep outline --type function --match '^parse$' --view signatures src"
shows = "the function that reads a glossary and reports every reason it is refused"
since = 2026-11-10
sha = "e605d06fb4f4"
```

Read the change with `git diff`, and commit it. `ley since` changes no other file. `ley since` has been tried least of the commands, so [run it in a clone that you can throw away](status.md#what-has-been-tried-least) until you trust it. Details says what it does with your files, and how it chooses what each row records.

## Details

`ley since` reads the repository and writes one file, the glossary. It puts each commit's files into a temporary directory, through an index of its own. It registers no working tree and runs none of the repository's hooks.

Your files, your index and your HEAD stay as they were. If it is stopped half way, what remains is that temporary directory.

Git checks those files out the way it would for you. So it runs the filters that your git settings name for checking files out. It also fetches what a commit needs and the clone does not have. That means large files kept by git-lfs, and files that a partial clone left out.

Those fetched files are the only things a walk adds to the repository.

### Rule 10: what a row records

For each row, the walk stops at the newest commit at which the row did not hold. The oldest commit it reached at which the row held is the found commit.

So for a row that held, broke and held again, the found commit is from after the break. What the row then records turns on what it recorded before. This table gives each case, as `decide` in `src/since.rs` has it. The first case that fits is the one that applies.

| Case | The row then records |
| --- | --- |
| The row is not checked: its command fits no shape, or it has `rejects` and its shape does not say what a rejection looks like. | what it recorded before |
| The row does not hold at the current commit. Its command shows something else, or a path it names, or the glossary's directory, is not in that commit. Or that path, through a link, leads out of the glossary's directory or into `.git`. | no date and no commit |
| Its program fails at the current commit in any other way. | what it recorded before |
| It records no date. | the found commit and its day |
| It records the found commit. | what it recorded before |
| It records an older commit. The walk stopped at that commit, or at a newer one, because the row did not hold there. | the found commit and its day |
| It records an older commit, in any other case. | what it recorded before |
| It records a newer commit, and the found commit's day is not after the recorded date. | the found commit and its day |
| It records a newer commit, and the found commit's day is after the recorded date. | the found commit, beside the recorded date |
| Its commit cannot be placed, and the clone is shallow. | what it recorded before |
| Its commit cannot be placed, and the found commit's day is before the recorded date. | the found commit and its day |
| Its commit cannot be placed, in any other case. | the found commit, beside the recorded date |

One commit is older than another when it is an ancestor of it. A recorded commit cannot be placed when the row has no `sha`, or when that commit is neither the found commit, nor older, nor newer. A squash, a shallow clone or another line of the history can do this. In a full clone, a date kept from before can be older than a break that the history shows.

A shallow clone may not have the recorded commit. A full clone has it, and may show that the row broke after it. So a shallow clone leaves such a row as it is, and says why ([#46](https://github.com/ironblock/Ley-Lines/issues/46)).

Days are committer days, in UTC, and they need not grow along the history. The output's "moved earlier" and "moved later" name cases of the table, not what the dates did. With days out of order, or of the same day, the date can move the other way, or stay.

At an older commit, the walk stops where the program could not start, did not run to its end, or printed what `ley` cannot count. The walk stops too where the program printed more than 16 MiB, or where its output stayed open after the program ended. `ley since` then says so for that row, and does not move its date later.

Nothing is then known of the row at that commit, so it is not a commit at which the row did not hold. A program that said it failed there counts as a commit at which the row did not hold. So does a path or a glossary's directory that was not there yet. So does a path that led out of the glossary's directory or into `.git`.

`ley since` judges commits, and `ley check` judges the files in front of you. A row can be about a file that is in no commit, such as a file a build writes or a file inside a submodule. Such a row can hold for `ley check` and still cannot be dated. `ley since` says that such a row does not hold at the current commit.

`ley since` walks back along first parents only. `ley since` does not enter a branch that a merge commit brought in. A row may hold on such a branch and not on the main line just before the merge. Then `ley since` dates the row by the merge commit, not by the commit on the branch.

A row that already records a commit on that branch then keeps it.

### Links, and the file it writes

The glossary may be a link, and so may a directory on the way to it. `ley since` follows a link that is in a repository only when the link leads to a place in that same repository, and not inside `.git`. The same repository means that git, asked from that place, names the same root. So a link into a submodule, or into another repository inside this one's directory, is not followed either.

A link that is in no repository, such as `/tmp` on macOS, is followed. When a link is not followed, `ley since` says why, walks no history, and writes nothing. The same holds when `--glossary` names a path through a link. The repository made the link, and you may not know where it leads.

A link is not followed either when a folder at or above it holds `.git` that git does not accept as a repository. A link from one work tree into another is not followed, even from a home directory: name the real path, or `cd` there. A `..` after a link counts from where the link leads: name the real path, or put no `..` after a link.

Before it writes, `ley since` opens the file again, and checks that its text has not changed. `ley since` reads at most one byte more than the glossary held, which is enough to see a change. Then `ley since` writes through that open file.

On Linux, macOS and other Unix systems, `ley since` also checks that the open file is the one it checked before the walk. So there, a link that takes the glossary's place during the walk is not followed. On other systems, `ley since` checks only the text, and may follow such a link.
