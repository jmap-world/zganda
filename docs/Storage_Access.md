# Storage access

How zganda reaches its database. `ARCHITECTURE.md` §8 gives the store's design; this says which
library carries it and who may call it.

## Rules

1. **SQLite is reached through `rusqlite`.** The stage that builds the store chooses its features
   and how the schema is migrated.
2. **The store is synchronous.** It names no async runtime. One thread owns the write
   connection; readers have their own connections.
3. **All SQL lives in `zganda-store`.** No other crate names `rusqlite`.
4. **The engine calls the store from the blocking pool,** never from an async worker
   ([Async and concurrency](Async_And_Concurrency.md), rule 11). A call that has started
   finishes; when its caller was cancelled, only the reply is dropped, so no transaction is left
   half applied.

## Not used

`sqlx`: it is built for a store that is asynchronous throughout, and would put the runtime
inside the store. `diesel` and query builders: the schema is fixed and the SQL is written out.
Async wrappers around `rusqlite`: the writer thread already is one.
