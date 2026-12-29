# Direct in-process calls

Teilbar extensions call each other directly and synchronously. The runtime
catalog owns shared implementations, `cx.extension(Point)` returns a borrowed
reference to the trait implementation, and calling a method invokes it in the
same process and on the same thread, with no serialization round trip, task
scheduling, or global call tracing.

This is a deliberate trade-off. Earlier Teilbar versions also supported
WebAssembly and native dynamic-library extensions behind an RPC-style async
boundary. That boundary had to serialize every request and response, suspend the
caller while the host scheduled the callee, and prevented passing borrowed
references across the boundary. In particular, a trait method could not take a
host-owned `&mut egui::Ui` or return a borrowed `&mut State`:

- A WebAssembly module has its own linear memory and address space. It can call
  imported host functions, but it cannot hold or dereference a Rust reference to
  a value in the host's memory.
- A native dynamic library can receive pointers, but Rust has no stable ABI.
  Sharing `Vec`, `String`, `Arc`, trait objects, or generic Rust types requires
  identical compiler and library build settings plus a shared allocator.
- Even in one address space, handing out mutable references across an async
  boundary cannot be checked by Rust: the future can outlive the borrow, and
  reentrant calls could create two live mutable references at once.
- Browser WebAssembly modules do not share address space merely because they
  run in the same engine. Each module has private memory, tables, and globals,
  so ordinary Rust references still cannot cross between host and guest.

Trying to support those cases forced a wire protocol into every extension call,
made the API asynchronous and awkward, and added overhead to every interaction.
Teilbar now chooses the direct in-process model so that contracts are ordinary
Rust traits: synchronous methods, plain arguments and return values, mutable
references, and framework types such as `egui::Ui` can be passed directly.

Cross-process or WebAssembly execution could be reconsidered later as a
separate transport tier, but it cannot expose the same direct-reference API
without a generated proxy/facade and explicit marshalling. It is intentionally
not part of the current runtime.
