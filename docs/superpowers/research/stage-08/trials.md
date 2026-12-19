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
