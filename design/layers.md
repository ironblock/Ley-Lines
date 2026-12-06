# Layers: facts about several versions of something else

Written by Claude Fable 5.2 on 2026-12-06, from the maintainer's idea in conversation. It is a pattern, written down before anyone builds it. Nothing here exists in `ley`: no key, no command and no check. The maintainer expects [Kung Fu](https://github.com/ironblock/Kung-Fu) to build it first. Kung Fu's written design does not hold it yet. That design plans a range for each note that has a test of its own ([ironblock/Kung-Fu#8](https://github.com/ironblock/Kung-Fu/issues/8)), and a section below sets the two side by side.

Three words are used throughout.

- The **target** is the thing the facts are about: a library, a tool, a file format. It has versions.
- An **entry** is one fact as it is written down: a row of a ledger, a term of a glossary, a note about a library. An entry may have a **command**, which can be run to see whether the entry holds.
- A **change** is what a layer says of one entry: add it, replace it, or drop it.

## What is asked

An entry that holds at one version of the target may not hold at the next. The idea is to write an entry at the version where it starts to hold, and not again at each later version.

- The oldest version holds every entry known at that version. It is the base.
- Each later version holds only its changes.
- The entries at a version are the base with each later version's changes laid over it, in order.

JavaScript's spread syntax lays one object over another in the same way: `{...base, ...changes}`. A key in the second object adds to the first or takes the place of a key there. Spread cannot take a key away, so a layer needs one thing that spread does not have. Point 4 of the model takes it up.

The changes written at a version then answer a second question: how did this entry change between version A and version B?

A glossary of a target's words would work the same way. Suppose an entry says "the config file is `config.json`". At a later version, a change replaces it with "the config file is `config.ts`".

## When this is needed, and when git is enough

Most ledgers do not need this.

- **A ledger in the repository it describes needs nothing beyond git.** The ledger at a commit describes the code at that commit, and git keeps every version of the ledger. `git log -p ley.toml` shows how a row changed. For a row with a command, `ley since` walks back from the current commit to find how long the row has held (rule 10 in the README, "earliest known"). A project's own glossary ([#12](https://github.com/ironblock/Ley-Lines/issues/12)) is such a file, and needs no layers.
- **Something more is needed when one commit of facts must serve several versions of a target at once.** Git then keeps the history of what was written, and not the history of the target. Three cases:
  - Kung Fu's discs. A disc holds what Kung Fu keeps about one target, and notes about it are a part of that. Today each area of a disc is written for one version of its target, and the design plans for more.
  - A plugin that supports two major versions of its host.
  - Documents, or a glossary, that cover several releases of one product.

So this pattern is for facts about another project's releases. A project that pins one version of each thing it uses can edit its ledger and let git keep the rest.

## Layers beside Kung Fu's ranges

Kung Fu's design plans a *range* for each note that has a test of its own ([`design/discs.md`, "Ranges"](https://github.com/ironblock/Kung-Fu/blob/main/design/discs.md#ranges)). Kung Fu calls the test a probe, and it does the work that a command does here. The range is not built yet. It would hold three things:

- the earliest and the latest version at which the probe passed;
- whether each of those two ends was seen;
- each version that was checked, with what came of it: holds, differs, or could not run.

A note with no probe has no range. This note calls the third of the three *the record of checks*.

Layers and ranges are not two ways to write one thing. A range is what was seen, for an entry with a command. Layers are what is claimed, for every entry.

| | Kung Fu's planned range | Layers |
| --- | --- | --- |
| An entry that holds, stops, and holds again | Its record of checks can show it. Its two ends cannot | An add, a drop, and an add |
| That one entry took the place of another | Not held: a range says nothing of other entries | The link of a replace |
| An entry with no command | Has no range | Has an add, which is a claim |
| A version that nobody checked | Is told apart from one that was checked | Is not told apart from a version where the entry was checked and held: the entry is carried forward until a change drops it |

So neither can be computed from the other. Layers lack the record of checks. A range lacks the entries with no command, and the links. A design that wants both would keep both: the layers, and beside them the record of checks. The first choice below is about that.

## The model

1. **The layers are in the order of the target's versions.** The first is the base.
2. **A layer holds three kinds of change:** add, replace and drop.
3. **Each entry has a key,** and no two entries at one version share a key. A glossary's key is the name of the term. A Kung Fu note has an id. A `ley` ledger has no such key today: "Several rows may share a name", as the README says.
4. **A drop is written.** TOML has no null, which [JSON Merge Patch](https://www.rfc-editor.org/rfc/rfc7396) uses to take a key away. A layer in TOML needs a change that says "this is gone".
5. **Laying one layer over another works on whole entries.** A replaced entry is written out whole in its layer, and no change edits one field of an entry. So each change can be read without the entry it follows.
6. **A replace is a drop, an add, and a link from the new entry to the old one.** Where the two share a key, as two meanings of one term do, the key is the link. Where the new entry has a new key, it names the old key. A changed note in Kung Fu would be such an entry, since a note there is known by its words. Kung Fu has no such link today.
7. **A replace is not a rewrite by the writer.** A replace says that the target changed. A rewrite says that the writer changed the words, to correct them or to say more. The link of a replace must not be used for a rewrite. If it is, the question "how did this change between A and B?" returns the writer's own rewrites as changes in the target. Kung Fu has a link of its own for a rewrite: `mends` names the note that a note rewrites. A ledger in git has the history of its own text.
8. **Two questions are answered by reading the layers:**
   - What holds at version V: lay each layer over the base, up to and including V.
   - How X changed between A and B: the changes to X in the layers after A, up to and including B. Where a change replaced X, the changes to the entry that replaced it are read too, and so on along the links.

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

**1. Whether the record of checks is kept beside the layers.**

Laying layers over a base carries every entry forward until a change drops it. So the layers alone do not say whether an entry at version V was checked there and held, or was only carried there.

- *Keep the layers alone.* It is the least to write. An entry that was never checked at a version looks the same as one that was checked and held.
- *Keep the record beside them:* for each entry with a command, the versions at which the command was run, and what came of each. The cost is a second thing to keep true, and a program to run the commands at each version.
- Preference: keep the record, for entries with a command.

**2. What a version shows of an entry that nothing checked there.**

This choice needs the record of choice 1. With the layers alone, the two cannot be told apart, and every entry is shown. An entry with no command is never checked, so it is carried at every version after its add.

- *Show it, and mark it as carried.*
- *Do not show it* past the last version at which it was checked. A new version then starts almost empty, and an entry with no command is shown only where it was added.
- Preference: show it, and mark it.

**3. The order of the versions.**

The layers need one order. The numbers of the versions give one, but they stand in for the target's own history, and they can disagree with it. Suppose a fix is released in 8.x after 9.0 came out. By the numbers, the 8.x release comes before 9.0, so 9.0 would take the fix from it. 9.0 may not have the fix.

- *Order by the numbers,* and write this case down as a known fault.
- *Order by the target's own history,* which is a tree and not a line. Each version then needs a path through the tree.
- Preference: order by the numbers, until a target shows the fault.

## What a check could hold

None of this is built. The first three are for an entry with a command. "The version before V" is the nearest version before V at which the command was run.

- **A change is where its command changes.**
  - A drop at version V: the command holds at the version before V, and does not hold at V.
  - An add at V, in a layer after the base: the command does not hold at the version before V, and holds at V.
  - An add in the base: the command holds at the base. Nothing is known of earlier versions.
  - A replace is checked as its drop and its add.
- **Where there is no change, the command does not change.** An entry that is carried to V holds at V, wherever its command was run there.
- **A command that could not run is kept apart.** It says neither that the entry holds nor that it does not. Kung Fu's planned range and `ley since` both keep it apart.
- **Each change fits what is under it.** A drop names a key that is there. So does a replace, for the entry it replaces. An add does not name a key that is there already.
- **The versions can be put in order.**

An entry with no command gets only the last two.

## A hard case: ESLint's config files

ESLint changed how it is configured over three major versions. What follows was read from ESLint's own pages on 2026-12-06. No command was run against any version of ESLint, and the pages name more settings than this note lists.

- **In 8.x a second form of config file came in,** `eslint.config.js`, called flat config. ESLint's rollout plan dates "an experimental, opt-in version" to 8.21.0 ([the rollout plan](https://eslint.org/blog/2023/10/flat-config-rollout-plans/)). Its release posts are more exact. At 8.21.0 the new form was "accessible via the Node.js API" ([8.21.0](https://eslint.org/blog/2022/08/eslint-v8.21.0-released/)). At 8.23.0 it was "incorporated into the CLI", and a project opted in when it had an `eslint.config.js` file in its root ([8.23.0](https://eslint.org/blog/2022/08/eslint-v8.23.0-released/)). The older form, in files such as `.eslintrc.json`, stayed the default.
- **9.0.0** made flat config the default. The older form "is now deprecated and will not automatically be searched for" ([migrating to 9](https://eslint.org/docs/latest/use/migrate-to-9.0.0)). It still worked when the environment variable `ESLINT_USE_FLAT_CONFIG` was set to `false`.
- **The new form looks for its file in another place.** The new config system "switched from looking for config files relative to the file being linted to starting the search from the current working directory" ([the 9.12.0 release](https://eslint.org/blog/2024/10/eslint-v9.12.0-released/)).
- **9.12.0** added a new search behind a flag, `unstable_config_lookup_from_file`. It "starts the search from the file being linted". The same post calls it "a new configuration file resolution algorithm that more closely mirrors how the eslintrc config system worked". So it is not the old search brought back. **9.30.0** renamed the flag `v10_config_lookup_from_file`, and "The old flag name still works" ([the 9.30.0 release](https://eslint.org/blog/2025/06/eslint-v9.30.0-released/)).
- **10.0.0** took the older form of config file away: "the old configuration format is no longer supported". It made the search from the linted file the default, "and the `v10_config_lookup_from_file` flag has been removed" ([migrating to 10](https://eslint.org/docs/latest/use/migrate-to-10.0.0)).

The case shows three things about the model.

1. **An entry must name its setting.** Take "ESLint reads `.eslintrc.json`". At 8.x that was the default. At 9.x it was true when the variable was set to `false`, and not true when ESLint was told nothing. Written without its setting, the entry is true for some users of 9.x and false for others, and no change at 9.0.0 fits it. Written as one entry for each setting, add, replace and drop are enough. The entry for "told nothing" is replaced at 9.0.0. The entry for the variable is dropped at 10.0.0. The cost is more entries, and a writer who knows each setting. This note does not know them all: at 8.x, for one, a file in the project's root was a setting too.
2. **An entry can hold, stop, and hold again.** Take "told nothing, ESLint starts its search for config from the directory of the file it lints". By the pages above, that is true at 8.x, not true from 9.0.0, and true again at 10.0.0. Layers hold that with an add, a drop and an add. The two ends of a range cannot. The entry holds at both only as widely as it is worded here: the search at 10.0.0 is a new one.
3. **Deprecated is not gone, and a command may not see it.** From 9.0.0 the older form was deprecated, and it could still be made to run. A command that asks only whether the older form can be made to run holds at 9.x as it did at 8.x. An entry about the deprecation needs a command that reads what ESLint warns of, or it has no command.

So the model can hold all three, at a cost to the writer.

One thing the model cannot hold is not in the pages above. A shared config or a plugin has versions of its own. A fact about how one is named in a config file can depend on the plugin's version and on ESLint's. Layers in one order cannot hold a fact that depends on two versions. This note leaves that out.

## What this note does not do

- It adds nothing to `ley`. A ledger about its own repository does not need it.
- It does not choose among the three choices.
- It does not show that layers help a reader or a writer. Nothing here has been tried on either. Where it says that one form is less to write, or reads alone, that is a guess.
- Its part about ESLint was read from documents. A command would have to be run at each version before any of it went into a disc.
