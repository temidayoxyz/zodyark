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
