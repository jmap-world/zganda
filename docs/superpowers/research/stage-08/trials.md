# Trials of stage 8

Each trial tests a choice of the design against a measurement before the work that depends on it
goes on. A trial that contradicts the design stops the work.

## The counts, kept in the message's statement group

**The question.** Does keeping the counts of a mailbox's messages (`mailbox_count`, written by the
statements that write or delete a message) slow the load of a million messages by more than a
tenth?

- **Machine:** Mac17,7, Apple M5 Max, macOS 26.7.3, APFS, mains power. The load averages were 5
  to 10 when the loads began, from other sessions on the host.
- **Build:** the release profile, SQLite 3.55.0.
- **Command:** `mise exec -- just fixture-db 1000000 <new directory> --json`, three loads each of
  the commit before the counts (`bc2ce1b`, in a worktree) and of the branch with them,
  alternating: base, branch, base, branch, base, branch. Each load went into a new directory,
  removed after it.

| Load | Assign | Commit | Rest | Wall | Database octets |
| --- | --- | --- | --- | --- | --- |
| base 1 | 5.555 s | 12.796 s | 5.398 s | 23.749 s | 1,204,510,720 |
| branch 1 | 5.538 s | 13.865 s | 5.376 s | 24.779 s | 1,204,518,912 |
| base 2 | 5.636 s | 12.827 s | 5.478 s | 23.941 s | 1,204,510,720 |
| branch 2 | 5.549 s | 13.896 s | 5.388 s | 24.832 s | 1,204,518,912 |
| base 3 | 5.538 s | 12.886 s | 5.416 s | 23.840 s | 1,204,510,720 |
| branch 3 | 5.459 s | 13.796 s | 5.354 s | 24.609 s | 1,204,518,912 |

| Median | Base | Branch | Ratio |
| --- | --- | --- | --- |
| Assign | 5.555 s | 5.538 s | 0.997 |
| Commit | 12.827 s | 13.865 s | 1.081 |
| Rest | 5.416 s | 5.376 s | 0.993 |
| Wall | 23.840 s | 24.779 s | 1.039 |

**The result.** The load of a million messages takes 3.9 % longer with the counts, and the commit,
which is where they are written, 8.1 %: under the tenth the design allows. The counts add 8,192
octets to the file.

## The views loop, under every order of its threads

**The question.** Does the views thread's loop (an aligned snapshot taken inside the slot's lock,
no request or publication while an item is kept, no snapshot open while it waits for a sink, a
close that ends a wait) hold under the orders of its threads, with the real writer loop and slot
beside it, before lists are built on it?

- **Machine:** Mac17,7, Apple M5 Max, macOS 26.7.3. The unit-test build, in which `crate::sync`
  is `shuttle` 0.9.11.
- **What ran:** the loop over a model of the store, as `views::thread::tests`: a snapshot is a
  copy of a model that the fake writer changes under a lock together with the log of change
  sets; the audit in the loop's probe checks, at every bringing up to date, that the changes
  taken are the model's commits after the commit the views were true at, up to the snapshot's.
  Twenty-one tests of the loop, each at 1,000 random schedules, except the five that make a
  hundred commits or requests or more (250), the one that makes a commit name 8,193 identifiers
  (40), and the alignment test, which runs 250 random schedules and 250 of `shuttle`'s PCT
  scheduler with depth 3.
- **Result:** every schedule passes. No deadlock, no failed schedule and no order that the loop's
  shape could not cure; the design holds as written.

Two findings about the tests, not the design:

- Random schedules seldom reach the order in which the writer publishes two commits while the
  views thread waits for the first. With the commit after the awaited one merged into the wrong
  value, the alignment test passed in half of ten runs at 1,000 random schedules; under the PCT
  scheduler it failed ten of ten. The test runs both.
- A test that must see a commit that wakes nobody cannot ask to settle after the commit: the
  request's own wake ends the wait that the missing wake should have left unended. It asks first.
  With the wake removed, the test reports the deadlock in ten of ten runs.

A sink that never has room makes the thread yield in a loop, which `shuttle` sees as a thread that
can always run. A defect that leaves such a wait unended is therefore reported as `exceeded
max_steps bound 1000000`, not as a deadlock.
