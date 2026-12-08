# Dependency Solver

Extension packs do not load in the order they happen to appear on disk. That would make the same set of packs behave differently depending on installation history, which is the most common source of confusing errors in extension systems.

The solver turns every pack's declarations into one deterministic target table before any extension is called. It works in two passes: first it resolves `defines` and `requires`, and only when that pass succeeds does it check the remaining errors and build the target lists.

A pass never stops at the first problem. It walks every pack, collects every violation it finds, and reports them together. That way a developer fixing a broken set of packs can see all the problems in one run.

## Declarations

A pack describes what it needs and what it contributes:

| Declaration | Meaning |
| --- | --- |
| `requires(EP)` | This pack needs the point to be available. |
| `defines(EP)` | This pack owns the point. |
| `adds(EP, factory)` | Contribute one implementation to the point. |
| `clears(EP)` | Remove every implementation contributed by other packs. |
| `replaces(EP, factory)` | Shorthand for `clears(EP)` followed by `adds(EP, factory)`. |

Additions are ordered first by pack name, then by the order of the `adds` calls inside that pack. No separate insertion position is needed.

## Algorithm

```mermaid
flowchart TD
    A[Collect all packs] --> B[Sort packs by name]
    B --> C[Pass 1: scan every pack for defines and requires]
    C --> D[Accumulate every double define and unsatisfied requirement]
    D --> E{Any errors collected?}
    E -- yes --> F[Report all pass 1 errors together]
    E -- no --> G[Pass 2: scan every pack for contributions]
    G --> H[Apply clears and replacements]
    H --> I[Apply adds in pack order and call order]
    I --> J[Accumulate every ambiguous clear and cardinality mismatch]
    J --> K{Any errors collected?}
    K -- yes --> L[Report all pass 2 errors together]
    K -- no --> M[Publish target table]
```

The first pass decides which points exist and whether every requirement can be met. It records all double defines and all missing requirements before deciding whether the pass succeeded. Errors from pass 1 prevent pass 2 from running, because contributions cannot be interpreted when the point table itself is invalid.

The second pass checks the remaining structural errors while building the target lists. It also accumulates everything it finds instead of returning early. Sorting by pack name happens before both passes, so the result depends only on the set of installed packs, not on discovery or install order. Within a pack, the order of `adds` calls decides the order of that pack's contributions.

## Error table

| Error | Pass | Cause | Resolution |
| --- | --- | --- | --- |
| Double define | 1 | Two packs declare the same point. | Only one pack may own a point. Remove the extra `defines` call. |
| Unsatisfied requirement | 1 | A `requires` point is not defined by the host or any pack. | Install a pack that defines the point, or remove the requirement. |
| Ambiguous clear | 2 | Two packs call `clears` on the same point. | Use a single `replaces` on the pack that should own the point. |
| Cardinality mismatch | 2 | The final implementation count is outside the point's `count` range. | Change the range or remove a contribution. |

Every error found in a pass is reported, not just the first one. A pack that causes any of them cannot load, and each error names the point involved.

## Why clears needs an explicit rule

`clears` changes the meaning of other packs' contributions. If two packs both clear a point, there is no principled way to decide which one should win without reintroducing load-order dependence. The solver rejects that case instead of picking a winner.

`replaces` is intentionally a shorthand: one pack clears the point and supplies the new implementation. That makes the ownership of the replacement visible in a single declaration.
