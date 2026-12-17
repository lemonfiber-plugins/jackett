# Jackett for lemonfiber

**Searches the trackers you add to it and serves them to your indexer as one.** This
plugin adds [Jackett](https://github.com/Jackett/Jackett) as an indexer source, in
Trackarr's stead: lemonfiber hands the Torznab API Jackett serves on to the indexer
search, so every tracker Jackett holds is searched with the rest. The bundle neither
ships nor offers it: you install it from this repository.

## How lemonfiber carries it

This repository holds Jackett's manifest and the adapter that speaks lemonfiber's
`indexer.source` contract in front of it: a Rust crate built on the core's adapter
kit, into the image `ghcr.io/lemonfiber-plugins/jackett`, published from every commit
on `main` and from each tag the release train cuts.

Jackett answers its settings only behind the password on its web interface. The
adapter sets that password to the one lemonfiber minted where Jackett holds none, and
signs in with it to read Jackett's key and release. The Torznab API it hands on is the
one Jackett serves for every indexer it holds at once, with each category those
indexers serve. You add trackers in Jackett's own web interface, signing in with the
password `lemonfiber credentials --reveal` prints for it; until Jackett holds one,
nothing is handed on.

## What is here

| Path | What it is |
| --- | --- |
| `plugin.toml` | The plugin's manifest |
| `Cargo.toml`, `src/` | The adapter, built on `lemonfiber-adapter-kit` |
| `Dockerfile` | The adapter's image |
| `recordings/` | What the pinned Jackett answered each proof |
| `conformance/` | What the adapter answered each case of `indexer.source@1`, in front of the pinned Jackett |
| `targets.toml` | The lemonfiber its checks run against, and the core the adapter is built on |
| `proofs.json` | What those checks said, committed |
| `status.toml` | The requirements this repository holds |

## Checks

The plugin verdict is one job of spec's
[`first-party-plugin`](https://github.com/lemonfiber/spec/blob/main/.github/workflows/first-party-plugin.yml)
workflow: the manifest as the lemonfiber `targets.toml` names reads it, every proof
against its recording, and every pinned digest. `rust.yml` holds the adapter to its
format, lints, tests, every line covered and its dependency policy. This repository
holds no Python of its own. `just ci` runs the gates that need nothing but this tree.

## Licence

The adapter and the data in this repository are under the licence in `LICENSE`.
Jackett itself is under the GNU General Public License 2.0 and is not distributed here:
this repository names an image, it does not contain one.
