# Release checklist

1. Update the workspace, npm, and Tauri versions together and record user-visible changes.
2. Run `pnpm install --frozen-lockfile` and `pnpm check` on a clean checkout.
3. Run `pnpm tauri:build` on Windows, macOS, and Linux; install and launch each resulting package.
4. Exercise onboarding, pause/resume, close-to-tray/quit, compact mode, notifications, history deletion, every export type, and configured provider secret deletion.
5. Confirm the production bundle contains no fixture controls and that routine monitoring transfers only documented small payloads.
6. Review dependency advisories, third-party notices, CSP/capabilities, and sanitized diagnostic output.
7. Sign Windows and macOS artifacts and notarize the macOS bundle using release-owner credentials.
8. Push an annotated `vX.Y.Z` tag. The release workflow creates a draft GitHub release with host-native artifacts. Inspect, smoke-test, and then publish the draft.

Code-signing certificates and Apple notarization credentials are intentionally external to the repository.

## 2.0.0 preparation

Run `node scripts/check-release.mjs` to verify package versions and the matching notes. For a tag build, the expected tag is `v2.0.0`. The release job reads `docs/releases/v2.0.0.md` and creates a draft. Tagging and publishing require release-owner authorization. Keep the display name and next release notes synchronized when bumping the version.

Use a Windows code-signing certificate or managed signing service and verify Authenticode on both MSI and NSIS packages. Configure a Developer ID Application identity, signing key and Apple notarization credentials in the protected macOS release environment. Verify Gatekeeper assessment and stapling. Do not commit key material. For Linux, verify package dependencies and publish independent checksums. The workflow does not supply signing credentials. Test installation on the oldest supported OS before announcing compatibility.

### Installer validation without release creation

The CI workflow supports manual dispatch on a reviewed branch. Its read-only jobs build Windows, Linux and macOS test packages after the checks pass. They upload the installers as short-lived workflow artifacts without creating a GitHub release or requiring a tag. These are for internal QA. The release matrix separately targets both Apple architectures. Verify installation and signature status in a clean VM for each intended platform.
