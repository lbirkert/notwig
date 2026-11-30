# AAX support research

## Verdict

AAX Native hosting is **technically possible but not a good fit for
notwig-rack right now**. It is not a small adapter like CLAP/VST3/AU:

- It requires Avid's C++ AAX SDK and a C++ shim; there is no pure-Rust path.
- The SDK is dual-licensed GPLv3 or commercial. GPLv3 would cover the
  combined host; the commercial agreement is Avid-negotiated and NDA-bound.
- Retail AAX plugins are PACE-wrapped/signed and are built for Avid's AAE
  host. There is no public, supported non-Avid host contract, and plugins can
  hide or reject themselves when the host is not recognized.
- macOS and Windows only; Avid ships no Linux SDK.
- The host surface is much larger than the other formats: ACF object model,
  description/collection, controller, effect parameters, algorithm context and
  ports, transport, host services, view container, automation, page tables.

Recommendation: **defer AAX**. Continue with VST3/AU/CLAP/ARA. AAX-only
plugins are rare, and most vendors also ship VST3/AU builds.

## What the SDK actually provides

The AAX SDK includes the host-side interfaces as well as the plug-in-side
ones. `AAX_ACFInterface` explicitly says interfaces "may be implemented by
either the AAX plug-in or the host", and names host-provided interfaces such
as `AAX_IController`, `AAX_ICollection`, `AAX_IViewContainer`, and transport
services.

Relevant host-side types in the SDK:

- `AAX_ICollection`, `AAX_ICollection::HostDefinition`, host version checks
- `AAX_IController` (sample rate, stems, latency, transport, automation)
- `AAX_IComponentDescriptor` / `AAX_IEffectDescriptor`
- `AAX_IHostServices` / `AAX_IACFHostServices`
- `AAX_ITransport` / `AAX_IACFTransport`
- `AAX_IAutomationDelegate`
- `AAX_IViewContainer` / `AAX_IEffectGUI`
- `AAX_IACFEffectParameters`, `AAX_IACFHostProcessor`

The SDK does **not** ship a complete reusable host/AAE implementation or a
host example. Avid's guide states that Pro Tools' AAE implements the host-side
AAX interfaces. Host-support tables enumerate Pro Tools, Media Composer, and
VENUE, not third-party hosts.

There are prototypes that load an AAX bundle with a synthetic host and run
describe/initialize/parameters/render/state checks (for example the `ravet`
AAX checker). That proves loading and processing are technically possible for
compatible/unsigned bundles; it is not evidence that arbitrary retail AAX
plugins work correctly or are contractually allowed in a non-Avid host.

## Hard blockers for notwig-rack

### 1. C++ ABI and SDK build dependency

AAX is built on ACF, Avid's COM-like C++ layer. The plug-in/host boundary is a
set of C++ virtual interfaces. Hosting it from Rust needs either:

- a C++ shim compiled against the AAX SDK, exposing a C ABI to Rust, or
- a hand-maintained pure-Rust model of ACF/vtable layout for each interface
  version.

The first is realistic; the second is fragile. Either way, `notwig-rack`
would stop being a no-SDK/pure-Rust workspace for this format. The shim needs
`AAX_SDK_PATH`, a C++17 compiler, and CMake/Xcode/Visual Studio.

### 2. Licensing

The SDK headers say:

- commercial Avid AAX SDK License Agreement, or
- GPLv3.

GPLv3 is a poor fit for Notwig's MPL-2.0 codebase: a GPLv3-linked AAX host
would make the combined distributed work GPLv3. The commercial route needs an
Avid developer agreement; the full terms are not public, and AAX work is
commonly NDA-bound. The SDK itself is not redistributable, so it cannot be
vendored like `ara2-bridge` or `vst3`.

### 3. PACE signing and retail plugins

- Pro Tools retail only loads AAX plugins signed with PACE Eden tooling.
- Pro Tools Developer loads unsigned plugins, but needs an Avid-provided
  developer iLok license.
- PACE signing tools require Avid approval and a physical iLok (or paid cloud
  signing).

For a *host*, this creates an awkward test matrix: unsigned self-built
plugins can be loaded, but retail third-party plugins were signed and built
for Pro Tools. Plugins can inspect the host during Describe and return an
empty description if they do not recognize it. The AAX validation docs even
show an "Unknown target host for the plug-in" failure. There is no guarantee
that a Notwig host would be accepted by arbitrary AAX plugins, and testing
retail plugins may require Avid/PACE arrangements.

### 4. Host-side feature scope

A minimally useful AAX Native host would need:

