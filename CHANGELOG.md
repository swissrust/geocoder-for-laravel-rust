# Changelog

## 2.0.0

- Needs Laravel for Rust 0.2 and MCP for Laravel Rust 2. An application on Laravel for Rust 0.1 stays on version 1 of this package. Nothing else changes: no code or configuration of an application needs to be touched for this package.

All notable changes to this package are documented here. The package follows [semantic versioning](https://semver.org).

## 1.1.0

- The tools for agents need an ability from callers with a token of their own: `geocoder.read` for `geocoder_search`, `geocoder_reverse`. Nothing changes for `MCP_TOKEN` and for `mcp:serve`.
- One caller may call `geocoder_search` and `geocoder_reverse` 60 times a minute.
- Needs MCP for Laravel Rust 1.2.

## 1.0.1

The first version numbered as stable. An audit of the package found nothing to fix.

## 0.2.1

- Cache keys are SHA-256 instead of a 64-bit hash, so a chosen search can't collide with another search's kept answer. Answers cached by earlier versions are fetched once more.

## 0.2.0

- Tools for AI agents through `mcp-for-laravel-rust`: `geocoder_search`, `geocoder_reverse`.
- An agent skill, installed by `mcp:install`.

## 0.1.0

- The first version: `geocoder::search`, `candidates`, `reverse`, and `batch` with Nominatim; a queue that keeps the rate limit; cached answers; and the `geocoder:search` and `geocoder:reverse` commands.
