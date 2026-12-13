default:
    @just --list

# Fast-forward master, build the locked frontend/backend, install/update the system service,
# preserve existing credentials, and start ANVIL for trusted-LAN access.
buildinstall:
    #!/usr/bin/env bash
    set -Eeuo pipefail

    if [[ "${EUID}" -eq 0 ]]; then
      echo "Run 'just buildinstall' as your normal user; the recipe uses sudo where required." >&2
      exit 1
    fi

    if [[ ! -d .git ]]; then
      echo "Run this recipe from an ANVIL Git checkout." >&2
      exit 1
    fi

    branch="$(git branch --show-current)"
    if [[ "${branch}" != "master" ]]; then
      echo "Expected branch master, found '${branch}'. Switch to master before installing." >&2
      exit 1
    fi

    if [[ -n "$(git status --porcelain)" ]]; then
      echo "Working tree is not clean. Commit or stash local changes before updating ANVIL." >&2
      exit 1
    fi

    # Just parses this recipe before executing it. If the fast-forward updates
    # justfile itself, re-exec Just so the current invocation uses the new recipe.
    recipe_before="$(git rev-parse HEAD:justfile)"

    echo "==> Updating ANVIL from origin/master"
    git pull --ff-only origin master

    recipe_after="$(git rev-parse HEAD:justfile)"
    if [[ "${recipe_before}" != "${recipe_after}" ]]; then
      echo "==> Deployment recipe changed; restarting with the updated justfile"
      exec just --justfile "${PWD}/justfile" buildinstall
    fi

    echo "==> Installing/updating build dependencies"
    sudo pacman -Syu --needed base-devel rust nodejs npm git openssl curl just sqlite

    echo "==> Building React frontend"
    (
      cd web
      npm ci
      npm audit --audit-level=high
      npm run build
    )

    echo "==> Building Rust release binary"
    CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" cargo build --release --locked

    echo "==> Preparing service account and directories"
    if ! getent group anvil >/dev/null; then
      sudo groupadd --system anvil
    fi

    if ! getent passwd anvil >/dev/null; then
      sudo useradd --system --gid anvil --home-dir /var/lib/anvil --create-home --shell /usr/bin/nologin anvil
    fi

    if ! getent group anvil-worker >/dev/null; then
      sudo groupadd --system anvil-worker
    fi
    if ! getent passwd anvil-worker >/dev/null; then
      sudo useradd --system --gid anvil-worker --home-dir /nonexistent --shell /usr/bin/nologin anvil-worker
    fi

    sudo install -d -o root -g root -m 0755 /opt/anvil /opt/anvil/bin /opt/anvil/web /opt/anvil/web/dist
    sudo install -d -o anvil -g anvil -m 0700 /var/lib/anvil
    sudo install -d -o root -g root -m 0700 /etc/anvil

    echo "==> Stopping existing application for a consistent update"
    if sudo systemctl cat anvil.service >/dev/null 2>&1; then
      sudo systemctl stop anvil.service
    fi
    if sudo systemctl cat anvil-worker.socket >/dev/null 2>&1; then
      sudo systemctl stop anvil-worker.socket
    fi

    if sudo test -f /var/lib/anvil/anvil.sqlite3; then
      echo "==> Backing up the application database before migration"
      sudo -u anvil sqlite3 /var/lib/anvil/anvil.sqlite3 ".backup /var/lib/anvil/anvil.sqlite3.pre-buildinstall.tmp"
      sudo -u anvil chmod 0600 /var/lib/anvil/anvil.sqlite3.pre-buildinstall.tmp
      sudo -u anvil mv -f /var/lib/anvil/anvil.sqlite3.pre-buildinstall.tmp /var/lib/anvil/anvil.sqlite3.pre-buildinstall
    fi

    echo "==> Installing application files"
    sudo install -o root -g root -m 0755 target/release/anvil /opt/anvil/bin/anvil
    sudo install -o root -g root -m 0755 target/release/anvil-worker /opt/anvil/bin/anvil-worker
    sudo find /opt/anvil/web/dist -mindepth 1 -maxdepth 1 -exec rm -rf -- {} +
    sudo cp -a web/dist/. /opt/anvil/web/dist/
    sudo chown -R root:root /opt/anvil
    sudo install -o root -g root -m 0644 deploy/anvil.service /etc/systemd/system/anvil.service
    sudo install -o root -g root -m 0644 deploy/anvil-worker.socket /etc/systemd/system/anvil-worker.socket
    sudo install -o root -g root -m 0644 deploy/anvil-worker@.service /etc/systemd/system/anvil-worker@.service
    sudo install -o root -g root -m 0644 deploy/anvil-worker.conf /etc/tmpfiles.d/anvil-worker.conf
    sudo systemd-tmpfiles --create /etc/tmpfiles.d/anvil-worker.conf

    echo "==> Checking operator credentials"
    # /etc/anvil is intentionally root-only (0700), so test its contents via sudo.
    # An unprivileged [[ -e ... ]] incorrectly reports "missing" when it cannot traverse the directory.
    if ! sudo test -e /etc/anvil/anvil.env; then
      echo "First installation only: create the ANVIL operator password."
      password_hash="$(sudo /opt/anvil/bin/anvil hash-password)"
      session_key="$(openssl rand -hex 32)"
      {
        printf 'ANVIL_PASSWORD_HASH=%s\n' "${password_hash}"
        printf 'ANVIL_SESSION_KEY_HEX=%s\n' "${session_key}"
      } | sudo sh -c 'umask 077; cat > /etc/anvil/anvil.env'
      unset password_hash session_key
    else
      echo "Existing operator credentials found; preserving them (no password prompt)."
    fi

    if ! sudo test -s /etc/anvil/anvil.env ||
       ! sudo grep -Fq 'ANVIL_PASSWORD_HASH=' /etc/anvil/anvil.env ||
       ! sudo grep -Fq 'argon2id' /etc/anvil/anvil.env ||
       ! sudo grep -Eq '^ANVIL_SESSION_KEY_HEX=[[:xdigit:]]{64}$' /etc/anvil/anvil.env; then
      echo "/etc/anvil/anvil.env is missing or invalid; refusing to overwrite existing credentials." >&2
      exit 1
    fi

    sudo chown root:root /etc/anvil/anvil.env
    sudo chmod 0600 /etc/anvil/anvil.env

    echo "==> Enabling and restarting ANVIL"
    sudo systemctl daemon-reload
    sudo systemctl enable --now anvil-worker.socket
    sudo systemctl enable anvil.service
    sudo systemctl restart anvil.service

    echo "==> Checking application health"
    health_response=""
    for attempt in {1..15}; do
      if health_response="$(curl --fail --silent --connect-timeout 1 --max-time 2 http://127.0.0.1:8080/health 2>/dev/null)"; then
        break
      fi
      if ! sudo systemctl is-active --quiet anvil.service; then
        break
      fi
      sleep 1
    done

    if [[ -z "${health_response}" ]]; then
      echo "ANVIL did not become healthy. Service status and recent logs follow:" >&2
      sudo systemctl --no-pager --full status anvil.service anvil-worker.socket || true
      sudo journalctl -u anvil.service -n 80 --no-pager || true
      exit 1
    fi
    printf '%s\n' "${health_response}"

    echo
    echo "ANVIL is installed and running."
    echo "Open one of these IPv4 addresses from a device on the trusted LAN:"
    ip -4 -o addr show scope global | awk '
      {
        split($4, address, "/");
        split(address[1], octet, ".");
        if (octet[1] == 10 ||
            (octet[1] == 172 && octet[2] >= 16 && octet[2] <= 31) ||
            (octet[1] == 192 && octet[2] == 168)) {
          print "  http://" address[1] ":8080";
        }
      }'
    echo
    echo "HTTP is not encrypted. Do not use on untrusted networks or configure router port forwarding."
    sudo systemctl --no-pager --full status anvil.service || true

# Remove installed runtime; preserve source, credentials and state.
uninstall:
    bash scripts/uninstall.sh
