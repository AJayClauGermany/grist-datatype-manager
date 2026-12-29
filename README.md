# Grist Datatype Manager

What it does, and for whom.

## Where things are

| Folder           | Contains                                               |
| ---------------- | ------------------------------------------------------ |
| `crates/core`    | Application logic, no Tauri                            |
| `crates/cli`     | Command-line interface to the core                     |
| `crates/storage` | Key-value storage, as a JSON file or SQLite            |
| `crates/desktop` | Tauri shell around the core                            |
| `crates/env`     | Environment variables, generated from `.env.schema`    |
| `crates/wasm`    | The core as WebAssembly, for browsers                  |
| `web`            | The interface, in Svelte                               |
| `openspec`       | What the app does, and the changes in progress         |
| `docs`           | How things are done, and why they are built this way   |
| `skill-library`  | Skills for agents, to pick from. Inactive until copied |

## Setup

[mise](https://mise.jdx.dev) installs everything, in the versions this project uses. [Install it and activate it in your shell](https://mise.jdx.dev/getting-started.html), then run this in the repository:

```bash
mise trust && mise bootstrap
```

On Debian and Ubuntu, that includes system libraries, and asks before installing them. Elsewhere, install [what Tauri needs](https://v2.tauri.app/start/prerequisites/) yourself first. If you only work on the interface, leave them out with `mise bootstrap --skip packages`.

If your own mise configuration has a `[bootstrap]` section, this applies it too.

Where a host is blocked, as in many cloud sessions, `scripts/setup-without-mise.sh` installs the same tools from crates.io, npm and apt. It needs Node.js, pnpm and rustup.

If you use Nix, `nix-shell` has the tools instead of mise. [docs/nix.md](docs/nix.md) explains it.

From then on, [Mask](https://github.com/jacobdeichert/mask) runs everything, so there is no need to remember what uses pnpm and what uses Cargo.

```bash
mask dev desktop
```

`mask dev` runs the app in a browser, at http://localhost:5173.

`mask --help` lists all commands, and [maskfile.md](maskfile.md) shows what each one runs. [AGENTS.md](AGENTS.md) explains how to add a feature.

## Trying it without setting anything up

CI builds the app for every pull request. On the page of the repository, open Actions, then Builds, then the latest run. The files are at the bottom, below "Artifacts". Downloading them needs an account at GitHub.

- **macOS:** open the `.dmg` and drag the app to your applications. macOS blocks it at first, because it is not signed with a certificate. Allow it in System Settings, below Privacy & Security, with "Open Anyway".
- **Debian and Ubuntu:** install the `.deb` with `sudo apt install ./<file>`.
- **Other Linux:** make the `.AppImage` executable with `chmod +x <file>`, then start it.

Releases are prepared but switched off: see [the draft workflow](.github/drafts/release.yml).

## Working with agents

```bash
mask agent claude
```

This runs an agent in a sandbox, on macOS and Linux. It can edit the project, run its tests, install packages and read documentation. It cannot reach other websites, read your SSH keys, use the logins that Git, `gh` and npm saved, or see secrets that [.env.schema](.env.schema) describes. So it has nothing to push or publish with. Any agent works: `mask agent codex`, `mask agent opencode`, `mask agent pi`. Install the agent yourself first.

- [fence.jsonc](fence.jsonc) holds the limits. Add websites there.
- `mask sandbox` checks that it works on your computer. On Ubuntu 24.04 and later, AppArmor may first need [permission for it](https://github.com/fencesandbox/fence/blob/main/docs/troubleshooting.md).
- `mask env` says which environment variables are missing or wrong. Put your values in `.env.local`.

What it does not cover: an agent can read most other files in your home folder, and environment variables that `.env.schema` does not mention. A token there, or in the address of a Git remote, still works. The code it writes also runs without limits once you run it yourself, so look at the changes first.

---

Made from [a template](https://github.com/AJayClauGermany/rust-tauri-svelte-template), as it was on 2026-12-29. [Its changelog](https://github.com/AJayClauGermany/rust-tauri-svelte-template/blob/main/CHANGELOG.md) says what has been fixed since.
