# Changelog

All notable changes to this package are documented here. The package follows [semantic versioning](https://semver.org).

## 1.0.1

The first version numbered as stable. An audit of the package found nothing to fix.

## 0.2.1

- Cache keys are SHA-256 instead of a 64-bit hash, so a chosen search can't collide with another search's kept answer. Answers cached by earlier versions are fetched once more.

## 0.2.0

- Tools for AI agents through `mcp-for-laravel-rust`: `geocoder_search`, `geocoder_reverse`.
- An agent skill, installed by `mcp:install`.

## 0.1.0

- The first version: `geocoder::search`, `candidates`, `reverse`, and `batch` with Nominatim; a queue that keeps the rate limit; cached answers; and the `geocoder:search` and `geocoder:reverse` commands.
