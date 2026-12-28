# Increasing Demands on Software

The demands placed on modern software have changed considerably over the past few years. Users expect applications to offer an increasingly broad range of features, integrate with their existing workflows, and accommodate highly individual requirements. At the same time, applications have become increasingly easy to replace. When a competing product offers a better feature set or fits a particular workflow more closely, users have fewer reasons to stay.

For application developers, this creates a difficult trade-off. Feature quality and feature quantity both require development time, but the resources available to a team are finite. Every additional feature introduces implementation, maintenance, and testing costs. Small development teams in particular struggle to keep up with growing feature demands without compromising the quality of the software they already maintain.

The *Everything Is An Extension* paradigm addresses this problem by making users responsible for extending the functionality of their applications. Instead of implementing every conceivable feature, developers provide a well-designed application foundation and a set of contracts through which additional functionality can be integrated. Users can then assemble collections of extensions that match their individual requirements.

This allows development teams to concentrate their resources on the quality, stability, and capabilities of the application foundation, while the extension ecosystem takes responsibility for much of the variation in functionality demanded by individual users. It also makes applications less vulnerable to replacement: users can adapt their existing software to new requirements without having to migrate to another product whenever a particular feature is missing.

An important consequence is that extensions can become reusable across applications. When different applications implement the same extension contracts, developers can distribute functionality without maintaining separate integrations for every host. Over time, this creates a shared ecosystem in which improvements, integrations, and entirely new features can benefit multiple applications.

# The Rust Ecosystem Lacks Cross Platform Extension Support

Extension-based applications are commonly built using languages and runtimes with established support for dynamically loading and executing code. JavaScript and Python are prominent examples. Their runtime environments provide mechanisms for importing modules dynamically, and established application ecosystems such as Visual Studio Code demonstrate how extensive functionality can be distributed through independently developed extensions. [See: VS Code Extension API](https://code.visualstudio.com/api)

Rust provides many of the language-level features needed to implement this architecture. Traits allow developers to define explicit contracts, and Cargo provides an established distribution and dependency management system. However, there is no broadly adopted, cross-platform ecosystem that provides a common foundation for building extension-based Rust applications.

One difficulty is the runtime loading of independently compiled Rust code. Rust does not guarantee a stable ABI, meaning that Rust types and trait objects cannot safely be exchanged between independently compiled dynamic libraries without additional compatibility guarantees. Existing approaches therefore commonly rely on C-compatible interfaces or specialized ABI-stability frameworks. Both introduce additional constraints on how extensions are implemented and distributed.

WebAssembly introduces further complications. Browsers do not provide the native dynamic library loading mechanisms available on desktop operating systems. WebAssembly modules have separate memories and execution environments by default, so extensions cannot simply share Rust objects or link against one another as ordinary native libraries.

Browser execution also imposes restrictions on concurrency. Although WebAssembly threads and shared memory are supported in suitable environments, their use depends on browser capabilities, deployment requirements, and explicit synchronization. Web Workers execute in separate contexts and communicate through message passing. An extension architecture that assumes shared memory or unrestricted thread creation therefore cannot be transferred directly to the browser.

These differences make it difficult to establish a single extension interface that works consistently across native and browser environments without sacrificing performance or introducing substantial platform-specific infrastructure.

# Existing UI Frameworks Are Not Composeable

User interfaces introduce another significant challenge. Most Rust UI libraries are designed around a single application that owns the UI framework, its rendering context, and the associated state. They generally do not provide a standard mechanism for composing interfaces from independently loaded components running across execution boundaries.

This becomes particularly apparent with immediate-mode frameworks such as egui.

An egui application operates through an `egui::Context`, which manages the state required to process input and produce rendering output. This includes resources such as fonts, textures, input state, and painter information. Within a single application, individual components can access this context and contribute their UI during each frame.

However, this model does not translate directly across WebAssembly module boundaries. A guest module cannot simply receive the host's Rust `egui::Context` and use it as though it were part of the same application. The underlying types, memory ownership, and execution contexts are not shared in the required way.

A communication mechanism would therefore be necessary to transport UI contributions across the boundary. Simply forwarding raw widget calls would also leave each extension responsible for its own presentation decisions, making it difficult for the host to maintain consistent styling, layout, and interaction behavior.

The host needs to retain control over rendering while allowing extensions to contribute meaningful UI elements. This requires an interface that operates independently of the underlying UI framework and can represent contributions as data rather than relying on shared framework state.

Teilbar addresses these challenges by providing a common extension infrastructure based on explicit Rust contracts. The current runtime intentionally runs all extensions in process and calls them directly, so traits can use ordinary synchronous methods, mutable references, and host UI types; see [Direct In-Process Calls](in-process.md) for the trade-off.
