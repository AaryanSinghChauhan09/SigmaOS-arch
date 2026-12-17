# Security Policy

## Reporting Vulnerabilities

Please report security vulnerabilities privately via GitHub Security Advisories.

## Supported Versions

Only the latest rolling release on `main` is supported.

## Security Practices

- No hardcoded secrets; use environment variables or `SigmaOS-secret-manager`
- Enforce `#![forbid(unsafe_code)]` in Rust crates
- Fail-fast error handling and secure defaults
