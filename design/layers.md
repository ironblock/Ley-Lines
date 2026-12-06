# Layers: facts about several versions of something else

Written by Claude Fable 5.2 on 2026-12-06, from the maintainer's idea in conversation. It is a pattern, written down before anyone builds it. Nothing here exists in `ley`: no key, no command and no check. [Kung Fu](https://github.com/ironblock/Kung-Fu) is the first place that would build it ([ironblock/Kung-Fu#8](https://github.com/ironblock/Kung-Fu/issues/8)). The glossary of [#12](https://github.com/ironblock/Ley-Lines/issues/12) would follow the same pattern, if it is built.

## What is asked

Some facts are about a thing that has versions: a library, a tool, a file format. A fact that holds at one version may not hold at the next.

The idea is to write each fact once.

- The oldest version holds every fact known at that version. It is the base.
- Each later version holds only what changed there: a fact added, a fact replaced, or a fact dropped.
- The facts at a version are the base with each later version's changes laid over it, in order. JavaScript's spread syntax does the same with objects: `{...base, ...changes}`.

The changes written at a version then answer a second question with no more work: how did this fact change between version A and version B?

A glossary would work the same way. Suppose an entry says "the config file is `config.json`". A later version replaces it with "the config file is `config.ts`". The entry is written twice, once at each version where it is true, and the second names what it replaced.

## When layers are needed, and when git is enough

Most ledgers do not need this.

- **A ledger in the repository it describes needs no layers.** The ledger at a commit describes the code at that commit. Git already keeps every version of the ledger. `git log -p ley.toml` shows how a row changed. `ley since` finds the earliest commit at which a row held (rule 10 in the README).
- **Layers are needed when one commit of facts must serve several versions of something else at once.** Then git's history is the history of what was written, and not the history of the target. Three cases:
  - Kung Fu's discs, which hold notes about a library at more than one of its releases.
  - A plugin that supports two major versions of its host.
  - Documents that cover several releases of one product.

So this pattern is for a ledger about another project's releases. A project that pins one version of each thing it uses can edit its ledger and let git keep the rest.

## The same history, written two ways

Kung Fu's design gives each note a *range*: the versions of the library at which the note is true ([`design/discs.md`, "Ranges"](https://github.com/ironblock/Kung-Fu/blob/main/design/discs.md#ranges)). Layers hold the same history from the other side.

| | A range on each fact | Layers |
| --- | --- | --- |
| What is written | "This fact holds from 1.0 to 2.4" | "At 1.0, add this fact. At 3.0, drop it" |
| What a new release costs | An edit to each fact that changed | One new file, which reads as what changed |
| What a look at older versions costs | An edit to one end of a range | A line moves from one file to another |
| "What holds at 2.0?" | Every fact whose range holds 2.0 | The base, with each layer up to 2.0 laid over it |

When the versions stand in one line, either form can be computed from the other. So the choice is which form people write, and which form a program makes. It is not a choice between two features.

## The model

