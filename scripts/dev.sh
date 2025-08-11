#!/bin/bash

set -euxo pipefail

docker compose up --build -d
cargo loco start
