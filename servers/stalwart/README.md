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
