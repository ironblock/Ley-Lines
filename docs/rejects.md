# A command its program rejects

Some facts are that a program rejects a command. ast-grep, for one, rejects the rule `{nthChild: 2}`, which gives only a position. A row says so with `rejects` in place of `shows`. [`fixtures/rejection`](../fixtures/rejection) is a small place with such a row, and one file for its commands to run on:

```toml
[[row]]
name = "a rule needs a kind"
run = "ast-grep scan --inline-rules '{id: r, language: js, rule: {nthChild: 2}}' facts"
rejects = "a rule made only of a position"

[[row]]
name = "a rule needs a kind"
run = "ast-grep scan --inline-rules '{id: r, language: js, rule: {kind: number, nthChild: 2}}' facts"
shows = "each number that is the second of its list"
count = "some"
```

```console
$ cd fixtures/rejection
$ ley show a rule needs a kind
If you run
    ast-grep scan --inline-rules '{id: r, language: js, rule: {nthChild: 2}}' facts
ast-grep will reject it. It rejects a rule made only of a position.

If you run
    ast-grep scan --inline-rules '{id: r, language: js, rule: {kind: number, nthChild: 2}}' facts
it will show you each number that is the second of its list: 1 result or more.
$ ley check
2 rows: 2 hold.
```

`rejects` says what kind of command the program rejects, in your words, not the program's. A rule written in the command is part of it, so `rejects` may name a kind of rule, as here. `rejects` is one line with no full stop, as `shows` is. And `ley check` reports `rejects` when it repeats a value or a phrase that the program said ([rule 1](rules.md)).

## Details

What a rejection looks like is not in the row. The rejection is in the command's shape, and `ley shapes` prints it. For `ast-grep scan` it is:

- exit status 8.
- nothing printed but white space.
- a first line on standard error that starts "Error: Cannot parse rule" and a space, and goes on.

Blank lines and spaces before it do not count. Any other line does. The row holds when the program does exactly that, and differs when the command runs.

Any other failure could not run. Some examples of such a failure:

- a program too old for the command.
- a flag it does not know.
- a configuration file it cannot read or parse.

Only `ast-grep scan` has a rejection in its shape so far, so a row with `rejects` on another command is not checked. Paths are checked before the program starts, as for any row.

So a warning before the rejection makes the row could not run. An `sgconfig.yml` or `sgconfig.yaml` in the place or above it can declare custom languages. The program ast-grep prints such a warning when the user running it has not trusted those languages at that place.

A rule in such a language is rejected for that user, and may run for one who trusts the place. So `ley` does not pass the warning. `ley` does not read the configuration, so it cannot tell which languages it declares. And `ley` does not pass the warning for a rule in any other language either.

The message then quotes the rejection's line, not the warning, and says it is not a rejection as the shape describes one. Run the command to see the warning.

`ley since` works in a fresh copy of the repository, at a path nobody has trusted. So `ley since` sees the warning from a configuration file in the repository even where `ley check` does not. `ley since` does not see a configuration file above the repository, and may date a row that `ley check` reports as could not run.

`ley` does not check the program's reason. The program ast-grep starts every rule it rejects with the same line, whatever is wrong with it. So a rule with a misspelled language holds as well as one made only of a position. That is why the example has a second row: the nearest command that runs.

The two rows together show the program's reason. `ley` does not check that the second row is there. For a row that holds, `ley check -v` prints every line the program said that is not blank.

`ley since` dates a row with `rejects` as [rule 10](since.md#rule-10-what-a-row-records) says for any row. The walk goes back, commit by commit, while the program rejects the command. The walk ends at the first commit that it reaches where that is not so. For example, the walk ends at a commit where:

- a path the row names was not there yet, so the program was not started.
- a rule file given with `-r` had another form.
- a file in the place or above it in the repository made the program run the command or say something else first. Such a file is, for example, a configuration file or a utility rule it names.

`ley since` runs the program installed now. So the date says nothing about which versions of the program reject the command.

A program rejecting a command is not a refusal: a refusal is `ley` turning a glossary away.

The example's rejection is a fact about ast-grep, not about this place, so by [What belongs in a glossary](../README.md#what-belongs-in-a-glossary) it belongs with [Kung Fu](https://github.com/ironblock/Kung-Fu). For now Kung Fu keeps its facts about what ast-grep rejects in a file of facts with its own check, not in a glossary. A rejection can also be a fact about one place, as when the rule is a file in that place, given with `-r`.
