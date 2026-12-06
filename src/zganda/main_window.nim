# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri

## The application's one window: a plain widget holding a single button
## whose label counts the presses. The only module that touches Qt widgets.

{.push raises: [].}

import seaqt/[qwidget, qboxlayout, qpushbutton, qabstractbutton]
import ./button_label

type MainWindow* = ref object
  ## The window and its button. Qt owns the button and layout through the
  ## widget tree; Nim owns the top-level widget.
  widget: QWidget
  layout: QVBoxLayout
  button: QPushButton
  presses: Natural

proc onClicked(w: MainWindow) =
  ## Counts the press and relabels the button.
  inc w.presses
  w.button.setText(buttonLabel(w.presses))

proc newMainWindow*(): MainWindow =
  ## Builds the window, not yet shown. The handler is connected to
  ## `clicked`, so a keyboard activation counts once, like a mouse click.
  let w = MainWindow(widget: QWidget.create())
  w.widget.setWindowTitle("zganda")
  w.layout = QVBoxLayout.create(w.widget)
  # The widget now owns the layout; Nim must not delete it as well.
  w.layout.owned = false
  w.button = QPushButton.create(buttonLabel(0))
  w.layout.addWidget(w.button)
  # Adding to the layout reparents the button under the widget.
  w.button.owned = false
  w.button.onClicked(
    proc() =
      w.onClicked()
  )
  w

proc show*(w: MainWindow) =
  ## Shows the window.
  w.widget.show()

proc close*(w: MainWindow) =
  ## Closes the window; with no other window open, the event loop ends.
  discard w.widget.close()

proc press*(w: MainWindow) =
  ## Activates the button as a click would, emitting `clicked`.
  w.button.click()

proc buttonText*(w: MainWindow): string =
  ## The button's current label.
  w.button.text()

proc windowTitle*(w: MainWindow): string =
  ## The window's title.
  w.widget.windowTitle()

func pressCount*(w: MainWindow): Natural =
  ## How many times the button has been activated.
  w.presses
