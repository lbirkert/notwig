# Caching

Extensions can cache expensive derived values in their own extension instance
and invalidate them with typed messages.

```rust,ignore
#[derive(Message, Hash)]
pub enum CommandMessage {
    Update(&'static str),
}

let value = cx
    .cache(
        async || cx.extension(CommandKey("save")).descriptor().await,
        |_| cx.on(CommandMessage::Update("save")),
    )
    .await;
```

`cx.cache` takes two closures:

1. `compute` runs when no value is cached or the cached value was invalidated.
2. `invalidate` runs on every cache call with the current value. Return `true`
   to discard the value and recompute it.

On the first call the value is computed and stored. On later calls the
invalidation closure runs. If it returns `false`, the cached value is returned
without running `compute`. If it returns `true`, `compute` runs and replaces the
cached value.

## Messages

`cx.send(Message::...)` publishes a typed message to the current runtime.
`cx.on(Message::...)` returns `true` when that exact message value was sent
since the previous call at the same source location. Message identity includes
the concrete type, the enum variant, and all fields, so
`CommandMessage::Update("save")` does not invalidate a cache subscribed to
`CommandMessage::Update("render")`.

The first `cx.on` call for a source location establishes a baseline and returns
`false`; messages sent before that baseline do not invalidate the cache.

Messages are process-local and shared by all extensions in one runtime. Cache
storage belongs to each extension instance, so rebuilding an extension starts
with empty caches.
