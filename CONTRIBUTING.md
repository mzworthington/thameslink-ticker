# Contributing

## Setup

Follow [Set up a local development environment](./docs/how-to/local-setup.md), then [Verify the Rust workspace](./docs/tutorials/verify-the-workspace.md).

## Commits and pull requests

Use conventional commits for every commit and every PR title (`feat:`, `fix:`, `docs:`, …). This repo squash-merges; the PR title becomes the commit on `main`.

Fill in the pull request template. On a checkout you admin, `wk init --hook` installs local `pre-commit` and `commit-msg` hooks. `wk doctor` reports missing community files (README, license, contributing, GitHub templates) and can fill gaps with `--write` without overwriting existing files.

## License

Contributions use the same terms as [LICENSE](./LICENSE).
