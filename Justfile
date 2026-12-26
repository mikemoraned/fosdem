model_dir := "./shared/data/model"
pentabarf_years := "2024 2025 2026"
# years with no pentabarf schedule on fosdem.org yet, so are converted from pretalx instead
# (see https://git.fosdem.org/FOSDEM/website/issues/34)
pretalx_years := "2027"
years := pentabarf_years + " " + pretalx_years
current_year := "2027"
pentabarf_dir := "./content/schedule"
assets_dir := "./assets"
blog_content_dir := "./blog/content/posts"

claude:
    safehouse claude --permission-mode auto

prerequisites:
    cargo install --git https://github.com/mikemoraned/prose-gate
    cargo install --git https://github.com/mikemoraned/doclinks
    cargo install cargo-nextest --locked

test: test-doc-links
    cargo nextest run --release --workspace

# Check that every link between the docs, and between the shared Claude Code files, resolves.
test-doc-links:
    doclinks . .claude/shared

fresh_test:
    cargo clean
    cargo build --release
    cargo nextest run --release --workspace

fetch_schedules:
    for year in {{ pentabarf_years }}; do \
        wget -O {{ pentabarf_dir }}/$year.xml https://fosdem.org/$year/schedule/xml; \
    done
    for year in {{ pretalx_years }}; do \
        RUST_LOG=info cargo run --bin pretalx_to_pentabarf --release -- --year $year --output {{ pentabarf_dir }}/$year.xml; \
    done

import_schedules:
    mkdir -p {{ model_dir }}
    RUST_LOG=debug cargo run --bin import_events --release -- --pentabarf-dir {{ pentabarf_dir }} --years "{{ years }}" --model-dir {{ model_dir }}

index_next: embeddings_next

embeddings_next:
    RUST_LOG=info op run --no-masking --env-file=local.env -- cargo run --bin fetch_openai_embeddings --release -- --model-dir {{ model_dir }}
    gzip -9v  --force {{ model_dir }}/embeddings.json

bring_up_to_date: fetch_schedules import_schedules index_next
    cargo nextest run -p shared --test integration_tests
    RUST_LOG=info op run --env-file=local.env -- cargo run --bin add_data_post --release -- --model-dir {{ model_dir }} --blog-content-dir {{ blog_content_dir }}

webapp:
    RUST_LOG=debug op run --env-file=local.env -- cargo run --bin fly --release -- --model-dir {{ model_dir }} --blog-content-dir {{ blog_content_dir }} --current-year {{ current_year }} --selectable-years "{{ years }}"

test_webapp:
    cargo nextest run --release -p webapp --test server

# Capture, from OpenAI, the embedding that answers the searches in the web app's tests. It reads the key from 1Password.
capture_search_embedding:
    mkdir -p ./webapp/tests/fixtures
    RUST_LOG=info op run --env-file=local.env -- cargo run --bin capture_query_embedding --release -- --query gnome --output ./webapp/tests/fixtures/embedding_of_gnome.json

deploy_staging: deploy_staging_secrets deploy_staging_app test_staging

deploy_staging_secrets:
    fly secrets deploy --config fly.staging.toml

deploy_staging_app:
    fly deploy --config fly.staging.toml

test_staging:
    TEST_BASE_URL=https://fosdem2024-staging.fly.dev cargo nextest run --release -p webapp --profile end-to-end

deploy_prod: deploy_prod_secrets deploy_prod_app test_prod

deploy_prod_secrets:
    fly secrets deploy --config fly.prod.toml

deploy_prod_app:
    fly deploy --config fly.prod.toml

test_prod:
    TEST_BASE_URL=https://fosdem.houseofmoran.io cargo nextest run --release -p webapp --profile end-to-end
