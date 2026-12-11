# Call Tracing

Teilbar can record the extension calls made during a frame. This is useful for
debug overlays, performance investigations, and understanding which extension
invoked which other extension.

The runtime owns one shared trace:

```rust
let trace = runtime.call_trace();
```

`Runtime::call_trace`, `WebRuntime::call_trace`, and
`ExtensionContext::call_trace` all return the same `Arc<ExtensionCallTrace>`.
When a context has a trace, its transport is wrapped so every extension call is
recorded automatically. Nested calls are linked to their parent, so a call made
while another extension call is still polling appears as its child.

```rust
let trace = cx.call_trace();
if let Some(trace) = &trace {
    for entry in trace.entries() {
        println!(
            "{:indent$}{} {} ({} us)",
            "",
            entry.method,
            entry.target,
            entry.duration_us.unwrap_or_default(),
            indent = entry.depth * 2,
        );
    }
}
```

`ExtensionCallEntry` contains:

- `id`: unique id within the current frame.
- `parent`: the id of the enclosing call, if any.
- `depth`: nesting depth, starting at zero.
- `method`: the extension method that was invoked.
- `target`: the invocation target.
- `duration_us`: elapsed microseconds, or `None` while the call is still active.

Call `trace.begin_frame()` once the frame has consumed the trace. This clears
the entries and resets ids for the next frame.
