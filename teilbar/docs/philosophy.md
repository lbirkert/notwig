# Philosophy

I have a bias: I don't like frameworks that decide what my application is.

Most of them are helpful in the beginning. They give you a window, a menu bar, a document abstraction, and a way to draw widgets. But the moment your application grows past the shape the framework had in mind, the helpful parts become walls. You end up fighting the framework instead of writing your program.

Teilbar tries to be the opposite. It does one job: it connects an implementation to a slot you declared. That's all.

There is no privileged "core" object in Teilbar. Your shell is not special. The header is not special. A contribution from someone who downloaded your pack last week is not special. All of them meet in the same way: through a trait and a point.

That choice has a few consequences I like.

First, the contracts are small. An extension only needs to know the trait it implements. It never imports your application state, your database types, or your window struct. If it could, the boundary would disappear, and with it the reason to have extensions at all.

Second, we can write plain Rust. I was tired of DSLs and attributes that turned a function into something else entirely. In Teilbar you write `impl Greeter for Hello` with an `async fn` inside. The attribute I do ask you to write generates plumbing; it does not invent a new language.

Third, the UI stays honest. An extension never receives a pointer to the host window. It receives a `UiBuilder`, which is an owned description of what it wants to draw. The host places those descriptions into one scene and paints them. I like this because it means an extension cannot paint over another extension by accident. It can only describe its own little corner.

```text
extension A ─┐
extension B ─┼──▶ UiBuilder trees ──▶ host paints one scene
extension C ─┘
```

I also decided that Teilbar should not own state. No document, no undo stack, no settings model. You keep those where they belong — in your application. If Teilbar owned them, every application would have to agree with me about what a document is, and I don't want that job.

Anyway, that is why Teilbar looks the way it does. The rest of this book is just what it feels like to work with.
