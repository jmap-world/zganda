# Domain type design rules

## 1. Mindset

1. Treat types as the primary design artifact. Design the domain types and their public surface before writing any logic.
2. Make illegal states unrepresentable. If a value can be constructed, it must be valid.
3. Write total functions. Every function returns a value for every input its type accepts; if it cannot, narrow the input type or widen the return type.
4. Keep domain logic pure. The same inputs always give the same outputs, with no observable side effects.
5. Apply the principle of least power. Each function asks for the weakest access, the fewest capabilities, and the fewest trait bounds that let it do its job.
6. Optimise for the reader and the reviewer. A signature should tell the reader what a function can and cannot do.
7. Prefer boring, explicit code over clever abstraction. Use the simplest type feature that enforces the invariant, and stop there.

## 2. Module layout

9. Give each domain concept its own module. That module owns the type, its constructors, accessors, conversions, and trait implementations.
10. Write the public interface first and keep it minimal. Everything is private unless there is a reason to expose it.
11. Structure the application as a pure functional core inside a thin effectful shell. The shell parses inputs, calls the core, and executes the results.
12. Keep the domain crate free of transport, storage, runtime, and framework dependencies. Dependencies point inwards towards the domain.

## 3. Purity and effects

13. Rust does not track effects in types, so purity is a convention. 
14. Domain functions do not perform I/O, read clocks, generate randomness, read environment variables, or log. 
15. Do not use global mutable state, lazily initialised globals, or thread-locals in domain code.
16. Keep domain functions synchronous. Async is an effect and belongs in the shell.
17. When domain logic must cause effects, return them as data: a value describing the commands or events to carry out
18. Where the core must call out during a computation, pass a narrow capability trait for that one need. Never pass a general context object that can do everything.
19. Do not put interior mutability or shared mutable state, including locks, atomics, and reference-counted cells inside domain types. 
20. Treat domain values as immutable data. Prefer methods that take a value and return a new one; use in-place mutation only through exclusive access and only when it re-establishes all invariants.
21. Domain values are fully evaluated data. Do not store closures, unevaluated iterators, or deferred computations in domain types.

## 4. Abstract types by default

22. Hide the representation of every type that carries an invariant. Fields are private; reads go through accessors.
23. Expose fields publicly only when the type is plain data with no invariant between or within its fields.
24. Never implement `Deref` or `DerefMut` to the underlying representation.
25. Never hand out mutable access to internals that could break an invariant.
26. Seal traits that outsiders must not implement. On stable Rust the seal is a convention: the trait has a supertrait in a `#[doc(hidden)] pub mod __private`, which other crates can name and must not implement. The module is public because a private supertrait of a public trait trips the `unnameable_types` lint, which is on, and `just suppressions` refuses every suppression attribute, so `#[expect(unnameable_types)]` is not open. The seal becomes one the compiler enforces once `impl(crate) trait` (RFC 3323) is stable.

## 5. Primitives and newtypes

27. Do not let bare primitives cross a domain boundary. Every identifier, quantity, price, percentage, duration, and name gets its own type.
28. Give two values distinct types if swapping them would be a bug, even when their representation is identical.
29. Make newtypes zero-cost by giving single-field wrappers a transparent representation.
30. Implement only the operations that are meaningful for the concept. 
31. Encode units, currencies, and validation status in the type. Use a zero-sized marker parameter when many types share one representation.
32. Choose phantom markers so they do not accidentally change ownership, variance, or thread-safety of the type.
33. Never use floating point for money or for anything compared for equality. Use fixed-point or integer minor units with explicit rounding rules.
34. Use checked or explicitly saturating/wrapping arithmetic. Avoid `as` casts; use fallible conversions.

## 6. Construction and validation

35. Parse, don't validate. A constructor takes untrusted input and returns either a valid domain value or an error; the returned type is the proof of validity.
36. Use fallible conversions whenever construction can fail. Reserve `From` for conversions that are total and lossless.
37. Provide exactly one construction path that enforces the invariant, and route every other path through it, including deserialisation.
38. When validating input with several independent fields, accumulate all errors and return them together. Fail on the first error only when later checks depend on earlier ones.
39. Do not implement `Default` unless the domain has a real neutral value.
40. Name panicking variants so the panic is obvious, and restrict them to tests and compile-time-known inputs.
41. Replace long or ambiguous parameter lists with a parameter struct or builder.

## 7. Modelling alternatives and state