1. **The layers are in the order of the target's versions.** The first is the base.
2. **A layer has three kinds of line:** add, replace and drop.
3. **Laying one layer over another is shallow.** It works on whole entries. A replaced entry is written out whole in its layer, and no layer changes one field of an entry. So each line can be read alone.
4. **A drop is written.** Spread cannot take a key away, and TOML has no null. [JSON Merge Patch](https://www.rfc-editor.org/rfc/rfc7396) uses null for this. A layer in TOML needs a line that says "this is gone".
5. **A replace is a drop, an add, and a link from the new entry to the old one.** Where an entry is known by its words, as a Kung Fu item is, a changed fact is a new entry already. The line only joins the two.
6. **A replace is not a correction.** A replace says that the target changed. A correction says that the writer was wrong. They need two links, or the question "how did this change between A and B?" returns the writer's own mistakes as changes in the target. Kung Fu has `mends` for a correction. Git has the history of a ledger's own text.
7. **Two questions are answered by reading the layers:**
   - What holds at version V: lay each layer over the base, up to and including V.
   - How X changed between A and B: the lines that name X in the layers after A, up to and including B.

A sketch of two layers of a glossary. Every name in it is invented, and no program reads this form.

```toml
# layers/1.0.toml, the base
[[add]]
name = "config file"
is = "config.json, in the root of the project"

[[add]]
name = "loader"
is = "the function that reads the config file"
```

```toml
# layers/2.0.toml
[[replace]]
name = "config file"
is = "config.ts, in the root of the project"

[[drop]]
name = "loader"
```

## Three choices, not made here

Each is the maintainer's to make. The preference under each is a guess, and nothing here is tested.

**1. Which form people write.**

- *Write the layers, and check them.* A new release makes one file. The glossary has no commands, so it must be written by hand in any case, and both would then have one form. The cost: when someone looks at older versions and finds that a fact held earlier, lines move between files. A new, older base means that the old base is written again as a layer. A program should do both.
- *Write the ranges, and make the layers from them.* The evidence stays beside each fact. But a release is then an edit to many facts, and no one file says what changed.
- Preference: write the layers.

**2. What a version takes from a fact that nothing has checked there.**

Laying layers over a base carries every fact forward until a line drops it. For a fact with a command, the command can be run at the later version. For a fact with none, carrying it forward is a claim that nobody checked.

- *Carry it forward, and mark it* wherever the facts of a version are shown.
- *Do not carry it* past the last version at which it was checked. A new version then starts almost empty.
- Preference: carry it forward, and mark it.

**3. The order of the versions.**

The layers need one order. The numbers of the versions give one, but they stand in for the target's own history, and they can disagree with it. Suppose a fix is released in 8.x after 9.0 came out. By the numbers, the 8.x release comes before 9.0, so 9.0 would take the fix from it. 9.0 may not have the fix.

- *Order by the numbers,* and write this case down as a known fault.
- *Order by the target's own history,* which is a tree and not a line. Laying layers over a base then needs a path through the tree for each version.
- Preference: order by the numbers, until a target shows the fault.

## What a check could hold

None of this is built.

- **Each line is where its command changes.** For a fact with a command, an add or a drop at version V says two things: the command gives one answer just before V, and another at V. Both can be run. Kung Fu's design calls an end of a range *seen* when the command was run on both sides of it.
- **Each line fits what is under it.** A drop or a replace names an entry that is there. An add does not name one that is there already.
- **The versions can be put in order.**

A fact with no command gets only the last two.

## Where the model stops: ESLint's config files

ESLint changed how it is configured over three major versions. What follows is read from ESLint's own pages on 2026-12-06. No command was run against any version of ESLint.

- **8.21.0** brought a second form of config file, `eslint.config.js`, called flat config. It was "an experimental, opt-in version" ([the rollout plan](https://eslint.org/blog/2023/10/flat-config-rollout-plans/)). The older form, in files such as `.eslintrc.json`, stayed the default.
- **9.0.0** made flat config the default. The older form "is now deprecated and will not automatically be searched for" ([migrating to 9](https://eslint.org/docs/latest/use/migrate-to-9.0.0)). It still worked when the environment variable `ESLINT_USE_FLAT_CONFIG` was set to `false`.
- **10.0.0** took the older form away: "the old configuration format is no longer supported" ([migrating to 10](https://eslint.org/docs/latest/use/migrate-to-10.0.0)).
- **Where ESLint looks for the file** also changed. In 9.x it looked from the working directory, and a flag, `v10_config_lookup_from_file`, made it look from the directory of each file it lints. In 10.0.0 "this behavior is now the default" and the flag is gone (the same page).

Add, replace and drop are not enough for this, in four ways.

1. **Nothing was replaced at 9.0.0.** "The config file is `.eslintrc.json`" was true at 8.x and still true at 9.x, for a project that set the variable. What changed is which form ESLint takes when it is told nothing. A replace at 9.0.0 would be false. The true drop is at 10.0.0.
2. **A fact can depend on a setting as well as a version.** "ESLint looks from the directory of the linted file" is true at 9.x with the flag, false at 9.x without it, and true at 10.0.0. Versions alone cannot say that. The cheapest answer is to put the setting in the fact's own words, as two facts. A second kind of order, beside the versions, would be a larger change, and nothing has yet needed it.
3. **Deprecated is not gone.** From 9.0.0 the older form was deprecated, and it still ran. A command that only asks "does this run?" gives the same answer at 8.x and at 9.x. A fact about deprecation needs a command that reads what the tool warns of.
4. **Some facts depend on two versions.** A shared config or a plugin has versions of its own. A fact about how one is named in a config file can depend on the plugin's version and on ESLint's. Layers in one order cannot hold a fact like that. This note leaves it out.

## What this note does not do

- It adds nothing to `ley`. A ledger about its own repository does not need it.
- It does not choose among the three choices.
- It does not say that layers help a reader or a writer. Nothing here has been tried on either.
- Its part about ESLint was read from documents. Kung Fu would have to run commands at each version before any of it went into a disc.
