# Contributing

Issues and pull requests are welcome.

## Before you change anything

Read [`AGENTS.md`](AGENTS.md). Its rules are for anyone who changes this repository, a person or an agent. It lists the checks to run before a commit, what to add with each kind of change, and how to write here.

Nothing from your job goes into this repository. Examples use invented names, or a public project named with its version.

## A change that a user can see

Add a line to [`CHANGELOG.md`](CHANGELOG.md), under `## [Unreleased]`. Put it in the section that fits: Added, Changed, Deprecated, Removed, Fixed, Security or Documentation. Link the pull request.

## Making a release

1. In one pull request:
   - set `version` in `Cargo.toml` to the new version, and run `cargo build`, so that `Cargo.lock` has it too. Commit both files: CI builds with `--locked`.
   - rename `## [Unreleased]` in `CHANGELOG.md` to `## [X.Y.Z] - YYYY-MM-DD`, with the day of the release.
   - add a new, empty `## [Unreleased]` above it, and fix the links at the end of the file.
2. Merge it. Tests check that the newest version in `CHANGELOG.md` is the one in `Cargo.toml`, and that each heading and link has its form.
3. Tag the merge commit on `main`, and push the tag:

   ```sh
   git switch main
   git pull --ff-only
   git tag -a vX.Y.Z -m "ley X.Y.Z"
   git push origin vX.Y.Z
   ```

4. The workflow `release` checks that the tag names the version in `Cargo.toml`. Then it publishes a GitHub release, with that version's entry in `CHANGELOG.md` as its notes.
5. If the workflow fails, it publishes nothing. Delete the tag with `git push origin :refs/tags/vX.Y.Z` and `git tag -d vX.Y.Z`. Fix the cause in a pull request, and start again at step 3.
