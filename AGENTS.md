# AGENTS.md — lemonfiber-plugins/jackett

> **Start at the roadmap and board on [lemonfiber.app](https://lemonfiber.app),
> rendered from the report of where every unreleased version stands. Then the
> rules** every repository shares:
> [working in the repositories](https://github.com/lemonfiber/spec/blob/main/50-governance/working-in-the-repositories.md)
> and [the rules for agents](https://github.com/lemonfiber/spec/blob/main/50-governance/ai-contributors.md).
> This file holds only what is true of this repository.

## What this repo is

Jackett as a first-party lemonfiber plugin, the substitute that proves
`indexer.source` in Trackarr's stead: `plugin.toml` and the adapter that speaks the
`indexer.source@1` contract in front of Jackett. The adapter is the Rust crate at the
root, built on `lemonfiber-adapter-kit` from the core at the commit `Cargo.toml` pins,
into the image the `Dockerfile` builds. `release.yml` publishes that image from every
commit on `main` and from the train's tag.

## The rules you cannot break

- **The plugin id is the service's id** (`ARCH-R266`).
- **Jackett's web interface is behind the password lemonfiber minted.** Jackett takes
  a sign-in from anybody while it holds no password, so the adapter sets the minted one
  as soon as Jackett answers, and signs in with it for every read. A Jackett holding
  another password is answered unauthorised, never reset.
- **The Torznab API handed on is Jackett's aggregate**, `all`, which serves every
  indexer Jackett holds at once, with Jackett's own key. Its categories are the ones
  Jackett's capabilities name, subcategories with their parents.
- **A Jackett holding no indexer hands on nothing.** Its aggregate then serves no
  category, and the adapter answers `unsupported` saying so rather than handing on an API
  that finds nothing. That is how a new Jackett stands, so a seed reports it and does not
  fail (`ARCH-R910`).
- **Every service declares `reaches` and `asks_for`** (`ARCH-R270`).
- **No Python here.** The reader is spec's `first-party-plugin` workflow's.
- **No `unwrap`, `expect`, `panic` or indexing** outside tests. The lints in
  `Cargo.toml` are the core's.
- **The core's crates move with the train.** The `rev` in `Cargo.toml` is the core
  commit `targets.toml` names, the same for every `lemonfiber-*` crate.
- **Moving Jackett's digest** means recording every response again against the new
  image.
