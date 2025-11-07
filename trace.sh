
#!/usr/bin/env bash
set -euo pipefail

#delete the old game/assets dir if it exists
rm -rf game/assets

# Sync assets and enter game dir
cp -r wasm/assets game/assets
cd game

# Start Tracy in background (attached to this TTY)
# We want it to keep running if only the game exits,
# but terminate when the terminal/session closes (SIGHUP).
tracy-profiler >/dev/null 2>&1 &
TRACY_PID=$!
echo "tracy-profiler started (PID: $TRACY_PID)"

# On terminal hang-up, terminate tracy-profiler explicitly
trap 'kill -TERM ${TRACY_PID} 2>/dev/null || true' HUP

# Run the game with Tracy instrumentation
cargo run --release --features bevy/trace_tracy

echo "Game exited. tracy-profiler is still running (PID: $TRACY_PID)."
