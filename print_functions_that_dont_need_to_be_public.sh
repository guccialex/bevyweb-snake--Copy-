#!/usr/bin/env bash
set -euo pipefail

# Build the list of source directories that actually exist to avoid rg errors.
RG_SCOPE=()
for d in game/src server/src; do
  if [ -d "$d" ]; then
    RG_SCOPE+=("$d")
  fi
done

if [ ${#RG_SCOPE[@]} -eq 0 ]; then
  echo "No source directories found (looked for game/src and server/src)."
  exit 1
fi

# Find all public function declarations and check for cross-file references.
# Output format: file:line  pub fn <name>  (no cross-file refs)
rg -n '^\s*pub\s+fn\s+[A-Za-z_]\w*' "${RG_SCOPE[@]}" | \
while IFS=: read -r file line rest; do
  name=$(printf "%s\n" "$rest" | sed -nE 's/^\s*pub\s+fn\s+([A-Za-z_]\w*).*/\1/p')
  [ -z "$name" ] && continue

  # Search for the function name in other files within the same scope, excluding:
  # - the defining file itself
  # - any target/ directories
  if ! rg -q -n -w "$name" "${RG_SCOPE[@]}" -g "!$file" -g '!**/target/**'; then
    echo "$file:$line  pub fn $name  (no cross-file refs)"
  fi
done
