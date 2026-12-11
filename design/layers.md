# Layers: facts about several versions of something else

Written by Claude Fable 5.2 on 2026-12-06, from the maintainer's idea in conversation. This note describes a pattern that is written down before anyone builds it. Nothing here exists in `ley`: no key, no command and no check.

The maintainer expects [Kung Fu](https://github.com/ironblock/Kung-Fu) to build it first. Kung Fu's written design does not hold it yet. That design plans a range for each note that has a test of its own ([ironblock/Kung-Fu#8](https://github.com/ironblock/Kung-Fu/issues/8)). A section below sets the two side by side.

Three words are used throughout.

- The **target** is the thing the facts are about: a library, a tool, a file format. The target has versions.
- An **entry** is one fact as it is written down, such as a note about a library. An entry may have a **command**, which can be run to see whether the entry holds.
- A **change** is what a layer says of one entry: add it, replace it, or drop it.

## What is asked

An entry that holds at one version of the target may not hold at the next. The idea is to write an entry at the version where it starts to hold, and not again at each later version.

- The oldest version holds every entry known at that version. This oldest version is the base.
- Each later version holds only its changes.
- The entries at a version are the base with each later version's changes laid over it, in order.

JavaScript's spread syntax lays one object over another in the same way: `{...base, ...changes}`. A key in the second object adds to the first or takes the place of a key there. Spread cannot take a key away, so a layer needs one thing that spread does not have. Point 4 of the model takes it up.

The changes written at a version then answer a second question: how did this entry change between version A and version B?

Suppose an entry says "the config file is `config.json`". At a later version, a change replaces it with "the config file is `config.ts`". Ley Lines has nothing made for layered glossaries: see [Ley Lines has nothing made for layered glossaries](#ley-lines-has-nothing-made-for-layered-glossaries).

## When this is needed, and when git is enough

Most glossaries do not need this.

- **A glossary in the repository it describes needs nothing beyond git.**
  - The glossary at a commit describes the code at that commit, and git keeps every version of the glossary.
  - `git log -p --follow GLOSSARY.toml` shows how a row changed.
  - For a row with a command, `ley since` walks back from the current commit. `ley since` records a commit at which the row held, and a date (rule 10 in the README, "earliest known").
  - A project's own glossary ([#12](https://github.com/ironblock/Ley-Lines/issues/12)) is such a file.
  - Ley Lines has nothing made for layered glossaries in any case: see [Ley Lines has nothing made for layered glossaries](#ley-lines-has-nothing-made-for-layered-glossaries).
- **Something more is needed when one commit of facts must serve several versions of a target at once.** Git then keeps the history of what was written, and not the history of the target. Three cases:
  - Kung Fu's discs. A disc holds what Kung Fu keeps about one target, and notes about it are a part of that. Today each area of a disc is written for one version of its target, and the design plans for more.
  - A plugin that supports two major versions of its host.
  - Documents that cover several releases of one product.

So this pattern is for facts about another project's releases. A project that pins one version of each thing it uses can edit its glossary and let git keep the rest.

## Ley Lines has nothing made for layered glossaries

In the maintainer's words of 2026-12-10, Ley Lines "doesn't specifically support layered glossaries, deliberately". The maintainer first gave this decision on 2026-12-08.

The decision is a choice for Ley Lines, and other projects may keep their glossaries as they choose. Below is the writer's account of why the maintainer chose this for Ley Lines. Only the words in quotation marks are the maintainer's own.

- A glossary does not split into versions. A glossary keeps its old words.
- Code is different. When an interface is removed, a tool that reads the code can find what still uses it.
- A word, such as a name or an acronym, lives on in old documents and messages. So what a word meant stays a live question for a reader.
- That question has only two right answers, "then and now": what the word meant then, and what it means now.

## Layers beside Kung Fu's ranges

Kung Fu's design plans a *range* for each note that has a test of its own ([`design/discs.md`, "Ranges"](https://github.com/ironblock/Kung-Fu/blob/main/design/discs.md#ranges)). Kung Fu calls the test a probe, and it does the work that a command does here. The range is not built yet. It would hold three things:

- The earliest and the latest version at which the probe passed.
- Whether each of those two ends was seen.
- Each version that was checked, with what came of it: holds, differs, or could not run.

A note with no probe has no range. This note calls the third of the three *the record of checks*.

Layers and ranges are not two ways to write one thing. A range is what was seen, for an entry with a command. Layers are what is claimed, for every entry.

| | Kung Fu's planned range | Layers |
| --- | --- | --- |
| An entry that holds, stops, and holds again | Its record of checks can show it. Its two ends cannot | An add, a drop, and an add |
| That one entry took the place of another | Not held: a range says nothing of other entries | The link of a replace |
| An entry with no command | Has no range | Has an add, which is a claim |
| A version that nobody checked | Is told apart from one that was checked | Is not told apart from a version where the entry was checked and held: the entry is carried forward until a change drops it |

So neither can be computed from the other. Layers lack the record of checks. A range lacks the entries with no command, and the links.

A design that wants both would keep both: the layers, and beside them the record of checks. The first choice below is about that.

## The model

1. **The layers are in the order of the target's versions.** The first is the base.
2. **A layer holds three kinds of change:** add, replace and drop.
3. **Each entry has a key,** and no two entries at one version share a key. A Kung Fu note has an id.
4. **A drop is written.** TOML has no null, which [JSON Merge Patch](https://www.rfc-editor.org/rfc/rfc7396) uses to take a key away. A layer in TOML needs a change that says "this is gone".
5. **Laying one layer over another works on whole entries.** A replaced entry is written out whole in its layer, and no change edits one field of an entry. So each change can be read without the entry it follows.
6. **A replace is a drop, an add, and a link from the new entry to the old one.**
   - Where the two share a key, as the two entries for the config file do in the sketch below, the key is the link.
   - Where the new entry has a new key, it names the old key.
   - A changed note in Kung Fu would be such an entry, because a note there is known by its words. Kung Fu has no such link today.
7. **A replace is not a rewrite by the writer.**
   - A replace says that the target changed. A rewrite says that the writer changed the words, to correct them or to say more.
   - The link of a replace must not be used for a rewrite. If it is, the question "how did this change between A and B?" returns the writer's own rewrites as changes in the target.
   - Kung Fu has a link of its own for a rewrite: `mends` names the note that a note rewrites. A glossary in git has the history of its own text.
8. **Two questions are answered by reading the layers:**
   - What holds at version V: lay each layer over the base, up to and including V.
   - How X changed between A and B: the changes to X in the layers after A, up to and including B. Where a change replaced X, the changes to the entry that replaced it are read too, and so on along the links.

A sketch of two layers of facts about a target, where the key is `name`. Every name in it is invented, and no program reads this form.

```toml
# layers/1.0.toml, the base
[[add]]
name = "config file"
is = "config.json, in the root of the project"
said = [{ by = "maintainer", on = 2026-12-06 }]

[[add]]
name = "loader"
is = "the function that reads the config file"
said = [{ by = "maintainer", on = 2026-12-06 }]
```

```toml
# layers/2.0.toml
[[replace]]
name = "config file"
is = "config.ts, in the root of the project"
said = [{ by = "maintainer", on = 2026-12-06 }]

[[drop]]
name = "loader"
```

The sketch leaves two things open. The sketch does not show a replace between entries with different keys. And the sketch does not say who vouches for a drop: an add carries `said`, and a drop here carries nothing.

## Three choices

Each is the maintainer's to make. The preference under each is a guess. Nothing here is tested.

The maintainer replied to them on 2026-12-06, and the section after this one holds an account of the replies. The choices stand here as they were put.

**1. Whether the record of checks is kept beside the layers.**

Laying layers over a base carries every entry forward until a change drops it. So the layers alone do not say whether an entry at version V was checked there and held, or was only carried there.

- *Keep the layers alone.* Keeping the layers alone is the least to write. An entry that was never checked at a version looks the same as one that was checked and held.
- *Keep the record beside them:* for each entry with a command, the versions at which the command was run, and what came of each. The cost is a second thing to keep true, and a program to run the commands at each version.
- Preference: keep the record, for entries with a command.

**2. What a version shows of an entry that nothing checked there.**

This choice needs the record of choice 1. With the layers alone, the two cannot be told apart, and every entry is shown. An entry with no command is never checked, so it is carried at every version after its add.

- *Show it, and mark it as carried.*
- *Do not show it* past the last version at which it was checked. A new version then starts almost empty, and an entry with no command is shown only where it was added.
- Preference: show it, and mark it.

**3. The order of the versions.**

The layers need one order. The numbers of the versions give one, but they stand in for the target's own history, and they can disagree with it.

Suppose a fix is released in 8.x after 9.0 came out. By the numbers, the 8.x release comes before 9.0, so 9.0 would take the fix from it. 9.0 may not have the fix.

- *Order by the numbers,* and write this case down as a known fault.
- *Order by the target's own history,* which is a tree and not a line. Each version then needs a path through the tree.
- Preference: order by the numbers, until a target shows the fault.

## The maintainer's answers, 2026-12-06

The maintainer replied to the three choices in conversation on 2026-12-06. This section is an account of the replies by Claude Fable 5.2, the writer of this note. The account is in the writer's words and not the maintainer's.

Under each reply is what the writer proposes from it. Each proposal is the writer's, and where one differs from what the maintainer said, it says so. Nothing here is built or tested. In this section a user is a person, and a reader is a model that is handed entries.

**1. Yes to keeping the record of checks, with care about where results are kept.** The maintainer asked where the thing that keeps results lives, and three things under that. Whether the three shut one another out was not said.

- Is it a part of `ley`?
- Are results kept as test fixtures, for regression tests?
- Is there an optional feature that keeps results on a user's machine, under `~/.cache` or the like? With it, a user could see a fact that held there stop holding while it is in use.

The writer's proposal:

- The record that others read is the third part of Kung Fu's planned range. Kung Fu's design has each item with a probe carry its range. The tool that runs the probes at one version is in Kung Fu's bench (`bench/notes.py check`). No item carries a range yet, and nothing writes one into a disc ([ironblock/Kung-Fu#8](https://github.com/ironblock/Kung-Fu/issues/8)).
- The fixture for a regression test is that same record. The test runs the commands again and compares what comes with what the record holds.
- Results kept on a user's machine do two different things.
  - As a cache of results for a released version of a public target, they save time, because the check can be run again anywhere.
  - As a record of what held on that machine before a change, they hold something that cannot be made again after an upgrade.
  - The second is the use the maintainer named.
  - The writer would build the record in the disc first. The reason is that the second needs a program on the user's machine that runs entries and keeps what came of them. The first does not.
- Nothing goes into `ley` for this yet.
- One line of the record could serve these uses. The line could hold:
  - the entry
  - the version of the target
  - the version of the program that ran the command
  - what came of it (holds, differs, or could not run)
  - the date
  - where it was run
- Kung Fu's planned record holds the version and what came of it. The version of the program, the date and where it was run would be added to it.

**2. Not decided.** The maintainer is not sure. The maintainer imagines that in time there will be degrees of certainty. At a version older than the oldest one known or checked, an entry would be assumed and not asserted: it may hold there.

Likewise, at a version newer than the newest, an entry would be assumed and not asserted. The maintainer thinks this asks for features that are not sketched yet, and named two. The maintainer may have raised the first before. The writer found no word of it in the design notes or front pages of either repository.

- An easy way to send in what a user saw, for a public target that has a disc. The user has checked an entry at another version.
- A user is shown when an entry is assumed at their version and was not tested there.

The writer reads this as a lean to "show it, and mark it", in the terms of choice 2.

This lean also goes past the model in "The model" in one way. The model carries an entry forward from its add, and has nothing to say of a version before the add. The next section says of an entry added in the base: "Nothing is known of earlier versions". So an entry assumed at a version before its add has no place in the model yet.

The writer's proposal differs from what the maintainer imagines in two things. It names what was done and does not rank it. And it treats what a user sends in as a request to run a check, and not as a result.

- For an entry with a command, at a version V, say what was done nearest to V.
  - If the command was run at V, give what came of it there: holds, differs, or could not run.
  - If it was not, look along V's own path.
    - Before V, give the nearest version at which the command held or differed, and which of the two.
    - After V, give the same on each branch that goes on from V.
    - Where a side has no such version, say that.
  - A run that could not run, nearer to V than those, is named as well.
  - A run on another branch is on neither side.
- An entry whose command was never run is a state of its own, and so is an entry with no command.
- Whether a drop or a replace lies between V and the nearest run is read from the layers, and is shown beside the state.
- These states carry no rank. The reason is by likeness to the rule "no grades", which is about sources: a glossary "records who said a thing and when, and assigns no level of trust". Whether the states are the maintainer's degrees under another name is the maintainer's to say.
- "Held on both sides" is not "holds". The hard case below has an entry that holds at 8.x, stops at 9.x, and holds again at 10.
- What a user sends in would be a request.
  - A check that the keepers of the disc run would then run the command at that version, where it can. The record would keep what that check saw.
  - No such check exists yet. Nothing leaves a user's machine unless the user sends it.
- To show a user that an entry is assumed at their version, a program must know which version they have.
  - Nothing here reads that.
  - Two parked items are ways a row could show a version. One is a shape for structured files ([#19](https://github.com/ironblock/Ley-Lines/issues/19)). The other is a shape for a tool describing itself ([#18](https://github.com/ironblock/Ley-Lines/issues/18)). Neither hands the version to a program, because a row keeps no output.
  - A program in Kung Fu could read a lock file itself. No way is chosen.

**3. The order is more tangled than choice 3 put it.** The maintainer said that the designs so far softly assume version numbers of the kind semver gives. The maintainer thinks that in time other schemes will be wanted: the revision of a document, a date, or paths that branch. The maintainer could imagine a fix on an old series of releases as one of those.

The maintainer also sees chances to test, or to think about, explaining a target as a difference from something already known. Three pairs were named: the first and second versions of OpenCode, Babylon.js and Babylon Lite, and ESLint's older and flat forms of config.

The maintainer suspects that such a design would be harder to keep true, for little gain, than stating what is true. Such a design would rest on what a given model already knows. The maintainer's view is that this would be very hard to assume for one model, and not practical to measure for all of them.

A layer is itself a difference from the version before it. So this lean may bear on layers.

The writer reads this lean as a lean about what is handed to a reader, and not about how entries are stored. Both of the maintainer's reasons are about what a model knows, and what a layer differs from is written down beneath it. Against that reading, "harder to keep true" is a cost to a writer, and layers have a cost to a writer too. The maintainer has not said which.

The hard case below already shows the fault of choice 3. By npm's dates of publishing, read on 2026-12-06, ESLint 8.57.1 came out on 2024-09-16, after 9.0.0 on 2024-04-05. The preference under choice 3 was to order by the numbers "until a target shows the fault", and ESLint is such a target. Whether 9.0.0 lacks what 8.57.1 changed was not read.

The writer's proposal adds to the preference under choice 3, and does not take its place:

- A version may name its parent: the version it was made from.
  - A version that names none has as its parent the version next below it by number.
  - Take 8.5, then 9.0, then a fix, 8.6, that is released after 9.0. 9.0 names 8.5. 8.6 names none, so its parent is 8.5.
  - Then 9.0 does not take what 8.6 changed.
  - There is a cost. The layer for 9.0 was written before 8.6 came out, and it may name no parent. The layer has to be given one when the fix comes out, unless every version always names its parent.
- The order is then a tree. The model's words "in the order of the target's versions" and "up to and including V", and "the nearest version before V" in the next section, would each be read along V's own path from the base. "The versions can be put in order" would become: each version has one path from the base. None of those four is changed here.
- Dates and revisions of a document have an order of their own. They would need a parent only where they branch. Nothing here has tried them.
- What is stored is kept apart from what is handed to a reader. Layers are a way to store entries. A reader at version V is handed the entries that hold at V, each whole. The model's second question, how an entry changed between A and B, is then one that a writer or a program asks.
- Babylon.js and Babylon Lite are two packages. They would be two targets, each with a base of its own.
- Whether OpenCode's two versions are two targets, or one target across its versions, the writer does not know enough of them to say.
- ESLint's two forms of config are one target across its versions. The hard case below writes facts about both forms as entries of that one target, and each entry names its setting.
- One thing near the maintainer's idea can be tested in Kung Fu.
  - Is a reader helped by being told what a thing was, as well as what it is?
  - A run would hand one group of readers what holds, and another group that and what changed.
  - The test is not the same as a difference from what a model knows, which nobody can write without knowing what the model knows.
  - No such run is planned.

With the third reply, as a related point, the maintainer did not recall how far one question had got. The question was which data a given model needs, from which version of a disc. The maintainer thought this could be worth thinking about in those terms. The writer takes "this" to be the choices here.

Where the question got is this. Kung Fu's design first defined the register of a disc as "which items a model needs, in which setting, at which versions, and the runs that show it". The definition was changed on 2026-12-03, because "A comparison and its answer do not say what a model needs" ([`design/discs.md`](https://github.com/ironblock/Kung-Fu/blob/main/design/discs.md)).

A register now holds comparisons from the runs, each with its model, setting, area and version. [ironblock/Kung-Fu#4](https://github.com/ironblock/Kung-Fu/issues/4) asks a question. Does a reader still pass when one note, or one group of notes, is held out? No run has tried it. The writer's view is that layers do not answer the question.

## What a check could hold

None of this is built. The first three are for an entry with a command. "The version before V" is the nearest version before V at which the command was run.

- **A change is where its command changes.**
  - A drop at version V: the command holds at the version before V, and does not hold at V.
  - An add at V, in a layer after the base: the command does not hold at the version before V, and holds at V.
  - An add in the base: the command holds at the base. Nothing is known of earlier versions.
  - A replace is checked as its drop and its add.
- **Where there is no change, the command does not change.** An entry that is carried to V holds at V, wherever its command was run there.
- **A command that could not run is kept apart.**
  - Such a command says neither that the entry holds nor that it does not.
  - Kung Fu's planned range keeps it apart.
  - At an older commit, `ley since` keeps apart a program that could not start, did not run to its end, or printed what `ley` cannot count. `ley since` counts a program that said it failed, or a path that was not there, as a commit at which the row did not hold.
- **Each change fits what is under it.** A drop names a key that is there. So does a replace, for the entry it replaces. An add does not name a key that is there already.
- **The versions can be put in order.**

An entry with no command gets only the last two.

## A hard case: ESLint's config files

ESLint changed how it is configured over three major versions. What follows was read from ESLint's own pages on 2026-12-06. No command was run against any version of ESLint, and the pages name more settings than this note lists.

- **In 8.x a second form of config file came in,** `eslint.config.js`, called flat config.
  - ESLint's rollout plan dates "an experimental, opt-in version" to 8.21.0 ([the rollout plan](https://eslint.org/blog/2023/10/flat-config-rollout-plans/)).
  - ESLint's release posts are more exact. At 8.21.0 the new form was "accessible via the Node.js API" ([8.21.0](https://eslint.org/blog/2022/08/eslint-v8.21.0-released/)). At 8.23.0 it was "incorporated into the CLI", and a project opted in when it had an `eslint.config.js` file in its root ([8.23.0](https://eslint.org/blog/2022/08/eslint-v8.23.0-released/)).
  - The older form, in files such as `.eslintrc.json`, stayed the default.
- **9.0.0** made flat config the default. The older form "is now deprecated and will not automatically be searched for" ([migrating to 9](https://eslint.org/docs/latest/use/migrate-to-9.0.0)). It still worked when the environment variable `ESLINT_USE_FLAT_CONFIG` was set to `false`.
- **The new form looks for its file in another place.** The new config system "switched from looking for config files relative to the file being linted to starting the search from the current working directory" ([the 9.12.0 release](https://eslint.org/blog/2024/10/eslint-v9.12.0-released/)).
- **9.12.0** added a new search behind a flag, `unstable_config_lookup_from_file`.
  - The new search "starts the search from the file being linted".
  - The same post calls the new search "a new configuration file resolution algorithm that more closely mirrors how the eslintrc config system worked". So the new search is not the old search brought back.
  - **9.30.0** renamed the flag `v10_config_lookup_from_file`, and "The old flag name still works" ([the 9.30.0 release](https://eslint.org/blog/2025/06/eslint-v9.30.0-released/)).
- **10.0.0** took the older form of config file away: "the old configuration format is no longer supported". It made the search from the linted file the default, "and the `v10_config_lookup_from_file` flag has been removed" ([migrating to 10](https://eslint.org/docs/latest/use/migrate-to-10.0.0)).

The case shows three things about the model.

1. **An entry must name its setting.**
   - Take "ESLint reads `.eslintrc.json`". At 8.x that was the default. At 9.x it was true when the variable was set to `false`, and not true when ESLint was told nothing.
   - Written without its setting, the entry is true for some users of 9.x and false for others, and no change at 9.0.0 fits it.
   - Written as one entry for each setting, add, replace and drop are enough. The entry for "told nothing" is replaced at 9.0.0. The entry for the variable is dropped at 10.0.0.
   - The cost is more entries, and a writer who knows each setting. This note does not know them all: at 8.x, for one, a file in the project's root was a setting too.
2. **An entry can hold, stop, and hold again.**
   - Take "told nothing, ESLint starts its search for config from the directory of the file it lints". By the ESLint pages cited above, that is true at 8.x, not true from 9.0.0, and true again at 10.0.0.
   - Layers hold that with an add, a drop and an add. The two ends of a range cannot.
   - The entry holds at both only as widely as it is worded here: the search at 10.0.0 is a new one.
3. **Deprecated is not gone, and a command may not see it.** From 9.0.0 the older form was deprecated, and it could still be made to run. A command that asks only whether the older form can be made to run holds at 9.x as it did at 8.x. An entry about the deprecation needs a command that reads what ESLint warns of, or it has no command.

So the model can hold all three, at a cost to the writer.

One thing the model cannot hold is not in the ESLint pages cited above. A shared config or a plugin has versions of its own. A fact about how one is named in a config file can depend on the plugin's version and on ESLint's.

Layers in one order cannot hold a fact that depends on two versions. This note leaves that out.

## What this note does not do

- This note adds nothing to `ley`. A glossary about its own repository does not need it.
- This note does not settle the three choices. The maintainer said yes to the first, with questions about where results are kept. The maintainer was not sure of the second, and said that the third is more tangled than it was put. What the writer proposes from the answers is a proposal.
- This note does not show that layers help a reader or a writer. Nothing here has been tried on either. Where this note says that one form is less to write, or reads alone, that is a guess.
- Its part about ESLint was read from documents. A command would have to be run at each version before any of it went into a disc.

*(Changed 2026-12-06 by Claude Fable 5.2: the section "The maintainer's answers, 2026-12-06" is new. The heading of the three choices said "Three choices, not made here", and two sentences were added under it, from "The maintainer replied to them" on. The last section said "It does not choose among the three choices.")*

*(Changed 2026-12-10 by Claude Opus 5.5: the section "Ley Lines has nothing made for layered glossaries" is new. It gives the maintainer's decision of 2026-12-08 and the wording the maintainer chose on 2026-12-10. Six lines no longer give a glossary as a thing to layer: the list of what an entry is, the example under "What is asked", the third case under "When this is needed, and when git is enough", points 3 and 6 of the model, and the line before the sketch. The example under "What is asked" and the first bullet under "When this is needed, and when git is enough" now point to the new section. That bullet said `ley since` finds "how long the row has held". It now says that `ley since` records a commit at which the row held, and a date, and points to rule 10. The point "A command that could not run is kept apart" now says which programs `ley since` keeps apart at an older commit, as the README does.)*

*(Mended 2026-12-11 by Claude Opus 5.5: the maintainer decided on 2026-12-11 that "glossary" is the one name for a file such as `GLOSSARY.toml`. So "ledger" is now "glossary" in seven places, and "ledgers" is now "glossaries" in one. Ley Lines makes nothing for layers of a whole glossary, as the section "Ley Lines has nothing made for layered glossaries" says. So two lines no longer call a glossary row an entry: the list of three words, and point 3 of the model.)*
