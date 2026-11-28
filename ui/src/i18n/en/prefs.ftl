# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## Preferences: language, notifications and shortcuts

preferences-page-language = Language
preferences-language-group = Language
preferences-language = Language of the interface
preferences-language-about = Applies at once. More languages come with translations.
preferences-language-system = System ({ $language })
preferences-language-pseudo = Pseudo-locale (for testing)
preferences-formats = Dates and numbers
preferences-formats-about = Written as the system's locale { $locale } writes them.

preferences-notifications-group = Notifications

preferences-page-shortcuts = Keyboard shortcuts
preferences-shortcuts-search = Search shortcuts
preferences-shortcuts-none = No shortcut matches.
preferences-shortcuts-later = Changing the keys of a shortcut comes in a later version.

## Preferences: Calendar feeds. A feed is an .ics file that calendar
## programs (GNOME Calendar, Thunderbird, Evolution) subscribe to.

preferences-page-calendar = Calendar feeds
calendar-feeds-title = Calendar feeds
calendar-feeds-about = A feed writes the dates of the tasks a query finds to an .ics file, and keeps it up to date while the app runs. Add the file to your calendar program as a calendar on this computer. No server or network is involved.
calendar-feeds-encrypted = This workspace is encrypted, but feed files are not. A feed shows task titles only if you allow it; otherwise use "Hide titles".
calendar-feeds-none = No calendar feeds yet.
calendar-feed-new = New calendar feed
calendar-feed-new-about = Choose the tasks with a query, such as is:open has:due or project:TM.
calendar-feed-edit = Edit
calendar-feed-edit-named = Edit { $name }
calendar-feed-edit-title = Edit calendar feed
calendar-feed-delete = Delete
calendar-feed-delete-named = Delete { $name }
calendar-feed-deleted = Calendar feed deleted: { $name }
calendar-feed-saved = Calendar feed saved. Its file is written.
calendar-feed-copy-path = Copy file path
calendar-feed-path-copied = File path copied
calendar-feed-open-folder = Open folder
calendar-feed-status-off = Off: the file is not kept up to date.
calendar-feed-status-held = Held back: the workspace is encrypted and titles are not allowed.
calendar-feed-status-error = Not written: { $error }
calendar-feed-status-written = Written { $at }
calendar-feed-status-waiting = Not written yet
calendar-feed-field-name = Name
calendar-feed-query = Query
calendar-feed-query-about = Only tasks with a date take part.
calendar-feed-holds = Options
calendar-feed-option-spans = Start to due date as one event
calendar-feed-option-milestones = All open milestones
calendar-feed-option-versions = Version dates
calendar-feed-option-sprints = Sprints
calendar-feed-option-alarms = Alarms from my reminders
calendar-feed-option-hide-titles = Hide titles
calendar-feed-closed-days = Keep closed tasks
calendar-feed-closed-days-about = Days a closed task stays in the feed; 0 leaves closed tasks out.
calendar-feed-days = { $count ->
        [one] day
       *[other] days
    }
calendar-feed-folder = Folder
calendar-feed-folder-about = Where the .ics file is written.
calendar-feed-folder-default = Use default
calendar-feed-enabled = Keep the file up to date
calendar-feed-plaintext-row = Titles in plain text
calendar-feed-plaintext-about = Anyone who can read the folder can read the titles in the file.
calendar-feed-plaintext-allow = Allow titles in a file that is not encrypted
calendar-feed-cancel = Cancel
calendar-feed-save = Save
calendar-feed-save-in-folder = Save in folder…
calendar-setup-title = Adding a feed to a calendar program
calendar-setup-gnome = GNOME Calendar
calendar-setup-gnome-steps = Calendar settings, Add Calendar, From a file or URL: give the file path as a file:// address. GNOME Calendar reads the file again when it changes.
calendar-setup-thunderbird = Thunderbird
calendar-setup-thunderbird-steps = New Calendar, On the Network, iCalendar (ICS): give the file path as a file:// address, then set how often it refreshes.
calendar-setup-evolution = Evolution
calendar-setup-evolution-steps = New, Calendar, Type On the Web: give the file path as a file:// address, then set how often it refreshes.

## Preferences: About. The licence's name, "GNU General Public License", is
## kept in English where no official translation of the licence exists.

preferences-page-about = About
about-group = About Glyphkeel
about-version = Version
about-licence = Licence
about-licence-about = Glyphkeel is free software under the GNU General Public License, version 3 or later: you may share and change it under its terms. It comes with no warranty.
about-show-licence = Show licence
about-licence-title = GNU General Public License
about-source = Source code
about-source-about = The complete source code of this version, under the same licence.
about-source-open = Open in browser
about-source-failed = The address could not be opened.
about-notices = Third-party notices
about-notices-about = The software by others that Glyphkeel contains, with its licences.
about-show-notices = Show notices
about-back = Back
about-loading = Loading…
# $file is a file name, such as THIRD-PARTY-NOTICES.txt.
about-text-elsewhere = Shown in the desktop app. The file { $file } is also part of Glyphkeel's source code.
# $years is the years of the copyright, such as 2026.
about-copyright = Copyright © { $years } Glyphkeel contributors

## Preferences: the estimate hint, a personal choice

preferences-estimates = Estimates
preferences-estimate-hint = Show how estimates usually turn out
preferences-estimate-hint-about = In the task panel, beside the estimate: how the time logged on closed tasks of the same type compared with their estimates. Only for you, on this computer.
