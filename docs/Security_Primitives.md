# Security primitives

The building blocks zganda's security rests on: how a secret is held, where randomness comes
from, and which cryptography the program carries. What the program accepts and refuses with them
is policy, and is not written here.

## Rules

1. **A credential is a `secrecy::SecretString`,** erased from memory when dropped. Its content is
   exposed only at the place that uses it.
2. **Any other private value is a `Private<T>`** ([Error handling](Error_Handling.md), rule 7): an
   address, a subject, a display name, a snippet of a body.
3. **One cryptography family.** TLS is `rustls` with its default provider, `aws-lc-rs`. Digests,
   HMAC, key derivation, constant-time comparison and random bytes come from `aws-lc-rs` too, so
   the binary holds one implementation of each primitive.
4. **Trust comes from the operating system,** through `rustls-platform-verifier`: a certificate
   authority the user or their organisation installed is honoured, and no list of roots ships
   inside the program to go stale.
5. **Cryptography lives in crates at the edge.** Pure code receives a digest or a nonce as a
   value.
6. **A nonce or an idempotency key is made from the operating system's randomness,** through the
   cryptography library, in a crate at the edge.
7. **A seeded generator is `rand_pcg`,** for tests and for the generator of synthetic mail. A test
   pins a known output, so that a library update which changes the values is seen, and the
   fixtures are then regenerated on purpose. `rand`'s `StdRng` and `SmallRng` are never used for
   this: they may differ between machines and versions.

## Not used

`ring`, RustCrypto's digests and `blake3`: each would be a second implementation of what the
binary already has. A bundled root list (`webpki-roots`). `native-tls` and OpenSSL: a different
stack on each platform. A redacting derive (`veil`): a field left unmarked would print.
