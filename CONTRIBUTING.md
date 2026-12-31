# Contributing to Kuro

How to build the app is in the [README](README.md#build-from-source).

## Branches

| Branch | What it is | How changes get in |
| --- | --- | --- |
| `dev` | The next version. Every push publishes a build for the Dev channel. | Pull requests start here |
| `master` | The stable release and the website | Pull request with one approval and green checks |

- Name a branch after the work: `feat/…`, `fix/…`, `perf/…`, `chore/…`. GitHub deletes it after the merge.
- Write commits as `type(area): what changed`, for example `fix(updates): keep hand-installed dev builds`.
- `[internal]` in the last commit message keeps a push away from testers. More in
  [Release channels](https://github.com/kurolauncher/kuro-launcher/blob/dev/docs/RELEASE_CHANNELS.md).

## Before you push

```bash
npm run build                          # types and frontend; the Rust build needs its output
cd src-tauri && cargo test --lib
```

New text in the app needs all five languages: English, French, Spanish, German and Polish.

## From a Discord post to a release

1. Someone posts in the bugs or suggestions forum on Discord.
2. The staff votes, and the bot creates the issue with the label `from-discord`.
3. A pull request with `Closes #12` marks the issue, and the post, as in progress. Repeat the word for each
   issue: `Closes #12, closes #14`.
4. The merge into `dev` closes the issue. The bot tells the reporter that it is fixed.
5. When a Dev build or a release with it is out, the bot asks the reporter to check it.

So nobody has to update the post by hand.

## Labels

- **Kind:** `bug`, `enhancement`, `documentation`
- **State:** `in progress`, `blocked`, `needs info`
- **Area:** `area: …`, set on pull requests from the changed files
- **System:** `os: windows`, `os: linux`, `os: macos`
- **Priority:** only `priority: high`. Everything else is normal.
