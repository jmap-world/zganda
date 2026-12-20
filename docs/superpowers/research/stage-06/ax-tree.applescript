-- SPDX-License-Identifier: MPL-2.0
-- SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Lists the accessible tree macOS gives assistive technology for the front window of a running
-- process, through System Events: one line per element, indented by depth, with its role, its
-- subrole, its title or description, and its value when it has one.
--
-- Usage: osascript ax-tree.applescript <process name> [depth]
-- The terminal that runs it needs Accessibility permission in System Settings.

on run argv
	set processName to item 1 of argv
	set maxDepth to 12
	if (count of argv) > 1 then set maxDepth to (item 2 of argv) as integer
	tell application "System Events"
		tell process processName
			set out to my walk(window 1, 0, maxDepth)
		end tell
	end tell
	return out
end run

on describe(element)
	tell application "System Events"
		set roleText to ""
		set subroleText to ""
		set nameText to ""
		set descText to ""
		set valueText to ""
		try
			set roleText to role of element
		end try
		try
			set subroleText to subrole of element
		end try
		try
			set nameText to title of element
		end try
		try
			set descText to description of element
		end try
		try
			set valueText to (value of element) as text
		end try
	end tell
	if subroleText is missing value then set subroleText to ""
	if nameText is missing value then set nameText to ""
	if descText is missing value then set descText to ""
	return roleText & " " & subroleText & " title=\"" & nameText & "\" description=\"" & descText & "\" value=\"" & valueText & "\""
end describe

on walk(element, depth, maxDepth)
	set indent to ""
	repeat depth times
		set indent to indent & "  "
	end repeat
	set out to indent & my describe(element) & linefeed
	if depth < maxDepth then
		set children to {}
		try
			tell application "System Events" to set children to UI elements of element
		end try
		repeat with child in children
			-- An element can go between listing and reading, or refuse to be read; it is skipped.
			try
				set out to out & my walk(child, depth + 1, maxDepth)
			end try
		end repeat
	end if
	return out
end walk
