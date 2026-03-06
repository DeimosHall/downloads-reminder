#!/bin/bash
set -e

echo "Building and installing downloads-reminder via cargo..."
cargo install --path .

echo "Setting up systemd user units..."
mkdir -p "$HOME/.config/systemd/user/"
cp ./systemd/downloads-reminder.service "$HOME/.config/systemd/user/"
cp ./systemd/downloads-reminder.timer "$HOME/.config/systemd/user/"

echo "Reloading systemd and enabling timer..."
systemctl --user daemon-reload
systemctl --user enable --now downloads-reminder.timer

echo "Success! The reminder will run 1 minute after login."
