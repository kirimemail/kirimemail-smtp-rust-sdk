# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-10

Covers all 52 documented endpoints.

### Added

- `DomainsApi::ed25519_status` and `DomainsApi::generate_ed25519`, backed by the
  new `GET`/`POST /api/domains/{domain}/ed25519` endpoints
- Models `Ed25519Status`, `Ed25519Config`, `Ed25519Keys` and `Ed25519Generate`
- Integration tests for the ed25519 status and key generation calls

## [0.1.0] - 2026-12-02

Initial release, covering all 50 documented endpoints.

### Added

- `Client` with basic-auth credentials, a custom base URL, a configurable
  timeout and user agent, and secret-safe `Debug` output
- `MessagesApi`: send inline or template email with attachments
- `DomainsApi`: list, create, get, update, and delete domains, plus
  authentication-domain and tracking-domain setup, verification, and removal
- `CredentialsApi`: list, create, get, delete, and reset SMTP credentials
- `LogsApi`: filtered log history, per-message logs, and the real-time
  Server-Sent Events stream
- `SuppressionsApi`: unsubscribes, bounces, and whitelist entries
- `EmailValidationApi`: single, strict, bulk, and strict-bulk validation
- `WebhooksApi`: list, create, get, update, delete, and test webhooks, with a
  typed `WebhookEvent` enum
- `UserApi`: quota, plus user API token creation, scope updates, regeneration,
  and revocation
- `ApiKeysApi`: domain API key status, generation, scope updates, and revocation
- `DomainApiKey` and `UserApiToken` models with `has_scope()` and
  `allows_domain()` helpers
- `ScopeUpdate` to express the tri-state scope field: omitted, `null`, or a list
- Permission scope support (`messages:write`, `logs:read`) with
  `available_scopes` discovery
- Domain allowlists and expiry timestamps for user API tokens
- `Error` with status and message accessors plus retry helpers, including
  `is_temporary_dns_failure()` for the `503` answered when a DNS lookup fails
- Client-side validation of the limits the API enforces: recipients,
  attachment count and size, token name length, webhook URLs, and empty scope
  updates
- Unit, integration, and documentation tests covering the wire contract

### Notes

- DNS verification requires DKIM and SPF; a missing MX record no longer fails
  verification, and responses may include `a` and `dmarc` records
- Creating a domain may return `409 DomainConflict`
- Secrets are only ever returned by key generation, token creation, and token
  regeneration

[0.1.0]: https://github.com/kirimemail/kirimemail-smtp-rust-sdk/releases/tag/v0.1.0