42. Use an enum whenever a value is one of several cases. Put data that exists only in one case inside that variant.
43. Do not use booleans for domain choices. Use a two-variant enum with meaningful names.
44. Do not use `Option` when absence has more than one meaning, and do not throw away the reason for a failure by collapsing a `Result` into an `Option`.
45. Never model state as a struct with a status field plus optional fields valid only for some statuses. Use one variant per state.
46. Model lifecycles as explicit state machines, with transitions as pure functions from one state to the next.
47. Use ownership to enforce protocol. A transition consumes the old state, so stale states cannot be reused.
48. Use typestate when the state is known at compile time and the protocol is small. Use an enum when the state is determined at runtime or must be stored.
49. Use an uninhabited type to express that a case cannot occur, instead of an unreachable branch.
50. Do not derive `Clone` or `Copy` on types that represent unique things: tokens, handles, one-shot permissions.
51. Use non-empty and bounded collection types when the domain requires them.

## 8. Totality and exhaustiveness

52. Domain code does not panic. No `unwrap`, `expect`, unchecked indexing, unchecked slicing, or overflowing arithmetic.
53. A panic means a bug in the program, never a bad input or an environmental failure.
54. Match exhaustively on domain enums. Do not use wildcard arms; a new variant should break the build at every site that needs a decision.
55. Do not mark internal enums `#[non_exhaustive]`. 
56. Destructure structs fully where every field matters, so that adding a field forces a review.
57. Avoid unbounded recursion and unbounded loops over untrusted input. Bound them by type or by an explicit limit.

## 9. Traits, laws, and abstraction

58. Every trait implementation must obey the trait's laws. If a type cannot satisfy them, do not implement the trait.
59. Derive `Eq`, `Ord`, and `Hash` deliberately, per type, and only when the derived meaning is the domain meaning.
60. Keep `Eq`, `Ord`, and `Hash` consistent with one another and with the canonical form of the value. Normalise at construction, not at comparison.
61. A type has one implementation of a trait. When the domain needs an alternative behaviour, such as a second ordering or a different way of combining, use a wrapper newtype or a named function.
62. When values of a type can be combined, define the combining operation explicitly and make it associative, with an identity where one exists. 
63. Define a trait only when there are several implementations or a real law-governed abstraction. Do not use traits as namespaces or to hide a single implementation.
64. Keep generic signatures as unconstrained as they can be. Fewer bounds mean fewer things the implementation can do, which is information for the reader.
65. Do not use runtime type inspection or downcasting in the domain. It breaks the guarantees a generic signature gives.
66. Use associated types to tie related types together, such as a request to its response, instead of leaving the pairing to convention.
67. Do not emulate higher-kinded abstractions, monad stacks, or effect systems. Use the concrete combinators on `Option`, `Result`, and iterators.
68. Use ordered collections wherever iteration order can reach output, logs, or serialisation.

## 10. Errors

69. Errors are values. Every fallible operation returns `Result`.
70. Give each module its own error enum, with variants that name domain failures a caller could act on.
71. Do not use strings or catch-all error types in the domain. Opaque errors are acceptable only in the shell.
72. Carry enough context in an error to diagnose it from a log line alone.
73. Distinguish in the type between retryable, permanent, and caller-fault errors.
74. Mark results and important return values `#[must_use]`.
75. Do not put fallible or domain-significant steps in `Drop`. Use an explicit consuming method, and keep `Drop` as a safety net for releasing resources.

## 11. Serialisation and stability

76. Keep wire and storage types separate from domain types.
77. Version every wire type explicitly. Once a version has shipped, never edit it; add a new version with an explicit conversion.
78. Do not derive deserialisation on a type that has invariants. Deserialise into the wire type, then convert through the validating constructor.
79. Decide explicitly how unknown fields and unknown enum variants are handled at each boundary, with rollout order and rollback in mind.
80. Give every value type with a natural text form a stable, human-readable one that round-trips, alongside `Debug`. Composite types (entities, commands, change sets, diffs, view definitions) have `Debug` only.

## 12. Operability

81. Implement `Debug` on every type, with no exceptions.
82. Redact secrets and personal data in `Debug` and `Display` at the type level.
83. Parse configuration into fully validated domain types at startup and fail fast, reporting every configuration error at once.
84. Represent timeouts, limits, retry budgets, queue capacities, and sizes as typed, bounded values.
85. Give operations that must be safe to retry an explicit idempotency key type.
86. Make resource use predictable. Domain types have known, bounded size wherever the domain allows it.

## 13. Testing

87. Test laws and invariants with property-based tests: round-trips, trait laws and state-machine transitions.
88. Build test generators through the real constructors, so that tests cannot create values production code cannot.
89. Lock every wire and text format with fixed-output snapshot tests.
90. Test core types without mocks, runtimes, or network. If a domain test needs any of those, the boundary is in the wrong place.
