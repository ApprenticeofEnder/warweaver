#!/bin/bash

set -euxo pipefail

docker compose -f dev.docker-compose.yml up --build -d
cargo loco start
