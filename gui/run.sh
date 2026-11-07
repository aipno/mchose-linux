#!/bin/sh
set -eu
cd "$(dirname "$0")"

if [ ! -x .venv/bin/python ]; then
    uv venv
    uv pip install -r requirements.txt
fi

exec .venv/bin/python main.py "$@"
