#!/usr/bin/env bash
# Installs packages from one dated snapshot of Ubuntu's archive, inside the image.
#   install-packages.sh SNAPSHOT PACKAGE...
set -euo pipefail

snapshot=$1
shift
here=$(cd "$(dirname "$0")" && pwd)

# The snapshot only answers over https, and the base image trusts no certificate yet.
ca=/run/secrets/ca
if [[ ! -s $ca ]]; then
  dpkg-deb -x "$here/certificates.deb" "$here/certificates"
  ca=$here/ca.pem
  cat "$here"/certificates/usr/share/ca-certificates/mozilla/*.crt > "$ca"
  chmod 0444 "$ca"
fi

rm -f /etc/apt/sources.list.d/*
for suite in noble noble-updates noble-security; do
  echo "deb [signed-by=/usr/share/keyrings/ubuntu-archive-keyring.gpg] https://snapshot.ubuntu.com/ubuntu/$snapshot $suite main"
done > /etc/apt/sources.list

export DEBIAN_FRONTEND=noninteractive
apt=(apt-get -q -y --no-install-recommends -o "Acquire::https::CaInfo=$ca" -o Acquire::Languages=none
  -o Acquire::Retries=3 -o APT::Sandbox::User=root)

"${apt[@]}" update
# The snapshot is slow on one connection and not on eight. apt checks each package against
# the signed index. One that fails here is fetched again by the install.
cd /var/cache/apt/archives
"${apt[@]}" --simulate install "$@" | awk '/^Inst /{print $2}' > "$here/names"
xargs -P 8 -n 1 "${apt[@]}" download < "$here/names" || echo "some packages did not come; trying them again"
for try in 1 2 3; do
  if "${apt[@]}" install "$@"; then break; fi
  if [[ $try == 3 ]]; then exit 1; fi
done
rm -rf /var/cache/apt/archives/*.deb /var/lib/apt/lists/*
