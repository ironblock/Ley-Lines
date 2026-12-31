# Changelog

This file lists the changes in each version of `ley` that a user can see, newest first. Its form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and its versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Before 1.0.0, a new minor version can change what `ley` reads or prints.

## [Unreleased]

### Added

- A row with `run` and no `is` may carry `said`: who saw the command show what the row says, and when. `ley show` prints "Said by … on …" under the command. ([#69](https://github.com/ironblock/Ley-Lines/pull/69))
- Before, `ley` refused `said` on a row with no `is`. On a row with `is`, `said` still names the sources of `is`. ([#69](https://github.com/ironblock/Ley-Lines/pull/69))

### Changed

- **`count` is 0, 1 or `"some"`.** `count = "some"` holds when the command shows one result or more. `ley` refuses a glossary where `count` is 2 or more, because a tally goes out of date when a thing is rightly added. A row that lists a set takes `count = "some"`, and each thing in it that must stay takes a row of its own. [How many results](docs/writing.md#how-many-results) says how to change each kind of row. An older `ley` refuses a glossary with `count = "some"`. ([#74](https://github.com/ironblock/Ley-Lines/pull/74))
- `ley terms` says when the glossary has commands for a name. Under each definition of the name, it prints "The glossary also has 2 commands for "*name*", and ley show prints them." ([#70](https://github.com/ironblock/Ley-Lines/pull/70))
- `ley terms` still prints no command. Before, a hook that passed on what `ley terms` prints gave no sign that commands exist. ([#70](https://github.com/ironblock/Ley-Lines/pull/70))
- `ley show` marks a row whose command `ley check` does not run. After the sentence "it will show you …" or "… will reject it", it prints "`ley check` does not run this command, so it never checks `shows`." (or `rejects`), and then the reason that `ley check` gives for "not checked". Before, such a row looked the same as one that `ley check` runs. ([#68](https://github.com/ironblock/Ley-Lines/pull/68))
- For such a row, `ley show` no longer prints "True since at least" for `since`. It prints "`since` says <date>, and `ley check` did not check that date either." ([#68](https://github.com/ironblock/Ley-Lines/pull/68))

### Documentation

- `docs/writing.md` says [which facts are worth a row](docs/writing.md#which-facts-are-worth-a-row), and how a row can point at the test that shows what a thing does. The example has one such row and its test. ([#73](https://github.com/ironblock/Ley-Lines/issues/73))
- The design note on rows for a working tree, `design/working-tree.md`, is shelved. It now says so in its first line, and `docs/status.md` says so too. ([#71](https://github.com/ironblock/Ley-Lines/pull/71))
- The README is now for a person who is deciding whether to use `ley`, and then for a new user. It is about 1,000 words. Its details moved to the pages in `docs/`, and the full status is on a new page, `docs/status.md`. ([#66](https://github.com/ironblock/Ley-Lines/pull/66))
- Each page in `docs/` now starts with the common case and an example. Edge cases follow under a heading `Details`. ([#66](https://github.com/ironblock/Ley-Lines/pull/66))
- The README, rule 10 in `docs/rules.md` and the table of keys now use the words of the rule "earliest known": "a date, and a commit where the row held". The short help of `ley since` now reads "Fill in `since` and `sha` for each row with a command". ([#66](https://github.com/ironblock/Ley-Lines/pull/66))
- The README is shorter. It says what Ley Lines is, gives the example, and says what belongs in a glossary. It also lists the commands, gives the status, and says how to build `ley`. ([#63](https://github.com/ironblock/Ley-Lines/pull/63))
- The rest of the README is now on pages in `docs/`. `ley show`, `ley terms`, `ley check` and `ley since` each have a page. Other pages cover the file, the rules, a command its program rejects, and where `ley` looks for the glossary. ([#63](https://github.com/ironblock/Ley-Lines/pull/63))
- The text moved word for word. Only links, headings and pointers changed, and three phrases next to new links were reworded, and the parts of `docs/since.md` are in a new order. Two sentences that were in two places are now in one. ([#63](https://github.com/ironblock/Ley-Lines/pull/63))
- `ley since --help` names the page of the Ley Lines repository that gives each case, in place of the README. ([#63](https://github.com/ironblock/Ley-Lines/pull/63))
- In what `ley rules` prints, the rule "earliest known" no longer points at the README. ([#63](https://github.com/ironblock/Ley-Lines/pull/63))
- The table of keys in `docs/writing.md` says that a row needs `run` to carry `since` and `sha`, and that a row with `sha` needs `since`. Rule 10 in `docs/rules.md` links to it. ([#65](https://github.com/ironblock/Ley-Lines/pull/65))

## [0.3.0] - 2026-12-11

### Added

- A row may have the key `instead`, a list of the names used in its place. A row with `instead` is a retired name. `ley show` prints it with the line "Used in its place: …". ([#61](https://github.com/ironblock/Ley-Lines/pull/61))
- `ley` refuses a glossary where `instead` is on a row with no `is`, is empty, or has an empty name. The refusal is named `instead`. ([#61](https://github.com/ironblock/Ley-Lines/pull/61))

### Changed

- `ley terms` leaves out a row with `instead`. The old name is usually a plain word, and such a row would print wherever that word appears. ([#61](https://github.com/ironblock/Ley-Lines/pull/61))
- `ley rules` leaves out a row with `instead`, because a retired rule is not one that the glossary follows. ([#61](https://github.com/ironblock/Ley-Lines/pull/61))
- `ley terms` finds a name in its plural, so "stage" is found in "stages", "box" in "boxes", and "glossary" in "glossaries". Before, it found no plural. ([#61](https://github.com/ironblock/Ley-Lines/pull/61))

### Documentation

- `README.md` has a part on names. It says what a name is and how to look up a word. It also says how to keep a row for an old name. ([#61](https://github.com/ironblock/Ley-Lines/pull/61))
- `AGENTS.md` asks that a new name be looked up first, with `git grep`. ([#61](https://github.com/ironblock/Ley-Lines/pull/61))

## [0.2.3] - 2026-12-11

### Security

- `ley` keeps every search out of `.git`, in any mix of capitals, whatever an ignore file in the repository says. Before, an ignore file could lead rg or ast-grep into `.git`. ([#57](https://github.com/ironblock/Ley-Lines/pull/57))
- `ley check` and `ley since` read at most 16 MiB of each stream that a row's program prints. A program that prints more is stopped, and its row could not run. Before, `ley` kept all of it in memory. ([#59](https://github.com/ironblock/Ley-Lines/pull/59))
- After a row's program ends, `ley` waits 2 seconds for its output to end. If it does not end, the row could not run. Before, a child that held the output open could make `ley` wait past its limit of 60 seconds. ([#59](https://github.com/ironblock/Ley-Lines/pull/59))
- `ley` reads at most 1 MiB of a glossary, and reads none that holds more. Before, a glossary that was a link to a file without end made `ley` read until memory ran out. ([#59](https://github.com/ironblock/Ley-Lines/pull/59), [#41](https://github.com/ironblock/Ley-Lines/issues/41))
- `ley since` writes a glossary only inside the repository that holds it, and never inside `.git`. `ley since` does not write through a link that leads anywhere else, also when `--glossary` names it, and it says why. It reads and writes the glossary through one open file, so a link put in its place during the walk is not followed. ([#58](https://github.com/ironblock/Ley-Lines/pull/58))

### Fixed

- Once a found glossary is open, `ley` reads it only if it is still a file. ([#59](https://github.com/ironblock/Ley-Lines/pull/59))
- In a shallow clone, `ley since` may not find the commit that a row records, or the row may record none. `ley since` then leaves the row as it is. A full clone can then still move the date later. ([#58](https://github.com/ironblock/Ley-Lines/pull/58), [#46](https://github.com/ironblock/Ley-Lines/issues/46))

### Documentation

- The row for `sha` now says "at which the row held", in place of "at which its command showed what the row says". The old words fit a row with `rejects` badly, because its command shows no results. ([#56](https://github.com/ironblock/Ley-Lines/pull/56))

## [0.2.2] - 2026-12-11

### Documentation

- `README.md`, `AGENTS.md` and the proposals under `design/` are rewritten to pass the plain English skill. They say the same things, in shorter sentences. ([#55](https://github.com/ironblock/Ley-Lines/pull/55))

## [0.2.1] - 2026-12-11

### Documentation

- The glossary has a row for `sha`. The row for `since` now says that only a row with a command records a `since` date. ([#54](https://github.com/ironblock/Ley-Lines/pull/54))
- `AGENTS.md` asks that each issue and each page of docs pass the plain English skill before it is published. ([#54](https://github.com/ironblock/Ley-Lines/pull/54))

## [0.2.0] - 2026-12-11

### Added

- `ley terms PATH` prints the definitions whose names appear in a text, worded as `ley show` words them. A hook can run it on each file that an agent reads. The README says what such a hook should do. ([#43](https://github.com/ironblock/Ley-Lines/pull/43))
- A row may have `rejects` in place of `shows`. Such a row holds while its program rejects its command, and `ley show` says what kind of command the program rejects. ([#37](https://github.com/ironblock/Ley-Lines/pull/37))
- `ley` reads a glossary named `GLOSSARY.toml`. It still reads `ley.toml`, the older name. A directory that holds both names is not read, and `ley` says why. ([#42](https://github.com/ironblock/Ley-Lines/pull/42))

### Changed

- The help, the messages and the docs say "glossary", not "ledger". The flag `--ledger` is now `--glossary`. ([#47](https://github.com/ironblock/Ley-Lines/pull/47))
- The search for a glossary stops at the root of the git repository. Outside a repository, `ley` looks only in the current directory. Before, the search went up to `/`. ([#40](https://github.com/ironblock/Ley-Lines/pull/40))
- When no glossary is found, the message says where `ley` looked. ([#40](https://github.com/ironblock/Ley-Lines/pull/40))
- An entry named `GLOSSARY.toml` or `ley.toml` that is not a file, such as a directory or a broken link, now stops the search. `ley` says why, and exits with 2. Before, `ley` passed over such an entry and could read a glossary further up. ([#40](https://github.com/ironblock/Ley-Lines/pull/40), [#42](https://github.com/ironblock/Ley-Lines/pull/42))
- An error from the file system, such as a denied permission, also stops the search, and the message gives the error. ([#40](https://github.com/ironblock/Ley-Lines/pull/40))
- When a partial name matches several names, `ley show` prints the rows of each name together, under a line that gives the name. ([#10](https://github.com/ironblock/Ley-Lines/pull/10))
- A reason that `ley` refuses a glossary is now called a refusal, and only the ten rules are called rules. `ley rules` ends by saying that `ley` refuses a glossary that breaks some of the rules, and that `ley check` reports a row that breaks others. ([#11](https://github.com/ironblock/Ley-Lines/pull/11))
- What `ley` prints about `since` and `sha` says what the code records: a commit at which the row held, and a date. The new wording is in two lines of `ley since`, two refusals, the rule "earliest known" and four help texts. ([#45](https://github.com/ironblock/Ley-Lines/pull/45))
- `ley` finds each row's line number in one pass. Before, on 5,000 rows, this took 0.65 s for every command. ([#43](https://github.com/ironblock/Ley-Lines/pull/43))
- The library is not published, and some of its names changed. For example, the module `ledger` is now `glossary`, and `RULES` is now `REFUSALS`. ([#11](https://github.com/ironblock/Ley-Lines/pull/11), [#47](https://github.com/ironblock/Ley-Lines/pull/47))

### Deprecated

- `--ledger`. It still works, so a script written for 0.1.0 keeps working, but the help no longer shows it. Use `--glossary`. ([#47](https://github.com/ironblock/Ley-Lines/pull/47))

### Fixed

- `ley show`, `ley check` and `ley since` escape a hidden character, such as a line break or a tab, in the glossary's path. Before, such a character in the path could start a new line of the output. ([#43](https://github.com/ironblock/Ley-Lines/pull/43))

### Documentation

- The README says what `ley since` records, in a table of the cases of rule 10. It also states rule 1 as the code keeps it, and lists names that live in code. ([#45](https://github.com/ironblock/Ley-Lines/pull/45))
- The README says when a row with `count = 0` holds, and what such a row cannot tell. ([#39](https://github.com/ironblock/Ley-Lines/pull/39))
- `design/layers.md` describes a pattern for facts about several versions of a thing. Ley Lines makes nothing for layered glossaries. ([#14](https://github.com/ironblock/Ley-Lines/pull/14), [#36](https://github.com/ironblock/Ley-Lines/pull/36), [#45](https://github.com/ironblock/Ley-Lines/pull/45))
- The links to Kung Fu point to where its runs moved. ([#13](https://github.com/ironblock/Ley-Lines/pull/13))
- Ideas that wait for a condition are issues with the label `parked`, not lines in `LATER.md`. ([#35](https://github.com/ironblock/Ley-Lines/pull/35))
- This changelog is new, and so is `CONTRIBUTING.md`, which says how to make a release. ([#48](https://github.com/ironblock/Ley-Lines/pull/48))
- `SECURITY.md` says how to report a security problem in private. ([#49](https://github.com/ironblock/Ley-Lines/pull/49))

## [0.1.0] - 2026-12-06

The first tagged version, at commit `9f4f525`. This version has the file format, the ten rules, and five commands: `show`, `check`, `since`, `shapes` and `rules`.

[Unreleased]: https://github.com/ironblock/Ley-Lines/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/ironblock/Ley-Lines/compare/v0.2.3...v0.3.0
[0.2.3]: https://github.com/ironblock/Ley-Lines/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/ironblock/Ley-Lines/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/ironblock/Ley-Lines/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/ironblock/Ley-Lines/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ironblock/Ley-Lines/releases/tag/v0.1.0
