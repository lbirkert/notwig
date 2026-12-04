# Introduction

Teilbar is a small framework for building applications out of independent
pieces called **extensions**. It provides two things:

- a runtime that discovers, loads, and connects extensions;
- a UI model that lets extensions build the parts of the screen they own.

Teilbar deliberately provides **no application**. It has no document model, no
commands, no project format, and no built-in windows. You decide what your
application does, which parts are extendable, and how those parts fit together.

This book is about the happy path. It will teach you to:

- describe the extendable parts of your app as small Rust traits;
- implement those traits in plain Rust;
- compose the results into one working application;
- ship those pieces as installable extension packs.

You do not need to understand the wire protocol, task scheduling, or generated
code to follow along. Teilbar hides that machinery behind two small attributes.
When you do need the details, the [technical reference](technical/core_concepts.md)
is there.

Before you start, you should be comfortable with Rust — traits, async
functions, and `Arc` are enough.

## How this book is organized

- **Learning the Basics** introduces the ideas and walks through a small
  application.
- **Building an Application** shows how to implement contracts, draw UI, and
  compose pieces.
- **Extension Packs** covers packaging and installation.
- **Technical Reference** collects the design details for readers who want to
  look under the hood.
