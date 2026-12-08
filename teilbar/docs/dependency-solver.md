# Dependency Solver

Extension packs do not load in the order they happen to appear on disk. That would make the same set of packs behave differently depending on installation history, which is the most common source of confusing errors in extension systems.

The solver turns every pack's declarations into one deterministic target table before any extension is called.

## Declarations

A pack describes what it needs and what it contributes:

| Declaration | Meaning |
| --- | --- |
| `requires(EP)` | This pack needs the point to be satisfied. |
| `defines(EP)` | This pack owns the point. |
| `adds(EP, factory)` | Contribute one implementation to the point. |
| `clears(EP)` | Remove every implementation contributed by other packs. |
| `replaces(EP, factory)` | Shorthand for `clears(EP)` followed by `adds(EP, factory)`. |

Additions are ordered first by pack name, then by the order of the `adds` calls inside that pack. No separate insertion position is needed.

## Algorithm

```mermaid
flowchart TD
    A[Collect all packs] --> B[Sort packs by name]
    B --> C[Collect declarations from every pack]
    C --> D{Two packs define the same point?}
    D -- yes --> E[Error: double define]
    D -- no --> F{Two packs clear the same point?}
    F -- yes --> G[Error: ambiguous clear]
    F -- no --> H[Apply clears and replacements]
    H --> I[Apply adds in pack order and call order]
    I --> J{Every requirement satisfied?}
    J -- no --> K[Error: unsatisfied requirement]
    J -- yes --> L{Point count within bounds?}
    L -- no --> M[Error: cardinality mismatch]
    L -- yes --> N[Publish target table]
```

Sorting by pack name happens before anything else. From that point on, the result depends only on the set of installed packs, not on discovery order or install order. Within a pack, the order of `adds` calls decides the order of that pack's contributions.

## Error table

| Error | Cause | Resolution |
| --- | --- | --- |
| Double define | Two packs declare the same point. | Only one pack may own a point. Remove one `defines` call. |
| Ambiguous clear | Two packs call `clears` on the same point. | Use a single `replaces` on the pack that should own the point. |
| Unsatisfied requirement | A `requires` point has no usable implementation after the other rules are applied. | Install a pack that defines or adds to that point. |
| Cardinality mismatch | The final implementation count is outside the point's `count` range. | Change the range or remove a contribution. |

All of these are detected before the runtime publishes routes. A pack that causes one of them cannot load, and the error names the point involved.

## Why clears needs an explicit rule

`clears` changes the meaning of other packs' contributions. If two packs both clear a point, there is no principled way to decide which one should win without reintroducing load-order dependence. The solver rejects that case instead of picking a winner.

`replaces` is intentionally a shorthand: one pack clears the point and supplies the new implementation. That makes the ownership of the replacement visible in a single declaration.
