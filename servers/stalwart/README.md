# Stalwart's set-up

Stalwart keeps its whole configuration in its data store. `config.json` names only the store; the
rest is written by `stalwart-cli apply` from two plans, in Stalwart's own plan format (one JSON
operation per line). JSON has no comments, and Stalwart rejects an unknown property such as
`"//"`, so the reasons for the plans' settings are kept here.

`tools/servers/stalwart.ts` runs the plans. A new store starts in recovery mode, where only the
management listener on port 8080 runs and a recovery administrator can sign in;
`build/servers/stalwart/recovery.env` sets that mode while it exists. The script fills the
placeholders of `plan.ndjson` (`"{{alice-password}}"` and the others) with the test certificate and
the passwords of `build/servers/stalwart/passwords.json`, applies it, deletes `recovery.env` and
starts the server again normally. It then applies `after-start.ndjson` as the plan's administrator
and starts the server once more.

## `plan.ndjson`

| Operation                                     | Why                                                                                                                                                                                                                                                                                      |
| --------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Domain `example.test`                         | The accounts' domain. Certificates, DKIM and DNS are managed by hand, so Stalwart asks nothing of the network for them.                                                                                                                                                                  |
| Certificate destroy, then create              | Stalwart cannot match a certificate for an upsert, so the plan removes any certificate and writes the test one. The plan does not set `SystemSettings.defaultCertificateId`: a certificate it names cannot be destroyed, and Stalwart serves its only certificate on every TLS listener. |
| Accounts `admin`, `alice`, `bob`              | The administrator signs in for the second plan; alice and bob are the seeded accounts.                                                                                                                                                                                                   |
| Seven network listeners                       | Plain HTTP on 8080 for management and health, HTTPS on 443, IMAP on 993 (TLS) and 143 (STARTTLS), submission on 465 (TLS) and 587 (STARTTLS), ManageSieve on 4190 (STARTTLS).                                                                                                            |
| MTA route `sink` and the outbound strategy    | Mail for a domain Stalwart does not serve is relayed to the `sink` service (Mailpit) on port 1025; local mail is delivered locally. No test message can leave the machine.                                                                                                               |
| HTTP, security and IMAP limits removed        | The checks and the seed sign in many times from one address in a short time; Stalwart's rate limits and ban rules would refuse them.                                                                                                                                                     |
| JMAP upload count and quota raised            | The seed uploads every message before importing them.                                                                                                                                                                                                                                    |
| Application `Stalwart Web Interface` disabled | Stalwart downloads its web interface when it starts. The download needs the network and, for the pinned release, fails: the current web interface needs a newer server. The tests use no web interface.                                                                                  |
| System settings                               | The default hostname matches the test certificate, and the default domain is `example.test`.                                                                                                                                                                                             |

## `after-start.ndjson`

These objects exist only after the first normal start, so they cannot be changed in recovery mode.

| Operation                                  | Why                                                                                                                                                                                            |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Tracer reconciled to one stdout tracer     | The default tracer writes to a file inside the container. Logging to stdout lets `compose logs` show the server's log, from which the script reads the release.                                |
| The two default inbound throttles disabled | They limit messages per sender and per address, which the submission check and repeated runs would reach.                                                                                      |
| ASN and geolocation data disabled          | Stalwart downloads address-to-network tables from GitHub when it starts. The tests need no such lookup. The first normal start writes the default, so that one start still tries the download. |

## OAuth

Stalwart is an OAuth 2 and OpenID Connect authorization server as it starts, and the plans set
nothing for it. Its issuer is `https://stalwart.example.test`, from the default hostname, and its
discovery documents are at `/.well-known/oauth-authorization-server` and
`/.well-known/openid-configuration` on the HTTPS listener (and on 8080). Checked against the
pinned release:

- **Registration.** `POST /auth/register` registers a public client (`"token_endpoint_auth_method":
  "none"`) with its redirect URIs and its `scope`; a request for a scope the registration does not
  name is refused with `invalid_scope`.
- **Authorization code with PKCE.** Only `S256` is accepted: `plain` is refused with
  `invalid_request`. A redirect URI on another host is refused; one on the loopback address with
  another port is accepted, as RFC 8252 §7.3 asks for a native client. Every answer, errors
  included, carries `state` and `iss`.
- **Signing in without a browser.** `/login` is a page served by the server itself, not the
  disabled web interface; it posts to `/api/auth`. A test does what it does: `GET
  /api/auth/client?<authorization query>`, then `POST /api/auth` with `{"type": "authCode",
  "accountName": "alice@example.test", "accountSecret": <password>, "query": <authorization
  query>}`, which answers `consentRequired` with a `token`, then `{"type": "authConsent", "token",
  "query", "consent": true}`, which answers `authenticated` with the redirect `location` holding
  the code.
- **Tokens.** `POST /auth/token` with the code and verifier gives a bearer access token for an
  hour, a refresh token with `offline_access`, and an ID token signed with ES256. A wrong verifier
  is refused with `invalid_grant` and does not use up the code. The refresh grant works.
- **Using the token.** JMAP takes it as `Authorization: Bearer`; IMAP takes it through
  `AUTHENTICATE OAUTHBEARER` and `XOAUTH2`.

A test of a token that expires mid-session needs a lifetime shorter than the hour above; which
Stalwart setting holds it was not checked. navikt's mock-oauth2-server, which scripts lifetimes,
was judged and not adopted (`docs/DEPENDENCIES.md`).
