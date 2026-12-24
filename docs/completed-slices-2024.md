# Completed Slices: FOSDEM 2024

## similar events from embeddings

Fetched the Pentabarf schedule, stored an OpenAI embedding of each event's title and abstract in a
remote Supabase database, and found similar events by vector distance.

## open queries from a command line

A local CLI embedded a free-text query through OpenAI and found the related events in the remote
database. `dotenvy` replaced the unmaintained `dotenv`.

## a minimal search website

Moved querying into a shared library, and served it from a shuttle.rs service with limits on input
size. A page with a form took an open query and listed the matching events, each linking to its
page on the FOSDEM site.

## hosting on fly.io instead of shuttle.rs

Split the web app's core, its `Router`, from the shell that hosts it, and ran it on fly.io with
its own secrets. Both hosts ran side by side for a day before shuttle.rs and its code were removed,
which also freed axum and the other libraries to move to their latest versions. A local Docker
build was dropped, since it took hours on an M1.

## related events, and times

Each search result showed its five most related events, found in under a second for twenty
results. A D3 visualisation drew every related pair, coloured by the time of day of each event,
and each event showed its start time and duration.

## a design system

Adopted Bulma, and added icons.

## general release

Moved to the domain https://fosdem.houseofmoran.io, with its own certificate and Plausible setup.
Added example queries that the main site cannot answer, named "connections" consistently, and
logged what people search for.

## now and next

Showed the talks of the current hour and those starting in the next. "Now" is clamped to the
earliest or latest hour of the weekend.

## richer content, and no external database

Added rooms and tracks to each event, then re-fetched the embeddings and related events. Events now
load into memory from files, behind a `Queryable` trait, with nalgebra computing vector distances,
so the Supabase database was removed.

## links into Sojourner

Each event linked to its page in Sojourner, and related events linked to now-and-next rather than
to the FOSDEM site, so they could be bookmarked there.

## slide content in the embeddings

Ran Apache Tika on fly.io, fetched every event's slides, and added the text extracted from them to
the input of each embedding.

## events and embeddings as JSON

Events and embeddings moved from CSV to JSON files read through serde. This let an event hold every
slide URL and its list of presenters, whose names now show on each event and feed its embedding.
Also cleared the clippy lints, and brought the README up to date.

## video search

A CLI downloads each event's video, extracts its audio with ffmpeg, and transcribes it with Whisper
into WebVTT captions. The caption text joined the input of each embedding, and a new page shows a
video with its captions.

## latency in Asian regions

Searches from Asian regions took over a second, against under 750 ms elsewhere. OpenTelemetry now
sends traces to Honeycomb, tagged with environment and region, and falls back to console logging if
it cannot start. Moving every machine to Los Angeles made latency worse, so one machine per region
stayed. Finding related events now runs serially, which is simpler and no slower. Latency then fell
below a second everywhere, for no reason the traces showed.
