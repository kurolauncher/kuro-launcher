# Release channels: Stable, Dev, Internal

Kuro ships on three levels. Everything below "Stable" lives on the `dev` branch.

| Level | Where | Who gets it | How it's published |
|---|---|---|---|
| 🟢 **Stable** | `master`, tagged `vX.Y.Z` | Everyone on the **Stable** update channel (the default) | `release.yml`: the tag must be on `master`, the build runs in the protected `release` environment (manual approval) and the release goes live after a second approval |
| 🟡 **Dev** | every push to `dev` | Testers who picked **Dev** in Settings → Updates | `dev-build.yml` rebuilds the rolling `dev-latest` pre-release (versions like `2.1.0-dev.42`) |
| 🔴 **Internal** | on `dev` too | The team only | Never published (see below) |

## 🟡 Dev: how testers join

Settings → **Updates** → **Update channel** → **Dev**. Kuro then installs every
build of the `dev` branch automatically. Switching back to **Stable** installs
the latest published release.

Auto-clips only run on the Dev channel for now (`auto_clips_allowed` in
`src-tauri/src/watcher.rs`).

## 🔴 Internal: on `dev`, but not for testers yet

Two tools, use one or both:

### 1. `[internal]` in the commit message: no Dev build for that push

```
git commit -m "feat(clips): new highlight engine [internal]"
```

CI still checks the code, but `dev-build.yml` publishes nothing. When the work
is ready, push a normal commit, or run **Dev build** by hand in GitHub Actions
(workflow_dispatch) to publish what is on `dev` now.

Only the **last** commit of a push counts: a later normal push publishes
everything on `dev`, internal commits included. To keep a feature away from
testers for longer, use the flag below.

### 2. The `INTERNAL` flag: a feature only team builds have

The code can sit on `dev` and ship in every Dev build, switched off. It only
runs in builds made with `KURO_INTERNAL=1`:

```bash
npm run dev:internal     # tauri dev, internal features on
npm run build:internal   # installer for the team, internal features on
```

Frontend:

```tsx
import { INTERNAL } from "./lib/buildKind";

{INTERNAL && <NewFeature />}
```

Rust:

```rust
if crate::build_kind::internal() {
    // team-only behaviour
}
```

Internal builds show a red **INTERNAL** badge in the bottom-left corner and
never update themselves (they would turn into the public Dev build). The
`build_kind` command returns `"internal"`, `"dev"` or `"stable"`.

When a feature is ready for testers, remove the flag around it and push to `dev`.

## Shipping a Stable release

1. Merge `dev` (or the fixes chosen for it) into `master`.
2. Bump the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`.
3. Tag `vX.Y.Z` on `master` and push the tag.
4. Approve the build, then the go-live, in GitHub Actions (`release` environment).
