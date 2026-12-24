#!/usr/bin/env bash
set -euo pipefail

LEAPFROG_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

for command_name in cargo install systemctl t1bridge flock python3; do
  command -v "$command_name" >/dev/null 2>&1 || {
    printf 'Missing required command: %s\n' "$command_name" >&2
    exit 1
  }
done

state="$HOME/.local/share/leapfrog"
mkdir -p "$state"
exec 9>"$state/installer.lock"
flock -n 9 || { printf 'Another Leapfrog update is running.\n' >&2; exit 1; }
stage="$(mktemp -d "$state/update.XXXXXX")"
trap 'rm -rf -- "${stage:?}"' EXIT

cargo build --release --manifest-path "$LEAPFROG_DIR/touchbar/Cargo.toml"
install -Dm755 "$LEAPFROG_DIR/touchbar/target/release/leapfrog-touchbar" "$stage/leapfrog-touchbar"
install -Dm755 "$LEAPFROG_DIR/bin/leapfrog" "$stage/leapfrog"
install -Dm644 "$LEAPFROG_DIR/system/sleep/components" "$stage/leapfrog-sleep-components"
install -Dm644 "$LEAPFROG_DIR/camera/leapfrog-camera.service" "$stage/leapfrog-camera.service"
"$LEAPFROG_DIR/camera/build-relay" "$stage/leapfrog-camera-relayd"
test -x "$stage/leapfrog-camera-relayd" || { printf 'Missing camera relay.\n' >&2; exit 1; }
"$LEAPFROG_DIR/lock/install"
python3 "$LEAPFROG_DIR/script/activate" "$stage"
printf '\nLeapfrog installed. Run `leapfrog status` to inspect it.\n'
