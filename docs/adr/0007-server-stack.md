# The server runs on tokio, axum and sqlx

`superfik-server` serves clients over WebSocket with axum on tokio and
stores with sqlx: Postgres when self-hosted, SQLite when embedded in the
desktop, one query layer for both. The app's backend stays thread-based
(crossbeam workers); only the network edge and storage are async. We
rejected an ORM (SeaORM) for its extra abstraction over a small schema, and
a thread-only server for scaling poorly with many open connections.
