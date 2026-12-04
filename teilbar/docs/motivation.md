# Motivation

Most applications have their shape decided on the first day. You open a project and see a window with a header, a sidebar, a main area, and a status line. That is what the program is. When somebody wants a different sidebar, you add an option. When they want a panel of their own, you add a plugin API. After a while the application is mostly hooks around the original shape, and the hooks are harder to change than the code they were meant to extend.

I think there is a better way to start.

A collection of extensions working together in an ordered way can produce any application imaginable. Nothing has to be the core. The window, the header, the file format, the tool somebody added last week — each of them is an extension, fitted into a place the host chose and arranged so the pieces make sense together. You decide the order and the contracts. The extensions decide what happens inside them.

That changes who gets to build. A user can replace one part without waiting for a release or forking the repository. Someone outside your team can add a feature by writing code against a small trait, not by learning your whole application. If several applications agree on the same contracts, one extension works in all of them. The ecosystem gathers around those contracts instead of scattering into a private plugin API per program. There is less to write and less to keep in sync. An application becomes harder to replace, because it can grow without being torn apart and rebuilt.

That is the idea behind Teilbar.

## The Ecosystem

Rust is not the problem. Traits describe boundaries cleanly, the compiler checks both sides, and Cargo makes code easy to share. What is missing is the ecosystem around extension-based applications. There is no widely used set of crates that says how a host declares a slot, how an extension describes what it contributes, how it gets packaged, or how it is loaded. Every team ends up inventing those pieces again.

The obvious answer is a dynamic library, but that carries a cost. Rust has no stable ABI, so a host and a plugin have to agree on much more than a function signature. People fall back to C-shaped exports, and then the Rust types they wanted to share are gone. A version mismatch becomes a failure at load time. A dylib also lives in the host's address space: it can hold a pointer into host memory, corrupt state, or bring the whole process down. Sometimes that is acceptable. Often it is not.

A browser gives you even less to work with. There are no dylibs, no `dlopen`, and no shared address space. WASM modules do not link to each other the way native libraries do. Web Workers and shared memory exist, but the coordination code starts to dominate the application.

The UI is where the gap becomes most visible. egui works well inside a single WASM module. What does not work is handing the host's `egui::Context` to a guest and letting the guest draw into it. Fonts, textures, painter state, and input all live on the host side. And if every extension draws raw widgets with its own spacing and styling, the result stops feeling like one application. It feels like several applications glued together.

So the boundary has to be smaller than a UI toolkit: values in, values out, with the host doing the painting and the runtime doing the connecting. That is the gap Teilbar fills.
