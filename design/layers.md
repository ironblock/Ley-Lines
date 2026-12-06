# Layers: facts about several versions of something else

Written by Claude Fable 5.2 on 2026-12-06, from the maintainer's idea in conversation. It is a pattern, written down before anyone builds it. Nothing here exists in `ley`: no key, no command and no check. The maintainer expects [Kung Fu](https://github.com/ironblock/Kung-Fu) to build it first. Kung Fu's written design does not hold it yet: that design plans a range for each fact ([ironblock/Kung-Fu#8](https://github.com/ironblock/Kung-Fu/issues/8)), and a section below sets the two side by side.

Three words are used throughout.

- The **target** is the thing the facts are about: a library, a tool, a file format. It has versions.
- An **entry** is one fact as it is written down: a row of a ledger, a term of a glossary, a note about a library.
- A **change** is what a layer says of one entry: add it, replace it, or drop it.

## What is asked

An entry that holds at one version of the target may not hold at the next. The idea is to write each entry once, at the version where it starts to hold.

- The oldest version holds every entry known at that version. It is the base.
- Each later version holds only its changes.
- The entries at a version are the base with each later version's changes laid over it, in order.

JavaScript's spread syntax lays one object over another in the same way: `{...base, ...changes}`. A key in the second object adds to the first or takes the place of a key there. Spread cannot take a key away, so a layer needs one thing that spread does not have. Point 4 of the model takes it up.

The changes written at a version then answer a second question: how did this entry change between version A and version B?

A glossary of a target's words would work the same way. Suppose an entry says "the config file is `config.json`". At a later version, a change replaces it with "the config file is `config.ts`".

## When this is needed, and when git is enough

Most ledgers do not need this.

- **A ledger in the repository it describes needs nothing beyond git.** The ledger at a commit describes the code at that commit, and git keeps every version of the ledger. `git log -p ley.toml` shows how a row changed. `ley since` walks back from the current commit to find how long a row has held (rule 10 in the README, "earliest known"). A project's own glossary ([#12](https://github.com/ironblock/Ley-Lines/issues/12)) is such a file, and needs no layers.
- **Something more is needed when one commit of facts must serve several versions of a target at once.** Git then keeps the history of what was written, and not the history of the target. Three cases:
  - Kung Fu's discs. A disc holds notes about one library. Today each part of a disc is written for one version of its library, and the design plans for more.
  - A plugin that supports two major versions of its host.
  - Documents, or a glossary, that cover several releases of one product.

So this pattern is for facts about another project's releases. A project that pins one version of each thing it uses can edit its ledger and let git keep the rest.

## Layers beside Kung Fu's ranges

Kung Fu's design plans a *range* for each note that has a test of its own, which it calls a probe ([`design/discs.md`, "Ranges"](https://github.com/ironblock/Kung-Fu/blob/main/design/discs.md#ranges)). The range is not built yet. It would hold three things: the earliest and the latest version at which the probe passed, whether each end was seen, and each version that was checked, with what came of it. A note with no probe has no range.

Layers and ranges are not two ways to write one thing. Each holds something that the other cannot.

| | A range on each entry | Layers |
| --- | --- | --- |
| An entry that holds, stops, and holds again | Cannot be held: a range has two ends | An add, a drop, and an add |
| That one entry took the place of another | Cannot be held: a range says nothing of other entries | The link of a replace |
| An entry with no command | Has no range | Has an add, which is a claim |
| A version that nobody checked | Is told apart from one that was checked and failed | Is not told apart: the entry is carried forward until a change drops it |

So neither can be computed from the other. A design that wants both would keep two things: the layers, as what is claimed, and beside them a record of what was checked at which version, as what was seen. The ends of a range then follow from the two together. The first choice below is about that record.

## The model

1. **The layers are in the order of the target's versions.** The first is the base.
2. **A layer holds three kinds of change:** add, replace and drop.
3. **Each entry has a key,** and no two entries at one version share a key. A glossary's key is the name of the term. A Kung Fu note has an id. A `ley` ledger has no such key today: "Several rows may share a name", as the README says.
4. **A drop is written.** TOML has no null, which [JSON Merge Patch](https://www.rfc-editor.org/rfc/rfc7396) uses to take a key away. A layer in TOML needs a change that says "this is gone".
5. **Laying one layer over another works on whole entries.** A replaced entry is written out whole in its layer, and no change edits one field of an entry. So each change can be read without the entry it follows.
6. **A replace is a drop, an add, and a link from the new entry to the old one.** Where the two share a key, as two meanings of one term do, the key is the link. Where a changed fact is a new entry with a new key, as in Kung Fu, the new entry names the old key.
7. **A replace is not a rewrite by the writer.** A replace says that the target changed. A rewrite says that the writer changed the words, to correct them or to say more. The two need two links. With one link, the question "how did this change between A and B?" returns the writer's own rewrites as changes in the target. Kung Fu's `mends` names the note that a note rewrites. Git has the history of a ledger's own text.
8. **Two questions are answered by reading the layers:**
   - What holds at version V: lay each layer over the base, up to and including V.
   - How X changed between A and B: the changes to X in the layers after A, up to and including B, and the changes to each entry that replaced X.

A sketch of two layers of a glossary, where the key is `name`. Every name in it is invented, and no program reads this form.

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

The sketch leaves two things open. It does not show a replace between entries with different keys. And it does not say who vouches for a drop: an add carries `said`, and a drop here carries nothing.

## Three choices, not made here

Each is the maintainer's to make. The preference under each is a guess. Nothing here is tested.

**1. Whether a record of checks is kept beside the layers.**

Laying layers over a base carries every entry forward until a change drops it. So the layers alone do not say whether an entry at version V was checked there, or only carried there.

- *Keep the layers alone.* It is the least to write. An entry that was never checked at a version looks the same as one that was.
- *Keep a record beside them:* for each entry with a command, the versions at which the command was run, and what came of each. Kung Fu's planned range holds this. The cost is a second file to keep true, and a program to run the commands at each version.
- Preference: keep the record, for entries with a command.

**2. What a version shows of an entry that nothing checked there.**

- *Show it, and mark it as carried.* This needs the record of choice 1 to tell the two apart.
- *Do not show it* past the last version at which it was checked. A new version then starts almost empty.
- Preference: show it, and mark it.

**3. The order of the versions.**

The layers need one order. The numbers of the versions give one, but they stand in for the target's own history, and they can disagree with it. Suppose a fix is released in 8.x after 9.0 came out. By the numbers, the 8.x release comes before 9.0, so 9.0 would take the fix from it. 9.0 may not have the fix.

- *Order by the numbers,* and write this case down as a known fault.
- *Order by the target's own history,* which is a tree and not a line. Each version then needs a path through the tree.
- Preference: order by the numbers, until a target shows the fault.

## What a check could hold

None of this is built.

- **A change is where its command changes.** This is for an entry with a command.
  - A drop at version V: the command holds at the version before V, and does not hold at V.
  - An add at V, in a layer after the base: the command does not hold at the version before V, and holds at V.
  - An add in the base: the command holds at the base. Nothing is known of earlier versions.
  - A replace is checked as its drop and its add.
- **Each change fits what is under it.** A drop or a replace names a key that is there. An add does not name a key that is there already.
- **The versions can be put in order.**

An entry with no command gets only the last two.

## A hard case: ESLint's config files

ESLint changed how it is configured over three major versions. What follows was read from ESLint's own pages on 2026-12-06. No command was run against any version of ESLint.

- **8.21.0** brought a second form of config file, `eslint.config.js`, called flat config. It was "an experimental, opt-in version" ([the rollout plan](https://eslint.org/blog/2023/10/flat-config-rollout-plans/)). The older form, in files such as `.eslintrc.json`, stayed the default.
- **9.0.0** made flat config the default. The older form "is now deprecated and will not automatically be searched for" ([migrating to 9](https://eslint.org/docs/latest/use/migrate-to-9.0.0)). It still worked when the environment variable `ESLINT_USE_FLAT_CONFIG` was set to `false`.
- **9.0.0 also changed where ESLint looks for the file.** It "switched from looking for config files relative to the file being linted to starting the search from the current working directory" ([the 9.12.0 release](https://eslint.org/blog/2024/10/eslint-v9.12.0-released/)).
- **9.12.0** brought the older search back behind a flag, `unstable_config_lookup_from_file`. **9.30.0** renamed the flag `v10_config_lookup_from_file` ([the 9.30.0 release](https://eslint.org/blog/2025/06/eslint-v9.30.0-released/)).
- **10.0.0** took the older form of config file away: "the old configuration format is no longer supported". It made the search from the linted file the default, "and the `v10_config_lookup_from_file` flag has been removed" ([migrating to 10](https://eslint.org/docs/latest/use/migrate-to-10.0.0)).

The case shows four things about the model.

1. **An entry must name its setting.** "ESLint reads `.eslintrc.json`" is true at 8.x when ESLint is told nothing. At 9.x it is true only when the variable is set to `false`. Written without the setting, the entry is false somewhere whatever the layers do. Written with it, as one entry for each setting, add, replace and drop are enough: the entry for "told nothing" is replaced at 9.0.0, and the entry for the variable is dropped at 10.0.0. The cost is more entries, and a writer who knows to split them.
2. **An entry can hold, stop, and hold again.** "Told nothing, ESLint looks for its config from the directory of the file it lints" is true at 8.x, not true from 9.0.0, and true again at 10.0.0. Layers hold that with an add, a drop and an add. One range cannot.
3. **Deprecated is not gone, and a command may not see it.** From 9.0.0 the older form was deprecated. With the variable set to `false`, a command that asks only whether the older form still runs gets the same answer at 8.x and at 9.x. An entry about the deprecation needs a command that reads what ESLint warns of, or it has no command.
4. **Some entries depend on two versions, and the model cannot hold them.** A shared config or a plugin has versions of its own. A fact about how one is named in a config file can depend on the plugin's version and on ESLint's. Layers in one order cannot hold that. This note leaves it out.

So the model holds the first three, at a cost to the writer, and does not hold the fourth.

## What this note does not do

- It adds nothing to `ley`. A ledger about its own repository does not need it.
- It does not choose among the three choices.
- It does not show that layers help a reader or a writer. Nothing here has been tried on either. Where it says that one form is less to write, or reads alone, that is a guess.
- Its part about ESLint was read from documents. A command would have to be run at each version before any of it went into a disc.
