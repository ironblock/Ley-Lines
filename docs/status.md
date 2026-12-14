# Status

This page gives the status of Ley Lines in full. The README gives a short summary. The sections of this page say what `ley` has and does not have. They also say what is parked, what is designed, and what others found.

## What is built

Ley Lines is an early version. The version has the file format, the rules, and six commands.

`ley` itself delivers no row into an agent's session. `ley terms` prints the definitions whose names appear in a text, and a hook that a harness runs must pass them on. `ley` does not choose which rows a reader needs, beyond the names that appear in a text. And `ley` does not follow one fact across several repositories.

## What is parked, and what is designed

What is parked is in the issues with the label [`parked`](https://github.com/ironblock/Ley-Lines/issues?q=is%3Aissue+is%3Aopen+label%3Aparked). Each issue says what would bring its item back.

[`design`](../design) holds proposals that are not built yet. The first is [rows for a working tree](../design/working-tree.md), which waits on the maintainer's read. Its numbers measure how large such rows would be, not whether they help.

The second is [layers](../design/layers.md): how to write facts about several versions of another project, without writing each fact again at every version. The maintainer replied to its three choices on 2026-12-06: yes to the first, with questions, and the other two are open. The note holds an account of the replies. The maintainer expects Kung Fu to build it first, and it adds nothing to `ley`.

## What others found

[Kung Fu](https://github.com/ironblock/Kung-Fu) had six sessions write [glossaries for one directory of a real library](https://github.com/ironblock/Kung-Fu/tree/main/runs/babylon-lite/camera/2026-11-14-map-camera): `ley check` passed all 204 of their rows, and "46 sentences of 204 hold something the code shows is not so". For [one reader with that library's code in hand](https://github.com/ironblock/Kung-Fu/tree/main/runs/babylon-lite/camera/2026-11-15-reader), a glossary of that directory, read first, "did not help it pass and did not save reading", and in [a study of one tool](https://github.com/ironblock/Kung-Fu/blob/main/runs/ast-grep/outline/2026-11-13-fourth-a/STUDY.md) "The rows were not shown to save". Whether a glossary makes a reader faster, or right more often, is an open question.

## What has been tried least

`ley since` is the part that has been tried least. `ley since` has walked a made-up history of 401 commits, with one row. Until it has met longer ones, run it in a clone that you can throw away.
