# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri

## The text shown on the main window's button, from the number of presses.

{.push raises: [].}

func buttonLabel*(presses: Natural): string =
  ## "Press me" before the first press, then the running count with the
  ## noun in the singular for exactly one press.
  case presses
  of 0:
    "Press me"
  of 1:
    "Pressed 1 time"
  else:
    "Pressed " & $presses & " times"
