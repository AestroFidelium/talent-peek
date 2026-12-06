#!/usr/bin/env bash
# Stores the Twitch extension secret where talent-peek reads it: a Secret Service entry
# (KeePassXC) with the attribute service=talent-peek. It asks for the secret without
# echoing it; the secret goes to the Secret Service over a pipe, never into a file, an
# argument or the environment.
#
#   tools/store-secret.sh
#
# KeePassXC needs its Secret Service integration on and a group of the database exposed
# to it (Database Settings → Secret Service Integration): new entries go there.
#
# Runs inside the nix dev shell (secret-tool comes from libsecret); re-enters it when
# called from outside.
set -euo pipefail
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
if [[ -z "${IN_NIX_SHELL:-}" ]]; then
  exec nix develop --quiet -c "$0" "$@"
fi

attribute=(service talent-peek)
label="Talent Peek extension secret"

die() {
  echo "store-secret: $*" >&2
  exit 1
}

if secret-tool lookup "${attribute[@]}" >/dev/null 2>&1; then
  read -rp "An entry with service=talent-peek exists already. Replace it? [y/N] " answer
  [[ "$answer" == [yY]* ]] || { echo "Left as it is."; exit 0; }
  # talent-peek wants exactly one entry: remove the old ones (KeePassXC may ask first).
  secret-tool clear "${attribute[@]}" || die "could not remove the old entry"
fi

echo "The extension secret: Twitch developer console → Extensions → your extension →"
echo "Settings → Extension Secrets (base64, like AbCd…=)."
read -rsp "Secret (not shown): " secret
echo
# Whitespace around it (a newline pasted along) does not count, as in talent-peek.
secret="${secret#"${secret%%[![:space:]]*}"}"
secret="${secret%"${secret##*[![:space:]]}"}"
[[ -n "$secret" ]] || die "nothing entered"
# Standard base64 with its padding, as talent-peek reads it.
if ! [[ "$secret" =~ ^[A-Za-z0-9+/]+={0,2}$ ]] || (( ${#secret} % 4 != 0 )) ||
  ! printf '%s' "$secret" | base64 -d >/dev/null 2>&1; then
  die "that is not the secret as the developer console shows it (standard base64)"
fi

printf '%s' "$secret" | secret-tool store --label="$label" "${attribute[@]}" ||
  die "the Secret Service did not take it: is KeePassXC running and unlocked, with a group exposed to the Secret Service?"

[[ "$(secret-tool lookup "${attribute[@]}")" == "$secret" ]] ||
  die "stored, but reading it back gave something else"
echo "Stored in the Secret Service as \"$label\" (service=talent-peek)."
echo "KeePassXC saves the database after each change unless that setting is off."
echo "Next: cargo run -p talent-peek -- --channel <channel id> --client-id <client id>"
