#!/usr/bin/env bash
# Run only on a disposable Linux CI runner with systemd and sudo.
set -Eeuo pipefail

cleanup() {
  sudo systemctl stop anvil-worker.socket || true
  sudo journalctl -u 'anvil-worker@*.service' --no-pager -n 60 || true
}
trap cleanup EXIT

sudo groupadd --system anvil-worker
sudo useradd --system --gid anvil-worker --home-dir /nonexistent --shell /usr/sbin/nologin anvil-worker
sudo install -d -m 0755 /opt/anvil/bin
sudo install -m 0755 target/release/anvil-worker /opt/anvil/bin/anvil-worker
sudo install -m 0644 deploy/anvil-worker@.service /run/systemd/system/anvil-worker@.service
sed -e "s/^SocketUser=anvil$/SocketUser=$(id -un)/" \
    -e "s/^SocketGroup=anvil$/SocketGroup=$(id -gn)/" deploy/anvil-worker.socket |
    sudo tee /run/systemd/system/anvil-worker.socket >/dev/null
sudo install -m 0644 deploy/anvil-worker.conf /run/tmpfiles.d/anvil-worker.conf
sudo systemd-tmpfiles --create /run/tmpfiles.d/anvil-worker.conf
sudo systemctl daemon-reload
sudo systemd-analyze verify anvil-worker.socket anvil-worker@.service
sudo systemctl start anvil-worker.socket

python3 scripts/test-worker.py
cargo test --locked coordinator::tests::real_worker_lifecycle -- --ignored --nocapture
