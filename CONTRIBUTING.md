# Contributing to Zodyark

Thanks for helping improve Zodyark.

## Before opening a change

- Search existing issues and keep proposals focused.
- Do not include credentials, router responses, network identifiers, or personal connection history.
- Open a private security report instead of a public issue for vulnerabilities.

## Development

Follow [DEVELOPMENT.md](DEVELOPMENT.md), add tests for behavior changes, and run:

```bash
pnpm check
```

Network tests must use local fixtures and must not depend on the public internet. Missing measurements must remain absent rather than being replaced by zero. Hardware support requires sanitized real-device fixtures and an explicit verification record.

## Pull requests

Explain what changed, why it changed, user impact, and the checks you ran. Keep unrelated formatting or dependency changes out of the same pull request. By contributing, you agree that your contribution is licensed under `MIT OR Apache-2.0`.
