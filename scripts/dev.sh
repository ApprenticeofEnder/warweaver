#!/bin/bash

set -euxo pipefail

docker compose up --build -f dev.docker-compose.yml
cargo loco start
