#!/bin/bash
set -e

trap "kill 0" EXIT

# Install cargo-watch if not present
if ! command -v cargo-watch &> /dev/null
then
  echo "cargo watch not found. Installing..."
  cargo install cargo-watch
fi

# Check to see if the user set up an environment file
if [ ! -f .env ]; then
  echo "🤖 .env not found. Generating..."
  cat >.env <<EOF
PORT=8080
# Require "Authorization: Bearer <token>" on POST /send.
MAILMAN_REQUIRE_API_TOKEN=true
# Shared secret checked when MAILMAN_REQUIRE_API_TOKEN is true.
MAILMAN_API_TOKEN=dev-secret-change-me

# SMTP connection details.
SMTP_HOST=smtp.example.com
SMTP_PORT=587
SMTP_USERNAME=
SMTP_PASSWORD=
# Default From address. Accepts "name@example.com" or "Name <name@example.com>".
SMTP_FROM=Mailman <noreply@example.com>
# How to negotiate TLS: starttls (587), tls (465), or none (local relay only).
SMTP_ENCRYPTION=starttls
EOF
  echo "✅ .env generated. Edit it with your SMTP credentials before sending."
else
  echo "✅ .env file found."
fi

# Start the dev server
echo "🦀 Starting Rust dev server..."
cargo watch -x 'run --no-default-features --features server'
