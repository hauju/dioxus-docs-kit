# Compile the example site's own theme and landing page styles.
example-css:
    bun install --frozen-lockfile
    ./node_modules/.bin/tailwindcss -i tailwind.css -o assets/tailwind.css

# Build the application
[group("dev")]
build: example-css
    cargo build --workspace

# Run tests (matches CI)
[group("dev")]
test:
    cargo test --workspace

# Start the application
[group("dev")]
serve: example-css
    dx serve

# Run Chromium checks against an already running preview (agent-browser 0.23.4).
[group("dev")]
browser-test url="http://127.0.0.1:18479":
    python3 scripts/browser-smoke.py {{url}}

# Rebuild the kit's precompiled stylesheet (matches the CI freshness check).
# Uses the lockfile-pinned tailwind binary — bunx may silently resolve a newer
# cached version, which changes the output byte-for-byte and fails CI.
[group("dev")]
css:
    bun install --frozen-lockfile
    ./node_modules/.bin/tailwindcss -i crates/dioxus-docs-kit/tailwind.css -o crates/dioxus-docs-kit/assets/docs-kit.css --minify

# Report the bundled web asset sizes (run after `dx bundle --web --release`)
[group("dev")]
size:
    ./scripts/wasm-size.sh

# Format check (matches CI)
[group("lint")]
fmt:
    cargo fmt --all --check

# Clippy (matches CI)
[group("lint")]
clippy:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

# Unused dependency check (matches CI)
[group("lint")]
machete:
    cargo machete

# Run all lints and tests (matches CI)
[group("lint")]
check: fmt clippy machete test
