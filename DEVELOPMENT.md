# Install

Most stuff used here is defined in `./Justfile`, so you'll need to install `just`

## OpenAI keys

To create openai keys, go https://platform.openai.com/api-keys and select the `fosdem` project.

These are different service-accounts:
* `fosdem-local`: used for local dev
* fly.io: used for respective environments:
    * `fosdem-fly-staging`
    * `fosdem-fly-prod`

These are remembered in 1Password under `OpenAI Fosdem {{service-account}} Key` e.g. `OpenAI Fosdem fosdem-local Key`

For local dev, the key lives in 1Password, and `local.env` names its 1Password item. A `Justfile`
recipe that needs the key runs its command under `op run --env-file=local.env`, which reads the key
from 1Password. Other recipes run without 1Password.

For usage in `fly.io` the same password needs to be stored in secrets.

## Auth

Before any `fly` commands work need to:

    brew install flyctl
    fly auth login


# Bring up to date

    just bring_up_to_date

# Run locally

    just webapp

# Run locally in a docker container

    docker build --tag fosdem --platform linux/amd64 --file Dockerfile .
    docker run --platform linux/amd64 -p 8080:8080 -it fosdem

# Deploy

Note that all deployment is currently still done from local machine.

To staging:

    just deploy_staging

To prod:

    just deploy_prod
