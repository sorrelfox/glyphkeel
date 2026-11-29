# Git licence files

`COPYING`, `reftable/LICENSE` and `sha1dc/LICENSE.txt` are copied unchanged
from the licence files of git 2.56.0 as the freedesktop SDK 26.08 installs
them (`/usr/share/licenses/freedesktop-sdk/git/`); they are git's own files of
the same names (`https://git.kernel.org/pub/scm/git/git.git`). `COPYING` is
the GPL version 2 with the project's note that only that version applies; the
other two are the licences of the reftable library (BSD-3-Clause) and of the
SHA-1 collision detection (MIT), both compiled into the `git` program.

No git code is kept here. The Flatpak copies the `git` program from its SDK
into the app, as a separate program that Glyphkeel runs, so `cargo xtask
notices` puts these files in `THIRD-PARTY-NOTICES.txt` and the Flatpak
installs `COPYING` next to Glyphkeel's licence. Replace them when the
Flatpak's runtime moves to a newer git.
