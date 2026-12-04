# Introduction

I started Teilbar because I was tired of writing the same shell again and again.

Every application seems to begin the same way. You need a window, a header, a place to put the main content, a status line at the bottom. Then someone asks whether they can add their own item to the sidebar. Then someone else wants to replace the status line entirely. Suddenly you are not writing an application anymore; you are writing a plugin system, and the plugin system has swallowed the application.

Teilbar is my attempt to keep that part small.

It gives you two things:

- a runtime that connects independent pieces to slots you define;
- a way for those pieces to build the parts of the screen they own.

It does not give you an application. There is no document model, no command palette, no project format, no idea of a "track" or a "note". I did not want to guess what your application is. You bring the domain; Teilbar brings the plumbing that lets other people extend it.

Here is the shape of a typical application:

```text
your code          teilbar                    other people's code
─────────          ───────                    ───────────────────

contracts   ──▶   points  ──▶  calls  ──▶   implementations
   │                                             │
   └───────────── trait ─────────────────────────┘
```

You write a trait. You put a point in your app. Someone writes an implementation. Teilbar connects the two and gets out of the way.

You do not need to understand bitcode, task scheduling, ABI exports, or the generated code to follow this book. I wrote those parts so that you would not have to think about them. When you do want to look under the hood, the [technical reference](technical/core_concepts.md) is waiting at the end.

I assume you know Rust — traits, async functions, and `Arc` are enough. If you know those, you can build a composable application with what follows.

So let's start with why I made the choices I did.