- bundle scanning in the Avid plug-in directories
- ACF registration/factory calls and version negotiation
- `AAX_ICollection` / descriptor implementation
- controller, sample rate, stem format, transport, automation delegate
- algorithm context/ports, audio buffers, MIDI nodes, sidechain fields
- effect parameters, state chunks, latency notifications
- view container/editor hosting
- AudioSuite/offline is a separate processing model
- AAX DSP is hardware/platform-specific and out of scope

This is substantially larger than the existing VST3/AU/CLAP wrappers, and the
data-model/algorithm split does not map cleanly onto `PluginCore`.

### 5. Platforms

macOS and Windows only. There is no Linux AAX SDK, so every AAX CI target must
be Apple/Windows and cannot be exercised in the current Linux development
environment.

## ARA on AAX

ARA supports AAX as a companion API, but the AAX SDK's ARA integration is an
optional part of the AAX SDK and inherits every blocker above. If AAX is ever
added, ARA-on-AAX can be considered afterward; it is not a shortcut around the
AAX host restrictions.

## Reverse-engineered or alternative AAX SDK?

No credible reverse-engineered AAX host/SDK was found. The landscape is:

- **Official SDK mirror, not reverse engineering:** `audiosdk/aax` is a public
  copy/fork of Avid's SDK under the Avid dual license. It is the same C++ SDK,
  not an independent reimplementation.
- **Synthetic host prototypes:** `ravet`'s `ravet_aax_check` loads a built AAX
  bundle, supplies a synthetic controller/transport/collection, and exercises
  describe, parameters, render, state, MIDI, and editor paths. It is a test
  harness built against the official SDK, not a general third-party host or a
  replacement SDK, and it does not establish support for arbitrary retail
  plugins.
- **SDK-free Rust plugin bridges are plugin-side only:** `truce-aax` exports a
  C ABI from Rust and has a prebuilt AAX template binary (built with the AAX
  SDK) `dlopen` it. The Rust source has no SDK dependency, but the shipped
  plugin still uses the SDK/template and still needs PACE signing. `mkapk-aax`
  and `openplugin` take similar "external SDK + C++ shim" approaches.
- **No pure-Rust AAX host:** unlike VST3 (`vst3`), CLAP (`clap-sys`), or ARA
  (`ara2-bridge`), there is no maintained Rust crate that models ACF and the
  host interfaces independently of Avid's headers.

A clean-room host-side AAX reimplementation might be technically possible, but
it would have to reproduce ACF/AAX versioned interfaces and host services, and
it would run straight into the same plugin assumptions, PACE-wrapped retail
binaries, and Avid licensing/NDA issues. Reverse engineering beyond
interoperability, or circumventing PACE signing/wrapping, can violate the SDK
agreement and anti-circumvention law. This is not a practical or advisable
route for notwig-rack.

## If pursued later

Suggested phases, gated on a legal/developer-account decision:

0. **Legal and accounts:** obtain the AAX SDK, decide GPLv3 vs commercial,
   obtain Pro Tools Developer and PACE signing access.
1. **Shim + scan/load:** C++ shim crate, `.aaxplugin` discovery, ACF exports,
   describe-only metadata.
2. **Native processing:** controller, parameters, state, latency, algorithm
   context, stereo/stem audio.
3. **Editor and extras:** view container, automation, MIDI nodes, sidechain.
4. **Retail matrix:** signed third-party plugins in Pro Tools and in Notwig,
   with explicit Avid guidance on non-Pro Tools hosting.

## Sources

- Avid AAX SDK landing page: <https://developer.avid.com/aax/>
- AAX SDK public mirror (Avid dual-license headers):
  <https://github.com/audiosdk/aax>
- ACF host/plug-in interface model:
  <https://raw.githubusercontent.com/audiosdk/aax/main/Documentation/Doxygen/dox/AAX_ACFInterface.doxygen>
- Host support table:
  <https://raw.githubusercontent.com/audiosdk/aax/main/Documentation/Doxygen/dox/AAX_HostSupport.doxygen>
- Pro Tools guide (AAE is the host; signing requirements):
  <https://learn-cdn.avid.com/AAX_SDK_2p1p1/Documentation/Doxygen/output/html/a00274.html>
- Pro Tools describe validation, "Unknown target host":
  <https://raw.githubusercontent.com/audiosdk/aax/main/Documentation/Doxygen/dox/AAX_CommonInterface_Describe.doxygen>
- Example synthetic AAX host/checker prototype:
  <https://github.com/mo0kid/ravet/blob/main/docs/aax.md>
- PACE AAX signing overview:
  <https://paceap.com/getting-started-with-aax-code-signing-for-pro-tools-plugins>
