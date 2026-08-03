set windows-powershell := true

dev:
    pnpm dev

desktop:
    pnpm tauri:dev

check:
    pnpm check

build:
    pnpm build
    cargo build --workspace --locked

package:
    pnpm tauri:build

clean-history:
    @echo "Use Settings > Privacy > Delete history so the running app can close its database safely."
