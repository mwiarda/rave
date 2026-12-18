# Changelog

Rave's releases. Versions follow [SemVer](https://semver.org/); before 1.0 a minor
version may change configuration or behaviour. Details of each change are in
[docs/changes.md](docs/changes.md).

## [Unreleased]

### Added

- **Text snippets in chat**, as in Slack: **+** → *Text snippet* (or Ctrl/⌘+Shift+Enter) writes a title, a type and text in a monospace field, sent as a text file with the message. Text files in a chat (a Slack snippet, a log, code, up to 256 kB) show in place with line numbers, *Show all*, wrap, copy and download, instead of only a file card. Your own snippets can be edited (sent anew, the old one deleted), and **View as** picks the language a snippet is shown in. See [Chat](docs/chat.md).
- **Save a chat message as a note**: *Save as note* and *Add to note…* in a message's ⋮ menu, with who wrote it, where and when, a link back, its formatting as Markdown, a snippet as a code block and a file as the note's attachment. See [Notes](docs/notes.md).
- **Syntax colours for code** in Notes (code blocks of a known language, while editing and reading; the saved text is unchanged), chat snippets (by the file's extension) and chat code blocks that name their language (```` ```rust ````, which Rave now sends as Matrix's `language-rust` class). About 35 common languages, loaded only when code is shown; plain text, logs and Mermaid stay plain. See [Notes](docs/notes.md) and [Chat](docs/chat.md).
- **A warning in the mail list when a connected account's sign-in fails.** When Rave can no longer sign in to a connected account (a Google or Microsoft sign-in that was revoked or expired, or a changed password), fetching stops until it is fixed; that only showed on the account's card in Settings. The mail list now shows a bar that names the account, with *Fix sign-in* opening its card ([#145](https://github.com/henrikekblad/rave/issues/145)). It also warns when an account has not been fetched for over 6 hours for another reason (the server unreachable, a certificate), when fetched mail could not be delivered here (a full mailbox, a message too large; dismissable), and when the connection to your own mailbox has failed for over 5 minutes. See [Other accounts](docs/other-accounts.md#how-fetching-works).
- **Single sign-on with OpenID Connect, including mailbox sign-in.** Administrators can configure Google, Microsoft and other OpenID Connect providers under Administration → Single sign-on (with optional per-provider trust for administrator two-step, off by default). Signed-in users link an existing account from Settings → Security → Sign-in after re-authentication; linking never creates an account and shows which identity was connected. Linked users sign in from the login page with **Continue with …**; sign-in never creates an account. Re-confirming with the provider forces a fresh login and checks `auth_time`. With the bundled Dovecot, IMAP/SMTP/ManageSieve use XOAUTH2 mailbox tokens minted by Rave and introspected at its internal listener (shared secret, rate-limited per user, not public); disabling a provider, unlinking, deleting it or signing out ends the sessions/tokens, and XOAUTH2 is only offered while a provider is enabled. A provider outage is retryable and does not treat the mailbox password as wrong. Existing external IMAP servers keep their own mailbox credentials. See [docs/sso.md](docs/sso.md).

### Changed

- **Notes in the demo.** The public demo has an example notebook (a project tree, a launch plan with a table and a Mermaid diagram, recipes, templates and a journal of day notes) that visitors can write in and arrange; uploading attachments, emptying the trash and Trilium imports stay off. `DEMO_MODE` no longer turns Notes off.
- **Security updates.** Updated the bundled libraries and the optional Caddy image to patched versions, including mail sending, TLS, OpenID Connect sign-in, the rich-text editor and HTTP/2. Nothing changes in the settings.

## [0.20.0] – 2026-12-17

**Highlights.** Notes: a notebook for each user, inspired by Trilium, next to Mail, Files and Tasks. A tree of Markdown notes with clones, tabs, a jump box (Ctrl/⌘+J), a slash menu, tables, code blocks and Mermaid diagrams drawn in place, day notes beside the calendar, templates, revisions, backlinks, pictures and files from Files and Immich, *Save as note* from mail, MCP tools for agents, and an import of your Trilium export. The inbox shows each mail's account as a coloured dot when it mixes several accounts, compact rows are easier to scan, and signatures go in right in replies and plain-text mail.

### Added

- **Notes.** A notebook for each user, inspired by Trilium, as its own view next to Mail, Files and Tasks: a tree of Markdown notes at any depth (drag to move, or *Move to…*), where one note can sit in several places (clones) with a prefix in each; a reading view that shows checklists, pictures and Mermaid diagrams and follows links between notes, and notes that open ready to edit, as in Trilium: the title in place, a toolbar with text styles, colours, highlights, *Remove colour*, tables with merged and header cells, lists, quotes, code blocks with a language and Mermaid diagrams drawn in place, links that open with Ctrl+click, Find in note, Print, a path bar with the note's places and when it was made and changed, and Delete with Undo; it saves as you type, writes back exactly what it shows, and never saves a note just because it was opened; when the note changed elsewhere meanwhile it keeps your text as a revision and offers the newer version or a copy; a note the editor cannot show exactly opens as Markdown text so nothing is lost. Open notes are tabs above the note, as in Trilium: a click replaces the tab you are in (not a pinned one), Ctrl/⌘+click or a middle click opens a new tab, and each tab keeps its scroll and what you typed; pin, reorder by dragging, close others, to the right or all, and reopen the last closed (also Alt+W, Alt+←/→ and Alt+Shift+T); the tabs are remembered on the device. The tree and the side panel (calendar and details) are resized by dragging and remembered. Backlinks, the same tags as mail and Files, revisions to view, restore and pin, a trash with 30 days to restore, attachments counted in the Files quota, day notes with *Today* and a calendar, the day's calendar events beside a day note (with *Insert agenda*) and *Open day note* in the Calendar, search (also in the global search and the command palette), a Markdown zip export, and an import of a Trilium export zip with its progress in Settings → Notes that keeps clones, links, colours, attachments and labels (but not a code editor's theme colours from pasted code, also dropped when pasting into a note). Links in notes only go to the web, mail, other notes and attachments, and pictures from other sites are not loaded. On a phone the tree is in the ☰ drawer and Notes can be a tab. Agents get `notes.read` and `notes.write` (off until ticked on a token) and never see notes marked hidden from agents. Mermaid diagrams never load anything from another site or link away, and one in a saved mail stays code. Notes can have an emoji icon (shown in the tree, tabs, path bar and search; Trilium's common icons show as emoji), and any note can be a template (*Use as template*, as Trilium's `#template`): *New note ▾* and *New note from template* in the tree copy its text, icon, tags and the notes below it, and a template can be the one Today's new day notes are made from. A mail's ⋯ menu has *Save as note* (into an Inbox note) and *Add to note…*, with the mail's pictures and files and a link back to it that survives moves; a share from the phone can be saved to Notes; and the user export holds the notes as Markdown too. A jump box (Ctrl/⌘+J, as in Trilium) finds a note by part of its title at once and shows where each one is, the details show the note's outline (its headings, click to go there), and `/` in a note opens a slash menu of blocks to insert. Pictures can be inserted from Files or Immich and any file of My files with *Insert from Files*, as an attachment that shares the file's bytes (it outlives the file) or as a link to the live file, and attachments and linked files open in the app's viewer. Revisions skip empty notes, copies of the newest one and an agent's repeated writes but catch a save that takes a lot away, conflict revisions age out after 30 days, notes of 1–2 MB save, and a Trilium import stays within a memory and disk budget. On by default (`NOTES_ENABLED`); not in the demo. See [Notes](docs/notes.md).
- **A colour per account in the inbox.** Where the inbox mixes mail of several accounts, each row has a small coloured dot in its left margin that shows which account the mail came to, with the account's name in its tooltip. Every account gets a colour of its own automatically; pick another, or no dot, under *Colour in the inbox* on the account's card in Settings → Accounts (the Mailbox card has one for mail to your own addresses). *Settings → Reading → Account colours* turns the dots off. See [Accounts](docs/other-accounts.md#what-it-does) ([#85](https://github.com/henrikekblad/rave/issues/85)).

### Changed

- **X (Twitter) bridge updated to mautrix v0.2612.0**, with the other bridges (LinkedIn stays on v0.2611.0, Bluesky on v0.2510.0, their latest). The Docker stack's image and the LXC install's pinned binary (with its SHA-256) both move; `./rave-stack update` and `rave-admin update` bring it.
- **The mail list is easier to scan.** Compact rows show the subject, its tags and then the start of the message, so a row tells what it is about without opening it. Unread mail has its sender, subject and date in bold; read rows are shaded. The date column holds one short form per row (the time today, day and month this year, the date before), right-aligned, instead of switching between "11:52 PM" and "Dec 16 3:25 AM"; hover over it for the full date and time. In comfortable rows the star and unread dot move to the left beside the checkbox. Tags no longer add a line to a row. See [Mail](docs/mail.md#tags-and-the-archive).

### Fixed

- **Replies had no signature** when Rave picked the address to answer from (the one the mail came to): only new mail got one, the default address's. A reply now opens with the signature of the address it is answered from.
- **Signatures in plain-text mail** went in as HTML markup (`<div class="email-signature">…`) when you wrote in plain text, switched the From address or used the signature button. In plain text the signature is now text: `-- ` and its lines, replaced or removed as a whole, and a signature block again when you switch back to rich text.
- **The signature could be missing after you discarded a message.** The next message or reply opened without it: the editor ignored a body that changed while it was starting, which happens once its code is loaded. It now picks up that body when it is ready.
- **The Mail icon from another view** jumped to the oldest unread message, wherever it was (an old one in an imported archive, a new one each time). It now works like the Chat and Tasks icons: from another view it shows Mail as you left it, and only a further click while in Mail works through the unread mail ([#128](https://github.com/henrikekblad/rave/issues/128)).
- **Replying to a website form's mail** went back to yourself: a form that mails you from your own address with the visitor in Reply-To counted as a note to self. A message from you with no one else in To now replies to its Reply-To when that names someone other than you; replies to mail you sent to others are unchanged.
- **Hide reading pane with a message open** hid the list instead: the message took the whole width, and the button went with the list. Hiding the pane now closes the open message, so the list takes the width ([#129](https://github.com/henrikekblad/rave/issues/129)).
- **Export as mbox saved nothing in the Android app.** The export said it had started, but no file arrived in Downloads: the download link could be followed only once, and the app's WebView used it up before the app fetched the file. The link now works a few times within its minute, so the `.mbox` lands in Downloads with the usual notification, like attachments.
- **Exporting a selected conversation as mbox could save only one message.** With conversations on, *Export as mbox* on selected rows took only their messages in the open folder, so your replies in Sent (often the rest of the conversation) were left out. Each selected row now exports its whole conversation, as *Export conversation* in the reading pane does.
- **Replies are sent from the right account more often.** Reply picked the From address only from To and Cc and from the header Rave's own fetcher adds, so mail forwarded into the mailbox, sent to you in Bcc or through a list, or to a Gmail address written with dots, was answered from the default identity. It now also uses the account the inbox shows the message under, `Delivered-To` and `X-Original-To`, Gmail's dot-less addresses, and the account whose inbox (or folder) you are reading. MCP reply drafts pick the same way.
- **Unread & pinned** always shows Inbox, Sent and Trash, even with nothing unread. They are always pinned, so their menus no longer offer Unpin; Drafts and Spam can still be pinned or not ([#131](https://github.com/henrikekblad/rave/issues/131)).
- **Pinned folders** no longer have a pin beside the name, which looked like new mail. A pinned folder now shows a small pin in its folder icon instead; Inbox, Drafts, Sent, Spam and Trash keep their own icons ([#132](https://github.com/henrikekblad/rave/issues/132)).
- Selecting part of a formatted chat message no longer loses the selection when the Quote button appears, so the text can be copied as usual (the message's HTML was written again on every re-render). The same held for the quoted text under a reply in compose.

### Known issues

- **Notes are new**: back up before importing a big Trilium export, and report anything that looks wrong. A note the editor cannot show exactly opens as Markdown text.
- **WordCraft and GridCraft are temporary builds** from fork releases, as in 0.19.0, until the fixes are released upstream.
- **Dragging a file out** works in Chromium browsers only (Chrome, Edge, Brave), one file per drag, on Windows and macOS.
- **Android:** mail keeps a single notification ([#105](https://github.com/henrikekblad/rave/issues/105)).
- **Video thumbnails** need ffmpeg (the all-in-one image has it; the Docker stack's Rave image does not).

Thanks to @2xffwd (#127, #128, #129, #130, #135, #136, #139, #140, #141), @Slugger (#131, #132), @simtrax (#122) and everyone else who opened issues, and to the [Trilium](https://github.com/TriliumNext/Trilium) project, whose notes inspired ours.

## [0.19.0] – 2026-12-16

**Highlights.** Notifications show who wrote: the sender's picture, and a thumbnail for a photo or video in a chat, in browsers and in the Android app. The app (0.19.0, now called just *Rave*) gives chat notifications of their own, one conversation per room on a *Chat* channel, gone when the room is read on another device. Files can be shared with other users of the server and, when the administrator allows it, by public link; mounted on a computer or phone over WebDAV; and browsed next to your Immich photos. Pictures can be drawn on (pen, arrows, shapes, text and a blur that really removes what it covers), and pasted or picked from Files and Immich in mail and chat. Files also gets drag-out to the desktop (Chromium browsers), MCP tools that let AI agents read and organise your files (new permissions, off until you tick them on a token), `FILES_DIR` to keep file contents on another disk or a NAS share, and JPEG 2000 files and scanned PDF pages are read and previewed.

**Office previews without Gotenberg.** Word, Excel, PowerPoint, OpenDocument text and spreadsheet, and RTF files preview with ArtCraft's command-line tools in every install: the stack's `rave-office` converter, built into the all-in-one image, and the Debian/Proxmox LXC install. Spreadsheets take tens of milliseconds instead of LibreOffice's second. Only `.xls` and `.odp` still need Gotenberg.
- The all-in-one image's `:full` variant drops Tika and Gotenberg and is now the default image plus every chat bridge: **802 → 467 MB** compressed (1.9 → 1.2 GB unpacked).
- The default all-in-one image grows by **112 MB** compressed for the built-in Office previews.
- Upgrading `:full`: see [Upgrading from 0.18's `full`](deploy/aio/README.md#upgrading-from-018s-full) for the few formats that now need a Gotenberg or Tika beside it.

### Added

- **Immich photos in Files** ([#99](https://github.com/henrikekblad/rave/issues/99)). Connect your own Immich server in Settings → Accounts (its address and an API key; Rave needs only `asset.read` and `asset.view`, plus `asset.download` to save, attach and edit and `album.read` for albums) and its timeline and albums appear in Files under *From elsewhere → Immich*, with thumbnails, previews (HEIC too) and Immich's smart search in the Files search box. Photos can be downloaded, saved to Files, sent by mail or attached to the open draft, and picked in the composer's *Attach from Files* (new *Immich* tab). Quick edits save a copy in Files; Rave never changes anything in Immich. The key stays encrypted on the server and never reaches the browser; Settings tells you when Immich no longer accepts it or its address is no longer allowed. Servers on your network need `IMMICH_ALLOWED_PRIVATE_HOSTS`. Needs `FILES_ENABLED`; not in the demo. See [Files](docs/files.md#immich).
- **Chat: an open thread comes back with its chat.** Going to another chat and back opens the thread you had open there again (kept per chat in the browser, for the last 50 chats).
- **Chat: quote part of a message.** Select text inside one message and a *Quote* button (or `q`) starts a reply with the text quoted in the composer; in a thread it goes into the thread's composer. See [Chat](docs/chat.md).
- **Share files and folders** ([#118](https://github.com/henrikekblad/rave/issues/118)). *Share…* in a file's or folder's menu in Files shares it read-only with other users of the server, who find it under the new *Shared with me* (browse, download; your quota counts, nothing is copied), and makes **public links**: a page at `/s/<token>` where anyone with the link can see and download it without an account, with an expiry (7 days by default), an optional password (8 characters or more; ten wrong ones in a row lock the link for 15 minutes, then for an hour each time) and an optional download limit. Pictures are shown on the page, everything else is a download, and nothing in a shared file can run from Rave's address. *Shared by me* lists every link and share with its downloads and last access, to copy or remove. In the composer, *Attach from Files* can *Insert links* instead of attaching, also for files too large to attach. Sharing with users is on with Files (`FILES_SHARING=false` turns it off); public links are off until an administrator sets `FILES_PUBLIC_LINKS=true`, with `FILES_PUBLIC_LINK_MAX_DAYS` to cap their expiry; never in the demo, nor for users on another mail server. See [sharing](docs/files.md#sharing) and [how links are kept safe](docs/privacy-security.md#public-links-to-files).
- **Mount Files on your computer or phone (WebDAV)** ([#119](https://github.com/henrikekblad/rave/issues/119)). *My files* is at `https://<your Rave>/dav/files/` for Finder, Windows Explorer, GNOME Files, Dolphin, davfs2, rclone and phone file managers. Each device signs in with its own app password, made in Settings → Security → *Files on your computer* (shown once, after you enter your password again; listed with its last use, revoked there or by a password change, and expired after 90 days without use, set by `FILES_WEBDAV_IDLE_DAYS`); the account password never works there, so two-step verification holds, and repeated wrong passwords are refused for a while. Saving makes a new version (also when an app saves by moving a temporary file over the original), a save based on an older version is kept as a conflict version as in the web app, deleting moves to the trash, and the quota, upload limit and name rules apply. The scratch files apps write next to documents (`.DS_Store`, `._name`, `Thumbs.db`, `desktop.ini`, Office's `~$name`, LibreOffice's `.~lock.name#`, `*.swp`, and `*.tmp` made minutes ago) keep no versions and are deleted for good instead of filling the trash. Locks for Office and Finder are supported; a lock on a new name in a locked folder needs the folder's lock. Folder listings are bounded (at most 100 properties per request, large folders sent in parts). A reverse proxy must pass WebDAV's methods and headers and large bodies on `/dav/`. See [Files](docs/files.md#mount-on-your-computer-webdav) and [reverse proxies](docs/reverse-proxy.md#webdav-files-on-your-computer).
- **Excel 95 attachments are searchable without Tika.** Rave's own xls reader now also reads Excel 5/95 workbooks (BIFF5/7): sheet names, text, numbers and formula results, with the workbook's code page. Tika now only adds xlsb and Word 95 files.
- **Draw on pictures in Quick edit** ([#121](https://github.com/henrikekblad/rave/issues/121)). *Draw* marks a photo in the Files and mail-attachment previews before it is saved: pen, arrow, circle, rectangle, short text, and *Blur* boxes that pixelate personal details, in six colours and three sizes, with undo and redo, by mouse, pen or touch (keys: `D` opens it, `P`/`A`/`E`/`R`/`T`/`B` pick the tool, `[`/`]` the size; Esc drops the text being typed, then leaves Draw, asking before marks are thrown away, and does not close the preview). The marks stay editable until Save, which goes the same way as the other quick edits (a new version in Files, a copy for an attachment). Blur is done by the server on the picture's own pixels, so what it hides is not in the saved file; the file is written without its metadata as before. See [Files](docs/files.md).
- **Insert a picture from Files or Immich into a mail.** With Files on, the editor's *Insert image* opens a menu: *From your computer*, *From Files* and (with Immich connected) *From Immich*, to pick one or more pictures (HEIC and Photoshop files as their JPEG preview, Immich photos as Immich's ~1440 px preview), shrunk and inserted as inline images like one from the computer. See [Mail](docs/mail.md#reading-and-writing).
- **Send files from Files and Immich in chat.** With Files on, the chat composer's **+** also offers *From Files* (any file, one or more, sent as the file itself with the same limits as one from the computer) and, with Immich connected, *From Immich* (photos, sent as Immich's ~1440 px preview; videos not yet), into the open thread when sent from its composer. See [Chat](docs/chat.md#what-you-can-do).
- **Unread and pinned folders** ([#111](https://github.com/henrikekblad/rave/issues/111)). Filter the mail sidebar to folders with unread mail and folders you always want to see. Your choice follows you across browsers and the Android app. See [Mail](docs/mail.md#folder-sidebar). Drafts shows too while it holds a draft.
- **Drag a file out of Rave onto the desktop or into another app** ([#123](https://github.com/henrikekblad/rave/issues/123)). On a desktop, a file dragged from Files (list or grid), *Mail attachments*, *Chat files*, a message's attachment chips or a chat's file card and dropped outside the browser is saved there; dragging within Files still moves. One file per drag (the one dragged, even with several selected), no folders. Chromium browsers only (Chrome, Edge, Brave): Firefox and Safari ignore it, and on Linux it depends on the file manager. See [Files](docs/files.md).
- **Rich notifications** ([#120](https://github.com/henrikekblad/rave/issues/120)). Notifications show the sender's picture (contact photo, Gravatar and the other sender images for mail, the member's avatar in chat) and, for a picture or video in a chat, a small thumbnail. Pushes stay end-to-end encrypted and carry no pictures themselves: they carry short-lived signed addresses on your server (15 minutes, for that user and that one picture, no session needed) that the device fetches as the notification arrives, falling back to text when that is slow. Thumbnails are the sender's or the homeserver's, never the original, and a message that could not be decrypted gets none. New setting *Show pictures in notifications* under Settings → Notifications, on by default. Browsers show the picture as the notification's icon, and Chrome and Edge the thumbnail.
- **Android app 0.19.0: chat gets its own notifications.** One conversation per room (Android's messaging style, last five messages, senders' pictures, group chats titled with the room), on its own *Chat* channel with its own sound; tapping it opens the room, and it goes away when the room is read on another device (badge pushes now list the rooms still unread). Mail, chat, calendar and tasks each have their own group and summary, so Android (and ColorOS's aggregation) no longer stacks a reminder under chat lines; tasks get a *Tasks* channel. Mail keeps one notification that carries the icon badge's number and now lists the latest mails ([#105](https://github.com/henrikekblad/rave/issues/105): one notification per mail would break the badge on Launcher3 and One UI). Launchers that count every notification show one more per chat room showing. See [apps](docs/apps.md#android-app).
- **The app's badge follows chats read elsewhere**: reading a room on another device now sends the badge push too.
- **MCP: agents can read your Files** ([#117](https://github.com/henrikekblad/rave/issues/117)). With the new permission *Read files* (`files.read`, not ticked for new tokens, offered only on servers with Files) an AI agent can list a folder, Recent and the trash (`list_files`), search with the Files search syntax, text inside files included (`search_files`), read a file's details with its versions, tags and the mail it was saved from (`get_file`; the message only with `mail.read` as well), read the text Rave keeps for the search in pages (`read_file_text`), and get a small file's content, up to 100 KB (`get_file_content`). File names and contents are wrapped as untrusted data. A second permission, *Change files* (`files.write`, also not ticked), lets an agent create folders, save new text files up to 256 KB (`create_text_file`; plain text and data formats only, such as .txt, .md, .csv and .json, never a name a system runs or follows like .cmd or .url; a taken name gets a number, nothing is replaced), move and rename (`move_file`) and tag (`add_file_tags`, `remove_file_tags`), but never delete, trash or overwrite. See [MCP](docs/mcp.md#files).
- **JPEG 2000 files (JP2, J2K) are searchable and have a thumbnail and a preview** ([#102](https://github.com/henrikekblad/rave/issues/102)). The built-in OCR reads them like other pictures, and Files and *Mail attachments* show them as JPEG (browsers no longer show JPEG 2000), converted in the OCR's worker process, in every build. See [attachment search](docs/search.md#jpeg-2000).
- **Files on another disk or share (`FILES_DIR`).** The contents of Files (the blobs, thumbnails, unfinished uploads and Takeout archives) can now be kept in `FILES_DIR/<user>/`, e.g. a NAS share, while each user's database and search index stay in `DATA_DIR`. Unset, nothing changes (`DATA_DIR/<user>/files/`). Rave checks `FILES_DIR` at start (absolute, outside `DATA_DIR` and `STATIC_DIR`, writable) and does not start otherwise; it never makes the folder, so a share that is not mounted refuses Files instead of filling the disk below the mount point. Another file system is fine (uploads are staged beside the blobs). On first use Rave marks `FILES_DIR` as this `DATA_DIR`'s (`.rave-files` there, `files-dir.id` in `DATA_DIR`), so a new install or an older backup meeting an existing share, or another Rave on the same share, never touches its files; the clean-up of unreferenced blobs also stops (and logs) when the database does not look like the one for the store. When a user's files are not where they should be (still in `DATA_DIR` after `FILES_DIR` was set, the share not mounted, a `FILES_DIR` that is not this `DATA_DIR`'s, or `FILES_DIR` unset after it was used), Files is refused with *Your files are not available right now* (`503 FILES_STORAGE_UNAVAILABLE`) and an error in the log that says what to do, never shown empty, and nothing is written to the wrong place. New `rav-email-server files-move` moves the files kept so far, with Rave stopped (it refuses while the server holds `DATA_DIR/rave.lock`, from any container): a rename, or a copy across file systems with each blob's content checked that removes the old copy last, and a run that stopped half-way merges what is already there. The user export, deleting a user and the move to a lower-case login (`LOGIN_CASE=lower`) take `FILES_DIR` along; quotas are unchanged. All-in-one image: map a share to `/data/files` and set nothing else (moved there at that start; a folder holding other things is refused rather than taken over, and a mapping that goes away refuses Files rather than falling back to `/data/rave`); the Unraid template has an optional *Files folder*. LXC: `rave-admin files-dir <dir>` (the unit waits for the share's mount; with the files already in another `FILES_DIR` it refuses and says how to copy them); `rave-stack` and `rave-admin` export, delete and back up `FILES_DIR` too, and stop with an error when it cannot be reached rather than leave the files out or behind. See [where the files are kept](docs/files.md#where-the-files-are-kept).
- **MCP: agents can edit and discard the drafts they made (update_draft, delete_draft).** They can also change the subject, text and attachments of drafts you wrote in Rave, never who they go to or are from, and those drafts stay yours: an agent still sends only drafts agents made. A draft of yours that an agent discards goes to Trash, not away for good. `get_message` and `search_mail` give a draft's `draft_id`, so an agent that lost it finds it again. See [MCP](docs/mcp.md).
- **Office previews in the Debian/Proxmox LXC install, without Gotenberg.** The same converter as the stack's and the all-in-one image's (below) previews Word, Excel, PowerPoint, OpenDocument text and spreadsheet, and RTF attachments and files, with `rave-office-convert` (now in the release tarballs) and ArtCraft's command-line tools (`gridcraft-cli` from the same fork release as the image), as a sandboxed systemd service in a network namespace of its own, behind a socket on `127.0.0.1:3000`. On by default for new installs (`RAVE_OFFICE=0` leaves it out); `rave-admin office status|install|remove`; `rave-admin update` keeps the tools on the release's pinned versions, and installs made before say once how to turn it on. `.xls` and `.odp` need a Gotenberg elsewhere (`OFFICE_CONVERTER_URL`). See [deploy/lxc](deploy/lxc/README.md#office-previews).

### Changed

- **Chat bridges updated to mautrix v0.2612.0** (WhatsApp, Signal, Telegram, Google Messages, Messenger and Instagram, Slack; LinkedIn stays on v0.2611.0): encrypted Messenger chats come through now, with the bridges' own fixes of the month. The Docker stack's images and the LXC install's pinned binaries (with their SHA-256) both move; `./rave-stack update` and `rave-admin update` bring them.
- **Board and list settings in one menu.** In Tasks, the pencil beside a list's or board's name is now a settings button (*List settings* / *Board settings*) with *Rename list*, *Edit columns*, *Labels & milestones* and *Delete list* (each where it applies; the trash button is gone). The row under a board on a wide screen now holds only its search, first, and its filters; on a phone the Filters sheet holds only filters. See [Tasks](docs/tasks.md#boards).
- **Agent tokens that can change files ask for your password again.** Creating a token with *Change files* (`files.write`) in Settings → AI agents, or allowing it to a connected app, now needs your password again (and your second step, if you have one), as adding a permission to a token already did. A user may now have 25 app tokens (badge and agent tokens and WebDAV app passwords together), up from 10. See [MCP](docs/mcp.md#security-model).
- **Spreadsheets preview without Gotenberg.** Rave's Office converter (rave-office's `rave-office-convert`: `OFFICE_CLI_URL` in the stack, built into the all-in-one image and the LXC install) now previews `.xlsx`, `.xlsm`, `.xltx` and `.xltm` with ArtCraft's `gridcraft-cli`, besides Word, PowerPoint, OpenDocument text and RTF: every visible sheet as it prints, with its print area, scaling, orientation and headers, in tens of milliseconds instead of LibreOffice's second. `.ods` goes to Gotenberg first where there is one (GridCraft reads only its data, not its styles or page setup) and to the converter otherwise, as a plain grid. Only `.xls` and `.odp` still need Gotenberg, or download. A spreadsheet that prints to more than 1000 pages is not previewed by the converter (`CONVERT_MAX_PAGES`). Until a GridCraft release has the fix for blank pages from formatted empty cells ([gridcraft#5445](https://github.com/storytold/gridcraft/pull/5445)), `gridcraft-cli` comes from [a fork release](https://github.com/henrikekblad/gridcraft/releases/tag/rave-0.20.0-printrange1) with it, pinned by checksum; see [upstream workarounds](deploy/office/README.md#upstream-workarounds) (W10). The rave-office image grows by about 25 MB. New converter setting `CONVERT_HOST`, the address it listens on (all by default). Run the rave-office image of your Rave version (`RAVE_OFFICE_IMAGE` pinned to 0.18 leaves its converter without spreadsheets): Rave notices an older converter that refuses a format (it now answers 415) and sends those files to Gotenberg, or offers them as downloads, instead of calling them unreadable.
- **Office previews are built into the all-in-one image, and `:full` no longer has Tika or Gotenberg.** Both variants now run the stack's converter (above) inside the container, as its own unprivileged user on `127.0.0.1` only, so Word, Excel, PowerPoint, OpenDocument text and spreadsheet, and RTF attachments preview in the default image too (`RAVE_OFFICE_PREVIEWS=off` turns it off). `:full` drops Apache Tika (Java) and Gotenberg with LibreOffice and is now the default image plus every chat bridge: 1.2 GB instead of 1.9 GB (a 470 MB download instead of 800 MB), while the default image grows from 0.8 to 1.0 GB (400 MB download instead of 290 MB). Upgrading `:full`: everything above keeps previewing (`.ods` as a plain grid, without LibreOffice's formatting); old Excel files (`.xls`) and OpenDocument presentations (`.odp`) now download unless a Gotenberg runs beside the container (`OFFICE_CONVERTER_URL`); rare formats (xlsb, Word 95) need a Tika beside it (`TIKA_URL`) to be searched. A `TIKA_URL` or `OFFICE_CONVERTER_URL` naming the old built-in ones, `RAVE_BUILTIN_TIKA` and `RAVE_BUILTIN_OFFICE` are ignored with a line in the log, except that `RAVE_BUILTIN_OFFICE=off` also turns the new previews off. The Unraid, TrueNAS and Synology templates say so. See [deploy/aio/README.md](deploy/aio/README.md#upgrading-from-018s-full).
- **Worker processes go first when memory runs out.** Every worker (OCR, PDF text, thumbnails and previews, video frames) sets its `oom_score_adj` to 1000, so when the container or the host runs out of memory the kernel ends a worker rather than the server; that file then fails as it does over the worker's own memory limit.
- **The umbrelOS and CasaOS apps preview Office files and no longer have Tika.** They run the stack's converter from the rave-office image (converter only, read-only, capped, on a network of its own with Rave and no way out; `OFFICE_CLI_URL`), so Word, PowerPoint, Excel, OpenDocument text and RTF files preview; `.xls` and `.odp` download. Apache Tika and `TIKA_URL` are gone (Rave reads attachment text itself; xlsb and Word 95 are no longer searched), and the app needs about 1.5 GB of free memory instead of 2 GB. See [umbrelOS](docs/umbrel.md) and [CasaOS](docs/casaos.md).
- **Files is on by default in the all-in-one image and the umbrelOS and CasaOS apps** (`FILES_ENABLED=false` turns it off); the Unraid template has a Files field and describes 0.18's attachment search without Tika.

### Fixed

- **Your own messages in a Slack chat showed your Matrix name and initial** instead of your Slack name and picture when you have more than one Slack login: Rave looked for your Slack user among the room's members, where a double-puppeted account never is. It now picks the login by the chat's receiver or Slack workspace.
- **Pasting a screenshot into a mail did nothing on some systems:** the editor read pasted and dropped pictures only from the clipboard's file list, which some screenshot tools (Linux) leave empty; it reads the clipboard's items too. A picture pasted into a plain-text mail (a reopened plain-text draft, or one an agent wrote) turns it into rich text with the picture where the cursor was, instead of nothing happening; switching a plain-text mail to rich text also no longer reads `<` and `&` in it as markup.
- **On phones a search field's ✕ fell below the field and the magnifier slid down** (Tasks, Files and other searches): the larger tap area given to small buttons on touch screens took away the ✕'s own placement.
- **A view opened while the server restarted kept its spinner:** Chat, Calendar, Tasks, Files, Settings and the composer load on first use, and a load that failed (the server restarting behind its proxy) was never tried again. They now try again (1, 2, 4 … 15 s, at once when the browser is back online or the tab is shown), and a part that a new version replaced reloads the page once.
- **A board's active filters were hard to see:** *Assigned to me*, *Changed*, *Archived* and a chosen label or milestone are now drawn in the accent colour while they leave cards out, and a search on a wide screen shows only the columns with a match (one in Done, far right, was easy to miss), scrolled into view.
- **Searching a board for `#126` missed the card of GitHub's #126:** synced cards name the issue or pull request in their title with a board number of their own; `#N` in a board's search now finds both.
- **Settings → Mobile followed the tab bar only partly:** Compose stayed in the bar on a foldable's inner screen or a small tablet (that layout has no floating button) though it could be unticked; the row is now ticked and locked there with a note. *Search everything* was always in More's sheet; it now shows there only when Search is chosen as a tab (phones reach it from the menu too).
- **Compact list on phones** ([#126](https://github.com/henrikekblad/rave/pull/126), thanks @2xffwd). With the compact density, phones got the desktop's one-line row squeezed to the screen width; they now keep the phone's three-line rows (sender and date, subject, preview) in either density.
- **An agent could cut a task's notes to 1,000 characters by writing back what `list_tasks` showed.** `list_tasks` cuts long notes for listing; it now marks them (`notes_truncated`, with the full length in `notes_chars`), the new MCP tool `get_task` (scope `tasks.read`) gives one task with its notes whole, and `update_task` / `update_tasks` refuse notes that are exactly that cut part of longer notes, pointing the agent to `get_task` or `notes_append`. See [MCP](docs/mcp.md).
- **Tasks opened the first list after a reload** instead of the board or list you had open; it is remembered now (per browser), and a list that is gone falls back to the first.
- **Office thumbnails stayed icons while the converter was busy.** The thumbnail of a Word, Excel or PowerPoint file (in Files and *Mail attachments*) answered "no thumbnail" (415) when the office converter's queue was full, and the tile kept its icon until the page was reloaded. It now answers `503 PREVIEW_BUSY` with `Retry-After`, and the tile asks again and gets its picture.
- **Contacts: the title was cut to "Cont…"** in the contact list's header on a desktop, beside its buttons. *New contact* is now an icon there (named by its tooltip), with its label only where the header has room.
- **Contacts: long e-mail addresses broke mid-word** on the contact card. They now wrap after the `@` and before a dot of the domain, and only an address part wider than the card breaks anywhere.
- **Scanned PDFs with JPEG 2000 pages gave no text** ([#102](https://github.com/henrikekblad/rave/issues/102)): the built-in OCR skipped JPXDecode images, which some scanners and archive PDFs use. It reads them now, with hayro-jpeg2000 (pure Rust, MIT/Apache), the decoder the PDF thumbnails already used, so the binary barely grows. A very large picture is read at a half-size level that fits the worker's limits. Attachments read before are not read again for it.
- **Tika in the LXC install could reach the network.** Its unit kept it to localhost with `IPAddressDeny=`, which an unprivileged Proxmox container ignores (systemd cannot load the BPF programs behind it there). Tika now runs in a network namespace of its own with only a loopback, reached through `tika-proxy.socket` on `127.0.0.1:9998` as before; `rave-admin update` rewrites the units of a Tika set up earlier. The chat's homeserver and bridges need the machine's network (they talk over `127.0.0.1`, and the bridges to their networks); the docs no longer claim otherwise for the homeserver, which stays on localhost by its configuration (not federated). See [deploy/lxc](deploy/lxc/README.md#tika-optional).
- **A saved draft kept no Bcc.** Reopening a draft (or an agent sending one) lost its Bcc recipients, because they were left out of the copy stored in Drafts; they are kept now.
- **Thumbnails in a large Files grid stayed generic icons**: *Mail attachments* as one list asked for some 90 thumbnails at once, and the ones the proxy in front answered 429 kept the type's icon. Thumbnails in Files, *Mail attachments* and *Chat files* are now fetched only when on or near the screen, six at a time, and a 429 is asked again after its `Retry-After`.
- **Document thumbnails were faint in the light theme**: Word, Excel, PowerPoint and PDF pages now show as a framed sheet of paper on a slightly darker tile; photos are unchanged.
- **PSD and HEIC previews in Files showed a broken picture** when the address carried the account (`?account_id=…`): the version was added with a second `?`, so the server refused the request.

### Deprecated

- **Rave stops using Apache Tika in 0.20.** Rave reads attachment text itself, Excel 95 included since this release; 0.20 reads xlsb and Word 95 too and no longer uses Tika (`TIKA_URL`). A Tika you run can stay, it is just not asked any more; remove it when you like to free its memory. Word 2.0, Excel 2–4 and East Asian Word 6/95 files will then not be searchable (they still download).

### Known issues

- **WordCraft and GridCraft are temporary builds** from fork releases ([WordCraft 0.21.0 with the font-picker fix](https://github.com/henrikekblad/wordcraft/releases/tag/rave-0.21.0-fonts1), [GridCraft with gridcraft#5445](https://github.com/henrikekblad/gridcraft/releases/tag/rave-0.20.0-printrange1)), pinned by checksum. Rave goes back to the upstream releases once they have the fixes.
- **Without Gotenberg**, `.xls` and `.odp` download instead of previewing, and `.ods` previews as a plain grid (no styles or page setup). Rare formats (xlsb, Word 95) need Tika to be searched.
- **Dragging a file out** works in Chromium browsers only (Chrome, Edge, Brave), one file per drag, on Windows and macOS; GNOME Files 43+ and Wayland don't take the drop (mount Files over WebDAV instead).
- **Android:** mail keeps a single notification ([#105](https://github.com/henrikekblad/rave/issues/105)), as one per mail would break the icon badge on some launchers; launchers that count every notification show one more per chat room showing.
- **Video thumbnails** need ffmpeg (the all-in-one image has it; the Docker stack's Rave image does not).

Thanks to @Slugger (#111, #124), @2xffwd (#126) and @cdn4lf (#110), to the Unraid user who asked where Files keeps its data (now `FILES_DIR`), to everyone else who opened issues, and to the [ArtCraft](https://github.com/storytold) project for the command-line tools behind the previews.

## [0.18.0] – 2026-12-15

**Highlights.** This release brings **Files**: your own files and folders next to your mail, chat and calendar, with versions, trash, tags, a grid view with thumbnails, search that finds the text *inside* files (scans and photos too), *New* Word, Excel and PowerPoint documents, Google Drive and Takeout import, and *Mail attachments* and *Chat files* in one place. Documents open in ArtCraft's editors in the browser (beta).

**Smaller and faster.** Rave now reads attachment and file text itself, and its built-in OCR replaces Tika's:
- Text from PDFs about **4× faster** than through Tika (42 PDFs: 1.7 s against 6.7 s), Office/OpenDocument/RTF read in Rave too.
- OCR **finds more words** (97 % against 91 % word recall on our test pages, 94 % of Swedish å/ä/ö words against 89 %), is about **20 % faster per page**, and needs **~75 MB instead of 450 MB+** of memory per page.
- **Tika is optional:** a new stack runs without it, which saves its container (a 400–900 MB image) and the 0.5–1 GB of memory its Java process holds. It stays available for old formats (xlsb, Word/Excel 95). Word and PowerPoint previews come from ArtCraft's tools, many times faster than LibreOffice.

*Next:* without Tika and Gotenberg, the all-in-one image's `:full` variant is set to shrink to about half its size.

### Added

- **Global search** ([#116](https://github.com/henrikekblad/rave/issues/116)). Ctrl+K (⌘K on a Mac), `/` or the new search button at the top of the side rail (the *Search* tab on phones) opens one search over mail, chats, files, contacts, calendar events and tasks. The best few hits of each are shown in groups, with *Show all in Mail* (Chat, Files, Contacts, Tasks) to go on in that product's own search with the same words, and each product's search syntax works in its group. Tasks covers all your task lists and shared boards (card titles, notes and the comments of tasks outside shared boards, whose comments stay in their chat room), shows each card's list or board and puts done cards after open ones. Typing a name also offers quick jumps: the chat with that person and matching folders in Files; *Commands: Ctrl+P* at the bottom goes on to the command palette for actions such as *New mail* and Settings sections. The arrow keys move through everything, Enter opens, Ctrl+Enter (⌘Enter) opens in a new window and Esc closes; on phones it fills the screen. A product that takes too long to answer is left out with a note while the others show. See [Search](docs/search.md).
- **Files search finds text inside files.** Words typed in Files' search (and in global search's Files group) now match the text inside your files as well as their names: PDFs, Word, Excel, PowerPoint, OpenDocument, RTF and text files, and with the built-in OCR scans and photos (HEIC too), read as mail attachments are. Name matches come first, then files whose text matches, each with the words around the match marked; `content:invoice` searches the text only, `name:` the name only, and the other operators (`tag:`, `type:`, `in:`, sizes, dates) work as before. Only a file's current version is searched; a new version, a rename or a move is picked up at once, and files in the trash are left out. **On upgrading**, the files you already have are read once in the background, one at a time and after what you change yourself; Settings → Status shows how many still wait. See [Files](docs/files.md) and [attachment search](docs/search.md#files).
- **Scanned PDFs, faxes and photographed receipts are searchable without Tika** ([#98](https://github.com/henrikekblad/rave/issues/98)). Rave reads them itself with Tesseract built into the server: JPEG, PNG, WebP and TIFF images (every page, also the black and white fax compression of office scanners and fax servers) and the pages of a PDF that have no text layer, with their JPEG, CCITT G3/G4 or JBIG2 images (what multifunction printers produce). It finds more than Tika's OCR did (97.8 % of the words against 91.4 % on our test pages, Swedish å, ä and ö included), and needs no Tika and no 2.5 GB for it: each file is read by a separate worker process with memory, time and CPU limits, one at a time by default (`OCR_CONCURRENCY`), so a damaged or hostile image cannot take Rave down. The language data of Rave's 12 interface languages is in the image and the release tarballs, and Rave reads English plus the languages its users have chosen (with *Auto*, their browser's), at most four; `OCR_LANGS` fixes the list, `OCR_TESSDATA` points at a directory with other languages (`scripts/fetch-tessdata.sh` downloads them), `OCR_ENABLED=false` turns it off. Settings → Server → Status shows the languages, the progress, and *Built-in OCR* when there is no Tika. With Tika, `TIKA_OCR` is no longer used. **On upgrading**, the scans and photos already in your mail that gave no text before are read once, in the background and at low priority (one CPU core by default), so search finds their words after a while; nothing needs to be done. JPEG 2000 images in PDFs are not read. See [attachment search](docs/search.md#built-in-ocr). The Docker stack's `compose.ocr.yml` (OCR in Tika) is now empty: `./rave-stack update` takes it out of `COMPOSE_FILE` in `.env` by itself, and the file itself goes away in 0.19. **`TIKA_OCR_LANGS` is no longer used**: if yours listed languages beyond your users' interface languages (`pol+eng`), set `OCR_LANGS` to the same list, and for languages outside Rave's 12 add their language data (`OCR_TESSDATA`); Rave and `./rave-stack update` say so with what to set. The LXC install's `RAVE_OCR=1` installs Debian's language packages for the same 12 languages.
- **PDF, Word, Excel, PowerPoint, OpenDocument and RTF attachments are searchable without Tika** ([#98](https://github.com/henrikekblad/rave/issues/98)). Rave now reads the text of attachments itself: the text layer of PDFs (in a separate worker process with the OCR's limits) (form fields and the invisible text of scanned-and-OCRed PDFs included), Word, Excel and PowerPoint files (`.docx`, `.xlsx`, `.pptx` with their macro and template variants: body, tables, text boxes, headers and footers, footnotes, comments, every sheet, speaker notes), OpenDocument (`.odt`, `.ods`, `.odp`, `.odg`), RTF, the old `.doc`, `.xls` and `.ppt` formats (best effort; Word and Excel 95 files are not read), plain text, CSV, calendar and contact files, HTML, and attached e-mails with their own attachments. The same goes for files posted in chats. Untrusted files are read within limits: the size (`EXTRACT_MAX_BYTES`, default `TIKA_MAX_BYTES`, 20 MB) and time (`EXTRACT_TIMEOUT_SECS`, 30 s) per attachment, two files at a time, and guards against zip bombs, XML entity expansion and deep nesting; a file that trips a reader only counts as unreadable. **On upgrading**, the attachments in your mail that gave no text before (Office files on a server without Tika) are read once in the background, so search finds their words after a while; a server that had no Tika at all starts reading attachment text for the first time. See [attachment search](docs/search.md#what-rave-reads).
- **iPhone photos (HEIC/HEIF) are searchable** ([#102](https://github.com/henrikekblad/rave/issues/102)). The built-in OCR reads HEIC and HEIF pictures in mail attachments and chat files, 8 and 10 bits, tiled as iPhones store them, with the rotation and crop the file stores; a `.heic` sent as `application/octet-stream` counts too. They are decoded by pure-Rust decoders (zune-heic, and heic-rs for 10-bit pictures; no libheif) inside the OCR worker with its memory, CPU and size limits (64 megapixels), never in the server process. The published image and release tarballs have it (cargo feature `heic`); HEVC patents are the distributor's matter, see [attachment search](docs/search.md#heic-photos). The grid view of Files shows their thumbnails, and the preview of a HEIC attachment or file shows it as a JPEG (other browsers than Safari cannot show HEIC), both made by the same worker; *Download* gives the original. **On upgrading**, only messages with a HEIC or HEIF attachment are read again, not every attachment that gave no text, and HEIC pictures already in the chat index are read once.
- **Remove a bridged account's chat history when you disconnect it** ([#31](https://github.com/henrikekblad/rave/issues/31), [#100](https://github.com/henrikekblad/rave/pull/100)). *Remove* on an account in Settings → Chat now asks what happens to its conversations: *Disconnect and keep history* (the default, as before) or *Disconnect and remove history*, which lists that account's conversations with its private chats checked; groups and conversations Rave cannot tie to the account are only removed if you tick them. The account is disconnected first and the history removed only after that, with progress shown; conversations that could not be removed stay listed to try again (or later in *Manage chat history*). As with *Remove conversation from Rave*, this changes only your own Rave history, and a network that sends the history again after you reconnect brings it back.
- **Zoom, turn and quick edits of pictures** ([#107](https://github.com/henrikekblad/rave/issues/107)). The preview of a picture (mail attachments and Files) now zooms with buttons, `+`/`-`, `0` (fit) and `1` (100 %) besides the wheel and a pinch, pans when zoomed, and turns its view a quarter left or right (`Shift+R`/`R`) for a photo whose orientation is missing or wrong, without changing the file. *Quick edit* rotates, flips, resizes (*For mail* at 1600 px on the long side, half the size, or a long side you type) and crops with a frame you drag, previewed in the browser and undone step by step before *Save*; the server does the edit on the full picture, with its EXIF orientation applied first. In Files it is saved as a new version in the same format (JPEG, PNG, WebP, TIFF; the earlier one stays in the versions, and an edit of a picture changed meanwhile is kept as a conflict version), a GIF as a PNG next to it; a mail attachment's edit is saved to Files as a copy. Pictures over 50 megapixels are not edited. See [Files](docs/files.md).
- **Grid view in Files** ([#108](https://github.com/henrikekblad/rave/issues/108)). A *List* / *Grid* switch in the Files header shows a place as tiles: folders first, then files, pictures with a thumbnail and other files with their type's icon, the name, size and date under it. Clicks, Ctrl/⌘ and Shift select as in the list, a double click (a tap on a phone) opens, the arrow keys move across the rows, Enter opens, Delete moves to the trash, and the right-click menu, the ⋯ menu (a long press on a phone) and dragging tiles onto folders, the tree or the path work as in the list. The choice is remembered in the browser; the list stays the default. Thumbnails (256 px) are made by the server on first view and kept per version, and go with the file. PDFs show their first page, drawn on white by hayro (pure Rust) in the OCR worker with its memory and time limits, never in the server process; an encrypted or damaged PDF, or one with a page over 200 inches, keeps its icon. Office documents (Word, Excel, PowerPoint, OpenDocument, RTF) show their first page when an office converter is configured ([#114](https://github.com/henrikekblad/rave/issues/114)): converted to PDF by the same converter as the preview and kept in its cache, so a document's preview and thumbnail convert it only once, at most one conversion per user and two at a time; without a converter they keep their icon. Videos (MP4, QuickTime, WebM, Matroska) show a frame about a tenth of the way in when ffmpeg is installed (the all-in-one image; capability `video_thumbs`), taken by ffmpeg as a separate process under the OCR worker's limits, reading only that file (no network or playlists). A tile shows its icon until the thumbnail is ready. *Mail attachments* gets the same Office, video and PSD thumbnails in its rows and tiles. Photoshop files (PSD, PSB) count as pictures and show the composite image Photoshop stores, in the grid and as a JPEG in the preview of Files and mail attachments (no browser shows PSD; capability `psd_preview`, every build): read by the OCR worker with its limits, the layers left out before the file is sent to it, so a large layered file works when its flat picture is under 64 MB; a file saved without *Maximize compatibility* has no composite and keeps its icon. Other picture formats the editor opens (TIFF, BMP, camera raw, OpenRaster, Krita, GIMP and more) are listed as pictures too.
- **Slow chat requests are logged** ([#101](https://github.com/henrikekblad/rave/issues/101)). Opening a room that takes longer than `CHAT_SLOW_MS` (default 2000 ms) logs the room, the account and its homeserver, and how the time splits between the homeserver and Rave; a slow first sync after start-up is logged too. Groundwork for opening rooms on slow homeservers instantly.
- **Chats on slow homeservers open at once** ([#101](https://github.com/henrikekblad/rave/issues/101)). A chat that takes a while to load from its homeserver (an own Matrix account on matrix.org, above all after a restart) opens right away with what Rave showed of it last time, marked *Updating…*, and the new messages slide in when they arrive without moving what you are reading. After a restart, the chats you opened most recently are loaded in the background, and the chat list shows at once from the browser's cache. See [chat](docs/chat.md).
- **Import Google Drive into Files** ([#79](https://github.com/henrikekblad/rave/issues/79)). *Import* in the Files sidebar (or *Google Drive* on a Google account's card in Settings → Accounts) brings your Google Drive into one new folder, *Google Drive (imported YYYY-MM-DD)*, with its folder tree. With a connected Google account Rave asks Google once for read-only access and imports in the background with progress, Stop and Resume (also after a restart): Google Docs, Sheets, Slides and Drawings become Word, Excel, PowerPoint and PNG files, modification times are kept, *Shared with me* comes only when ticked (into a folder of its own), and shortcuts, forms, sites, maps, files over the upload limit and Google Docs over Google's 10 MB export limit are skipped and listed in a summary that stays after the import is done. When Google limits the requests the import waits and goes on by itself. *Import again* brings only what is new or changed since, and never overwrites a file you changed here (that one is skipped with a note). Without a Google sign-in, upload a Google Takeout archive (.zip, each part up to `FILES_MAX_UPLOAD_MB`) instead: it is checked against zip bombs and paths that would leave the folder before anything is unpacked, and a file one part brought is not brought again by another. The server's administrator enables the Google Drive API and adds the `drive.readonly` scope to the Google sign-in for the Drive import; until the API is enabled the import says so with a link to the page that enables it (V149). See [Files](docs/files.md) and [Google calendars](docs/calendar.md#google-calendars).
- **Files** ([#79](https://github.com/henrikekblad/rave/issues/79)). Rave can now keep your own files and folders next to your mail, off unless the administrator sets `FILES_ENABLED=true`; then *Files* is in the side rail (and can be a tab on phones, Settings → Mobile). Its sidebar has *My files* as a folder tree, *Recent* and *Trash*, then *Mail attachments* and *Chat files*. Upload with the Upload button (files or a whole folder), by dragging files and folders from your computer onto the list, a folder in the list or one in the tree, or by pasting; an upload tray shows each file's progress with Cancel and Retry, says why one failed (quota, too large, a name that cannot be used), and asks once what to do when names are taken (keep both, a new version, skip). Click a name to open a folder or preview a file (images, PDFs, text, and office files when the server converts them), select rows (Ctrl/⌘ and Shift too) to download, move, tag or delete them together, drag rows onto a folder (in the list, the tree or the path) to move them, right-click a row for its menu, and open *Details* for a file's dates, tags, the mail it came from and its versions to download, pin or make current again (conflict versions marked). On phones a tap previews and the actions are in a sheet. Rename, move, tag them with the same tags as mail, search them (`tag:`, `type:docs|sheets|slides|pdf|images`, `name:`, `in:`, `larger:`/`smaller:`, `before:`/`after:` and words in the name), and put them in a trash that keeps them for 30 days. Every save is a version: all of the last day, then one a day for a month, then the last 20, and versions you pin are kept; a save made from an older version never overwrites the newer one but is kept beside it as a conflict. *Save to Files* (beside each attachment in a message, in its preview and in *Mail attachments*; to *Saved from mail* unless you pick a folder) keeps a mail attachment with a link back to its message and the message's tags, and the same file saved twice takes its space once; *Attach from Files* in the composer attaches files from My files. *Mail attachments* lists all your mail attachments (without invitations, contact cards and signatures) by message or as one list, filtered by type, sender, date and account, with the message's tags shown as inherited and *Show message*. *Chat files* (when chat is set up) lists the pictures, documents, videos and audio files posted in your chats, of every network and both accounts, older history and encrypted chats included, by chat (the first three at once, then *Show N more*; on phones a chat folds to its newest file and how many more) or as one list, filtered by type, sender, chat, network and date, with *Preview*, *Download*, *Save to Files* (to *Saved from chat*, with a link back to the message) and *Show in chat*; stickers, voice messages and what you removed from your chat history are left out. **On upgrading**, the chat search index is built once more (it now keeps each file message's details), so chat search and *Chat files* fill again in the background as your chats' history is read. Each user has a quota (5 GB unless the administrator sets `FILES_QUOTA_MB` or a quota per user under Administration → Users, where each user's use is shown; your own is in Settings → Status), counting versions and the trash; files are part of the user export and go when a user is deleted. See [Files](docs/files.md) and [configuration](docs/configuration.md).
- **Edit documents in Files (beta)** ([#79](https://github.com/henrikekblad/rave/issues/79)). With the new optional `rave-office` image set up (`OFFICE_EDITOR_URL`, [deploy/office](deploy/office/README.md); the Docker stack's `compose.editors.yml`), *Edit* in a file's ⋯ menu and in its preview opens Word (`.docx`, `.doc`), Excel (`.xlsx`, `.xls`), PowerPoint (`.pptx`, `.ppt`) and PDF files in ArtCraft's WordCraft, GridCraft, DeckCraft and PdfCraft right in Rave, and pictures in PhotoCraft (experimental); on a desktop beside the side rail, on a phone full screen after a one-time note on the download size (WordCraft about 44 MB), and PDFs stay in the preview on phones. Save, Cmd/Ctrl+S or the editor's own Save store a new version; unsaved changes are saved every 30 seconds and on close, the automatic saves of one editing session taking each other's place (one version for the session, not one every 30 seconds against your quota), and opening another file saves the open one first. Closing while a conflict is shown asks about what you changed after it. When the file was saved elsewhere in between, your save is kept as a conflict version and you choose *Open the current version* or *Make mine current*. A `.doc`, `.xls` or `.ppt` (and a GIF or HEIC picture) is saved as `.docx`, `.xlsx`, `.pptx` (PNG) in a new file next to the original, never over it. A mail attachment (in *Mail attachments* or a message's attachment preview) opens as a copy, and Save asks: *Save to Files* or *Attach to new draft*. The editor follows Rave's light or dark theme; *Download* is always there. The editors run from their own address and get only the bytes of the file open, never your session: Rave refuses its live connection to their pages (and to any page of another address), refuses an `OFFICE_EDITOR_URL` on its own address, frames them sandboxed (they cannot navigate Rave's page away), and their server lets them reach nothing but their own address. The image is published as `ghcr.io/henrikekblad/rave-office` with each release, and `./rave-stack update` brings `compose.editors.yml` and `Caddyfile.editors` along. See [Files](docs/files.md#editing-beta).
- **New documents in Files** ([#79](https://github.com/henrikekblad/rave/issues/79)). With the editors set up (`OFFICE_EDITOR_URL`), *New* beside *Upload* in a folder of My files creates an empty Word document, Excel workbook or PowerPoint presentation (shown with WordCraft's, GridCraft's and DeckCraft's icons), asks for its name (*Untitled document* and so on, numbered when the name is taken) and opens it straight in its editor; saves are versions of that file as for any other. On a phone the round ＋ offers *Upload files* and the three kinds. The empty files are ordinary `.docx`, `.xlsx` and `.pptx` files made by the server (`POST /api/files/new`) that Microsoft Office and LibreOffice open as well, and count against the quota like an upload. Locked in the public demo, like uploads. See [Files](docs/files.md#editing-beta).
- **The editors open every format their apps can, and save in the same one where they can write it** ([#79](https://github.com/henrikekblad/rave/issues/79)). *Edit* now also takes OpenDocument text, RTF and Word's macro and template files (`.odt`, `.ott`, `.fodt`, `.rtf`, `.docm`, `.dotx`, `.dotm`, `.dot`) in WordCraft; `.xlsm`, `.xltx`, `.xltm`, `.xlt`, `.xlsb`, `.ods`, `.slk`, `.csv` and `.tsv` in GridCraft; `.potx`, `.ppsx`, `.pot` and `.pps` in DeckCraft; and Photoshop (`.psd`, `.psb`), TIFF, OpenEXR, camera raw, GIMP, Krita, Paint.NET, OpenRaster, BMP, Targa and the other pictures PhotoCraft reads. A file is saved as a new version in its own format whenever the editor can write it: an `.odt` stays an `.odt`, an `.rtf` an `.rtf`, a `.csv` a `.csv` (the sheet shown), an `.xlsm` keeps its macros, and a `.psd` keeps its layers instead of coming back as a flattened PNG. Formats an editor only reads are saved in another as a new file next to the original, never over it: `.ods` and `.xlsb` as `.xlsx`, `.pot` and `.pps` as `.pptx`, flat pictures (BMP, Targa, …) as PNG, layered and deep ones (TIFF, `.psb`, OpenEXR, camera raw, …) as `.psd`; the editor's status line says so before you save (*saves as scan.psd, next to the original*). Affinity files open read-only. The list is [`deploy/office/formats.json`](deploy/office/README.md#formats), checked against the pinned ArtCraft versions (none of the apps publishes it as data); the `rave-office` image of this release is needed for the new formats, and an older one is told apart (Rave then says it is too old for them).
- **Faster previews of Word and PowerPoint files** ([#79](https://github.com/henrikekblad/rave/issues/79)). With `OFFICE_CLI_URL` (the converter in the `rave-office` image) `.docx`, `.doc`, `.pptx` and `.ppt` attachments and files are turned into PDF by ArtCraft's command-line tools, 5–20 times faster than LibreOffice, with the same limits and cache; spreadsheets and the other formats stay on Gotenberg (`OFFICE_CONVERTER_URL`), which also takes over when the tools cannot read a file. See [configuration](docs/configuration.md).
- **OpenDocument text and RTF previews without Gotenberg** ([#79](https://github.com/henrikekblad/rave/issues/79)). With `OFFICE_CLI_URL`, `.odt` and `.rtf` attachments and files are now turned into PDF by ArtCraft's `wordcraft-cli` like Word files, so the `rave-office` converter alone previews them; Gotenberg (`OFFICE_CONVERTER_URL`) still takes over when the tool cannot read a file. The converter only accepts an `.odt` whose first ZIP entry is its `mimetype` and an `.rtf` that starts with `{\rtf`. See [configuration](docs/configuration.md).
- **Save pictures from mail and chat** ([#79](https://github.com/henrikekblad/rave/issues/79)). Right-click a picture in a message's text (a long press on a phone, or Shift+F10 / the menu key on a picture that has the focus) for *Save to Files…*, *Save as…* (with the picture's own name), *Copy image* and *Open in preview*. Inline pictures are saved like the attachment they are; remote pictures, once you have allowed the message's images, are fetched again through Rave's image proxy with its usual limits; pictures written into the mail are saved from their bytes. Saved pictures go to *Saved from mail* with a link back to the message and its tags, as attachments do. In chat, the ⋯ menu of a picture or file message (also a right-click or Shift+F10 on a picture) now has *Save to Files…*, *Save as…* and, for pictures, *Copy image*, and an opened picture has *Save to Files* beside *Download*. Locked in the public demo, like the other saves. See [Files](docs/files.md).
- **Thumbnails and the grid in Mail attachments and Chat files** ([#115](https://github.com/henrikekblad/rave/issues/115)). *Mail attachments* shows a small thumbnail of a picture, a HEIC photo or a PDF's first page in place of its icon, and both places now have the *List* / *Grid* switch, remembered for each place on its own. In the grid the tiles stay grouped under their message (sender, date and subject) or chat, or run on in *One list*; a tile opens the preview and its ⋯ has the row's *Preview*, *Download*, *Save to Files* and *Show message* / *Show in chat*. The thumbnails are made by the server from the attachment as Files' are (HEIC and PDF in the worker with its limits) and kept per message in your data directory, up to 64 MB, the oldest made going first; they are left out of exports. An attachment the server cannot read, and an encrypted message's attachments, keep their icon (`GET /api/messages/{folder}/{uid}/attachments/{id}/thumb`). Chat files' tiles ask the homeserver for a larger thumbnail than the rows (`?thumbnail=grid`).
- **Thumbnails in Chat files** ([#79](https://github.com/henrikekblad/rave/issues/79)). *Chat files* shows a small thumbnail of a picture in place of its icon, and of a video whose sender attached one. It is the thumbnail the sender sent (decrypted for an encrypted chat) or, for a picture in an unencrypted chat, a 64 px one made by the homeserver; Rave never fetches or decrypts the original for it, so a picture in an encrypted chat without its own thumbnail, a HEIC picture without a JPEG thumbnail and other files keep their icon (`GET /api/chat/rooms/{room}/media/{event}?thumbnail=small`).

- **Window titles say where you are, and the side rail opens apps in a new window.** The tab or window title now names the open chat (*Anna Berg · Chat*), the Files folder or place (*Mail attachments*, *Trash*, a search), the calendar's view and period (*Week 51, December 2026 · Calendar*), the open board or task list, and the chosen contact group or address book, with the unread count first and the owner last as before, kept to about 60 characters. Ctrl/⌘-click, Shift-click or a middle click on Mail, Contacts, Calendar, Tasks, Files, Chat or Settings in the side rail opens that app in a new window (in the installed app, a new app window) that starts right there, and leaves the window you are in as it was; a plain click works as before. An installed Chrome app with a single window shows only the app's name in its title bar (Chrome's choice); with two or more windows it shows *Rave - * and the page title. The installed web app is now called *Rave* (it was *Rave Mail*); Chrome may ask once to accept the new name.

- **Local usage counters.** Rave keeps a few usage counters per user (messages sent, received, imported and deleted with their sizes, chat messages per network, tasks created and done, and the like, per month and by hour of the week) in the user's own database. Counts and sizes only, never content, names or addresses; never sent anywhere; part of the user export and deleted with the user. `INTERNAL_STATS=false` turns counting off server-wide (V150). See [Privacy and security](docs/privacy-security.md).

- **More on the phone's bottom bar.** When you pick more tabs than fit (five, Mail and Chat included), the bar shows the first four and *More* (⋯) in the fifth place: a sheet with the other products and their counts, *Search everything* and Settings. More shows the summed unread counts of what is inside it (or the Calendar dot) and is highlighted while one of them is open. See [apps](docs/apps.md#phone-and-desktop).

### Changed

- **Settings → Mobile: any number of tabs, in your order.** The limit of three tabs besides Mail is gone, and the chosen tabs can be moved up and down (the bar follows that order); with more than five, each one says whether it is *On the bar* or *Under More*. Choices saved before keep their order until you move a tab.
- **The Linux app badge counts unread chat messages too.** `/api/badge` and `/api/badge/stream` (app tokens, used by [`contrib/linux-badge`](contrib/linux-badge/README.md)) now count unread mail plus unread chat messages, the same number the app icon shows on other systems and push notifications carry, with chats that are off, low priority or on a network or login whose notifications are off left out. The stream follows chat as it follows mail: a new message or a chat read elsewhere changes the count within about a second (a burst of messages is counted once). The JSON keeps `unread` and adds `mail` and `chat` beside it, so `rave-badge` works as before. App tokens with `unread:read` therefore now also reveal how many unread chat messages there are.
- **The command palette works from every view and has many more commands.** Ctrl+P (⌘P) now offers *New event*, *New task*, *New contact*, *New chat*, a new document, spreadsheet or presentation and *Upload files* in Files, *Search everything*, *Mark all mail as read* (it asks first, as in the Mail icon's menu), *Go to* Mail, Chat, Files, Calendar, Contacts, Tasks and Settings, and every Settings section by name (*Settings › Accounts*, shown once you type), besides what it had. A command for another product switches there first and then acts. Each command shows its key in your shortcut set (Gmail, Outlook, Thunderbird), and words in your language or in English find it (*settings accounts* or *inställningar konton*). Commands your server or account does not have (Files, chat, those locked in the demo) are left out. Ctrl+P in the palette closes it, and in the global search it goes on to the palette, instead of printing the page. See [Search](docs/search.md).
- **Mail search finds mail only** ([#116](https://github.com/henrikekblad/rave/issues/116)). The *Chats* block above the mail results is gone: chat messages are found in the global search and in the chat's own search. **Keyboard shortcuts:** Ctrl+K (⌘K) and `/` now open the global search in every shortcut set instead of focusing the mail search (in Settings, the settings search). Outlook's Alt+Q and Thunderbird's Ctrl+Shift+K still go to the search field of the view; the Gmail set has no key of its own for it any more (*Show all in Mail* in the global search goes there). The bottom bar's optional *Search* tab on phones opens the global search too. See [keyboard shortcuts](docs/keyboard-shortcuts.md).
- **Apache Tika is optional** ([#98](https://github.com/henrikekblad/rave/issues/98)). Rave reads attachment text first; with `TIKA_URL` set, Tika only reads the formats Rave does not (Excel's `.xlsb`, Word and Excel 95 files, ...) and gets a second try at files Rave's readers cannot read. With `TIKA_OCR` and the built-in OCR off, PDFs still go to Tika whole, as before. Settings → Server → Status shows *Read by Rave* and no longer treats a missing Tika as a problem; an unreachable Tika is a warning and only holds back the attachments that Tika alone reads. The Docker stack no longer runs Tika (it saves a Java container of up to 1.5 GB): it moved to `compose.tika.yml`, which you add to `COMPOSE_FILE` in `.env` to keep it, and `./rave-stack update` removes the old `tika` container and says how to keep Tika. See [the stack's README](deploy/stack/README.md#optional-older-formats-tika).
- **Tika is optional on the Debian/Proxmox (LXC) install too** ([#98](https://github.com/henrikekblad/rave/issues/98)). New installs leave out Apache Tika and its Java (`RAVE_TIKA=0` by default), since Rave reads attachment text itself and Tika only adds xlsb and Word/Excel 95 files. Running `install.sh` again keeps a Tika that is already installed. New `rave-admin tika status|remove|install`: `remove` (after a confirmation, `--yes` skips it) stops Tika, removes its files and user, removes Java when no other package needs it, takes `TIKA_URL` out of `rave.env` and restarts Rave; `install` brings it back. After `rave-admin update` to 0.18 or later with Tika installed, a one-time note per version says it can go. OCR no longer requires Tika on this install. Administrators also see on Settings → Server → Status that Tika is optional when it is set up, with a link to the docs.
- **Chat is no longer beta; networks with known issues (Google Messages, Messenger/Instagram) are marked beta with a link to the issue** ([#43](https://github.com/henrikekblad/rave/issues/43), [#103](https://github.com/henrikekblad/rave/issues/103)). Settings → Chat no longer opens with a beta notice; a *Beta* badge next to those networks (in the network list, the sign-in dialog and the list of supported networks) opens their GitHub issue. The documentation drops "(beta)" from chat, and [docs/chat.md](docs/chat.md#known-issues) lists the networks' known issues.
- **Boards on a phone leave the screen to the cards.** The toolbar above a board (Edit columns, Labels & milestones, Assigned to me, the label and milestone filters, Changed, Archived) is now a *Filters* button beside the search, opening a sheet with *Clear filters*; the button counts the filters that are on. The column's heading under the column chips is gone (the chip names it and counts its cards), a card's notes take one line, and *Move to…* left the cards for their ⋯ menu (or a long press), which moves or archives the card. On a shared board with changes since you last looked, a line above the cards shows *N changed* (tap it to show only those) and *Mark all read*. Wide screens are unchanged.

### Fixed

- **The editor's close question could stay on screen after the editor had closed** ([#79](https://github.com/henrikekblad/rave/issues/79)). Closing the picture editor (PhotoCraft, which cannot tell Rave about unsaved changes) asks whether to save first. Pressing Close again, or opening another file, while that question was open asked it a second time, and the second one stayed after the editor had gone; answering it then could close a file opened since. Each close now asks once, and the question goes away with the editor.
- **Documents in the editors were drawn in the wrong fonts** ([#79](https://github.com/henrikekblad/rave/issues/79)). WordCraft and DeckCraft on the web have only the few fonts built into them, so text in Arial, Times New Roman, Courier New, Calibri or Cambria was drawn in other faces with other widths and its lines broke in other places (WordCraft's status bar said *8 fonts not installed*). The `rave-office` image now carries Liberation Sans, Serif and Mono, Carlito, Caladea, Noto Sans and Noto Serif (free fonts that measure like the Microsoft ones; Latin, Greek and Cyrillic), serves them from its own address, and the editor bridge hands them to the app before the document opens, in Chrome and Firefox alike and without asking for any permission; DeckCraft's font list shows them too. WordCraft keeps them in the browser after the first time; the image grows by about 5 MB. The editor frames also pass on the browser's local font access, so WordCraft's *Load System Installed Fonts* can ask for the fonts installed on your computer in Chrome and Edge (`Permissions-Policy: local-fonts=(self)` on the editors' address). WordCraft's own font box works too: WordCraft 0.21.0's box never got past *Loading fonts…* on the web ([storytold/wordcraft#10441](https://github.com/storytold/wordcraft/issues/10441)), so until a WordCraft release has the fix the image carries 0.21.0 rebuilt with it, and the box lists WordCraft's fonts and the bundled ones; see [upstream workarounds](deploy/office/README.md#upstream-workarounds) (W9).
- **Search mail in the command palette did nothing outside Mail.** From the calendar, contacts or any other view it now opens Mail and puts the cursor in its search field; Outlook's Alt+Q and Thunderbird's Ctrl+Shift+K do the same (in Settings they still go to the settings search).
- **Turning chat off did not stop it** ([#106](https://github.com/henrikekblad/rave/issues/106)). In the Docker stack, `./rave-stack update` started the homeserver and bridges again after they were taken out of `.env`, because it named a profile for every chat service that ran instead of following `COMPOSE_PROFILES`; and the README's `docker compose up -d --remove-orphans` left them running, as compose does not count a service whose profile is off as an orphan. `update` now follows `COMPOSE_PROFILES` in `.env` and stops and removes chat and bridge containers whose profile is off (volumes kept), and the new `./rave-stack chat off` (and `chat on`) edits both `.env` lines and applies them. Rave itself no longer starts the users' accounts on its own homeserver while `MATRIX_MODE=internal` is off, logging that once, and Settings → Chat tells users who had chat on that it is off on this server; their chats come back when it is on again. See [chat](docs/chat.md#the-chat-profile-internal-homeserver-and-bridges).
- **Connecting Google Drive from Files → Import goes back to Files** ([#79](https://github.com/henrikekblad/rave/issues/79)). After Google's consent the browser landed in Settings → Accounts saying the calendars were connected. It now returns to Files with the import dialog open, the account marked and ready to import, and a message that names the account and says Google Drive is connected; a cancelled or failed sign-in comes back to Files too, and when Google's page was left without access to Drive ticked, Rave says so and how to fix it. Where the browser returns is one of a fixed list kept in the signed sign-in state, never an address from the request. Connecting for Drive alone no longer asks Google for the calendar, so a Google account connected only to import its Drive gets no calendar sync (its calendar switch stays off until you turn it on); an account that already had its calendar keeps it, its calendars and its Tasks and Contacts settings as they were. Back in Settings → Accounts the message now names the account and what was connected: calendars, contacts, tasks and/or Google Drive.
- **Deleting, archiving or moving a conversation's row took only its newest message.** In conversation view a selected row (Ctrl/⌘-click, Shift-click or its checkbox) now stands for the whole conversation in that folder, as the list counts it: Delete, Archive, Move, Junk, Mark as read/unread, Snooze and Export as mbox take all of its messages, so the row goes away instead of staying with the next message, and deleting for good in the trash asks with the real count. Star and tags still mark the row's own message. When a selected row was already gone (moved or deleted elsewhere), Rave says how many could not be found and loads the list again instead of doing nothing.
- **Word and PowerPoint attachments with å, ä, ö or other non-ASCII letters in the name showed no preview**: the conversion worked, but the answer carried the name in a form the server refused, so the preview failed. The name is now sent as downloads send it.
- **A chat you were removed from stayed in the chat list until Rave restarted.** When a bridge took you out of its rooms (a log-out with the bridge's clean-up, a deleted portal) or someone kicked or banned you, Rave's own homeserver's sync never said so, and Rave only compared its rooms with the homeserver's every ten minutes, not at all when many rooms went at once. Rave now looks as soon as the homeserver's room count drops, so such a chat leaves the list within seconds, also many at once, and the copy of it kept for opening at once (#101) is dropped. It stays in *Manage chat history* for a later clean-up, as other chats you left.
- **The Android app's mail notification showed the total unread count, not the new mail** ([#110](https://github.com/henrikekblad/rave/issues/110)). The number the app gives its mail notification is what launchers draw on the icon badge, all unread mail and chat, and some phones showed it with the notification as well. The badge keeps that count, but a notification that new mail or chat messages are added to now says how many came since it was last cleared or the app was open (*3 new messages*) with the latest one under it; it counts afresh once you have opened the app. The browser's notifications do the same per folder (*3 new emails*) instead of showing only the latest push.
- **Typing in the mail body could come out backwards in the Android app** ([#104](https://github.com/henrikekblad/rave/issues/104)): the editor wrote its own just-typed text back and moved the cursor to the start. It now only takes content from outside (such as an opened draft), never its own edits coming back.
- **"Fetched today" for connected accounts turned over at the server's midnight, not yours** ([#112](https://github.com/henrikekblad/rave/issues/112)): on a server in UTC, someone in New York saw the count drop to zero at 7 PM in winter and keep the evening's mail after their own midnight. Settings → Status and Settings → Accounts (and the card after saving an account) now send the browser's time zone and count from local midnight, also on days with a daylight-saving change. Without one (a page loaded before the update), Rave uses the time zone the calendar saved, then the server's as before.

### Security

These come from a security review of the 0.18 changes.

- **PDF text is read in a separate, limited process.** Rave's own PDF reader (new in this release) ran in the server, where a small crafted PDF in a mail, a chat or Files could take the server's memory or keep its attachment readers busy for good. PDFs are now read by the `ocr-worker` process with the OCR worker's limits (`OCR_MEMORY_MB` of address space, CPU time, no files written), stopped when the attachment's time (`EXTRACT_TIMEOUT_SECS`) is up; the reader also stops itself at that time. A PDF over the limits is tried again later and then given up on, like one that times out. This holds in every build; PDFs attached to attached e-mails are no longer read. Chat files now have the same time limit as mail attachments. See [attachment search](docs/search.md#what-rave-reads).
- **Files thumbnails.** Each user has at most one PDF or HEIC conversion running at a time, plain picture thumbnails no longer wait behind them, and a file whose conversion fails twice (out of time or memory) is remembered as having no thumbnail instead of being converted again on every view.
- **Chat files in Files.** When an account's chat client is not running (chat turned off on the server, not started yet), its files are not listed: the messages and history you removed could not be checked, and came back in the list.

### Known issues

- **Encrypted Messenger chats still don't come through** with the pinned mautrix-meta (v0.2611.0). The bridge release with the fix is expected within days and comes in a patch release.
- **WordCraft is a temporary build** from [a fork release](https://github.com/henrikekblad/wordcraft/releases/tag/rave-0.21.0-fonts1): WordCraft 0.21.0 plus the font-picker fix from [wordcraft#8611](https://github.com/storytold/wordcraft/pull/8611) and [craft-libs#9143](https://github.com/storytold/craft-libs/pull/9143). Rave goes back to the signed upstream release once it has the fix.
- **The editors are beta, picture editing (PhotoCraft) is experimental.** Spreadsheet (xls, xlsx, ods) and ODP previews still need the optional Gotenberg (`compose.office.yml`); without it those files download.
- **Video thumbnails** need ffmpeg (the all-in-one image has it; the Docker stack's Rave image does not).
- **Files is personal for now:** no sharing ([#118](https://github.com/henrikekblad/rave/issues/118)) and no desktop sync ([#119](https://github.com/henrikekblad/rave/issues/119)) yet.

Thanks to @Slugger (#100, #109, #111, #112, #113), @cdn4lf (#106, #110), @simtrax (#122) and everyone else who opened issues, and to the [ArtCraft](https://github.com/storytold) project for the editors.

## [0.17.0] – 2026-12-14

### Added

- **Remove a whole conversation from your own history** ([#31](https://github.com/henrikekblad/rave/issues/31), [#82](https://github.com/henrikekblad/rave/issues/82)). In the chat list's menu, or Settings → Chat → *Manage chat history*: the conversation leaves your own Rave history (timeline, room list, search, notifications) without deleting it for anyone else. Messages that arrive afterwards show as usual, and a conversation you have already left can be removed too. Works with the stack's homeserver and with external Matrix accounts (Synapse and others). See [chat](docs/chat.md).
- **Passkeys in the Android app** ([#87](https://github.com/henrikekblad/rave/issues/87)). Rave serves `/.well-known/assetlinks.json` and accepts the app's sign-in when passkeys are configured. Android checks that file from the internet, so the server must be reachable with a valid certificate. Only the Play Store app is trusted by default; `PASSKEY_ANDROID_APPS` adds others (such as a self-built test app). See [apps](docs/apps.md).
- **Import the whole account from any IMAP server, with all its folders** ([#97](https://github.com/henrikekblad/rave/issues/97), reported in [#96](https://github.com/henrikekblad/rave/issues/96)). *Mail from before → The whole account* was Gmail only; other accounts could only fetch the inbox's last few days. It is now offered for every IMAP account (Outlook / Microsoft 365, Yahoo, iCloud, Fastmail, Proton Mail Bridge, Dovecot, hosting providers), when adding one and on its card. The card lists the account's folders with their messages and where each goes here: the inbox to the Inbox, Sent, Archive, Junk and Trash to the folders here with the same use (by their SPECIAL-USE mark or a well-known name), every other folder to a folder of the same name here, made when missing, with its subfolders and non-ASCII names, optionally under one folder of its own (*Put the account's own folders under*). Trash and Junk come only when ticked (also a second folder with such a name, folders under them, and any folder that would land in the Trash or Junk here), drafts never (they are counted). It runs like the Gmail import: in the background, newest first, Stop and Resume (also after a restart), the daily download budget (`FETCH_IMPORT_DAILY_MB`), no notifications for old mail, and nothing twice: not what the ongoing fetch or *The last few days* already brought, not mail that is here already or that you deleted here on purpose, and not again after the server renumbers a folder. The account is only read (nothing marked read, moved or deleted there), and messages marked deleted there are not imported (they are counted); read, starred, answered and keywords (as tags) carry over with the original arrival time. A message the server files in two folders comes into both, or once when the server marks it as one message (OBJECTID). When the server throttles or has too many connections open, the import waits minutes, not hours (a single damaged message the server always answers that way is recorded as failed after a few tries instead of holding up the rest); a folder it will not open for now is tried again, and a folder it refuses for good (or that cannot be made here) is left out and listed on the card under *Not everything was imported*, also once the import is done. *The last few days* now says it is the inbox only. Gmail's import is unchanged (V146, V147). See [other accounts](docs/other-accounts.md#importing-a-whole-account-from-another-server).
- **Contacts: import and export CSV** ([#90](https://github.com/henrikekblad/rave/issues/90)). *Import* in Contacts now takes `.csv` files next to `.vcf`: Google Contacts and Outlook exports and plain spreadsheets (`name,email,phone`) are recognised by their header row, and for any other layout a short mapping step shows the first rows and lets you say which column is the name, email, phone, company, notes, groups or birthday. UTF-8, UTF-16 and Windows-1252 files (older Outlook) are read, with commas or semicolons (as Excel writes in many countries) between values; several addresses and phone numbers per contact, with their kinds, and notes with line breaks come along. As with vCards, a contact already in Rave with the same address is updated with what it lacks, not doubled, and the result says how many were added, updated and skipped. Google's *Labels* and Outlook's *Categories* become contact groups, and vCard imports now do the same with a card's categories. *Export* is now a menu: all contacts, or the group whose chip is chosen, as vCard or as CSV in Google's layout, ready for Gmail or a spreadsheet; both write the contacts' groups. See [Contacts](docs/contacts.md).
- **Create a filter from a search or a message** ([#88](https://github.com/henrikekblad/rave/issues/88)). The filter button in the search bar (also at the foot of the search tips) opens the filter editor with the search already turned into conditions: `from:`, `to:`, `cc:` and `subject:` as "contains" (with `-`, "does not contain"), `has:attachment` as the attachment check, and the free text as the new condition *Subject or body (preview) contains*, one per word or quoted phrase, which Rave's own filters check (also in the Settings editor; not for a server-side Sieve script, where the words are listed as not used). What a filter cannot check (folders, dates, `is:`, `tag:`, `filename:`, `has:invite`) is listed as not used. A message's ⋯ menu has *Filter messages like this*, with its sender or anyone at the sender's domain. It is named after what it does, such as *From @example.com → tag Receipts*, until you type a name. Rules made from a search, a message or a filter suggestion go before your other rules (at the top of the Sieve script on the server, after *Spam senders*), so an older rule that files mail into the inbox does not take its messages first, and when it moves or deletes, *Stop processing further rules* starts ticked, so a later rule does not file the same message a second time. The filter editor (here and in Settings) warns when a rule above the one you edit already moves the same messages or stops further rules for them. Tick *Also apply to the N messages that match now* to run the new rule over the mail that is already there, as a job with progress and Stop (and Undo for a move), like *Select all N matching*: the search's results while the conditions are still the search's, otherwise what the conditions match (within the search's folders and dates), and either way only what the filter would have seen on arrival: mail in the inbox (and in the folder the search names with `in:`), never Sent, Drafts or other folders, and never mail from your own addresses; forwarding is only for new mail. A filter made from a search by name (`from:"Alice Smith"`) files that sender's later mail too: *From contains* looks at the name as well as the address, in Rave and on the mail server. When your filters also run on the mail server (ManageSieve), the editor warns when a rule the server runs files the mail before a new rule only Rave can run would see it, and *Stop processing further rules* says when a rule below forwards or answers mail. A rule made first stays below your own spam tests at the top of a server-side Sieve script, and changing or deleting a rule in Settings is refused with a note when the server-side script changed meanwhile (another tab, Roundcube), instead of hitting another rule. Ticking *Also apply* just after an edit waits for the new count instead of skipping it. When your filters also run on the mail server (ManageSieve), a rule that can only run in Rave (body, subject-or-body or regular-expression conditions, tags) says so in the editor. See [Mail](docs/mail.md#filters-and-vacation).
- **Empty Trash and Junk automatically** ([#37](https://github.com/henrikekblad/rave/issues/37)). Settings → Accounts, in your mailbox's card: choose for the Trash and for Junk, each on its own, how long messages may stay (Off, 7, 14, 30, 60 or 90 days; off until you turn it on). Once a day older ones are deleted for good, on any mail server. Their age counts from when they were put in the folder where the server records that (Dovecot does), otherwise from their received date, so an old message moved to the Trash today may go at the next run; Settings tells you which applies. Before you turn a folder on or shorten its period, Settings shows how many messages would be deleted right away in each folder, and asks first when there are any. Only the folders the server marks as Trash and Junk (or the one by that name when none is marked) are touched, never another folder if one is missing, and only the old messages: other mail marked deleted stays; when the server refuses one of the searches that check this, nothing is deleted and the folder is tried again. A page left open with old settings (another window) cannot turn a folder on or shorten it without its count; a removal that fails halfway takes the deleted marks off again; by received date a message stays a day longer, as servers compare that date in its own time zone; a server clock far ahead deletes nothing. The last run's result is shown per folder; a failed folder is tried again within the hour. For connected accounts, mail expiring from the Trash counts as deleted on purpose (as emptying the Trash does), mail expiring from Junk never does, so a message wrongly in Junk never takes its original at the source with it (V144). See [Mail](docs/mail.md#reading-and-writing).
- **Filter suggestions** ([#89](https://github.com/henrikekblad/rave/issues/89)). When you keep moving mail from the same sender to the same folder, or giving it the same tag, a note after the move asks *"You often move mail from X to Y. Create a filter?"*. *Create filter* opens the filter editor with the sender (or anyone at its domain) and the move or tag, with *Also apply to existing messages* on offer; *Not for this sender* and *Never ask* turn it down. It takes at least 3 times to the same place within 30 days, and that place at least 80 % of where that sender's mail went (folders and tags counted apart); a domain only when at least 2 of its senders go there, never for webmail domains (gmail.com, outlook.com, hotmail, yahoo, icloud.com, proton.me, gmx, …). Nothing is suggested when a filter with that sender or domain and that action exists, and a suggestion comes at most once a week per sender. Only your own moves into your own folders and the tags you add count: not Archive, Delete, Junk or moves back to the Inbox, not your own mail (from your addresses, or out of Sent or Drafts; your own domain is never suggested), nor filters, *Select all N matching* jobs or AI agents (MCP). The counts are kept per sender in your own database for 90 days. Settings → Filters has a *Suggest filters* switch (off forgets the counts) and the senders and domains you turned down, each with Undo. See [Mail](docs/mail.md#filters-and-vacation).

### Changed

- **Dialogs behave the same everywhere** ([#95](https://github.com/henrikekblad/rave/issues/95)). Every dialog keeps the keyboard inside it, closes with Escape (the top one first), returns focus to what opened it and is announced to screen readers; on phones they open as sheets from the bottom or full screen. Confirmations are Rave dialogs instead of the browser's.
- **Clearer sign-in to Google Messages and other networks that sign in with a copied request** ([#99](https://github.com/henrikekblad/rave/issues/99)). The steps now say exactly how to find the request: open the developer tools' Network tab, type the site Rave names in the filter box (reload if nothing is listed), right-click the first request and choose *Copy → Copy as cURL* (in Firefox *Copy Value → Copy as cURL*), for Google Messages, Messenger, Instagram, LinkedIn, X and Slack's token and cookie. For Google Messages the Google account sign-in is the way to go; the QR code moved under *Other ways to sign in*, as only older versions of Messages still have the scanner under Device pairing. See [chat](docs/chat.md#signing-in-to-a-network).
- **`cc:` in mail search** ([#88](https://github.com/henrikekblad/rave/issues/88)). `cc:alice@example.com` finds messages with that address (or part of it) in Cc, and `-cc:` leaves them out, as `to:` does for To; before, `cc:` was searched as plain words. Search and filters now read it the same way.
- **Settings for the all-in-one image in a `.env` file** ([#86](https://github.com/henrikekblad/rave/issues/86)). Variables set in Dockhand's environment panel (and in other compose tools that write `.env`) never reached Rave, because the Synology compose file did not use them. It now passes every setting to Rave as `VAR: ${VAR:-default}`, so a `.env` next to `compose.yaml` sets them and wins over the file's defaults (a value typed into the file in place of its `${...}` still wins over `.env`), and the file works as before without one; Synology's Compose 2.20 has no optional `env_file`. The new [deploy/aio/.env.example](deploy/aio/.env.example) lists the optional settings, commented out with a line each: *Sign in with Google / Microsoft* and their redirect URIs, reverse proxy and passkeys, administrators, your own mail server, the chat, MCP and webhooks, Tika and Office previews, the `FETCH_*` limits; `docker run --env-file .env` takes it too. Variables Dockhand marks *secret* are not written to `.env`. To pass every variable in `.env`, also those the file does not list, add `env_file: .env` (the file must then exist). See [Synology](docs/synology.md#settings) and [the image](deploy/aio/README.md#with-a-compose-file).

### Fixed

- **Replying to a message you sent addressed the reply to yourself;** replies now go to its recipients, and the Reply-To header is followed (mailing lists, help desks, no-reply senders). Reply all leaves out all of your addresses (identities, aliases and connected accounts), not only the account's own, and keeps display names.
- **A compose window could open off the screen** when its remembered place was on a larger screen (a monitor or dock unplugged since). Movable windows (compose, the event window) now always open wholly on screen, and move back on when the browser window gets smaller.
- **Filters handed to the mail server (ManageSieve).** A filter moving mail to a folder with non-ASCII letters (*Räkningar*) or `&` made the server file into a new folder with a garbled name; Delete filed into a new folder named "Trash" on accounts whose trash is called otherwise (*Deleted Items*, *Papperskorgen*), also in Rave's own filters. When the server did not take the filters (down, or refusing the script), no new mail was filtered at all until a later save got through; Rave now filters it with every rule until the server has them, and two saves close together can no longer leave the older rules on the server. In a server-side Sieve script (`SIEVE_SCRIPT`) Delete moves mail to the Trash, as elsewhere in Rave, instead of discarding it for good.
- **Filters by sender domain or regular expression with ManageSieve.** With Rave's own filters handed to the mail server's Sieve (`SIEVE_HOST` without `SIEVE_SCRIPT`), a condition "domain is" / "domain contains" or "matches regex" was left out of the Sieve script while Rave skipped the rule as one the server runs: a rule with only such a condition ran nowhere, and one with more ran on the others alone. Domain conditions are now written as Sieve `address :domain` tests; regex conditions (and rules without conditions) keep the rule in Rave.
- **Signed mail from an older browser tab lost text after a line starting with `--`:** a `-- `
  signature delimiter or an `-----Original Message-----` line cut off everything below it. The
  whole text now goes out.

### Known issues

- **Encrypted Messenger chats still don't come through** with the pinned mautrix-meta (v0.2611.0).
  The bridge release with the fix comes in a patch release as soon as it is out.
- **Importing a whole account from servers that offer OBJECTID** (Fastmail, Cyrus) is untested on a
  real server; Dovecot and other servers without it are tested.

Thanks to @Slugger (#82, and #100 coming in 0.18), @meiser79 (#91, #94), @cdn4lf (#86, #87, #99),
@nitrostudios (#96) and everyone else who opened issues.

## [0.16.0] – 2026-12-13

### Added

- **Connect claude.ai and other apps to Rave's MCP with OAuth** ([#73](https://github.com/henrikekblad/rave/issues/73)). Connectors on claude.ai and in the Claude apps, and other MCP clients that sign in, can now connect without a token pasted by hand: add a custom connector with Rave's MCP endpoint (`https://<your Rave>/api/mcp`), sign in to Rave, and pick what the app may do on Rave's consent dialog (the same permissions as agent tokens; nothing ticked for an app you never connected, sending never, and allowing sending asks for your password again). The dialog shows the name the app gave itself as just that, and where it sends you back to (scheme, host and port), flagging look-alike letters. The connection appears under Settings → AI agents as a *Connected app* and works exactly like an agent token: scopes you can edit, the activity log, rate limits, 90-day idle expiry, revoked by *Revoke* or a password change. OAuth 2.1 per the MCP authorization spec: protected resource and authorization server metadata, dynamic client registration (https or loopback redirect URIs, limited per address), authorization code with PKCE S256 only, hour-long access tokens bound to the MCP URL, rotating refresh tokens with reuse detection (a refresh token presented twice at once within a minute is refused without disconnecting), revocation; only hashes are stored. Beta, off by default: turn it on with `MCP_OAUTH_ENABLED=true` and Rave's public address in `WEBAUTHN_RP_ORIGIN` (without it OAuth stays off, with a warning at start) (V013, V014, server database). See [AI agents](docs/mcp.md#connecting-with-oauth-claudeai-connectors).
- **Agents make filters that file and tag** ([#74](https://github.com/henrikekblad/rave/issues/74)). With the new permission *Change filters* (`filters.write`, not ticked for new tokens) an AI agent can create filters (`create_filter`) that move mail to a folder, tag it, mark it read or star it, on the conditions Rave's filter editor has; forwarding, replies, deleting, rejecting and Sieve text are refused, and so is filing into the trash. Folders and tags must exist, and agents may have at most 50 filters. Agents change or delete (`update_filter`, `delete_filter`) only filters an agent made, never yours, and not one you have made do more. The filters are written as the settings write them (Rave's list and ManageSieve, or your Sieve script on the server, where a `# rave:agent` comment marks them), run after your own, and are marked *agent* in Settings → Filters; `list_filters` gives each filter's id and whether an agent made it (V140). See [AI agents](docs/mcp.md#filters).
- **Agents write HTML drafts with attachments** ([#75](https://github.com/henrikekblad/rave/issues/75)). The MCP tools `create_draft` and `draft_reply` take an HTML body (`html`), sanitized by Rave (no scripts, forms, frames or style sheets; links and images only to the web and mailto), with the plain-text version made from it unless the agent gives one; an HTML reply quotes the original as HTML. They also take `attachments`: files from your mail (by folder, uid and the attachment's id, which `get_message` now lists; needs `mail.read` as well) and small files given inline as base64 (512 KB each, 700 KB together; 20 files and 25 MB in all). `draft_reply` can take the original's attachments along (`forward_attachments`, needs `mail.read`). The files go on the draft as files you attach yourself, so you see them when you open it; drafts stay drafts, and sending is unchanged. See [AI agents](docs/mcp.md).
- **Agents archive cards and release boards** ([#69](https://github.com/henrikekblad/rave/issues/69)). The MCP tool `release_board` (`tasks.write`) does what *Archive done as release…* does: every card in a board's Done column gets the milestone (an existing one by name or id, or a new name) and is archived, and the milestone is marked released (on `date`, default today); it answers how many cards were archived and the milestone. `update_task` takes `archived: true` or `false` to archive a single card or bring it back, the board's own way, so shared boards, the card's history and webhooks see it as when it is done in Rave. On a shared board only managers release. See [AI agents](docs/mcp.md).
- **Changes on shared boards since you last looked** ([#65](https://github.com/henrikekblad/rave/issues/65), [#66](https://github.com/henrikekblad/rave/issues/66)). Cards someone else changed since you last looked get a dot and a short reason (*New*, *Assigned to you*, *Moved from Next*, *2 new comments*, *Edited*; who did it on hover), and each column's header counts them. Opening a card takes its mark away, *Mark all as seen* above the board the rest. *Changed (N)* in the board's toolbar (or a click on a column's count) shows only the changed cards, and turns itself off once all are seen. The Tasks icon counts the changed cards on all your shared boards, like unread mail, and updates live (no push); with a count, clicking it opens the next board with changes with only those cards shown, and its right-click or long-press menu has *Mark all as seen* (asks first) and each board with changes. What you have seen is kept on the server, so phone and computer agree. Changes AI agents make with your own account count as someone else's: their card changes are now marked as an agent's in the board's events (`via`), as their comments already were. Agents see the same in `list_tasks` (`change`) (V136). See [tasks](docs/tasks.md#changes-since-you-last-looked).
- **Activity log per shared board** ([#67](https://github.com/henrikekblad/rave/issues/67)). *Activity* above a shared board gathers every card's history and comments, newest first, with older entries loading as you scroll: filter by kind (new, moved, comments, assignments, deleted, edited, archived) and by person, agent changes marked; a row opens its card (cards no longer on the board are shown, not opened). The side panel on a wide screen, the whole screen on a phone. A line marks what came *since your last visit* (the last time you had the board open, on any of your devices; V138). AI agents read it with `list_board_activity` (`tasks.read`, as untrusted data). See [tasks](docs/tasks.md#activity).
- **Mail webhooks for other folders than the inbox** ([#77](https://github.com/henrikekblad/rave/issues/77)). A webhook's *New mail* now chooses its folders: *Inbox only* (the default, as before), *All folders* (all but Sent, Drafts, Trash, Spam and Gmail's virtual folders) or *Folders I pick* (any, Sent and Spam too). It fires for mail a filter files into such a folder (the server's Sieve or Rave's own rules) and for mail fetched from another account into it, never for mail you move there yourself (in Rave, through an agent, or with another mail program); a hook beyond the inbox gets each message once, whatever folder it shows up in. `folder` in the event says where it landed. Only mail that arrived after the hook began to cover the folder counts (V139). See [webhooks](docs/webhooks.md#which-folders).
- **Agents work with every calendar, and with guests** ([#76](https://github.com/henrikekblad/rave/issues/76)). The MCP tool `list_calendars` (`calendar.read`) lists the calendars Rave shows (Rave's own, Google, CalDAV, Outlook / Microsoft 365, subscriptions) with whether events can be added and who tells guests; `create_event` takes its `calendar_id` to add the event there instead of Rave's own calendar. `create_event` and `update_event` take `attendees`, and agents now change and delete meetings you organize (invitations and other people's meetings stay refused). Guests are told as in the app (Google, Outlook or a CalDAV server that handles invitations mails them; Rave's own calendar mails nobody), and only when the token also has `mail.send`, counted against its send limit: without it a Google event is saved with its guests and Google is asked not to mail them, while Outlook and inviting CalDAV servers are refused. The result says whether the guests were told. See [AI agents](docs/mcp.md#events-with-guests).
- **Russian** ([discussion #80](https://github.com/henrikekblad/rave/discussions/80)). Rave's interface is now in Russian too, translated by Andrey (mirnuy02a); choose it under Settings → Appearance, or *Automatic* picks it for a Russian browser. Corrections from native speakers are welcome ([translating](docs/translating.md)).

### Changed

- **Rave says when Sign in with Google / Microsoft is only half set up** ([#86](https://github.com/henrikekblad/rave/issues/86)). With some but not all of `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` and `GOOGLE_REDIRECT_URI` set (or the `MICROSOFT_` ones), the button simply did not appear. Rave now logs one warning per provider at start naming the missing variables (never their values), and a redirect URI the provider would refuse: not https (http only to localhost) or without a host, such as `https:///api/...` from an empty `RAVE_DOMAIN`; such a provider is not offered, for mail nor for Google calendars, instead of failing at Google or Microsoft. Administrators see the same under Settings → Status, *Sign in with Google / Microsoft*: *Offered*, *Not set up* or *Not offered* with the reason. See [other accounts](docs/other-accounts.md#sign-in-with-google--microsoft-oauth-20).
- **`X-Frame-Options: DENY` on every page** ([#73](https://github.com/henrikekblad/rave/issues/73)), on top of the Content-Security-Policy's `frame-ancestors 'none'`. With `CSP_ENABLED=false`, which some installs use to show Rave in a frame of their own (a Home Assistant panel), pages can still be framed; only an app's OAuth consent page, however its address is written, never can. The public demo (`DEMO_MODE`, `DEMO_FRAME_ANCESTORS`) is unchanged.
- **The Chat icon shows your chats; nothing is read until you open one** ([#83](https://github.com/henrikekblad/rave/issues/83)). Clicking Chat in the left rail (or the bottom bar on a phone) with unread chats opened the one that had waited longest straight away and marked it read, and on a phone skipped the list for a full-screen chat. From mail or another view it now shows the chat list with no chat open (on a phone, the list); only once you are in chat does a click open the next unread chat, as before. The Tasks icon works the same way: the first click shows Tasks, a click in Tasks opens the next board with changes. See [chat](docs/chat.md) and [tasks](docs/tasks.md#changes-since-you-last-looked).
- **WhatsApp: the bridge links as Chrome on Windows.** WhatsApp's linked devices showed it as "Rave" with an unknown browser; it now looks like an ordinary WhatsApp Web session, which users report draws fewer account suspensions. Applies to new links (link WhatsApp again under Settings → Chat to change an existing one).
- **Easier board upkeep for agents** ([#72](https://github.com/henrikekblad/rave/issues/72)). *Archive done as release…* (in the app and the MCP tool `release_board`) takes only the cards in Done that have this milestone or none; cards planned for another milestone stay in Done, and the dialog counts both. `update_task` takes `notes_append` to add a line to a task's notes without reading them first (written onto the notes as they are then; on a shared board only the notes go out). The new tool `update_tasks` (`tasks.write`) makes up to 50 `update_task` changes in one call, counted once against the token's rate limit, with ok or the error per change. `list_tasks` comes by list and card number in pages of 200 (`cursor`, `next_cursor`) and filters `archived` (`include`, `exclude`, `only`). See [AI agents](docs/mcp.md).
- **Notification levels per board** ([#68](https://github.com/henrikekblad/rave/issues/68)). *Notify me* in a shared board's people dialog is now *Notifications* with three levels: *Off*, *Only me* (what concerns you: assigned to you, a comment on your card, a mention; the default, and what *Notify me* on becomes) and *Everything*: also everyone else's changes on the board, your agents' included, bundled into at most one notification per board every 10 minutes that sums up who did what (*Alex moved 3 cards, commented on #42*), in Rave and by push. Your own changes never notify (V137). See [tasks](docs/tasks.md#comments).
- **The demo's example accounts are labelled *Demo account*, not *Off*** ([#85](https://github.com/henrikekblad/rave/issues/85), the demo part). In the public demo, Settings → Accounts listed the example Gmail and work accounts as *Off* while the inbox showed their mail, which made the merged inbox look mocked. They now carry a *Demo account* chip with a line saying their mail is already in the demo's inbox and the demo doesn't connect to real servers, and the address table names them *(demo account)* instead of *(off)*. Outside the demo nothing changes.

### Fixed

- **Boards on a phone: back from a card lands on the same column.** Opening a card from a board's second or later column and going back showed the first column again; the column you were on is now kept, scrolled where you left it (with as many cards shown as before), for each board while the page is open.
- **Sent shows a message as soon as it went out** ([#84](https://github.com/henrikekblad/rave/issues/84)). After sending, Sent could still show the list from before (until it was opened a second time, or for up to half a minute), also when it was open. Its list and count now refresh when the message has actually gone out, not when it was queued (undo send and *Send later* wait for that), and the copy in Sent is fetched at once instead of at the next check. Sent's count could also drop from one opening to the next (359 to 206 in the demo): the first list shown, from the folder list, counted messages while the list counts conversations; both now count conversations.
- **The list's count says conversations in conversation view** (follow-up to [#84](https://github.com/henrikekblad/rave/issues/84)). With conversation view on, the count above the mail list is the number of conversations, but it read "N messages". It now says "N conversations", and "N messages" when conversation view is off and in a tag's list, which have a row per message. Search keeps its count of results.
- **Lists show their bullets and numbers while writing mail.** Bulleted and numbered lists (pasted, or made with the toolbar) were shown without bullets or numbers in the composer, a reply's quote and a signature's preview, though the mail itself had them.
- **Chat: what you were writing is kept when you switch away.** Text in a chat's composer (and in a thread's) was lost on going to another room, to mail or to a board; it is now back when you return to that chat, until you send it. Kept in the browser's memory only, so a reload clears it.
- **Google Messages: no more "sign in in the Rave app" offer.** Google refuses sign-ins inside an app's WebView ("Couldn't sign you in"), and Google Messages signs in with a Google account, so the Android app's sign-in and the tip pointing to it are no longer shown for it; the sign-in hint also says to use Firefox, as Chrome and Edge bind Google's cookies to the device and the bridge's copy soon stops working.
- **Gmail: clearer help when Google refuses the password, and a fair import estimate** ([#78](https://github.com/henrikekblad/rave/issues/78)). Google's normal password does not work for mail in other apps, and its app passwords only appear once 2-Step Verification is on; the hint when adding a Gmail account now says so, and it also shows next to the error when Gmail refuses the password (adding the account or *Test connection*). The setup guides say the same. Importing a whole account that fits in Gmail's daily allowance now says *less than a day* instead of *about 1 day*.
- **LXC: the mail backup no longer refuses after a copy that failed partway** ([#81](https://github.com/henrikekblad/rave/issues/81)). `rave-admin mail-backup run` took the messages a failed or stopped copy had already saved for mail delivered here, and refused (*… came after the last copy …*) until `--force`. It now counts deliveries from where the last copy attempt ended, failed or not (also when the run is stopped), and mail really delivered here after that still stops the copy. When `doveadm backup` exits 2 (mail came in on the other server during the copy), it is run again straight away before the copy counts as failed.

### Known issues

- **Encrypted Messenger chats still don't come through** with the pinned mautrix-meta (v0.2611.0).
  The bridge release with the fix (expected around 16 December) comes in the next patch release.
- **OAuth for agents is new and off by default** (`MCP_OAUTH_ENABLED=true` turns it on); treat it as
  beta.

Thanks to @Slugger (#62, #63 and the issues behind several fixes), Andrey (@mirnuy02a) for the
Russian translation, Adam for the first-look feedback behind #83–#85, @cdn4lf (#86) and everyone
else who opened issues.

## [0.15.0] – 2026-12-12

### Added

- **Remove chat messages from your own history** ([#31](https://github.com/henrikekblad/rave/issues/31)). *Select messages* in a message's menu picks several, and *Remove from Rave* takes them out of your own Rave history (timeline, search, saved messages, kept copies) without deleting them for anyone else; private reminder tasks made from them go too, other linked private tasks only if you say so. Up to 500 messages per request; the app sends a larger selection in parts (V135). See [chat](docs/chat.md#remove-messages-from-rave).
- **Comment counts on tasks.** Board cards show how many comments they have beside the checklist, and tasks in the API and in `list_tasks` for agents have `comment_count` and `last_comment_at`, counted from what Rave holds (on a shared board, the comments it has seen in the room) without asking the chat server per task (V131). See [tasks](docs/tasks.md#comments).
- **Mute a conversation, and follow-up reminders** ([#47](https://github.com/henrikekblad/rave/issues/47)). *Mute conversation* in the reading pane's *⋯* menu, the selection bar or with `m` (Gmail set; `k` in the Thunderbird set, like its *Ignore thread*) archives the conversation from the inbox, and new replies in it skip the inbox from then on: archived and marked read, with no notification, push or `message.received` webhook. That holds for mail fetched from other accounts and mail the server's Sieve filters leave in the inbox. Muted rows show a crossed-out bell; *Unmute* in the same places (or Undo right after) ends it. *Remind me if no reply…* on a message you sent (the *⋯* menu), or the bell beside *Send* while writing, picks 1 to 14 days: if nobody has replied in the conversation by then, the message comes back to the top of the inbox, unread, with a note (*No reply in 3 days*) and a notification, like a snooze. A reply cancels it; the note has *Dismiss*, a waiting reminder *Cancel reminder* (V129). Only new replies leave the inbox: mail you move back, a woken snooze and mail from before the mute stay, and muted mail is marked read only once it is in the archive. A reminder brings back the very message it was set on (or its copy in Sent), never someone else's mail with the same Message-ID, and ends when that message is only in the trash; replies count by when they arrived, and mail from your connected accounts is yours (V133). See [Mail](docs/mail.md#mute-and-follow-up-reminders).
- **Select all N matching** ([#46](https://github.com/henrikekblad/rave/issues/46)). Once every loaded row of a folder or a search is selected, a line above the list offers *Select all 5,000 matching*, as in Gmail: the whole folder (with its year, account and quick filters) or every message the search finds, operators included. Archive, delete, move, mark read or unread, star, mark as junk, and add or remove a tag then run on the server over all of them, in batches, as a background job: a card shows the progress live and has *Stop*, the list follows as it goes, and a job cut short by a restart goes on where it was. When it ends a notice says how many were done, with *Undo* for a move (back where they were). Undo says when it can move back only part of a move (the server did not report where every message went), or none. Delete moves to the trash; only the trash itself (not a subfolder named *Trash*) is deleted for good, after a confirmation with the number. When mail came or went since you saw the number, Rave asks again with the new one; when the server renumbers a folder the job and its Undo stop rather than touch other messages. Not offered for a search whose results include the mail server's own full-text hits (they are not in the set). *Export as mbox* then saves the whole set. The selection bar also gained *Mark as junk* and *Remove tag* for the selected rows. See [Mail](docs/mail.md#reading-and-writing).
- **Export as mbox** ([#49](https://github.com/henrikekblad/rave/issues/49)). *Export conversation (mbox)* in the reading pane's *⋯* menu saves a whole conversation as one `.mbox` file, named after its subject; *Export as mbox* in the selection's actions saves the selected messages (also search results across folders), and *Export folder (mbox)* in a folder's menu every message in the folder. Each message is the mail server's original, attachments included, in the mboxrd format that Thunderbird, Apple Mail and mutt import. The file downloads as it is made, so large folders work and the browser can cancel the download. Not in the public demo. See [Mail](docs/mail.md#reading-and-writing).
- **Comments on tasks and board cards** ([#41](https://github.com/henrikekblad/rave/issues/41)). The open task has *Comments* at the bottom of its panel. On a shared board they are an end-to-end encrypted thread in the board's chat room, which Element and other Matrix apps show as an ordinary thread under a *Comments on "…"* note (replies written there show on the card), written with the chat's composer: formatting, @mentions of the board's members, files, pictures and voice clips, with the card's files gathered under *Files*. *History* puts who added, renamed, moved, assigned, archived or deleted the card, and when, between the comments. You are notified (in Rave and by push) when someone else assigns a card to you, comments on a card of yours or mentions you; *Notify me* in the board's people dialog turns that off per board. Tasks of other lists keep their comments in Rave. AI agents read comments with `list_task_comments` (`tasks.read`, as untrusted data) and add them with `add_task_comment` (`tasks.write`, marked as an agent's). See [tasks](docs/tasks.md#comments).
- **Links between cards** ([#45](https://github.com/henrikekblad/rave/issues/45)). In the open task, *Links* links a card to others of the same board by their numbers: *is blocked by*, *blocks* or *related to*; both cards show the link, each opening the other. A card blocked by one that is not done has a red *Blocked* mark on the board and in the list, and moving it to *Done* or ticking it off asks first. On Rave's own and CalDAV lists links are `RELATED-TO` lines in the tasks (`RELTYPE=DEPENDS-ON` for *is blocked by*), so a CalDAV server keeps them; on a shared board they are part of the card, so every member sees them; Google lists keep them in Rave. AI agents see `links` and `blocked` in `list_tasks` and set links with `update_task`; task webhooks report link changes (V128). See [tasks](docs/tasks.md#links-between-cards).
- **Labels, milestones and card numbers on boards** ([#42](https://github.com/henrikekblad/rave/issues/42)). Every board (Rave's own lists, CalDAV and Google lists, shared boards) numbers its cards (*#12*), and `#12` in a card's notes links to that card. *Labels & milestones* above a board names coloured labels and milestones (releases, with a date and open or released); the open task ticks labels and picks a milestone, and cards show them. *Archive done as release…* above the Done column gives every card in it the milestone and archives them, and the archive is grouped by milestone ("0.14 (12 Dec, 14 cards)"). Filters by label and milestone above the board, and `label:`, `milestone:` and `#12` in the task search. On Rave's own and CalDAV lists labels are the tasks' categories, so other apps see them; on a shared board everyone sees the same labels, milestones and numbers, which only managers define. AI agents see and filter them in `list_tasks`, set them with `create_task`/`update_task`, and define them with `set_board_labels` and `set_board_milestones` (V125). See [tasks](docs/tasks.md#labels-milestones-and-numbers).
- **Webhooks for tasks.** Settings → Webhooks has four more events: *Task added*, *Task changed*,
  *Task done* and *Task deleted*, for your own lists (Rave's own, CalDAV, Google Tasks) and shared
  boards, including changes by other members of a board (`by` names who: `me`, their Matrix ID,
  or `sync` for another app's change in a synced list). Each event has the list, the task's title,
  column, assignees, labels, milestone and due date, which fields changed and what they were,
  and a link that opens the task in Rave; the notes only if you tick that for the hook. Changes
  made close together come as one event per task. Loading a list or board for the first time and
  *Share…* send nothing, and storms are summed up: more than 20 events at once, or over 60 a
  minute for a hook, come as one `task.many_changed`. Signed, queued and retried like the mail and
  chat events. See [webhooks](docs/webhooks.md#task-events), with Home Assistant examples (V126).
- **Pick the trash folder of an other account whose server marks none.** Rave only moves mail at the source to the account's trash folder, and a server that marks no folder `\Trash` got no cleanup, no deletions passed on and no imported mail removed there. For such an account the card now offers *Choose trash folder*: its folders are listed with the likely ones first (*Trash*, *INBOX.Trash*, *Deleted Items*, *Papierkorb*, *Corbeille*, *Papperskorgen*…), and the folder picked, after a confirmation that mail will be moved there, is used by all three. It is checked at every run: once gone, nothing is moved and the card says so until another one is picked. A folder the server marks itself always wins, and pointing the account at another server or login forgets the choice (V127). Mail at the source is still never expunged outright. See [other accounts](docs/other-accounts.md#the-trash-folder-at-the-source).
- **Example boards in the public demo.** The demo seeds a *Website relaunch* board (its own columns, labels, a released milestone with archived cards and an open one, links, checklists, comments) and a small *Garden project* board, and visitors can now try labels, milestones, *Archive done as release…* and comments there. See [tasks](docs/tasks.md#in-the-demo).
- **Sender check** ([#48](https://github.com/henrikekblad/rave/issues/48)). A small shield next to the sender shows whether the mail server that received the message verified it (DKIM, SPF and DMARC from its `Authentication-Results` header), with the details on a click; a note above the message warns when DMARC failed, when the display name borrows a contact's name, another address or one of your own domains, or when the sender's domain only looks like one you write to or a well-known brand (`paypa1.com`, `exarnple.org`, letters from another alphabet). Nothing is blocked. Only a server you trust counts, since anyone can write such a header: the administrator names the receiving server in `TRUSTED_AUTHSERV_IDS`, or you choose *Trust &lt;server&gt;* on a message; for mail fetched from Gmail and Outlook.com the provider's own results are used, only for messages that carry the token Rave wrote when it fetched them (`X-Rave-Fetch-Token`, kept with the fetch record), so direct mail cannot pass for fetched mail; Microsoft's results only for mail Exchange marks as from outside the organization. A server that writes one header per check (OpenDKIM, OpenDMARC, an SPF milter) has them read together. Mail claiming to come from your own address is checked too (only what you sent yourself has no shield). Real providers (`ymail.com`, `email.com`) are no look-alikes of Gmail (V130, V134). See [Privacy and security](docs/privacy-security.md#sender-check).
- **Chat: people's profiles, and mentions from a name.** A click on a sender's picture opens
  their profile beside the chat (over it on a phone), as in Element: picture, name, their Matrix
  ID with a copy button, the network and, for someone on a bridged network, their phone number or
  handle when the bridge gives it; the linked contact (open its card, link, change or unlink); and
  *Send message* and *Mention*. A click on a sender's name puts an @-mention of them in the
  composer at the cursor. The sender's menu (right-click or press and hold) adds *View profile*
  and *Copy Matrix ID*. For the main and your own Matrix account. See
  [chat](docs/chat.md#what-you-can-do).
- **Chat: typed and pasted @names become mentions.** Sending a message with `@Name` that was not picked from the @ list (typed out, or pasted from elsewhere) now mentions the person when the name fits exactly one member of the chat: a whole display name in any case (the longest first), a unique first name or Matrix ID local part, or a full Matrix ID. The message goes out as if they had been picked (`@Full Name`, a pill and `m.mentions`), so they are notified and bridges pass the mention on; ambiguous names, your own, `@` in mail addresses, code and links stay text, and so does anything in doubt: a whole name that is also someone else's first name, a name the next word may go on from, a match only through look-alike letters, `@all`/`@here`/`@room`, and a first name alone in big chats whose members Rave has only in part. In threads and edits too. See [chat](docs/chat.md#remove-messages-from-rave).
- **Shared boards are easier to find from Chat.** Board rooms don't show in Chat; find them under Tasks. While you have a board invitation (on either chat account) a small line at the top of the chat list says so, *Board invite: Garden — boards are under Tasks*, with *Open in Tasks* (which shows the invitation there) and × to hide it for that invitation in this browser. A board you join, whether under Tasks, through its address in Chat or by accepting it in another Matrix app while Rave runs, brings a notice once, *"Garden" is now under Tasks*, with *Open*; boards you make or share yourself, and those already there at start, don't. See [tasks](docs/tasks.md#shared-boards).

- **Share contacts to Rave.** A contact card (vCard, `.vcf`) shared from the phone's contacts app to the installed Rave app (the PWA or the Android app) opens Contacts instead of a new message: one contact fills in the new-contact form, several show a list to pick from; choose the address book and save. Exactly the cards shown and chosen are saved, with every address, phone number, birthday and postal address; vCard 2.1 from Android and Samsung (quoted-printable names like `=C3=85sa`) is read too. In Rave only, a card whose contact is already there only fills in what it lacks (`POST /api/contacts/import-cards`). See [apps](docs/apps.md).
- **Search the open task list or board.** A search field above a list or board finds its tasks as you type: words in the title or notes, `#12`, `label:` and `milestone:`, as in the search over all lists. See [tasks](docs/tasks.md#lists).

### Changed

- **Lighter builds for contributors.** Debug and test builds keep only line tables (much less memory and link time), and docs/development.md has a "Building on modest hardware" section with recommended VS Code settings in `contrib/vscode/`.
- **Adding tasks and contacts on phones.** Contacts and Tasks have a round **＋** at the bottom right on phones (above the tab bar, hidden while a contact, a task or the keyboard is up) in place of the *New* button; wide screens show *New contact* and *New task*. The long *Add a task* field at the top of a list is gone: *＋ Add task* at the bottom of a list adds quickly (Enter adds and keeps the field open for the next one, Escape closes it), and *New task* opens the full form. On a board *＋ Add card* at the bottom of a column opens that form with the column chosen. See [tasks](docs/tasks.md#lists).
- **The task panel, redesigned.** An open task now reads first: its title large and its notes formatted, with its properties as chips under the title (assignees, labels, priority, due date, milestone, links). A click on the title renames it; *Edit*, a double-click or `e` opens the notes editor. Each change is saved at once, with a brief *Saved* and *Undo*, instead of a Save button. People, labels and milestones are picked from a list with a search, so large boards stay usable, and managers can make a new label there; what a task does not have sits under *+ Add*, so a simple task stays simple. The header has the card number, a status button that moves the card between columns (or marks it done) and a *⋯* menu with *Move to another list…*, *Make subtask of…*, *Copy link*, *Archive* and *Delete*; a card imported from GitHub has a button to its issue. The comment box stays at the bottom of the panel, and a shared board's history is under *Comments | All*. New keys in the panel: `e`, `c`, `a`, `l`, `m`, `d` and Esc. A new task can also be written in the panel first (*New task*). Checklist items in notes sit beside their tick box again instead of a line below. See [tasks](docs/tasks.md#the-task-panel).
- **Moving mail on a server without MOVE.** Rave moved messages there with copy, mark deleted and a plain EXPUNGE, which also removed every other message marked deleted in the folder (as Thunderbird and Outlook leave them). It now uses UID EXPUNGE of just those messages on a server with UIDPLUS, and moves nothing on a server with neither (the error says why). A batch of *Select all N matching* that was copied but could not be removed from where it was is reported, not copied again.

### Fixed

- **Back from a contact on a phone returns to the contact list.** Opening a contact and going back (Android's back, the swipe-back gesture or the browser's Back) jumped to the previous tab, such as Mail. The open contact is now part of the address, so Back returns to the list and a link to `#/contacts/<id>` opens the contact.
- **Chat: joining a shared board's room by its link opens the board.** Join by address told someone who had accepted a board's invitation in Element that the room takes invited people only, although they were in it. A room you are in now just opens (also one joined in another app that Rave has not caught up with yet), and a shared board's room leads to Tasks: *Open in Tasks* shows the board (made there at once if it was joined elsewhere), an invitation to one is accepted as a board, and a board you are not invited to says to ask its owner for an invitation. With the server's chat account and your own Matrix account alike. See [chat](docs/chat.md#what-you-can-do).
- **No more "database is locked" when two things change the same account at once.** Saving contacts, calendar events, tags, connected accounts, imports and the rest waits for a write in progress (a sync, another tab, an agent) instead of failing with "database is locked"; changing a connected account, starting an import and recording a vacation reply are now one write each.
- **Shared boards: a card assigned or edited right after it was made keeps the change.** An AI agent's *create_task* with assignees on a slow chat server (matrix.org), or a title or notes changed at once in the web app, could be dropped when the card came back from the server, though the reply showed it. A card made with assignees now carries them in its first event, and a change made while an earlier one is being sent goes out after it.
- **Shared boards: card numbers no longer go round for ever.** A card another member's app numbered near the top (up to 1 000 000 000), and dated before the rest, made every new card take that number and Rave renumber it again and again. Such a number is now shown but not built on: new cards go on from the board's own numbers (and take the lowest free one once a board's numbers reach the top), a card is never renumbered to the number it has, and of two cards with one number the one whose change reached the chat server first keeps it, whatever date a member's app writes into the card. Your own renumbering shows as yours in task webhooks, not as the member whose card came in.
- **Shared boards: labels and links set by others at the same time stay.** Ticking a label or adding or removing a link in the open task sent all of the card's labels or links as the panel showed them, so one someone else had just set could be taken off again. Rave now sends what you added and took away. *Undo* no longer brings back an old value over a change made since (it says so instead), also for a card moved on to another column.
- **Shared boards: card comments and notifications can no longer be flooded.** Rave takes a card's comment thread start only from a member who may change cards, for a card the board has, and keeps at most two besides the one the card names; a burst of comments reloads a card's comments once, and you get at most one notification a minute from each member of a board.
- **Shared boards: joining one by its address keeps to the limit of 50 boards**, says so instead of a server error when another board was joined at the same moment (leaving the room again), and shows where the board went when it was joined from a matrix.to link.
- **Tasks: moving a task to another list keeps its comments**, and a list kept again into one kept earlier (the same list switched off and on) keeps the comments of tasks that list already had and gives tasks whose numbers are taken there new ones.
- **Task webhooks: no task event is lost when queueing it fails.** The changes are taken only together with the events queued for them, so a busy or full database leaves them for the next try.
- **Shared boards: an invite accepted in another Matrix app shows as a board within seconds** ([#44](https://github.com/henrikekblad/rave/issues/44)). A board invite accepted in Element or another app while Rave runs could take up to a minute to show under Tasks, as the chat server does not always tell Rave about the join. For five minutes after a board invite arrives from someone you share a chat with, Rave now checks every 5 seconds, then once a minute again; invites from strangers, or a stream of them, do not keep the check fast, and a room that cannot be settled is tried less and less often.

### Known issues

- **Encrypted Messenger chats still don't come through** with the pinned mautrix-meta (v0.2611.0).
  The bridge release with the fix (expected around 16 December) comes in the next patch release.

Thanks to @Slugger (#61, and the issues behind much of this release) for their contributions, and
to everyone who opened issues.

## [0.14.0] – 2026-12-12

### Added

- **Chat: delivery and read ticks on your messages.** Outgoing messages show sending, one tick
  for sent, two for delivered and two blue ones for read, including partial group confirmations
  where the network supports them (#40).
- **Duplicate contacts: find and merge them.** Contacts → *Duplicates* (shown with a count when there are any) lists contacts that look like one person, the likely ones first, each with why: the same address (Gmail's dots and `+tags` understood), phone number however it is written, photo, or name (with or without accents, "Last, First"). People who share a family address or a company's number and *info@* are not suggested. *Review and merge* shows the merged contact field by field to choose from (name, addresses and the main one, numbers, company, birthday, postal addresses, notes, photo); groups, the favourite mark, counts and people in chats linked to either follow the one that stays. After a merge the next group opens, titled with where you are (*Next duplicate (2 of 66)*), with *Skip* to leave a group as it is and *Done* to stop; a group opened from *People in chats* is reviewed on its own. *Merge all likely* merges those with nothing to choose, each on its own, after one confirmation; or tick the groups you want (also possible ones, such as the same name with a work and a private address; *Select all* / *None* per section) and *Merge selected*, each with the suggested values. *Not duplicates* is remembered (with Undo). Every merge is listed under *Recent merges* and can be undone on its own for 30 days, also one from a bulk run. Contacts of Rave's own are merged into one; a contact of an address book (Google, CardDAV) and contacts of Rave's own are merged into the address book's contact: it stays as it is in the address book (nothing is written there), and the other contacts' addresses, phone numbers and postal addresses are kept on it in Rave only (marked *In Rave only*), also after a sync and when the address book is switched off and on. Two contacts of one address book are listed with why, and merged there in a later release; contacts of different address books are linked as one person (below). AI agents asking for a merged contact are told which one it went into.
- **Contacts of two address books linked as one person** ([#35](https://github.com/henrikekblad/rave/issues/35)). Duplicates in different address books (a Google contact and an iCloud or Nextcloud one, two CardDAV accounts, a read-only shared book) are no longer only listed: *Review and link* (also in *Merge all likely* and *Merge selected*, and by dragging one onto the other) shows them as one person in Rave, choosing the contact whose name and photo it shows. Nothing is written to or deleted from either address book, so read-only books and other people's books are safe and nothing can be half done. The list shows the person once (search, `in:` and the other filters look at all its contacts), its card shows the other contacts with their book and what they add, each edited where it is kept, with *Show as this* and *Unlink*; senders' photos go by the person's photo. Each link is listed under *Recent merges* and can be undone on its own (a later link or merge of the same contacts is undone first), and a link outlives an address book switched off and on (V120).
- **Merge any two contacts by hand.** Drag a contact onto another in the list (the one dropped on stays by default; Escape cancels), or *Merge with…* in a contact's menu (right-click, press and hold, or the button on its card) and pick the other with a search. The merge dialog opens whether or not they were suggested; the merge is logged and can be undone like the others. A contact of Rave's own and an address book's contact merge into the address book's one, whichever is dropped on which; two contacts of different address books are linked as one person, and two of one address book are not merged yet (said while dragging).
- **People in chats who look like a contact.** Contacts → *Duplicates* also lists people of your direct chats not linked to a contact yet: a WhatsApp person whose number is a contact's (also written without the country code) is *certain*, and so is a WhatsApp person with only an id of WhatsApp's own (LID) whom the bridge names after their number, when exactly one contact has it; a name like a contact's, or a contact's number as a name elsewhere (Signal, Telegram), is suggested. A person matching several contacts that look like duplicates is shown once, with a hint to merge those first. *Link*, *Link all certain* (each link logged and undoable on its own under *Recent links*) and *Not the same* (remembered). Slack, Telegram and plain Matrix people are suggested by name: bridges give no email addresses.
- **Favourite contacts, synced with Google.** A Google contact starred in Google Contacts or on an Android phone is a favourite in Rave, and the star on a contact's card stars or unstars it at Google too; a star changed at Google since the last sync wins at the next one, and Google's contacts switched off and on come back with Google's stars (a contact merged into a Google contact does not star it in Rave only). Contacts of CardDAV and read-only address books can be starred as well (in Rave only, kept through syncs and the address book switched off and on). A *★ Favourites* filter next to *All* above the contact list shows only them (with the search), and the filter chosen is remembered on the device. See [Google contacts](docs/contacts.md#google-contacts).
- **Contacts: one filter row, chat networks and search operators.** The two rows above the contact list (sources, then *All*, *★ Favourites* and the groups) are one row with *All* once: Favourites, Rave and each address book, each chat network with contacts linked to someone in chat (WhatsApp, Signal, Telegram…, with how many), and the groups; one chip at a time, remembered on the device, scrolling sideways on a phone. The search takes operators like mail's and chat's, combined with words and with each other: `is:favourite` (`is:starred`), `in:rave`, `in:google` or an address book's name, `network:whatsapp`, `group:"Book club"`, `has:phone`, `has:email`, `has:address`, `has:birthday`, `has:notes`, `has:photo`, `has:chat`, and `-` in front to leave out (`-has:email`). The *?* in the search field lists them.
- **Settings → Contacts: default country code** for phone numbers written without one (`070-123 45 67`), so they match the same number written with it when looking for duplicates. Guessed from your contacts' numbers until you choose one.
- **Task lists as boards.** Any task list (Rave's own, CalDAV, Google Tasks) can be shown as a Kanban board with the *List / Board* switch above it: columns *To do*, *In progress* and *Done*, and columns of your own. Drag cards between and within columns, or use the keyboard ([ and ] to the column before or after, Alt+Up/Down within one); on a phone one column at a time with a *Move to…* menu on each card. Moving a card sets the task's status (in progress, done…) on its server too, so other apps see it; a status changed elsewhere moves the card. Cards can be archived off the board. See [tasks](docs/tasks.md#boards).
- **Shared boards.** A board can be shared with other people over chat (Matrix): *New shared board* above the task lists picks the chat account and the people to invite, and invitations show there to join or decline. Everyone on it sees the same cards, columns and order; changes show at once and go out in the background (a clock marks a card not yet confirmed), and two people changing different fields of a card at the same time both keep their change. Roles follow the room: owner, manager, member and viewer. The board posts short grouped change notes to its room (managers can switch them off). Leaving keeps the cards as a list of your own. Board rooms do not show in the chat list. Cards are stored on the Matrix servers of everyone on the board and are not end-to-end encrypted. See [tasks](docs/tasks.md#shared-boards).
- **AI agents (MCP) can pick up and move cards on boards.** `list_tasks` shows a board's columns and which column each card is in, at which position (or that it is archived); `create_task` and `update_task` take a `column` (its name or id) and a `position` (top or bottom), and moving a card there changes the task as dragging it does: its status, or the column kept in the task, also on its CalDAV or Google list and on shared boards. `set_board_columns` adds, renames, reorders and removes a board's columns as *Edit columns* does. See [AI agents](docs/mcp.md).
- **Share an existing task list as a board.** *Share…* above an open list picks the chat account, the people and the board's name: a list of Rave's own becomes the shared board with its tasks as cards in their columns and order (done ones only if you ask, as archived cards; reminders and mail links stay yours), and a CalDAV or Google list is copied, its server staying the source. The cards go out at the chat server's pace, with *Sharing… 12 of 23* shown until they are all there.
- **Assignees on tasks and boards** ([#34](https://github.com/henrikekblad/rave/issues/34)). The open task has *Assigned to me* (kept in Rave, any list); on a shared board it lists the board's members to tick instead, saved at once and shown on the card for everyone as a circle with their initial, and the change notice in the room says who. *Assigned to me* above a board shows only your cards. Your tasks stay yours when you share a list or leave a board. See [tasks](docs/tasks.md#shared-boards).
- **AI agents can claim a task** ([#34](https://github.com/henrikekblad/rave/issues/34)). `claim_task` assigns a task to the token's user only if no one has it yet, else answers who has it; with `start: true` it also moves the card to *In progress*. Two claims on one Rave server cannot both win; a claim through another Matrix server at the same moment is found at the homeserver's echo and reported as taken. `update_task` sets and clears assignees, and `list_tasks` shows them. See [AI agents](docs/mcp.md).
- **Task notes as Markdown, with checklists.** The open task edits its notes formatted (bold, italic, lists, checklists, links, code) with a small toolbar, or as Markdown text with the *Markdown* switch (remembered in the browser); the notes stay plain Markdown text, so CalDAV apps and Google Tasks see the same, and a note opened and left alone is not rewritten. `- [ ]` lines are tick boxes that save the task when ticked, and lists and boards show how many are done (*2/5*). Pasted web pages become Markdown; HTML in notes is shown as text, and only web and mail links are kept. See [tasks](docs/tasks.md#what-a-task-has).
- **Delete at the source what you delete here** ([#29](https://github.com/henrikekblad/rave/issues/29)). Settings → Accounts → (account) has a new choice next to *Clean up at the source*: a fetched message you delete for good here (*Delete forever*, or emptied from the Trash) goes to the other account's trash on the next fetch run, within minutes and whatever its age (for Gmail from All Mail, so every label goes). *Also when I move it to the Trash here* is an extra choice; a message moved back out of the Trash before the run stays. Off unless turned on, and only deletions from then on count: mail already in the Trash here when it (or the Trash choice) is turned on stays at the source, also once the Trash is emptied. Only mail Rave fetched from the account's current server and login and can find again at the source as the same message is touched, never imported mail. Nothing is ever expunged outright at the source: an account without a trash folder, or a server with neither MOVE nor UIDPLUS, gets nothing deleted there, and the card says why. The preview lists what goes. See [other accounts](docs/other-accounts.md#delete-at-the-source-too).
- **Remove imported mail at the source** ([#36](https://github.com/henrikekblad/rave/issues/36)). After *Import the whole account*, the import section of the card offers *Remove imported mail at the source…*: a preview by folder here of the imported messages whose copy here was checked and those that stay (not imported, no copy here any more, no Message-ID, a shared Message-ID), folders to tick, and a confirmation in Rave's own dialog. Only the very messages the preview showed as verified in the confirmed folders go (anything changed since, and nothing starts), each checked again right before the move (same UID and UIDVALIDITY, Gmail id, Message-ID and size at the source, and its copy looked up on the mail server here, not only in Rave's cache), to the account's trash (Gmail: from All Mail, so every label goes); the copies here stay. Without a trash folder, or on a server with neither MOVE nor UIDPLUS, nothing is moved. It runs in the background with progress on the card, goes on where it stood after a dropped connection or a restart without moving anything twice, and Stop leaves the rest at the source, also a chunk about to be moved (what the server moved anyway is still counted); pointing the account at another server or login ends it. See [other accounts](docs/other-accounts.md#remove-imported-mail-at-the-source).
- **Chat in the all-in-one image.** `rave-aio` (Unraid, TrueNAS, Synology, `docker run`) has the internal chat inside: with `RAVE_CHAT=on` the container runs the Matrix homeserver and the bridges listed in `CHAT_BRIDGES` (WhatsApp, Signal, Telegram and Google Messages in this image; default `whatsapp,signal`), set up as the Docker stack's chat profile does and at the same versions, each as a user of its own on `127.0.0.1`, with their data in `/data/chat`. A bridge or the homeserver that stops is started again without restarting Rave, and `RAVE_CHAT=off` stops them and keeps the data. The Unraid template and the TrueNAS and Synology files have the new fields. See [the image's README](deploy/aio/README.md#chat).
- **`rave-aio:full`, everything in one container.** The all-in-one image with every chat bridge, and Apache Tika (search inside attachments) and Gotenberg with LibreOffice (Office previews) inside, so nothing has to run beside it (about 1.9 GB instead of 700 MB). Tika and Gotenberg start with the container on `127.0.0.1` with the stack's locked-down settings, each as a user of its own; `RAVE_BUILTIN_TIKA=off` or `RAVE_BUILTIN_OFFICE=off` leaves one out, and `TIKA_URL` or `OFFICE_CONVERTER_URL` still points Rave at one of your own. Tags `full`, `<version>-full` and `<minor>-full`, rebuilt weekly like `latest`. What one container can and cannot isolate is in [the README](deploy/aio/README.md#office-previews).

### Changed

- **Nothing at another account is expunged outright any more.** *Clean up at the source* on an account without a trash folder now moves nothing (the preview says why) instead of deleting the old mail there for good. Moving mail at the other account (cleanup, spam reports) uses MOVE, or copy and UID EXPUNGE of just those messages on a server with UIDPLUS; a server with neither gets nothing moved, since a plain EXPUNGE also removed every other message marked deleted in that folder (as Thunderbird and Outlook leave them). See [other accounts](docs/other-accounts.md#cleanup-at-the-source).
- On a shared board, when two people move the same card to different columns at the same time, the first move stays and the other person is told who moved it and where it stays, instead of the later move silently winning.
- **Bridge notices stay out of the chat list.** The chats with each bridge's bot (WhatsApp, Signal, Slack…), where the bridges post "State update …: `CONNECTED`" after every network outage, no longer show as chats, count as unread, notify or turn up in chat search. Settings → Chat shows each account's state instead (*Connected*, *Connection lost, reconnecting…*, *Connection problem* with the bridge's reason, *Needs signing in again* with **Sign in again**), and a small notice above the chat list says when an account must be signed in again. *Open bridge chat* next to an account still opens the bot's chat. See [chat](docs/chat.md#account-state-and-the-bridges-own-chat).
- *Delete at the source what you delete here* moves only the very message fetched at the source, never every message that matches it: when several messages there look the same (a copied Message-ID with the same sender, Date and size) and none is the one fetched, they all stay and the preview says so ([#36](https://github.com/henrikekblad/rave/issues/36)).
- Board cards show the start of the notes (two lines) and the priority flag beside the title; on a wide screen the *Move to…* menu gives way to an archive button on hover (cards move by dragging or with [ and ]; phones keep the menu).
- Settings → Chat lists the networks Rave supports also when chat is off, on a server without bridges and in the demo, and its intro names them all (not only WhatsApp, Signal and Matrix).
- **On a phone, the chat filters are one row** that scrolls sideways instead of wrapping over several rows.
- Chat: the thread panel's width can be dragged (or moved with the arrow keys on its edge), and is remembered in the browser.
- Tasks: the lists column and the open task can be dragged wider or narrower (or with the arrow keys on their edge), like mail's panes, and are remembered in the browser.
- Questions such as deleting a tag, revoking a token or signing out a session are asked in Rave's own dialog instead of the browser's, with the action named on its button (red when it deletes or signs out). Renaming a tag with tags below it asks *Only this tag* or *Rename them too*, and Cancel keeps the old name. The editor's link button opens a small dialog with the address filled in for an existing link, and *Remove link*.

### Fixed

- **Links in task notes can be opened.** On a board card the links in the notes' first lines open
  in a new tab (not the card), and in the notes editor a bar shows the link at the cursor to open
  or change (a plain click only placed the cursor).
- **Sharing a list of Rave's own no longer drops subtasks, repeat rules and due dates without asking.** *Share…* says how many subtask links, repeating tasks and due dates a card cannot carry and shares only after *Share anyway*; the tasks keep their own UIDs and other properties in Rave, and a done subtask left in "*list* (done)" whose parent became a card stands on its own instead of pointing at a task that is not there.
- **Shared boards take only Matrix IDs as assignees.** Anything else another member's app wrote there (including "me") is left out instead of shown, so the card can still be assigned in Rave.
- **Shared boards are safer against other members' apps.** Cards added past a board's 5 000 are not taken in, a card's place keeps at most 1 KB of keys Rave does not know, and a board change redraws the cards only when its columns changed.
- **Claims on shared boards tell the truth.** The claim's check and write are one step against changes arriving from the chat server; an assignment refused by the homeserver or given back to someone else's no longer makes this server's other claims say the card is taken; and `claim_task` reads the card from the homeserver after the echo before it answers `claimed` (else `unconfirmed`). Its answer names who has a card only inside the untrusted data, never in its summary.
- **`create_task` took no `assignees`.** AI agents' `create_task` ignored them (the task came back unassigned); it now sets them as `update_task` does, checked before the task is made, and its answer, `update_task`'s and `claim_task`'s say which column of its board a card is in.
- **A card moved only to make room no longer says your move lost.** When a neighbour got a new place because you moved another card, someone else's move of that neighbour wins without telling you that a move of yours lost.
- **The contact search looks in the notes and postal addresses too.** Searching "wife" finds the contact whose notes say so.
- **An address book switched off and on lost its chat contact links.** Its contacts came back as new contacts, so people in chats linked to them showed their network names again. They now come back as the same contacts, also when Google's contacts are switched off and on, or a card removed at its server comes back.
- **Pictures from Google Messages (MMS) did not show or download.** The bridge first sends a placeholder and edits it into the picture when the phone has it; Rave now serves the picture from the edit.
- **Google Messages showed up as three networks** (*Gmessages-sms*, *Gmessages-rcs* and *Google Messages*) in the chat filters and badges; they are one network again.

### Known issues

- **Encrypted Messenger chats don't come through** with the pinned mautrix-meta (v0.2611.0): Meta
  changed how encrypted-chat devices register in early December. Other Messenger chats work. The
  bridge release with the fix (expected around 16 December) comes in 0.14.1.

Thanks to @Slugger (#33, #40) for their contributions to this release, and to everyone who opened
issues.

## [0.13.1] – 2026-12-11

### Added

- **Resize windows from any edge**: the compose window and the calendar's event windows can be dragged larger or smaller at every edge and corner, not only the bottom-right corner.
- **Sign out at the bottom of Settings** (the sidebar, and the list of settings on a phone), the same as Settings → Sign-in: it also stops push to this browser. With several mailboxes signed in, the account switch sits above it, so it is clear which mailbox the settings are for. Not in the demo. ([#30](https://github.com/henrikekblad/rave/issues/30))

### Changed

- **A muted chat stays where it was in the chat list.** New messages in a chat muted (or snoozed) in Rave no longer move it to the top; it sorts by when it was muted, and as before once it is on again. Chats muted in another Matrix client, or before this version, keep sorting by their last message until muted again here.

### Fixed

- **Blank lines between paragraphs disappeared in sent HTML mail.** An empty paragraph was sent without content, which has no height, and a quoted Outlook message brought its own `P {margin:0}` style along for the whole reply. Empty paragraphs now carry a line break, and a quoted or forwarded message goes in without its `<head>` (and the styles there).
- **Sent HTML mail looks as it did in the editor.** A line in the editor is a paragraph, which mail programs (and Rave's reader) showed with a blank line's space around it; your own paragraphs now go out without that margin, and the quote keeps its own look.
- **The text part of HTML mail kept no line breaks** ("Hej" and "Du" on two lines became "HejDu", also in the list's preview): paragraphs, line breaks and list items are lines again.
- **Quoted inline images kept a wrong type.** A picture in a quoted or forwarded message was sent with the type it came with (Outlook labels a JPEG signature `image/png`); it now goes out with the type of its bytes.
- **Links in formatted chat messages.** A web address in a message with formatting (a list, bold text) stayed plain text; it is now a link, as in plain messages. Addresses inside links and code are left as they are.
- **Copying from chat:** a right-click on selected text in a chat shows the browser's menu (with Copy) instead of the message's actions.

## [0.13.0] – 2026-12-11

### Added

- **Link to contact** in chat. Right-click (or press and hold) a chat with one person, or a sender
  in a group, and pick one of your contacts or make a new one: chat then shows that contact's name
  for them everywhere (list, messages, notifications, mentions, search). It works for people a
  network shows without a number, such as WhatsApp contacts with a hidden number. The menu also
  offers Send mail when the contact has an address, and the contact's card gets Open chat.
- **Typing in chat.** "Anna is typing…" above the composer and *typing…* in the chat list while
  someone writes, from Matrix and from the bridges that pass it on; the others see the same while
  you type (sent at most every 3 seconds, and stopped when you send, clear the field or leave it).
  Settings → Chat → *Show when I'm typing* turns sending off. The public demo's people type
  before they post.
- **Chat: New chat and Join by address**, from the chat list's ☰ (the **+** beside *Chat* on a
  wide screen). *New chat* finds people on Matrix (the user directory, or a full Matrix ID) or
  through one of your network logins, using what the bridge offers (search by name, your
  contacts, or a phone number, email address or user name), and opens the one-to-one chat or
  starts a group (named where the network needs it). *Join by address* takes `#room:server`,
  `!id:server` or a matrix.to link, shows the room before joining, and picks your own Matrix
  account for rooms on other servers (the internal homeserver is not federated). New API routes:
  `POST /api/chat/address`, `/address/join`, `/people`, `/new`, and
  `GET /api/chat/bridges/{id}/capabilities`, `POST …/{id}/people`, `…/{id}/chats`. Refused in
  the public demo. See [docs/chat.md](docs/chat.md#what-you-can-do).
- **Keep chat messages others delete** (Settings → Chat, off unless turned on, every network at
  once). When someone deletes a message for everyone, or a disappearing-message timer runs out,
  Rave keeps its own copy from the chat search index and shows it greyed and marked *Deleted by
  the sender* or *Disappeared*; search finds it, marked, and the MCP chat tools flag it. Pictures
  and files stay openable while the homeserver keeps the file. Own deletions are always honoured,
  leaving a chat removes its kept messages, and *Delete kept messages now* removes them all.
- **Chat filters.** The field over the chat list takes filters as mail search does:
  `network:`, `account:`, `is:unread`/`is:read`, `is:group`/`is:dm`, `is:muted`, `is:snoozed`,
  `is:lowpriority` and `in:` (a chat by name), `-` in front to leave out; **?** beside the field
  lists them and puts one in on a click. Message search also takes `has:file`, `has:image`,
  `has:video`, `has:audio`, `has:media` and `has:attachment`, and searches with a search
  operator alone (`from:anna`); `network:` and `in:` narrow it too.
- **Filter per account.** A network with more than one account (two WhatsApp numbers, two Slack
  workspaces) gets one filter per account under its own when picked.
- **Saved chat filters.** The bookmark in the chat list's field saves the current filter as a chip;
  double-click, right-click or long press renames, changes or deletes it. Kept per user on the
  server, apart from mail's saved searches (migration V114 adds `kind` to `saved_searches`).
- **Webhooks.** Each user can add up to five webhooks in Settings → Webhooks: Rave POSTs a small
  JSON notice to an address of theirs when new mail arrives in the inbox (`message.received`) or a
  chat message comes (`chat.message.received`, filtered like notifications, by direct messages and
  mentions, or all). The notice says who, where and when, never the content; a receiver reads the
  message through MCP with its own agent token. Each request is signed (`X-Rave-Signature`,
  HMAC-SHA256 over the timestamp and body, a 300-second window) with a secret shown once;
  failed deliveries are retried for up to a day with growing pauses, one at a time per hook and in
  order; `410 Gone` or a day of failures turns the hook off with a notice. The settings page has a
  Test button and a delivery log with Send again. Adding a hook, changing its address, widening
  its events and making a new secret ask for the password; a password change pauses the hooks.
  Addresses must be public https (no redirects); `WEBHOOK_ALLOWED_PRIVATE_HOSTS` lets through
  hosts on the local network, `WEBHOOKS_ENABLED=false` turns webhooks off; off in the demo. Mail
  filed by Sieve gives no event, nor mail from before the hook was made or turned on, nor the
  inbox's first load. New migration V115. See [docs/webhooks.md](docs/webhooks.md)
  and the example [`contrib/webhook-mcp-mail`](contrib/webhook-mcp-mail/), which reads new mail
  over MCP and posts a short summary to a chat room.

### Security

These come from a security review of chat (beta).

- **Names.** A Rave contact's name stands in for a phone number only for the bridge ghost whose ID
  is that number. Before, a stranger on Signal, a WhatsApp hidden-number (LID) contact, or a
  Telegram or Slack user could name themselves after a contact's number and show (also in
  notifications) as that contact.
- **Bridge markers.** A message's own name and picture, call and system lines, and a room's
  network and features count only when a configured bridge's bot or ghost (or the user's own
  double puppet) sent them on the internal homeserver. On an external Matrix account, anyone in
  a room could send them; those rooms now show as plain Matrix rooms. Forwarding a message no
  longer copies them.
- **Opening a chat from a link.** A link to a person in a message opens a chat only when its text
  reads as a name, and a new chat (an invite, or one a bridge opens on the network) starts only
  after you confirm. `POST /api/chat/direct` (and the MCP tool `chat_open_direct`) only work for
  someone who is or was in the given room, and take `create: false` to only find a chat.
- **Links.** A link whose text reads as another address than the one it opens shows the real
  host after it. A link preview card always shows the address it opens; the site name the sender
  gave comes after it.
- **Large media.** Rave asks the homeserver for a file's size before downloading it (files,
  thumbnails, avatars, preview pictures) instead of trusting the size the sender declared, and at
  most two files too large for the media cache download at once.
- **External homeservers.** Discovery checks the well-known `base_url` and every OAuth endpoint
  against `MATRIX_ALLOWED_PRIVATE_HOSTS` before anything is sent there, and the browser is only
  sent to an http(s) sign-in address. Password sign-ins to other homeservers are limited to 10,
  and lookups to 30, per user in 10 minutes.
- **Bridge users.** A bridge ghost must be on the bridge's own server. Rave warns in its log when a
  user's own chat account falls in a bridge's namespace (an account made before that bridge was
  added).
- **Smaller fixes.** Push titles clip very long sender and room names. `chat-init` refuses a
  `MATRIX_SERVER_NAME` that is not a host name with an optional port. On the LXC install,
  `rave-admin` checks the chat scripts it fetches against SHA-256 sums of its own release.
  Changing an agent token's permissions refuses new chat scopes where chat is not offered. The
  WebSocket refuses other sites' pages where session cookies go cross-site (the demo with
  `DEMO_COOKIE_SAMESITE=none`). The Android app's in-app bridge sign-in shows the host of the
  page you type into.

### Fixed

- **An edited message came back as "Sending…".** A sent message was only hidden while the timeline had the same text, so editing it brought the old copy back. It is now dropped once it has arrived.
- **Chat I/O wait:** the Matrix stores no longer renew a cross-process lock lease in SQLite every 50 ms. Rave is the only process using them, so the locks are off. This stops constant disk writes and high I/O wait seen since 0.12.0.
- **New mail waited for the next open window.** With no Rave window open, the background watch
  saw new mail arrive but the sync that followed asked the server for the inbox status on a
  connection that had the inbox open, got the old answer and skipped it. Rave now refreshes the
  connection first, so new mail is fetched (and push notices sent) right away.
- Chat (Docker stack): a reboot or `docker compose restart` right after chat was first set up,
  before any other `docker compose up`, no longer leaves the homeserver restarting over and over
  ("Username is not available"). Its first-start setup command was run again on every plain restart
  and stopped the server when the admin account was already there.
- Chat: a message on its way no longer opens in the edit box until the server has it.
- Chat: starting a chat with the same person twice in quick succession no longer makes two chats,
  and with two one-person chats the one with the conversation opens, not an empty one.
- Chat: the thread panel has each message's toolbar and menu (edit, delete, copy, forward, task…);
  before, only reactions worked there.

## [0.12.1] – 2026-12-10

### Added

- **Chat (beta) with the bridges on the Proxmox LXC / Debian install.** `rave-admin chat enable
  [bridges]` installs the internal Matrix homeserver (Continuwuity) and the chosen mautrix bridges
  (`whatsapp,signal` by default; the same ten as the stack) from their release binaries, at the
  versions of the stack's images and checked against SHA-256 sums pinned in `rave-admin`, as
  systemd services, each under its own user with the same sandbox as Rave and on localhost only.
  The configuration, registrations and secrets come from the stack's own `chat/init.sh` and
  `chat/bridge-start.sh`, which now also take the paths and addresses of a machine without
  Docker (the stack's defaults are unchanged). It sets `MATRIX_MODE=internal` and `CHAT_BRIDGES`
  in `rave.env` and restarts Rave; run again to add or take out a bridge or apply changed
  `CHAT_*` settings. `rave-admin chat disable` stops it and keeps the data (`--purge` removes it),
  `rave-admin chat status` shows the services, `rave-admin update` brings the release's
  homeserver and bridge versions, and `rave-admin backup` copies chat's data as `chat.tar.gz`.
  `RAVE_CHAT=1` (or a list of bridges) turns it on from `install.sh` and `proxmox-rave.sh`, which
  then gives the container 512 MB more. See the
  [LXC guide](deploy/lxc/README.md#chat) and [docs/chat.md](docs/chat.md#turning-chat-on).

- **Chat in the public demo.** `DEMO_MODE` lets visitors read and write in the demo's seeded
  chats (text, replies, threads, edits, forwards, reactions, read markers), counted against the
  new `DEMO_CHAT_SENDS_PER_HOUR` (60), and refuses chat uploads, new chats and DMs, joining and
  leaving rooms, turning chat off, bridges and external Matrix accounts with 403 `DEMO_MODE`.
  Rave no longer starts in demo mode with `MATRIX_EXTERNAL` on. `deploy/demo` gets a
  homeserver of its own (no bridges, not federated) that `demo.sh seed` fills with made-up chats
  and `reset` puts back with the mailbox.

## [0.12.0] – 2026-12-10

### Upgrading

- **Chat (beta) is in the published image.** It stays off until an administrator sets it up: the
  Docker stack's `chat` profile for the internal homeserver and bridges, and `MATRIX_EXTERNAL=on`
  for users' own Matrix accounts ([docs/chat.md](docs/chat.md#turning-chat-on)). If you built your
  own chat image (`RAVE_IMAGE=rave-local:chat`), remove that line so updates pull the published
  image again.
- **`MATRIX_EXTERNAL` is off when unset**, so an upgraded server does not start offering users
  "Connect a Matrix account". To offer it, add `MATRIX_EXTERNAL=on` to the server's settings
  (`.env`, or the app's environment variables) and restart Rave. The templates for new installs
  set it on. On CasaOS and Umbrel the app's compose file is replaced on update, so
  those installs get it on with the update. Accounts already connected stay until the user
  disconnects them. With no chat on offer, Rave shows no Chat tab, no Settings → Chat and no chat
  scopes for AI-agent tokens.
- **Quieter Matrix logs:** the Matrix SDK logs warnings only and its HTTP client nothing by
  default; name the crates in `RUST_LOG` to see more (e.g. `matrix_sdk::http_client=error`).
- **No going back to 0.11.x.** Two migrations (V110, V111) run at start for every user, with or
  without chat, and only add empty tables. After them, 0.11.x refuses the user databases, as with
  earlier releases that added migrations. Back up before upgrading if you may want to go back.
- **Backups include chat.** `./rave-stack backup` now also copies the chat volumes (`chat-config`,
  `chat-secrets`, `matrix-data`, each `<bridge>-data`) and stops the homeserver and bridges while
  it does; the stack README's restore steps put them back. The backup directory is readable by its
  owner only.

### Added

- **Chat (beta): WhatsApp, Signal, Slack, Telegram and more next to your
  mail.** Rave becomes a Matrix client on the server: Settings → Chat → *Turn on chat* gives each
  user an account on the stack's internal homeserver (the optional `chat` compose profile:
  [Continuwuity](https://continuwuity.org), not federated, with [mautrix](https://docs.mau.fi/bridges/)
  bridges), and *Add account* signs in to a network through its bridge: a QR code or pairing code
  (WhatsApp, Signal, Google Messages), phone number and code (Telegram; its QR sign-in fails for
  some accounts and is not offered), or a request copied from the browser's developer tools for
  website sign-ins (Slack's token and cookie, Messenger, Instagram, LinkedIn, X, a Google account).
  `CHAT_BRIDGES` picks the bridges (`whatsapp,signal` by default; also `telegram`, `gmessages`,
  `slack`, `facebook`, `instagram`, `linkedin`, `bluesky`, `twitter`), each started with its own
  profile; Telegram needs `TELEGRAM_API_ID` and `TELEGRAM_API_HASH` from my.telegram.org.
  Settings → Chat lists the networks the server has not set up under *More networks*, with what
  the administrator does. The chat list has People, Groups, one filter per network and Saved;
  what you write on your phone shows as your own message (double puppeting), with your name and
  picture on that network. Chat is in the published images and off until an administrator sets it
  up; the [chat guide](docs/chat.md) has the setup and what each network supports.
- **Chat: pictures, videos and files.** Pictures, videos, audio and files in the timeline, loaded
  lazily and served through Rave (encrypted ones decrypted on the server); attach, paste or drop
  files to send them, refused with a clear message when the network does not take them. Files
  download under their own name, and photos sent without one (WhatsApp, Telegram) get one, with an
  extension. A picture opens large: pinch or the mouse wheel to zoom, drag to pan, double tap or
  click for fit or actual size. Settings → Chat → *Keep media* (30 or 90 days, 1 year, always)
  says how long opened files stay in the server's cache. Links show in blue and web addresses in
  plain-text messages become links. Settings → Chat → *Message layout*: bubbles, compact, or
  automatic per network.
- **Chat: history and notifications.** A chat a bridge makes gets up to 1,000 of its latest
  messages (`CHAT_BACKFILL_MESSAGES`, per bridge `CHAT_BACKFILL_<BRIDGE>`; threads a tenth);
  WhatsApp sends about three months from the phone, Signal none. `CHAT_BRIDGE_ADMINS` names the
  Matrix IDs that may use the bridges' admin commands, such as `delete-portal` to make a chat
  again with more history; a chat the bridge deleted leaves the list and the chat search. Push
  notifications for chat messages go to the same devices as mail's, with a short preview, and can
  be turned off overall or per network (Settings → Chat → Notifications); never for your own
  messages, edits or the chat open in front of you. `CHAT_CONTACT_NAMES=true` lets the bridges use
  the phone's contact names (only where contacts are not shared between users).
- **Chat: connect your own Matrix account** on another homeserver next to the internal one, in
  Settings → Chat → Your Matrix account: with the server's own sign-in page (OAuth, back to
  `/api/chat/connect/oauth/callback`), a code shown in Rave and entered on another device, or a
  password. Its rooms join the chat list with the homeserver beside them; invitations can be
  accepted or declined; end-to-end encryption is opened with the recovery key or by comparing
  emoji with another of your devices. Disconnecting signs the device out and deletes its keys
  here. Offered only with `MATRIX_EXTERNAL=on` (see Upgrading); `MATRIX_PUBLIC_URL` and
  `MATRIX_ALLOWED_PRIVATE_HOSTS` in [configuration](docs/configuration.md).
- **Chat: profile pictures.** People and chats show their picture from WhatsApp, Signal, Slack and
  Matrix (in the chat list, the chat's header, next to messages, in the @-mention list and when
  sharing to a chat), the coloured letter where there is none. A chat with one person shows
  theirs. The pictures come through Rave (`/api/chat/avatar`) as small square thumbnails, only
  PNG, JPEG, WebP or GIF, cached in the browser.
- **Chat: unread count on the Chat icon** (rail and phone's bottom bar): the unread messages of
  chats that notify (not muted in Matrix, not low priority, not on a network whose notifications
  are off in Settings → Chat). The tab title, favicon and app icon show mail and chat as one
  number, and so do push payloads' `unread`. The icon's menu has **Mark all chats as read** (`POST
  /api/chat/read-all`: a read receipt up to the newest message of every chat with unread messages,
  all accounts). With unread chats a tap opens the one waiting longest, and repeated taps work
  through them, as on the Mail icon.
- **Chat: search your chats.** A search field over the chat list finds messages in every chat of
  all your chat accounts (WhatsApp, Signal, Slack and the other bridges, your own Matrix account),
  muted and low-priority ones and encrypted chats included, and the text of files posted in them
  (PDF, Office, ...: with Tika, as mail attachments; images only with `TIKA_OCR`). A hit shows the
  chat, who wrote it, when, and the text around the match; a click opens the chat at that message.
  Mail search lists chat hits in their own "Chats" block above the mail results. `from:`,
  `after:`/`before:` and `filename:` work as in mail search. Older history is read in the
  background, newest chats first; Settings → Chat shows how far it has come. Edited messages are
  found by their new text, deleted ones no longer. Rave keeps this index on the server, like the
  mail index, so it holds the text of encrypted chats too; it is deleted when you disconnect the
  account.
- **Chat: notifications per chat.** A chat's menu (right-click, long press or ⋮ in the chat list,
  the bell in its header) sets it to all messages, mentions and replies only (for busy groups) or
  off, kept in your Matrix push rules so other Matrix apps follow it; or mutes it for 1 hour, 8
  hours, until tomorrow 08:00 or a week, after which it goes back by itself, also across restarts.
  Chats that are off or muted send no push and leave the Chat icon's count; their own count stays
  in the list, greyed, with a crossed-out bell. Settings → Chat can also turn off one of several
  accounts on a network (two WhatsApp numbers, two Slack workspaces) and lists the muted chats
  with an Unmute button.
- **Chat: a new composer.** On a phone a "+" and one line until you type; then a toolbar: **+**
  (camera, choose photo or video, record an audio or video clip, upload a file), **Aa** (bold,
  italic, strikethrough, code, code block, link, lists, quote; `*bold*`, `_italic_`, `~strike~`
  and `` `code` `` work as you type; the bar stays open or closed as you left it, and while it is
  closed selected text gets a small formatting bar over it, Esc hides it), emoji (one scrolling
  list by group, recently used first), and **@** to mention anyone in the chat, also in large
  channels and people a bridge added without a name (matching ignores case, accents and look-alike
  letters, and checks the Matrix ID). Formatting a network does not support (WhatsApp has no links
  or quotes) is greyed out. Files wait in the composer until you send. **Voice messages** from the
  microphone (sent as voice notes), **replies** (hover a message or long-press it, then Reply: the
  answered message shows above yours) and **threads** (Reply in thread: a panel beside the chat,
  with "Also send to" the chat).
- **Chat: reactions, edits, deletions and more on a message, like Slack.** Reactions show under
  the message as chips with the emoji and how many (yours outlined in the accent colour, who
  reacted on hover); a click adds or takes back yours, the round button after them adds another.
  On a computer a toolbar appears over the message on hover: add a reaction, answer in a thread (a
  plain answer where the network has no threads), forward (to another chat or as a new mail), make
  a task in Tasks that links back to the message, and ⋮ with: edit (in the message's place, with
  the formatting bar; Up arrow in the empty composer edits your last message, Esc cancels, Enter
  saves), mark the chat unread, save the message (a "Saved" filter in the chat list lists them),
  remind me (in 20 minutes, 1 hour, 3 hours, tomorrow, next week or a time of your own: a task
  with a reminder), get notified about new replies in a thread (where the chat server can), copy a
  link to the message (it opens the chat there; a matrix.to link too for your own Matrix account),
  copy the text, and delete your message for everyone (asks first). A long press on a phone opens
  the same as a sheet, with quick reactions. Shortcuts while a message is under the pointer: E, U,
  L, Ctrl+Shift+S, Ctrl+C, Del. Edited messages say "(edited)", and an edit of the last message
  changes the chat list's preview. What a network takes is respected: WhatsApp keeps one reaction
  per person (a new one replaces yours), networks without edits or deletions do not offer them,
  and time limits for edits and deletions apply. Reactions and deletions by others show at once in
  an open chat.
- **Chat: a click on a mentioned person, or on a sender's picture or name, opens your chat with
  them** in Rave instead of matrix.to: the one you have, else the bridge starts it (WhatsApp,
  Signal, Slack, ... through the network account the room belongs to), else, in a plain Matrix
  room, a new encrypted direct chat. Ctrl/Cmd-click on a mention still opens the link.
- **AI agents (MCP) and chat (beta)**: two new scopes, *Read chats*
  (`chat.read`: list chats, read a chat or one thread, search all chats) and *Send chat messages*
  (`chat.send`: send a message as you, find or start a one-to-one chat). Both are off for new
  tokens and are offered only on servers with chat. A chat message goes at once (no delay or
  undo), so sending needs the chat's exact id, is capped at 4000 characters and 10 messages a
  minute and 100 a day per token, and is logged without its text. See [docs/mcp.md](docs/mcp.md#chat).
- **AI agents (MCP): a token's permissions can be changed** with *Edit permissions* in Settings →
  AI agents (`PATCH /api/tokens/{id}`), instead of making a new token. Adding a permission asks
  for your password again (and your second step), as sign-in changes do; removing one does not.
  Each change is logged under Activity with the old and new scopes. Badge tokens cannot be
  changed into agent tokens. See [docs/mcp.md](docs/mcp.md#scopes).
- **Chat: link previews** that the bridges send (Slack unfurls, WhatsApp and Signal previews) show
  as cards under the message, with the picture (a GIF moves); Rave never fetches the links itself.
  The "400x216px image" text Slack's bridge adds for a picture-only unfurl is left out (that
  picture is not in the message, so there is none to show).
- **Chat: bridges' special messages show as what they are.** A Slack bot or webhook shows with its
  own name and picture (and each bot gets its own run of messages), without the "Name:" the bridge
  puts before the text. Calls the bridges only describe in text (Signal's "Call ended", Telegram's
  "Call missed") show as call lines, missed or rejected ones with a red icon. Notices of
  disappearing-message timers, message history, scheduled calls, pins, payments and changed safety
  numbers or security codes are small centred lines with an icon; a message in a chat with
  disappearing messages has a small hourglass. WhatsApp's "waiting for this message" shows as such
  (and as the message once it arrives, without "(edited)"); unsupported and view-once messages say
  to open them in the app; forwarded WhatsApp messages get a "Forwarded" label. Polls show as a
  card with the question and options (vote in the app), contact cards with the name, numbers and
  addresses and **Add to contacts**. **View source** in a message's ⋮ menu shows the message as
  the chat server has it (decrypted, attachment keys left out), with a copy button (`GET
  /api/chat/rooms/{id}/events/{event}/source`).
- **Chat: unnamed group chats** (Slack group messages, for one) are named after the people in them
  ("Anna, Bo, Carl +2") instead of Matrix IDs.
- **Chat: the divider between the chat list and the open chat can be dragged** (or moved with the
  arrow keys), as in mail; the width is remembered.
- **Share to chat:** with chat on, sharing to Rave (Android's share sheet, the app or the
  installed web app) asks "New mail" or "Send in chat…"; the chosen chat opens with the text and
  files in its composer, to check and send.
- **Android app: the camera in file pickers.** Choosing a picture or video (also in mail
  attachments) offers the camera next to the files; the chat's "Camera" opens it directly.
- **Android app: sign in to Slack, Messenger, Instagram, X and other cookie sign-ins in the app.**
  When adding a chat account asks for cookies, *Sign in in the app* opens the network's own
  sign-in page (captchas included); once you are signed in the app picks up the values and sends
  them, no developer tools needed. The network's session is deleted from the app afterwards. On
  the desktop the dialog mentions the app. Also: the app's Danish, German, Spanish, Finnish,
  French, Italian, Norwegian, Dutch and Portuguese texts were left out of the app until now.
- **Unread count on the Mail icon** (the left rail on the desktop, the bottom bar on phones), as
  the tab title counts it. A right-click, a long press or Shift+F10 on the icon offers **Mark all as
  read**: after asking (with how many), every folder is marked read except Junk, Trash, Drafts and
  Sent (`POST /api/folders/mark-all-read`).
  With unread mail, tapping the icon opens the oldest unread message in those folders, so repeated
  taps work through them oldest first (`POST /api/folders/oldest-unread`); with none it goes to
  Mail as before.
- **Meeting dot on the Calendar icon** (rail and phone's bottom bar): filled while a meeting is in
  progress, a ring when one starts within 15 minutes; the tooltip says which ("Now: Standup (until
  14:30)", "+1" for more). Its menu opens the meeting or joins its meeting link.
- **A picture in a mail opens large:** a click on a picture in the message's text opens it in the
  picture viewer, and the viewer (also for picture attachments) zooms: pinch or the mouse wheel,
  drag to pan, double tap or click for fit or actual size.
- **A ☰ on every tab on phones** (and wherever the left rail is hidden): Chat, Calendar, Contacts
  and Tasks get the same menu at the top left as Mail, with the tab's own entries and Settings.

### Changed

- Tagged messages show up to six tag names below the subject in comfortable lists and in search
  results, with a count for additional tags. Compact lists keep tags beside
  the subject and use coloured dots when space is tight.
- **Sending signed or encrypted mail with large attachments takes less memory on the server:**
  the attachments are in the body the browser signed or encrypted, so the server no longer reads
  them from disk once more or builds the whole message again just for its headers (when sending,
  and for the copy in Sent).
- The unread count in the tab title, on the favicon and on the app icon no longer counts the Drafts
  and Sent folders (by their special-use attribute).

### Fixed

- **Signed mail from an older browser tab with umlauts or long lines:** the recipient saw the
  text still encoded (`Gr=C3=BC=C3=9Fe`) instead of "Grüße". The text now goes out with its
  encoding named, so mail programs show it as written.
- **A queued encrypted or signed mail whose OpenPGP settings cannot be read** (for example after
  an update in between) no longer goes out without encryption: it stays in the outbox as failed.
- Mailbox usage and other numbers keep the language’s decimal separator when ISO dates and
  24-hour times are enabled.
- **Chat follows the user's account:** disabling a user, or an administrator resetting their
  password or two-step sign-in, stops their chat at once; disabled users' chat no longer starts at
  boot and starts again at their next sign-in. Deleting a user logs out every bridged network
  login (WhatsApp, Signal and other linked devices are removed), deactivates their account on the
  built-in chat server and logs out their own Matrix device, best effort and never blocking the
  delete (not yet for the command-line `deluser`/`purge`). A data directory moved by
  `LOGIN_CASE=lower` keeps its chat connection.

### Known limits (chat beta)

- Only the Docker stack runs the internal homeserver and the bridges (`chat` profile); the LXC
  install has them since the next release (above). Other installs (CasaOS, Umbrel, Synology,
  Unraid, TrueNAS, the all-in-one image) can connect only users' own Matrix accounts, with
  `MATRIX_EXTERNAL=on`.
- Own Matrix accounts need a homeserver with simplified sliding sync (matrix.org has it).
- At most 20 chat accounts run per server (`MATRIX_MAX_CLIENTS`); a user's internal account and
  own Matrix account count as two.
- No calls, presence (online, last seen) or typing indicators on any network. A call shows as a
  line.
- The first message in a chat that was just created may come without a push notification.
- If more than 5 chats (or over half of them) disappear from the server at once, Rave takes it as
  a server error and removes none of them from the list.
- Pictures and files are held whole in the server's memory while they are served (up to
  `MATRIX_MEDIA_MAX_MB`, 200 MB by default, checked against the size the sender declares).
- The bridges' double-puppeting token can act as any user of the internal homeserver, as is
  normal for mautrix bridges: a compromised bridge could read and write as every user's internal
  chat account.
- History depends on the network: WhatsApp sends about three months from the phone; Signal's
  history transfer is untested (a chat may start at the sign-in); Slack, Telegram and the others
  bring up to `CHAT_BACKFILL_MESSAGES` (1,000 by default) per chat. An existing chat gets older
  history only by being made again.
- Discord is not included.

### Thanks

Thanks to @Slugger (#24, #28) and @meiser79 (#27) for their contributions to this release.

If Rave is useful to you, the best help is telling someone who might need it, or opening an issue
when something doesn't work for you. Bug reports from setups other than mine are what make it
better.

## [0.11.0] – 2026-12-09

### Upgrading

- One migration (V109) runs by itself at start and corrects cached messages dated in the future
  on their next sync. No changed settings.
- Send and the Outbox now take requests up to 128 MB (for signed or encrypted mail with
  attachments). A reverse proxy in front may need a matching body limit; the shipped nginx
  configuration allows 50 MB per request, which is enough for normal sends since files go up one
  at a time.

### Added

- **Forward as attachment** (the arrow next to Forward, and the phone's menu): a new message with
  "Fwd:" and the subject, and the message attached unchanged as a `.eml` file, with its headers
  and attachments. Sent as `message/rfc822` in 7bit or 8bit, so mail programs open it as a
  message; one that cannot go so (lines over 998 characters, 8-bit text that is not UTF-8) goes as
  a plain `.eml` file.
- **An attached message opens in the attachment preview** like any other file: its From, To, Cc,
  Date and Subject, its text or HTML (remote images held back) and its own files, each opening a
  preview over it, read in the browser. The files of a decrypted message open there too (images,
  PDF, text, an attached message), from this browser only (the Content-Security-Policy's
  `connect-src` allows `blob:` for them); HTML and XML files only as downloads, as they would run
  in Rave's origin, and an SVG from a `data:` URL.

### Changed

- The SQLite built into the server is 3.54.1 (was 3.49.1; rusqlite 0.41, refinery 0.10). Existing
  databases open as they are: no migrations, and the migration history is read unchanged.

### Fixed

- **Cleanup at the source works off a large archive in hours:** it moves at most 2,000 messages a
  run and ran once a day, so a big Gmail archive took weeks. After a run that stopped at 2,000,
  the next one now follows an hour later, until the old mail is gone; then once a day again.
- **Mail dated in the future**: spam (or mail from a sender with a wrong clock) whose Date lies
  more than a day after it arrived no longer sorts to the top of the message list and stays
  there. It is listed, and shown, at the time it arrived on the server; the date it claims is
  still in its headers. Small clock differences and older mail copied or imported later keep
  their own date. Messages already cached with a date in the future are corrected on the next
  sync, without loading the folder again (migration V109, runs by itself).
- **A forwarded HTML message has no line under its header** (From, Date, Subject, To): a rule
  across the whole width sat between the header and the message, which the message itself does
  not have.
- **Forward takes the attachments along**: a forward had the text and the images in it, but not
  the message's attachments; they are now put on the new message (shown there, removable), and
  on that one only, also when another is forwarded meanwhile. Send waits until they are there. A
  PGP/MIME signature is left out, as it would not verify on the new message, and a file over
  25 MB, which is named (the others still come).
- **Attachments over 2 MB** can be added to a message: uploads were held to axum's default of
  2 MB, far below the 25 MB per file Rave allows (`POST /api/drafts/{uuid}/attachments` now takes
  one file of up to 25 MB a request). The app puts files up one a request, so several large ones
  fit a proxy's limit in front (50 MB in the shipped nginx), and a file over 25 MB is named.
- **Arrow keys in an attachment preview stay in it:** with a PDF or an attached message open, Up
  and Down also opened the next or previous message in the list behind it. The arrow keys, Page
  Up/Down, Home, End and Space now scroll the preview (a PDF's pages, a text, an attached message).
- **An encrypted message opened again can be decrypted:** once its body was cached (when opened, or
  by the sync), it showed as an empty message ("No content available") with nothing to decrypt, as
  the cache does not keep its OpenPGP status. OpenPGP/MIME messages (encrypted or signed) are now
  fetched each time they are opened, also those cached before.
- **OpenPGP: signed mail verifies, and signed or encrypted mail keeps its HTML and attachments.**
  Only the text was signed or encrypted: the HTML, inline images and attachments were dropped
  without a word, and the signature did not cover the part the server put in the message, so
  Thunderbird and Rave itself called it invalid. The server now builds the whole body for the
  browser (`POST /api/messages/pgp-body`: text, HTML, inline images, attachments; 7-bit,
  quoted-printable and base64, as RFC 3156 asks), the browser signs or encrypts exactly those bytes,
  and the server sends a signed body unchanged (`signed_part` in the send request's `pgp`; checked:
  7-bit, CRLF, no line over 998 characters, `Content-*` headers only; a line starting "From " is
  written `=46rom`, RFC 3156 §3). `micalg` names the hash the key signed with, SHA-3 too. Send and
  the Outbox take requests up to 128 MB for the attachments in them; the Outbox list
  (`GET /api/outbox`) leaves the signed or encrypted body out (`pgp` says it is one). A decrypted message shows its
  text and HTML (from a MIME body, as other mail programs send it too), the images in it, and its
  files to save, a message forwarded as attachment too; decrypted in the browser, so the server
  never has them in the clear. The armored ciphertext and signature go out in CRLF lines: openpgp.js
  ends them in LF alone, which a server read as one line and refused past 1000 characters ("line too
  long", with attachments). Queued sends from before keep the old way.
- **Copy buttons over plain http** (a LAN address, as the home-server apps use): copying an
  address from a message, a new app or agent token, an agent's setup text, a one-time password
  or the authenticator secret did nothing, as browsers offer their clipboard API only over https.
  Rave now copies the older way when it is missing.

If Rave is useful to you, the best help is telling someone who might need it, or opening an issue
when something doesn't work for you. Bug reports from setups other than mine are what make it
better.

## [0.10.5] – 2026-12-09

### Upgrading

- Nothing to do: no migrations and no changed settings.
- **LXC:** `rave-admin update` brings the new `rave-admin` with `mail-backup`; it stays off until
  `rave-admin mail-backup on`.

### Added

- **`rave-admin mail-backup on|off|status|run`** (LXC,
  [configuration.md](docs/configuration.md#a-copy-here-in-case-the-other-server-is-lost-lxc)): keeps
  the login handed on to another server (`MAIL_PROXY_*`) as an hourly copy in its own, otherwise
  unused mailbox here (Dovecot's `doveadm backup` over imapc: every folder, the read and starred
  states), which the login uses when that server is lost (`MAIL_PROXY_LOGIN=`,
  `rave-admin mail-proxy`, `rave-admin reset-mail`), with steps for switching back. A mirror: what
  goes there goes here. No copy while the login is not handed on, when the other server cannot be
  read, when it suddenly has much less mail than the copy, or when mail was saved in the mailbox
  here since the last copy (`doveadm search SAVEDSINCE`; `--force`). The first copy starts in an
  empty mailbox; one with mail from before is deleted only after asking, also after the login was
  used here and is handed on again. A copy that no longer fits the mailbox there (doveadm exit 65,
  e.g. a new UIDVALIDITY) starts over. One at a time: `on` is refused while a copy is made; `off`
  and `mail-proxy` stop it. Settings → Status shows that login the copy, once it was on: on or off,
  the last one, a failure since, out of date after three hours (`DATA_DIR/mail-backup.json`;
  `mail_backup` in `GET /api/status`).
- **Synology DSM** ([docs](docs/synology.md)): [deploy/synology/compose.yaml](deploy/synology/compose.yaml)
  for a Container Manager project (DSM 7.2 and later, Intel/AMD and the ARM models Container
  Manager runs on): the all-in-one image with its data in `docker/rave/data`, port 3011, a 768 MB
  memory limit, `MAIL_UID`/`MAIL_GID` 1026:100, and Tika as an optional service, off by default.
  The docs cover the project wizard and `docker compose` over SSH, the setup code in the
  container's log, HTTPS with DSM's reverse proxy and Let's Encrypt (WebSocket headers, the port
  on 127.0.0.1, `TRUSTED_PROXIES` at the project network's fixed gateway), updates, Hyper Backup
  and removal.

### Fixed

- **Typing on foldable inner screens and small tablets**: where the soft keyboard makes the window
  shorter (the Android app, Firefox on Android), it no longer switches the desktop layout to the
  phone one. The switch rebuilt the page around the field, so the keyboard closed at once and
  nothing could be typed, e.g. in search. The layout now ignores the keyboard (the width is
  unchanged and a text field has focus); folding, unfolding, rotating and resizing the window
  still change it.

If Rave is useful to you, the best help is telling someone who might need it, or opening an issue
when something doesn't work for you. Bug reports from setups other than mine are what make it
better.

## [0.10.4] – 2026-12-09

### Upgrading

- Nothing to do: no migrations and no changed settings.
- **The all-in-one image `ghcr.io/henrikekblad/rave-aio` is published from this release on**
  (for [Unraid](docs/unraid.md) and [TrueNAS SCALE](docs/truenas.md)). 0.10.3 was meant to be
  the first, but its build stopped at a test that could not look into the mail folder from the
  CI runner's user; the image itself was fine.

### Added

- **Expandable conversations in the message list** (conversation view): a conversation's count
  badge lists its messages under its row, newest first, one line each, those in other folders
  (a reply in Sent) with the folder's name. A click opens one, in its own folder. Opening an
  older message of a conversation (from the thread view) expands its row by itself, with that
  message highlighted and scrolled to; it folds away again when another conversation is opened,
  unless it was expanded by hand. `j`/`k` step through an expanded conversation's messages in
  the folder. Expanding marks nothing read: the list asks the new
  `GET /api/messages/{folder}/{uid}/thread`, which reads the cache only.
- **Conversations in search results**: a message opened from the thread view that is not a hit
  itself (an older message, a reply in Sent) is listed under the hit you came from (after a
  reload, the conversation's newest hit), with the conversation's other messages, highlighted and
  scrolled to; those that are not hits are subdued. A click opens one. The search stays, also
  when the thread view changes folder, and `j`/`k` step through those lines too. Search results
  carry no message counts, so a hit cannot be expanded by hand.

### Fixed

- **Opening a message of the conversation in another folder** (a reply in Sent, from the thread
  view) shows its row in the list again: the list loads the pages up to it when it is older than
  the first page, and in conversation view it scrolls to and highlights the conversation's row
  (an older message of a conversation has no row of its own). A message opened again after a
  visit to another folder is scrolled to again as well.

If Rave is useful to you, the best help is telling someone who might need it, or opening an issue
when something doesn't work for you. Bug reports from setups other than mine are what make it
better.

## [0.10.3] – 2026-12-09

### Upgrading

- Nothing to do: no migrations and no changed settings.
- **Home-server apps:** CasaOS/ZimaOS (now on 0.10.3), umbrelOS, Unraid and TrueNAS SCALE each have
  a page under Install in the docs. Unraid and TrueNAS use the new `rave-aio` image, published
  from this release on.

### Added

- **All-in-one image** `ghcr.io/henrikekblad/rave-aio` ([deploy/aio](deploy/aio/README.md)): Rave
  and Dovecot 2.4 in one container, for platforms where an app is one image with a form of
  settings. One data folder on `/data` (`rave/`, `mail/`, `auth/`, `ssl/`), settings only as
  environment variables (an empty one counts as unset), the first administrator from the
  first-run page, `ENVIRONMENT=production` with `COOKIE_SECURE=auto` so plain http on the LAN
  works. The built-in Dovecot uses the stack's own configuration and start script, and
  `RAVE_BUILTIN_IMAP` (`auto`, `on`, `off`) switches it off for your own IMAP server (`auto`: off
  when `IMAP_HOST` is set). Tika is not inside: run `apache/tika` beside it and set `TIKA_URL`;
  mail you already have is read when you add it. IMAPS on 993 when published, with a certificate
  made per install. `rave-aio adduser|passwd|users` in the container's console. Tagged with Rave's
  version (and `latest`), with the Dovecot of that release's stack; built on each release and
  rebuilt weekly for Debian's and Dovecot's security fixes (`.github/workflows/aio.yml`).
- **Unraid** ([docs](docs/unraid.md)): a Community Applications template,
  [deploy/unraid/rave.xml](deploy/unraid/rave.xml), with the port, the data path, `TIKA_URL`, the
  built-in mail server, `RAVE_ADMINS`, `TRUSTED_PROXIES` and more as fields.
- **TrueNAS SCALE** ([docs](docs/truenas.md)): [deploy/truenas/rave.yaml](deploy/truenas/rave.yaml)
  for *Install via YAML* (24.10 and later), with Tika as a second service. Tested on TrueNAS
  25.10.8.
- **umbrelOS app** ([deploy/umbrel](deploy/umbrel/rave/docker-compose.yml),
  [docs](docs/umbrel.md)): Rave, Dovecot and Tika as one app for umbrelOS 2.0, on port 3311
  behind the Umbrel login, laid out for the Umbrel App Store repository;
  `deploy/umbrel/community-store.sh` turns it into a community app store. On its first start,
  with no users yet, the app makes the administrator `admin` with the password umbrelOS shows as
  the app's default credentials (`deterministicPassword`), so setup needs no log; changing it in
  Rave afterwards sticks (umbrelOS keeps showing the initial one). Dovecot and Tika are only on
  the app's own network. umbrelOS does not pass on the client's address, so `TRUSTED_PROXIES`
  stays empty and the sign-in limits count all clients together. Tested on umbrelOS 2.0.1
  (amd64).
- **Remote access guide** ([docs/remote-access.md](docs/remote-access.md)): reaching a home-server
  Rave from outside, with Tailscale (`tailscale serve`), NetBird, WireGuard or the router's VPN, or
  Cloudflare Tunnel and an open port; what needs https, the settings each way needs, why notifications arrive with the VPN off,
  and what is tied to the address (passkeys, the installed app, push).

### Fixed

- **Writing mail over plain http** (a LAN address, as the home-server apps use): draft autosave,
  attachments, send-later and shared files needed `crypto.randomUUID()`, which browsers only
  offer over https; Rave now makes the ids itself when it is missing.
- **The week view's all-day row lines up with the days again**: a long all-day title made its
  day's column wider, so on a phone (three days) an event could sit under the day before.
- **CasaOS/ZimaOS app**: Dovecot's health check no longer writes a line to the app's log every 10
  seconds (it checks the doveadm port instead of IMAP), so the setup code stays in view; the docs
  and the app's tips give the verified way to the log in CasaOS and ZimaOS.

### Changed

- The Virtualmin guide uses the `0.10` image tag.

If Rave is useful to you, the best help is telling someone who might need it, or opening an issue
when something doesn't work for you. Bug reports from setups other than mine are what make it
better.

## [0.10.2] – 2026-12-09

### Upgrading

- Nothing to do for most installs: no migrations, and `COOKIE_SECURE` defaults to `auto`, which
  keeps cookies `Secure` over https (the stack and the LXC with https always were).
- If you ran Rave with `ENVIRONMENT=development` only to sign in over plain http, switch to
  `ENVIRONMENT=production`: `auto` now leaves `Secure` off on http by itself.
- A server that already has users never shows the first-run page; on the first start it writes
  `DATA_DIR/first-admin.json` with no login, and `RAVE_ADMINS` decides who is an administrator
  as before.
- Stack: `.env.example` has `RAVE_COOKIE_SECURE` (default `auto`); nothing to change in your
  `.env`.

### Added

- **CasaOS and ZimaOS app** ([deploy/casaos](deploy/casaos/docker-compose.yml),
  [docs](docs/casaos.md)): Rave, Dovecot and Tika as one app for the CasaOS/ZimaOS dashboard,
  on port 3011 over plain http on the LAN; the first administrator is made on the first-run page
  (no shell needed, no default password). `TRUSTED_PROXIES` is empty there, as the port is open
  to the LAN (set it to a reverse proxy's address). Tested on CasaOS 0.4.15 and ZimaOS 1.8.1.
- **First-run setup** ([docs](docs/configuration.md#first-run-setup)): on a server with a user
  directory and no users yet, the web app shows *Create the first administrator* instead of the
  sign-in. It needs the setup code Rave prints in its log at start (new on every start), works
  only while the user list is empty (two requests at once make one administrator), adds the user
  through `USER_DIRECTORY_COMMAND` as Administration → Users does, and closes for good afterwards
  (`DATA_DIR/first-admin.json`). The login made there is an administrator while `RAVE_ADMINS` is
  empty. Never in the demo. `rave-stack adduser` and `rave-admin adduser` work as before.
- **`COOKIE_SECURE`** (`auto`, the default, `true` or `false`; [docs](docs/configuration.md#cookies-over-http-and-https)):
  the cookies' `Secure` flag is its own setting. `auto` makes every cookie Rave sets (sign-in,
  session, the OAuth nonces) `Secure` when the browser came over https (`WEBAUTHN_RP_ORIGIN` is
  https, `X-Forwarded-Proto`/`Forwarded` says so, or the page's `Origin`/`Referer` is https), and
  leaves it off on plain http, so a LAN address over http no longer needs
  `ENVIRONMENT=development`. Headers only ever add the flag. The log says at start which mode is
  in effect.

### Fixed

- A mail whose only "attachments" are the images shown in its HTML (a Content-ID in
  multipart/related, even when marked as an attachment) no longer gets the paperclip in the list.
  Mail already in the list keeps its mark until it is synced again.

### Changed

- **Link previews**: a link to Rave shared in chat or social apps shows a title, description and
  picture (Open Graph).
- **Nav rail**: no logo at the top (the window and tab show it, and it did what Mail does); the
  line now sets mail (Mail, Compose) apart from Contacts, Calendar and Tasks.
- **Sender images in dark mode** sit on the page's own background instead of grey, and a dark
  logo on a see-through background gets a light plate so it stays visible.
- Account cards no longer say "coming later" about things that are there.
- **`ENVIRONMENT` no longer decides whether cookies are `Secure`** (`COOKIE_SECURE` does; see
  Added). `ENVIRONMENT=production` now only keeps cross-origin requests out, and is what every
  real install should use, also over plain http on a LAN. Installs that reach Rave only over
  https and want the flag whatever their proxy sends can set `COOKIE_SECURE=true`.
- **The demo mailbox has more HTML mail**: 20 recent messages of the usual kinds (newsletters,
  receipts, shipping updates, invitations, security mail, product news, a dark and an adaptive
  marketing mail, code-review notifications, travel bookings) and HTML meeting invitations, with
  inline images only, so the demo shows the HTML reader, its themes and the light/dark toggle.

If Rave is useful to you, the best help is telling someone who might need it, or opening an issue
when something doesn't work for you. Bug reports from setups other than mine are what make it
better.

## [0.10.1] – 2026-12-08

A fix for the calendar's week view on phones, and search results you can select.

### Added

- **Selecting search results**: hits can be selected as in a folder (the sender's circle or the
  row's box, Ctrl/⌘-click, Shift-click for a range, the selection shortcuts such as `x` and `* a`),
  and the selection bar takes the place of the results' header (on a phone, the top bar). Delete
  to the trash, move, archive, mark read or unread, star, tag and snooze act on each hit in its
  own folder, and the results reload afterwards.

### Changed

- Starred mail has an amber star (like a favourite contact) and keeps its normal text colour,
  instead of the whole row in the accent colour.

### Fixed

- **The calendar's week view on a phone** (three days) no longer crashes with "Cannot read
  properties of undefined (reading 'getFullYear')" when an event lies outside the three days
  shown; the view was remembered, so the calendar stayed broken until the setting was cleared (#20).
- The sidebar no longer shows an empty band above the mailbox size on wide screens.

### Thanks

- [@Psychoboy](https://github.com/Psychoboy) for the calendar crash report (#20).

## [0.10.0] – 2026-12-08

Rave on foldables and small tablets, a compact reading pane, remote images on your terms,
emptying the trash, downloading a message, subfolders, and a fix for bulk Delete.

### Upgrading

- **Bulk Delete no longer deletes for good** (#19): in 0.9.x, Delete in the selection bar expunged
  the selected messages at once, without asking and outside the trash. It now moves them to the
  trash, as the reading pane and swipe always did. Mail deleted that way in 0.9.x is gone from the
  server; check the trash of your other clients or a backup if something is missing.
- Migrations V107 and V108 run by themselves (which account mail belongs to is worked out again in
  the inbox and in an account's own folder). Cached dark-mode themes are detected again the next
  time a message is opened.
- **Proxmox/LXC**: `rave-admin migrate` (run by `rave-admin update`) adds a systemd drop-in so
  Rave never sees `MAIL_PROXY_PASSWORD`.
- If an account's mail is filed into a folder of its own by Sieve, set that folder as the account's
  *Deliver to folder* (Settings → Accounts) so the mail there shows which account it is for.

### Added

- **Download (.eml)** in the reading pane's ⋯ More menu (and the phone's ⋯ menu): saves the message's
  full source from the server (`GET /api/messages/{folder}/{uid}/raw`, `message/rfc822`, named after
  the subject, up to 50 MB).
- **New subfolder…** in a folder's menu (right-click, or ⋯ on the phone): creates a folder inside it
  with the server's separator (`/` or `.`), opens the parent and goes to the new folder. Not offered
  for `\NoInferiors` folders; a name containing the separator is refused.
- **`rav-email-server user-reset-mail <login>`**: forgets the cached mail and the search index of a
  login whose mailbox behind the same server changed (a Dovecot proxying the login to another
  server), keeping settings, accounts and two-step verification; read again at the next sign-in.
- **One login's mailbox on another IMAP server (`MAIL_PROXY_*`)**
  ([configuration.md](docs/configuration.md#keeping-one-logins-mail-on-another-server-mail_proxy_)):
  the Docker stack (`.env`) and the LXC install (`rave.env`, `rave-admin mail-proxy`) let Dovecot
  hand one login on to another server (TLS, certificate checked), its own password still checked
  here. Rave stores that login's fetched mail with IMAP APPEND instead of LMTP. LXC: `rave-admin
  migrate` adds the include to an existing `dovecot.conf` and an `UnsetEnvironment=` drop-in to
  an existing `rave.service`; `rave-admin mail-proxy` restarts Dovecot when the login handed on
  changes (a reload would let connections opened before it hand the new login on with the old
  settings), keeps the login's list in place when only its password or server changes, and on a
  refusal starts Dovecot again with the previous settings before putting the old list back; it refuses a
  `MAIL_PROXY_LOGIN` that is not a user here; `rave-admin reset-mail <login>` runs
  `user-reset-mail` as the service runs it. Rave itself does not get `MAIL_PROXY_PASSWORD` (LXC:
  `UnsetEnvironment=` in `rave.service`). An other account of that login for the very mailbox it
  is handed on to (`MAIL_PROXY_USER`) would fetch every message into itself: Rave switches its
  receiving off at start and greys the switch out (nor are spam moves reported to it); sending
  and its addresses stay.
- **After Delete or Junk** (Settings → Reading): open the next message (as before) or return to
  the message list with nothing open; for Delete and Junk from the reader, their keyboard
  shortcuts and deleting for good from Trash. Saved with the account (`after_delete` in the
  display preferences).
- **Remote images** (Settings → Reading → Privacy): load them through the image proxy (the
  default when `IMAGE_PROXY_ENABLED` is on), only for contacts and allowed senders (addresses
  and whole domains on a list of your own, "Always show images from this sender" in the
  message's banner), or never by themselves. Without the proxy images still wait for "Show
  images" (the banner's button, formerly "Allow") unless the sender is allowed. Mail whose
  images wait is not prefetched. API:
  `GET`/`PUT /api/settings/remote-images`, `POST /api/settings/remote-images/senders`; a
  message's `remote_images` says `load` or `ask`.

### Changed

- The sidebar's **New folder** is the last row of the folder list, its icon and name in line with the
  top-level folders'; a tag's unread count is the same pill as a folder's.
- In a narrow reading pane (about 380 px, beside the list on a foldable) the action bar stays one row:
  Star, Mark read/unread and Tags move into the ⋯ menu; the view toggles under the headers show
  their icons alone (with tooltips) on one line.
- Foldable inner screens and small tablets get the desktop layout: it now starts at 768 × 480 px or
  700 × 700 px (was 768 px wide, any height), so a ~750 × 825 inner screen shows the list beside the
  reading pane, and a phone turned sideways (wide but short) keeps the phone layout. Below 1024 px
  the folder tree is a drawer (the button before the search field; Back, Escape or a tap outside
  closes it), the list takes at most 45 % and the reading pane's bar shrinks its icons to stay one
  row. Tailwind's `md:`/`max-md:` and `useIsMobile` share the same media queries.
- A tag's badge in the folder list counts its unread messages, like a folder's: a tagged message
  stops counting when it is read and counts again when marked unread (single, bulk, swipe and
  "Mark all as read"). Settings → Tags keeps the total.
- Read/unread icons are the same everywhere: an open envelope marks a message read, a closed one
  marks it unread (the reading pane's bar and the desktop bulk bar showed the opposite of the
  phone's selection bar and the swipe actions).
- The reading pane's button bar is compact and fits on one line: Print, Make task and Snooze
  (and Unsnooze in the Snoozed folder) moved into a *⋯* menu at its end, as on phones, still
  reached by their shortcuts. **Settings → Appearance → Reading pane buttons** chooses the text:
  *Automatic* (default; text only on Reply, Reply all and Forward, and none when the pane is
  narrow), *Text on all* or *Icons only* (`reading_pane_buttons` in the display settings, 11
  languages). Icon buttons name their action and its shortcut in the tooltip; Tags looks like the
  other buttons instead of greyed out.

- **Settings → Reading → Show the inbox by account** (on by default) switches the per-account
  entries under the Inbox off (`inbox_by_account` in the display settings, 11 languages). Then
  each message in the inbox, and in a folder an account delivers into, shows the account it
  belongs to instead, by the same rule as those entries (the account it was sent to, else the
  one that fetched it, so also mail forwarded to this mailbox): the account's icon beside the
  date in the message list, with its name in the tooltip, and *via* and the account at the right
  end of the From line in the reading pane. Only a connected account is ever shown. API:
  `fetched_from` on messages in lists and on `GET /api/messages/{folder}/{uid}`, null for mail
  in other folders.
- The account mail belongs to only takes an `X-Rave-Fetched-From` header (which Rave adds to
  what it fetches) into account when it names a connected account: a sender could put one in
  mail delivered directly. A folder an account delivers into ("Deliver to folder") is that
  account's inbox: its mail, also imported or older mail without the header, is the account's,
  and it is classified again with the inbox when an account changes. Migration V107 makes such
  folders' sources, and inbox sources naming no account, unknown again for the background
  classification to fill in.

### Fixed

- **Bulk Delete** moves the selection to the trash; only mail already in the trash (or an account
  without one) is deleted for good, after asking (#19).
- **Replying** to mail sent to another address on one of your own domains (`info@example.com`)
  uses your identity on that domain, also when the mail came in through a fetched account.
- Junk and deleted mail never loads remote images by itself and is never prefetched, whatever the
  remote-images setting.
- Linked headlines in HTML mail wrap at spaces again instead of mid-word ("Alan Jackso / n's");
  only a link whose text is one long word, such as a URL, may still break anywhere.
- Open tagged messages and apply bulk actions from their actual folders, including when an
  imported Gmail label has messages in several folders with the same IMAP UID.
- Marketing mail whose dark-mode rule (`@media (prefers-color-scheme: dark)`) only keeps its
  background white is a light mail again, not adaptive: in dark mode it gets the light-mail
  handling (dimmed, inverted or shown as is) instead of following the app. Cached themes are
  detected again once (`email_theme_v3`).
- An account with its own folder and filters on (LMTP, Sieve decides where its mail goes) is
  known in the inbox as well, where mail no rule files stays; V108 has the inbox's sources
  classified again for such accounts. A folder only a Sieve rule files an account's mail into
  is the account's once it is chosen as the account's "deliver to folder".

### Thanks

- Peter Meiser ([@meiser79](https://github.com/meiser79)) for one login's mailbox on another IMAP
  server (#7) and which account a message came through (#17).
- Derek Battams ([@Slugger](https://github.com/Slugger)) for the tagged-message folder fix (#11)
  and the reports behind tag unread counts, the read/unread icons, remote images, After Delete or
  Junk, link wrapping and bulk Delete (#12–#16, #19).

If Rave is useful to you, the best help is telling someone who might need it, or opening an issue
when something doesn't work for you. Bug reports from setups other than mine are what make it
better.

## [0.9.1] – 2026-12-08

Contacts without an email address, AI agents that can work with contacts and change events,
emptying the trash in one go, and service notifications that show who they are from.

### Upgrading

- Migration V106 runs by itself (contacts may now be without an address). Google Contacts and
  CardDAV contacts that have only a phone number come in at the next sync.
- **AI agents (MCP)**: the new scopes (`contacts.read`, `contacts.write`, `settings.read`) are not
  added to existing tokens. Make a new token in Settings → AI agents to use the new tools.
- **Proxmox/LXC**: `rave-admin update --file <package>` installs a package you built yourself.

### Added

- **AI agents (MCP): contacts, changing events, deleting tasks, reading settings**
  ([mcp.md](docs/mcp.md)): new scopes `contacts.read` (`search_contacts` by name, any address,
  company, postal address or phone digits, also phone-only contacts; `get_contact` with every
  detail, groups and address book), `contacts.write` (`create_contact`, `update_contact` that
  changes only the fields given, `delete_contact`; address books written to their server,
  read-only ones refused) and `settings.read` (`get_vacation`, `list_filters` in readable form,
  `list_tags` with counts; nothing changes them). `calendar.write` adds `update_event` and
  `delete_event` (a recurring event needs `scope` this, following or all; events with attendees,
  invitations and other people's events are refused); `tasks.write` adds `delete_task`. New
  tokens have `contacts.read` and `settings.read` ticked and `contacts.write` not, in Settings →
  AI agents in all 11 languages. `lookup_contact` stays under `mail.read`. Delete tools carry
  MCP's `destructiveHint`.

- **Contacts without an email address** ([contacts.md](docs/contacts.md)): phone-only contacts
  (a name, a phone number or a company is enough) are synced from Google Contacts and CardDAV
  address books both ways, imported from vCard files (one without an address is the same contact
  as one with the same name and a shared phone number, else a new one) and exported with their
  phone numbers, and can be made in the contact form. The Contacts view lists them by name, then
  company, then phone, with the phone where the address would be and no compose button. They are
  never matched to, nor take over, another contact (matching stays by address), and compose,
  recipient suggestions and the MCP `lookup_contact` leave them out. A Google account's first
  sync counts them among the contacts added. Apple's contact groups (`KIND:group` cards) are not
  contacts. `POST /api/contacts` takes an empty `email`; a contact needs a name, an address, a
  phone or a company (400 `CONTACT_EMPTY`). Migration V106 (the address stays unique when there
  is one; contacts without one have it empty). Contacts without an address that a Google
  account's switch-off kept in Rave before are not matched when it is switched on again.

- **Relay-sender avatars** ([privacy-security.md](docs/privacy-security.md#sender-images)): mail a service
  sends on someone's behalf from one shared address ("Derek Battams
  <notifications@github.com>", "Peter Meiser via LinkedIn") shows the person's letter and colour
  with the service's logo as a small badge, instead of a column of identical logos. Known
  services (GitHub, GitLab, Atlassian, Bitbucket, Slack, Google Docs/Drive/Calendar, Teams and
  SharePoint, LinkedIn, Facebook, Discord, Figma, Notion, Trello, Asana, Linear) are listed, and
  the server adds addresses seen in your mail with three or more clearly different names
  (`GET /api/relay-senders`). The service's own mail ("GitHub", "github-actions[bot]") keeps the
  big logo.

- **Empty trash / Empty spam**: a button above the list of the trash or spam folder and an entry in
  that folder's menu delete everything in it for good, after asking (`POST /api/folders/{folder}/empty`;
  other folders are refused, mail arriving meanwhile stays, fetched mail among it is noted for
  cleanup at its account like any deletion for good).
- **`rave-admin update --file <package>`** ([deploy/lxc/README.md](deploy/lxc/README.md#a-package-built-elsewhere)):
  installs a package built elsewhere (`scripts/package-release.sh`) like a release: its version
  from the package, checked to run here, databases copied first, rolled back when it does not
  answer, `rave-admin rollback`, and older versions and copies removed. Refuses a package for
  another architecture, with files outside `rave-<version>/`, or older than the running version.

### Changed

- **Contacts: clear button, source filter and origin icons**: the search field has a × (Escape
  clears it too); a source filter (All, Rave, each address book with its account; a menu when
  there are many) beside the groups, remembered per device; rows and cards show a Google or
  address-book icon with book and account as tooltip, and the full card names the book under the
  name, read-only books with a lock.

- **Tasks: search and list origins**: a search above the lists (× and Escape clear it) finds
  words in the title or notes across all lists, open tasks first, each hit with its list, due
  date and done state, and opens the task in its list (`GET /api/tasks?q=`, at most 200 hits).
  Account headings show Google's G or a calendar icon with the account as tooltip; read-only
  lists show a lock and kept (detached) lists a "kept" badge.

### Fixed

- **Deleting for good** falls back to `EXPUNGE` when a server refuses `UID EXPUNGE` (the refusal
  was silently ignored and the messages stayed, flagged deleted).
- **Contacts**: the contact form no longer replaces a contact of an address book that has the
  address it saves (409 `CONTACT_ADDRESS_TAKEN`; Rave's own still gives way), and refuses a new
  address with a line break. vCard export escapes addresses; re-importing a file with cards
  without an address no longer duplicates them, and a nameless contact no longer gets its
  phone, company or address as its name after an export and import or a CardDAV round trip.
- Sender names are stored at most 512 characters long.

### Thanks

- Peter Meiser ([@meiser79](https://github.com/meiser79)) for Empty trash / Empty spam (#8) and
  `rave-admin update --file` (#10).
- Derek Battams ([@Slugger](https://github.com/Slugger)) for ignoring the stack's local Compose
  override (#9).

If Rave is useful to you, the best help is telling someone who might need it, or opening an issue
when something doesn't work for you. Bug reports from setups other than mine are what make it
better.

## [0.9.0] – 2026-12-08

Tasks, contacts synced both ways with CardDAV servers and Google, a new Contacts view, and
pictures of senders in the message list.

### Upgrading

- **Take a backup first** (`./rave-stack backup`, or your own of the data directory): migrations
  V095–V105 run by themselves at the first request of each user. A user database whose
  migrations fail is no longer used half-migrated: that user gets an error (the log says why)
  and it is tried again at the next request.
- **New setting `AVATARS_ENABLED`** (default `true`): the server looks up sender images.
  `false` turns the lookups off for everyone (contacts' own photos still show). It is in the
  stack's `.env.example`, so `./rave-stack update` lists it.
- **Google Tasks and Google Contacts** use the same OAuth client as Google calendars, but need
  more in its Google Cloud project before a user turns them on: enable the **Google Tasks API**
  and/or the **People API**, and add the scopes `https://www.googleapis.com/auth/tasks` and/or
  `https://www.googleapis.com/auth/contacts` to the OAuth consent screen. Then turn *Sync tasks*
  or *Sync contacts* on in Rave on the Google account's card; Rave asks Google once more, for
  that scope only. Accounts connected before keep working without them
  ([Google calendars](docs/calendar.md#google-calendars)).
- **Known limitation:** contacts without an email address (phone numbers only) are not synced
  from Google or CardDAV, nor imported from vCards, yet. They stay at the source untouched.
  Planned for the next release.
- **API:** the default identity and a connected account's own address can no longer be deleted
  through the API (`DELETE /api/identities/{id}` answers 400 `IDENTITY_DEFAULT` or
  `IDENTITY_ACCOUNT_ADDRESS`). `POST /api/contacts` with an `id` replaces the whole contact:
  fields left out (`phones`, `birthday`, ...) are cleared, so send the contact as
  `GET /api/contacts/{id}` returns it.

### Added

- **Tasks** ([tasks.md](docs/tasks.md)): a Tasks view next to Mail, Contacts and Calendar (with
  a phone layout, and a bottom tab you can add): lists of Rave's own, the task lists (VTODO) of
  calendar & contacts accounts (*Sync tasks* on the account's card, a switch per list) and
  Google Tasks (*Sync tasks* on the Google account; Google is asked for the Tasks scope only
  then), both ways. Title, notes, due date or time, priority, subtasks (`RELATED-TO`), done, and
  reminders through the calendar's notifications (web push, the Android app). Only the fields
  you change are written, with `If-Match`; a change made elsewhere to other fields is kept, one
  to the same field is shown as a conflict. **Make task** from an email (the reading pane's
  action bar, the phone's *…* menu, **Shift+T** in every shortcut set) links back to the mail
  (`X-RAVE-MESSAGE`, *Open email*). Tasks with a due date show in the calendar with a checkbox.
  Tasks are never lost when their source goes away: a list switched off or deleted on the
  server, an account removed or its Tasks switched off keeps them in Rave as a list of its own
  unless you choose to remove them from Rave (nothing is deleted on the server); doing so again
  joins the copy made before. Kept copies are capped at 100 lists of Rave's own and 200 MB per
  user; past that the list stays on the account, switched off, and the card says why. A task
  server out of reach answers `TASK_SERVER_UNREACHABLE` ("Couldn't reach the task server"). Task
  dates follow the *Date format* setting. MCP tools `list_tasks`, `create_task`,
  `complete_task`, `update_task` with the scopes `tasks.read` and `tasks.write`. `/api/tasks`;
  migration V103.
- **Contacts from calendar & contacts accounts (CardDAV), both ways**
  ([calendar.md](docs/calendar.md#contacts-carddav)), contributed by Peter Meiser (#4): a *Sync
  contacts* switch on the account's card finds its address books (iCloud, Fastmail, Nextcloud,
  Radicale, Baïkal...) with the same app password, and each address book has its own switch
  (off: listed, not synced, its contacts leave Rave). Cards with an email address become
  contacts with their name, addresses, phones, postal addresses, birthday, company, notes and
  photo; changes, new contacts (*Save in* an address book) and deletions are written back,
  editing only what changed in the card (`If-Match`, a concurrent change retried once on the
  fresh card, other changes kept). A contact of Rave's own with the same address is linked, not
  doubled, and gets its own details back (with the changes made in Rave meanwhile) when the card
  goes away, its book is switched off or the account's contacts are turned off; an address book
  never deletes another contact. Read-only address books are shown but do not take a contact
  over. A contact shows its address book's name on its card (its account's too when two accounts
  have a book of that name). Cards are read with at most 50 email addresses, phone numbers and
  postal addresses each and a note of 10,000 characters (Rave's own contacts' notes are not
  cut); what Rave does not read stays on the card. Contacts synced by an earlier version are
  read again from their stored vCards at the next sync (nothing fetched).
  `PUT /api/calendar/caldav/{id}/contacts`, `PUT /api/calendar/caldav/{id}/books/{book}`,
  `GET /api/contacts/books`; migrations V095, V100, V101, V102, V105.
- **Calendars, contacts or both** per calendar & contacts account: chosen when adding
  (`calendars`/`contacts` on `POST /api/calendar/caldav`) and switched on the card
  (`PUT /api/calendar/caldav/{id}/calendars`); an account for contacts only syncs no calendars
  and may be on a server without CalDAV. One of calendars, contacts and tasks stays on. The
  account can be renamed on its card. Migration V096.
- **Google Contacts, both ways**
  ([Google Contacts](docs/contacts.md#google-contacts)): a *Sync contacts*
  switch on a Google account's card syncs its My Contacts through the People API as an address
  book (*My Contacts*, offered in *Save in*): names, addresses, phones, postal addresses,
  company, notes, birthdays and photos (from Google's photo hosts only, placeholders skipped;
  failing photos retried later, not blocking the rest). Google is asked for the contacts scope
  only then (*Approve access at Google*). Incremental with sync tokens (a full listing when
  one expires), 429s backed off, one sync at a time per account; edits send only the changed
  fields with the etag and, when Google changed the contact meanwhile, go on top of Google's copy
  (the same field changed on both sides keeps Google's and reports a conflict). Contacts of
  Rave's own with any of a Google contact's addresses are linked, not doubled (the earliest
  address in Google's order wins; others stay untouched), and the first sync's result is shown
  on the card until dismissed. Switching it off or removing the account keeps the contacts in
  Rave (with photos) or removes them from Rave, never at Google. At most 20,000 contacts and
  50 MB per account. `PUT /api/contacts/google/{account}`,
  `DELETE /api/contacts/google/{account}/summary`, `contacts=1` on
  `/api/calendar/google/connect`, `contacts=keep|remove` on account removal; migration V104.
- **More on every contact**: phone numbers and more email addresses, each with its kind
  (*Mobile*, *Home*, *Work*, *Main*, fax, *Pager* or a label of your own; vCard `TYPE` and Apple's
  `X-ABLABEL`) and an icon per kind on the contact's card, chosen per row in the form; **postal
  addresses** (street, postal code, city, region, country) and a **birthday** (with or without
  the year, as vCard 4.0 and Apple write it); in the export too. **Photos** from address books
  (inline JPEG, PNG, GIF or WebP up to 1 MB; photos at a URL are not fetched) show for the
  contact and for mail from any of its addresses. `phones`/`emails` are entries
  `{value, types, label}` (plain strings still accepted), `email_kind` the first address's,
  `birthday`, `addresses`, `book_id`, `photo` on contacts; `GET /api/contacts/{id}/photo?v=`,
  `GET /api/contacts/photos`. Migrations V097, V098, V099.
- **Sender images** ([privacy-security.md](docs/privacy-security.md#sender-images)): the message list, the
  conversation and the reading pane show a picture per sender: the contact's photo, the domain's
  BIMI logo (only with an enforcing DMARC policy, never for freemail), Gravatar/Libravatar or the
  website's icon (both off by default), else the coloured letter. Rave's server looks them up
  (when new mail arrives, and for a row shown only the registrable domain), over https on port
  443 only, and caches them (30 days, "none" 7 days, at most 32 MB per user, 2,000 new lookups
  per user and hour); the browser never contacts anyone else. SVG logos are rebuilt from an
  allow-list and shown only as images. The Contacts view uses them for contacts without a photo.
  Settings → Reading → Senders chooses the sources and whether the list shows the circles on
  phones (on) and on wider screens (off). `GET /api/avatars`, `AVATARS_ENABLED`; never in the
  demo. No migration: the settings are kept in `user_meta`.
- **Selecting messages without the list jumping, and with the mouse**: the selection's actions
  take the place of the list's header (on phones, of the top bar) at the same height instead of
  appearing above the list. Without sender circles every row has a checkbox at its left edge;
  with them the circle shows a faint check on hover, and on a phone it flips round to a check. A
  click adds the row, Shift-click the range from the last one.
- **A long subject unfolds**: the reading pane shows a subject in two lines at most; a tap or
  click on a cut-off one shows all of it, and another folds it again.

### Changed

- **Contacts view** ([contacts.md](docs/contacts.md)): the whole address book in one
  list, sorted # A–Z Å Ä Ö (other accents with their letter) under letter headings, with an A–Ö
  rail along its edge to press or drag over (a toolbar of buttons for the keyboard and screen
  readers) and the current letter pinned on top. The search filters at once by name, any
  address, company or phone. On a wider screen the cards of the contacts from the top of the
  list fill the right side, the selected one in full; on a phone the list opens a contact as
  before.
- **Addresses are managed only in the table** on top of Settings → My account → Accounts: the
  mailbox and account cards no longer list them a second time; their summaries count them and
  link to the table. *Delete* moved into an address's form, asks first, and is not offered for
  the default address or a connected account's own address.
- CalDAV accounts are called **calendar & contacts accounts** in the interface; their texts are
  translated into German too.
- The repeat rule's end date in the event form follows the *Date format* setting.
- Google Tasks and Calendar: an API not enabled in the OAuth client's Cloud project is said in
  words on the account's card, with a link to the console page that enables it.
- Backend: the CardDAV and vCard code is in `src/contacts`, the WebDAV session and what CalDAV
  and CardDAV do alike with a collection in `src/dav`.

### Fixed

- **Junk in the reading pane** (#6) uses the server's detected junk folder, also one named
  `Junk`, and reports a failed move or a missing junk folder instead of showing success first.
- **A server Rave cannot parse is no longer "unreachable"**: an IMAP response that does not
  follow the protocol answers `SERVER_PROTOCOL` ("The mail server answered in a way Rave could
  not read", with a hint to report the server software) instead of `SERVER_UNREACHABLE`, and the
  log shows the response as text (cut to 200 characters) instead of a byte array.
- **`./rave-stack update` says each restart once, with its reason** (its files changed, or no
  record of what it read, to be sure), and names only services that are running, the dry run
  too.

### Security

Fixes to what 0.8.2 already had, from reviews of this release:

- **Calendar sync holds bounded memory**: a multiget stops reading once the fetched bodies pass
  the source's byte limit, instead of holding up to 20,000 bodies of 1 MB before the limit was
  checked. The same applies to the new address books and task lists.
- **Reminders**: at most 20 pushes per user and minute, sent at once; the rest are summed up in
  one push ("And N more reminders"). Thousands of alarms for one minute from a server held up
  every other user's reminders.
- **Identities**: a connected account's own address can no longer be deleted on its own or
  renamed to another address (which escaped the delete guard), and the default identity cannot
  be deleted (`IDENTITY_ACCOUNT_ADDRESS`, `IDENTITY_DEFAULT`).

### Thanks

- Peter Meiser ([@meiser79](https://github.com/meiser79)) for contacts from CardDAV address books,
  both ways (#4).
- Derek Battams ([@Slugger](https://github.com/Slugger)) for the Junk folder fix in the reading
  pane (#6).

## [0.8.2] – 2026-12-07

### Added

- **Docs: Rave with Podman on a Virtualmin server** ([docs/virtualmin.md](docs/virtualmin.md)):
  the settings for Virtualmin's Dovecot and Postfix, a Quadlet unit (rootful and rootless),
  Virtualmin's proxy with WebSockets, backups and `podman auto-update`. Tested on Virtualmin 8.3
  and Debian 13.
- **Wide HTML mails fit the reading pane**: a newsletter built with fixed-width tables (typically
  600 px) that is wider than the pane is shrunk to fit it, as Gmail and Apple Mail do, instead of
  scrolling sideways; never below 50 %, beyond which it scrolls as before. Mails that fit are left
  as they are. On a phone, pinch with two fingers to zoom between fit and 200 % around the fingers,
  and double-tap to switch between fit and 100 % at the tapped spot; zoomed in, the mail pans
  sideways and swipes between messages work at its edges as for other wide mails. A slim line above
  the mail says it was zoomed to fit, with a button for actual size / fit to width. Rave does this
  from its own page through the iframe's same-origin access (CSS `zoom` on the mail's body, touch
  listeners on its document); the sandbox and the mail's CSP are unchanged and nothing runs in the
  mail.

### Fixed

- **Remote images behind strict CDNs load through the image proxy**: some CDNs (Akamai, e.g. in
  front of community.oracle.com) refused the proxy's request with 403. It now speaks HTTP/2 and sends
  the `Sec-Fetch-*` headers a browser sends for an image of another site (still no cookies or
  Referer). An image that failed is tried again after an hour instead of a day.
- **`docker stop` / `podman stop` no longer take 10 seconds**: the server runs as PID 1 in the
  image and ignored SIGTERM, so every stop waited for the SIGKILL. It now shuts down on SIGTERM and
  SIGINT: no new connections, WebSockets closed ("going away", the page reconnects), requests,
  a running sync cycle or scheduled send get up to 5 seconds to finish, the databases' WAL is
  checkpointed, exit code 0 (a few milliseconds when idle). systemd (`rave.service`) benefits too.
- **Health check without curl, also under Podman**: `rav-email-server healthcheck` asks the server's
  own `/api/health` (HOST, PORT, BASE_PATH as the server reads them) and exits 0 or 1. The image's
  `HEALTHCHECK` uses it. The published image is OCI, which carries no `HEALTHCHECK`, so a Podman
  Quadlet unit sets `HealthCmd=/app/rav-email-server healthcheck` itself
  ([docs/virtualmin.md](docs/virtualmin.md)).
- **No live updates now says so**: behind a reverse proxy that does not pass WebSockets the page
  never heard of new mail and gave no sign of it. When the live connection never opens (three
  failed attempts, or one that hangs 15 seconds, while online and visible), a dismissible notice
  says live updates are off and points to the reverse proxy guide; the folder list and the open list
  refresh by polling meanwhile (as before while disconnected). Drops after the connection once
  worked (sleep, network changes, a restart) never show it.
- **Mail that came while signed out shows at once after sign-in**: signing in starts a sync right
  away, and a page that connects just after a sync is told to reload its lists; before, such mail
  appeared only at the next sync round, about 30 seconds later. A reconnecting page also syncs at
  once instead of after a round.
- **Logins without @ can sign in**: the sign-in field (and Add account, and the administrators'
  Add user) was an email field, so the browser refused `anna` or `anna.example` ("Please include an
  '@'") although the server accepts them with `LOGIN_REQUIRE_ADDRESS=false`. It is a text field with
  the email keyboard now.
- **`TLS_CA_CERT_PATH` reads a whole bundle**: only the first certificate of the PEM file was
  trusted, so a server signed by the second (an intermediate and its root in one file) failed. All
  certificates are trusted now (main mail server, other accounts, identity SMTP, ManageSieve), and
  the log says how many were loaded.
- **Accounts keep the name you give them, and two never look alike**
  ([#5](https://github.com/henrikekblad/rave/issues/5)): an account named after its own address
  was shown as "Gmail" (or "Outlook", or its domain), so two Gmail accounts were both "Gmail" under
  Inbox, in the list title, under "Receives in" and on the account cards. The name is now shown as
  typed, and where accounts are listed side by side, accounts that would share a label (two both
  named "Gmail") show their addresses instead. A second Gmail account is suggested its address as
  its name, and a name another account already goes by is refused. Accounts can be renamed with the
  new pencil button on their card in Settings → Accounts; an empty name names the account after its
  address.
- **Light mails with a dark footer are dimmed in dark mode again**: a white newsletter whose
  footer has a dark background was taken as a dark mail, so dark mode didn't dim it. Repeated
  elements of one kind (such as the newsletter's many white tables) now all count, with
  diminishing weight, instead of once; the same color twice on one element still counts once, and
  a body background still outweighs a few buttons. Mail classified before is classified again once,
  the next time it is opened.

### Thanks

- [@simonaplin](https://github.com/simonaplin) for #5 (two Gmail accounts both called "Gmail").
- The Virtualmin community for asking for a container setup, which led to the Podman guide and
  the shutdown, health check and live-update fixes.

## [0.8.1] – 2026-12-07

### Upgrading

- **Docker stack:** stacks on 0.8.0 or older don't have `./rave-stack update` yet. Get the new
  script once, then let it do the rest (it also works in a git checkout):
  `curl -fsSLO https://raw.githubusercontent.com/henrikekblad/rave/main/deploy/stack/rave-stack && chmod +x rave-stack && ./rave-stack update`.
  It updates the stack's files (keeping your own edits, with the release's version beside them as
  `.new`), adds the Dovecot script that keeps fetched mail's read state, never touches `.env`, pulls
  the images and restarts what changed. From now on `./rave-stack update` is all it takes.
- **Proxmox / LXC:** installs on 0.8.0 or older need the new `rave-admin` once:
  `curl -fsSL -o /usr/local/sbin/rave-admin https://raw.githubusercontent.com/henrikekblad/rave/main/deploy/lxc/rave-admin && rave-admin update`.
  It applies the Dovecot and Caddy changes itself; later updates refresh `rave-admin` on their own.
- **Behind a reverse proxy:** Rave now reads the client's address from the right of
  `X-Forwarded-For`. A proxy that sends only `X-Real-IP` needs `CLIENT_IP_HEADER=X-Real-IP`; set
  `TRUSTED_PROXIES` to your proxy's address rather than whole private ranges.
- **`ALLOW_CUSTOM_MAIL_SERVERS` is now `false` by default.** Installs that let users sign in to their
  own mail servers must set it again; see Security below.
- Database migrations run by themselves. Saved sessions count as signed in with the password
  only, so administrators with `RAVE_ADMIN_REQUIRE_2FA` confirm their second factor once.

### Added

- **Passkeys for two-step verification** ([privacy-security.md](docs/privacy-security.md#two-step-verification-and-passkeys)):
  after the password, confirm the sign-in with a passkey instead of, or besides, the authenticator
  app. Unlike passwordless passkeys they need no PRF extension, so they work with password
  managers such as Bitwarden and 1Password, the device's own passkeys and security keys (user
  verification preferred). Settings → Security lists them by name; sign-in asks for the passkey
  first and offers the code instead; they count as two-step verification for administrators, who
  can also confirm their re-authentication with one (migration V092). Administration → Users has
  *Reset two-step* for a user who lost their authenticator.
- **Clearer passwordless passkey errors**: where the browser reports that it cannot return a PRF
  result (`getClientCapabilities()`), Settings → Security says so before starting and suggests a
  passkey for two-step verification; a passkey refused for lack of PRF now explains that the
  password manager or browser may have saved an unusable passkey for the site, to delete there.
- **Several addresses per connected account** ([other-accounts.md](docs/other-accounts.md)):
  addresses are added in one place, the Addresses overview on top of Accounts, whose form asks
  where the mail arrives (*Receives in*: the mailbox or a connected account); editing an address
  can move it too (`PUT /api/identities/{id}` takes `account_id`; an account's own address stays).
  The Mailbox card's *Add address* shows only while there is no overview. An address of an account
  whose *Send* is on goes out through it like the account's own address, unless it has a route of
  its own.
- **Updates bring configuration changes** ([stack](deploy/stack/README.md#upgrading),
  [LXC](deploy/lxc/README.md#updating)): `./rave-stack update [version]` brings the Docker stack's
  own files (compose files, `dovecot/`, `tika/`, `Caddyfile`) to a release: in a git checkout by
  moving it to the release's tag, otherwise by downloading them; a file you changed is kept and the
  release's is written beside it as `.new`; `.env` is never touched and new settings in
  `.env.example` are listed; then it pulls (an image it cannot pull, such as a `RAVE_IMAGE` built
  by hand, is named in a warning and used as it is), starts and restarts what changed
  (`--dry-run` shows it all first). It records what it applied in `.rave-stack.applied`, so files
  changed since, for instance by a `git pull` of your own, still restart Dovecot, Tika or Caddy on
  the next `update`. A `dovecot.conf` you changed gets the LMTP flags block added (with a backup,
  checked with `doveconf -n` and put back if Dovecot refuses it); one that is not the stack's own is
  left alone, with the block printed to add by hand. From 0.8.0 and older, fetch the new
  `rave-stack` with `curl` first, in a git checkout too, then run `./rave-stack update`.
  `rave-admin update` now brings the release's `rave-admin` and applies the
  configuration changes the release needs (`rave-admin migrate` by hand): each adds only what it
  needs to a configuration you may have edited, validates it and puts the old file back if it is
  refused. Until now an update replaced only Rave (LXC) or the images (stack), so changes such as
  the LMTP flags script below did not reach existing installs.

### Fixed

- **Escape keeps your place**: cancelling a search, or going back from an open message, leaves the
  message selected and in view, and j/k go on from it (it jumped to the top of the list).
- **No "new mail" notice for a delete**: deleting or moving a message out of a folder you get
  notices for showed "(no subject)" with the folder's name at the bottom of the window.
- **Inbox per account**: the mailbox's own mail is listed as *Other*, after the accounts (its address
  in the tooltip); the chevron folds the Inbox and the Archive even while one of their entries is
  open.
- **A message without a To header** (sent as Bcc) shows "undisclosed recipients" instead of an
  empty *To:*.
- **The conversation list no longer jolts the window**: scrolling it to the open message scrolled
  the page's panes too when the list had nothing to scroll.
- **Settings → Reading**: the quick filter checkboxes sit under their switch, not crossed by a line.
- **Fetched mail keeps its read state with LMTP** ([other-accounts.md](docs/other-accounts.md)):
  mail delivered over LMTP (the Docker stack's and the LXC install's default) arrived unread and
  unstarred even when it was read, starred or answered at the source. Rave now puts the flags in an
  `X-Rave-Flags` header (removing any copy the message came with, so a sender cannot mark their
  own mail read), and a `sieve_before` script the stack and the LXC install set up turns it into
  flags before the user's filters run; the filters' `fileinto` and keep store them. Existing
  installs get it with their update: `rave-admin update` adds it to the LXC install's Dovecot
  configuration and `./rave-stack update` brings the stack's new `dovecot/` files and restarts
  Dovecot. A `rave-admin` or `rave-stack` from 0.8.0 or before must be fetched once first
  ([LXC](deploy/lxc/README.md#updating), [stack](deploy/stack/README.md#upgrading)). Updated
  another way: rerun `install.sh` (LXC), or take the release's `dovecot/` files and restart the
  dovecot container (stack). Mail already fetched is not changed.
- **A folder's unread count agrees with the list's unread dots**: a list that came with mail the
  folder list had not heard of (synced while the folder was opened, with no event to refresh the
  folder list) showed unread rows under a folder without a count. The list now brings the folder's
  count, counted from the same cache.
- **Scrolling a conversation list skipped conversations**: a folder opened right after the app
  loaded showed the folder list's preview (its newest 20 conversations) as the list's first page,
  and the next page was counted in pages of 50 after it, so conversations 21 to 50 never appeared
  (in the demo, everything between Friday and 10 November). The list now asks for the rows after
  the ones it shows. The quick filters, search and lists loaded without the preview were not
  affected.
- **The demo has tags again**: the seed never made any (the tags seen before were added by hand
  and gone at the next hourly reset). The generator now puts Clients/Copperleaf, Clients/Harbor &
  Finch, Clients/Quillmark, Follow up and Personal on the messages as IMAP keywords, and the seed
  names and colours the tags Rave makes of them.
- **Settings → Accounts**: in the demo, the example accounts show one locked "Example account" in
  place of sign-in and remove buttons that looked usable. An address of a switched-off account
  says "Gmail (off)" under *Receives in* instead of "—". A section's buttons sit level with its
  heading (a demo note under the button pushed "Connected accounts" down beside it).
- **Sidebar**: the mailbox's own entry under an expanded Inbox shows the address's local part (the
  whole address was cut off), with the full address as its tooltip.
- **Keyboard shortcuts (?)**: the keys wrap before the action's name does ("Delete (move to Trash)"
  with three keys took three lines), in a wider dialog.
- **Conversation list**: expanding it, or a conversation that loaded after the message, scrolls to
  the open message; "Currently viewing" was cut off at the bottom.

### Security

Fixes from a review of sign-in and two-step verification, and from a second review of those
fixes. **Upgrade notes** first:

- **Behind a reverse proxy, set `TRUSTED_PROXIES` to every proxy in front of Rave, and to nothing
  else**: narrow it to the proxy's own address or network. Every address listed may claim any
  client address, so the Docker stack's default (all RFC 1918 ranges, as the LXC install's in
  proxy mode) lets a LAN machine that reaches Rave directly choose a new address for every guess.
  Know too that **`X-Real-IP` is no longer read unless `CLIENT_IP_HEADER=X-Real-IP`**: the
  client's address now comes from `X-Forwarded-For`, read from the right (the first address that
  is not a trusted proxy). A proxy that sets `X-Forwarded-For` the usual way (nginx's
  `$proxy_add_x_forwarded_for`, Caddy, Traefik) needs no change; one that sends only `X-Real-IP`
  needs `CLIENT_IP_HEADER=X-Real-IP`, and must then overwrite any `X-Real-IP` the client sent
  ([reverse-proxy.md](docs/reverse-proxy.md#the-clients-address)). The shipped Caddyfiles set
  `X-Real-IP` now too, for other software behind them (`rave-admin update` adds it to the LXC
  install's Caddyfile; `./rave-stack update` brings the stack's). Entries with a port or an IPv6
  address in brackets (`192.0.2.1:5678`, `[2001:db8::1]:443`) are read; a trusted proxy's request
  with `X-Real-IP` but no usable `X-Forwarded-For` logs a one-time warning pointing at
  `CLIENT_IP_HEADER`.
- **`ALLOW_CUSTOM_MAIL_SERVERS` is now `false` by default** (breaking for installs that relied on
  the old default of `true`; the stack, the LXC install and the demo already set `false`). Set it
  to `true` to keep letting users sign in to mail servers of their own. A login on such a server
  now gets a data directory bound to the login and the server (its host, port and TLS together):
  its owner starts with an empty one after the upgrade unless the operator binds the old
  directory with `rav-email-server server-db bind-host <login> <imap-host> [--port <n>] [--plain]`
  ([configuration.md](docs/configuration.md#custom-mail-servers)). Only the configured
  `IMAP_HOST`, `IMAP_PORT` and `TLS_ENABLED` together are the configured server: the same host
  on another port, or with TLS on where it is off, is a custom server. Plain IMAP to a custom
  server is refused unless `CUSTOM_SERVERS_ALLOW_PLAIN_IMAP=true`. Rave refuses to start with
  custom servers and `USER_DIRECTORY_COMMAND` together.
- **Installs that had custom mail servers on: revoke app and AI agent tokens and review users.**
  Up to 0.8 a sign-in on another server used the data directory of the address alone, so anyone
  with a mail server of their own could reach a user's Rave data and make tokens there; tokens
  outlive sessions. Nothing recorded which sign-ins those were, so Rave cannot find such tokens
  itself: revoke them (each user in Settings → AI agents / Apps, or remove the rows of
  `app_tokens` in `DATA_DIR/server.sqlite`) and look at who has data directories and
  administrator rights. Rave revokes once, at the first start, the tokens of directories the
  server database records as used with another server (logged, and in the administrators' log).
- **`LOGIN_REQUIRE_ADDRESS`** (new, default `false`, also in the Docker stack, which reads it from
  `.env`, and the LXC install): logins must be full addresses. The stack and the LXC install leave
  it off because their users may be bare names (`adduser owner`) and their Dovecot has no default
  realm, so `owner` is one user there, not another spelling of an address; turn it on when every
  user is an address. Without a user directory, Rave keeps one data directory per
  person only if the mail server accepts one spelling of each user; one that also takes `anna`
  for `anna@example.com` (a default realm) makes that a second person to Rave, without the first
  one's two-step verification. Set it for such a server
  ([configuration.md](docs/configuration.md#one-data-directory-per-person)).
- **`LOGIN_CASE` keeps its default (`exact`)**, but sign-in now finds a person's data directory
  whatever case they type in both modes, and new directories are named by the lower-case login.
  Existing directories stay where they are (`lower` still moves them at the next sign-in, as
  before). Directories from before the server database recorded sign-ins are matched at start
  from the address in their identity; those that cannot be are logged. A login with two
  candidate directories is refused (`ACCOUNT_NEEDS_ADMIN`, the directories logged) until the
  administrator removes or merges one.
- Administrators under `RAVE_ADMIN_REQUIRE_2FA` need a session that went through two-step
  verification: sessions from before the upgrade (and password-only ones) are asked to
  re-authenticate with their second factor once. A passwordless passkey counts as two-step
  verification only with passkey-only sign-in on.
- Settings → Security asks for the password (and second factor) again before a factor is added
  or removed or passkey-only is switched; removing the authenticator app no longer asks for a
  code in its own dialog.
- Each lockout of the account in a row (wrong codes after the right password) lasts twice as long
  as the one before (15 minutes, then 30, 60 ... up to a day; migration V094), until a sign-in
  succeeds. A source's lockout (wrong passwords or answers from one address) is always 15
  minutes: a source may be shared, and a growing lock would let anyone behind the same NAT keep
  the owner out for a day.
- Persisted sessions (`SESSION_PERSIST`) whose data directory is not the one sign-in would give
  their login now are not restored after the upgrade: those people sign in again.
- Removing a user (`rave-stack`/`rave-admin deluser` and `purge`) removes every data directory of
  the login, other spellings' too (`rav-email-server user-dirs <login>` lists them). A directory
  left behind by an earlier removal (server migration V012) is never given to a new user of the
  login: sign-in is refused (`ACCOUNT_NEEDS_ADMIN`) until it is removed. Once removed, the new
  user's directory of that name is no longer marked as left behind before it is made (not only
  when the sign-in is recorded), so a failed record cannot lock the new user out.

The fixes:

- **Another spelling of the login skipped two-step verification.** Two-step settings live in a
  data directory named after the login as typed; with `LOGIN_CASE=exact` another case (accepted by
  a mail server that ignores case) found an empty directory, so the password alone opened the
  mailbox, and with an address in `RAVE_ADMINS` the administration too. Sign-in now resolves the
  person's directory without case (`users::login_case`), refuses a spelling whose directory lacks
  the factor another spelling's has, and with a user directory accepts only listed logins, in the
  listed spelling (so an alias such as `erik` for `erik@example.com` is refused too).
- **A custom mail server could sign in as anyone.** With `ALLOW_CUSTOM_MAIL_SERVERS`, the identity
  was the address alone: signing in as the victim against one's own IMAP server opened the
  victim's Rave data. Such logins now get a directory bound to (login, server), are never
  administrators, and the admin routes and their re-authentication require a session on
  `IMAP_HOST`.
- **`RAVE_ADMIN_REQUIRE_2FA` was satisfied by a factor never asked for**: a passwordless passkey
  counted as two-step verification while the password alone still signed in, and the
  administrator's re-authentication then took the password alone. Sessions now record how they
  were signed in (password, password and code, password and passkey, passwordless passkey); the
  admin routes want one that went through two-step verification, and re-authentication asks for
  the passkey when it is the only factor (`POST /api/mfa/second-factor/challenge` gives a
  passwordless passkey's challenge then).
- **Anyone could lock a user out**: five wrong passwords with any code, or answers to made-up
  challenges, locked the account's second step for 15 minutes for everyone. Failures are now
  counted per source (IPv4 address or IPv6 /64, migration V093); only wrong codes after the right
  password lock the whole account; answers to unknown or expired challenges and an unreachable
  mail server are not counted; and a lock that ran out starts the count over. A source's row is
  never pruned while its lock runs.
- **The client chose its own address**: `X-Real-IP` from a trusted proxy was believed first, and
  then the leftmost `X-Forwarded-For` entry; the bundled Caddy passed on whatever the client sent
  in either. Every guess could come from a new "source", so the per-source lockout and the
  per-IP rate limits never applied. Now `X-Forwarded-For` is read from the right, and another
  header only when `CLIENT_IP_HEADER` names it.
- **Codes guessed in parallel**: requests sent side by side all passed the lock check before any
  failure was counted, so 60 requests with the right password compared 60 codes. The lock is now
  read again, and the attempt counted, in the same write transaction as the comparison (at most
  five are compared; a failed commit rolls back, so the pooled connection is never left inside the
  transaction), and account locks in a row grow (15 minutes doubling, up to a day).
- **Pending passkey challenges could be used up**: one pool of 10 000 for every account and
  purpose, filled by asking for sign-in challenges; then five per account and purpose, the oldest
  replaced, so five requests from anyone threw out the challenge the owner was answering. Now at
  most five wait per account, purpose and source (sign-in, re-authentication, passwordless
  sign-in per address), a new one replacing only that source's oldest; a full pool refuses new
  challenges (503) instead of evicting others'. One source keeps at most 20 waiting across all
  accounts (its oldest replaced), the fake challenges of unknown or unenrolled addresses for
  passwordless sign-in are not stored at all, and the pool holds 20 000: one source asking for
  many addresses can no longer fill it and refuse everyone. Starting a ceremony is rate-limited per source;
  every per-IP limit counts an IPv6 address by its /64. A passwordless passkey's enrolment is
  bound to the user who began it.
- **The configured server was told by its host alone**: with custom servers on, an IMAP server on
  another port of `IMAP_HOST` (or the same port with TLS switched) was "the configured server":
  a password it accepted opened that address's data directory and, for an address in
  `RAVE_ADMINS`, administration. Host, port and TLS must now all match; a custom directory is
  bound to all three (server migration V012).
- **Artefacts kept after the upgrade**: a persisted session is restored only when its data
  directory is the one sign-in gives its login on its server now (or one `bind-host` bound to
  that login and server: those were dropped at every restart before). Tokens: see the upgrade
  notes.
- **An administrator signed in with a passwordless passkey could never step up**: a
  re-authentication with the password and a second factor upgraded only password-only sessions.
  It now upgrades any session that is not two-step.
- **A failed directory move or deletion locked the user out**: the directory stayed marked as
  deleted, and every sign-in answered 503 until a restart. The mark is now taken back when the
  directory is still there, and sign-in takes it back too.
- **`server-db bind-host` could strip two-step verification**: binding a directory with a second
  factor, or one the configured server's sign-in used, handed it to another server whose
  password alone then opened it. It now says what would happen and needs `--force`.
- **`deluser` left another spelling's directory behind**, and the backfill at the next start gave
  it back to the login, so a new user of the same login got the old one's data and two-step
  verification. See the upgrade notes.
- Smaller: the login is trimmed once where sign-in starts; the user directory's listed spelling
  is the one sent on (it was lower-cased); unknown logins asked at once start one user directory
  helper, not one each; passwordless sign-in drops a `browser_id` that is not one of Rave's (as
  password sign-in does); the server database compares logins in Unicode lower case (SQLite's
  `lower()` knows only ASCII, so `ÖRJAN@` and `örjan@` were two logins).
- **A session alone could add, remove or replace second factors**: enrolling or removing a
  passkey (either kind), TOTP setup, confirmation and removal, and passkey-only now need a
  re-authentication within ten minutes (`POST /api/mfa/reauth`: the password, and the second
  factor when enrolled), and a new authenticator app is refused while one is enrolled
  (`TOTP_ALREADY_ENROLLED`). Settings → Security asks for it in a dialog.
- **The two-step check failed open**: a database error read as "no two-step verification". Sign-in,
  re-authentication and the admin guard now refuse (503) when the settings cannot be read.
- **Before the password**: a login without two-step verification, or unknown, gets no challenge
  and no credential ids (the answer a wrong password gets); what the question still reveals for
  an enrolled account is documented in [privacy-security.md](docs/privacy-security.md#two-step-verification-and-passkeys).
- **An administrator's *Reset two-step*** now also signs the user out everywhere and revokes their
  app and MCP tokens (`{"keepSessions": true}` keeps them; logged either way).
- **Sign-in with a passkey for two-step verification** fetched a fresh challenge by sending the
  login again; when two-step verification had been reset meanwhile, that made a session the page
  ignored. The page now takes it as the completed sign-in.

### Thanks

- [@meiser79](https://github.com/meiser79) for the first contribution: several addresses per connected account (#3).
- [@ruhanirabin](https://github.com/ruhanirabin) for testing the Proxmox installer and reporting what went wrong (#2): the installer's error reporting, fetched mail's read state over LMTP and passkeys as a second factor all came from it.
- Everyone on Reddit who tried the demo and said what was missing, among them the Gmail-style keyboard shortcuts and Proton Mail Bridge as a connected account.

## [0.8.0] – 2026-12-07

### Added

- **AI agents (MCP)** ([mcp.md](docs/mcp.md)): a built-in Model Context Protocol server at
  `/api/mcp` (Streamable HTTP, stateless) for Claude Desktop, Claude Code and other MCP clients.
  Settings → AI agents makes agent tokens with scopes (`mail.read`, `mail.draft`,
  `mail.organize`, `mail.send`, `calendar.read`, `calendar.write`; reading, drafting and the
  calendar ticked by default, sending not), shows the endpoint, setup snippets and an activity log
  of every tool call (kept 30 days, no message bodies; migration V088). Tools: search mail with
  the web's query syntax, read messages, threads and extracted attachment text, list folders,
  addresses and contacts, create drafts and reply drafts (From picked as the web's Reply does),
  move, archive, flag, tag and snooze, send an existing draft through the Outbox (it waits at
  least a minute), list events, find free time, create events and answer invitations. Mail
  content is handed to agents as marked, untrusted data; per-token rate limits; badge tokens get
  no MCP access. `MCP_ENABLED` (default `true`) turns it off server-wide; the demo refuses it.
  Changing your password revokes agent tokens.
  Tightened before release (migration V090): `send_draft` sends only drafts an agent made
  (recorded with the draft), from the stored draft rather than the display copy, and drafts are
  listed without their Message-ID; an invitation answer that goes by mail needs `mail.send` too,
  counts as a send and is refused unless the organizer sent the mail; handler errors and other
  mail-derived text reach the agent only inside the untrusted-data markers, and long results are
  shortened before wrapping so the markers always close; `snooze` answers with a count only. The
  call limit is taken before scope checks, rate-limited calls write one *limited* audit row a
  minute, the log is pruned at 30 days or 50 000 rows, and sends and invitation answers are
  logged with their recipients, subject (80 characters), Outbox id or organizer (never bodies).
  At most 4 requests per token at once. Tokens unused for 90 days expire (shown in Settings),
  are refused while an administrator-set password must be changed, and every tool is suspended
  after the mail server rejects the kept login until the user signs in again; only a successful
  mail-server tool keeps that login alive. Agents use the kept login only for the configured
  mail server, and never create a database for a user without one. Only failed bearer attempts
  are throttled per address (a valid token passes; badge tokens too). The `Origin` check compares
  scheme, host and port and believes `X-Forwarded-Host` only from `TRUSTED_PROXIES`. The Claude
  Code snippet reads the token at a hidden prompt instead of putting it on the command line.
  After a test against a real mailbox: `search_mail`'s description teaches the query syntax
  (`word*`, `has:invite`, `is:read` added to the list) and how to search well (any word may match,
  so broad words find newsletters; use several specific terms, `word*` for compounds, and
  `has:attachment` or `filename:` for documents; attachment text is searched and `attachment_match`
  names the file). `get_attachment_text`'s `filename` is optional: the message's only attachment
  with text is read, and with several the names are listed to pick from. `list_accounts` keeps its
  data markers but says it is the user's own configuration, not other people's writing.
- Drafts keep their From identity: saving a draft writes the chosen identity as its From, and
  reopening it from Drafts picks that identity again.

- **Quick filters, your choice** ([mail.md](docs/mail.md#reading-and-writing)): Settings →
  Reading → *Quick filters* switches the chip row above the message list off, or chooses which of
  *Unread*, *Starred* and *Attachments* it shows; saved with the account (`quick_filters` in the
  display preferences, migration V089: null = all, the default; `""` = none; otherwise a comma
  list of `unread,flagged,attachments`, anything else refused with 400). With nothing to show the
  row is not drawn. A filter that is on (say `filter=unread` from a link) keeps its chip even when
  hidden, so it can be cleared. Also found by the settings search ("quick filters", "unread
  filter", "chips").
- **Quick filters over search results**: the same chips (as chosen in the settings) above the
  results; a chip is on while its operator is in the query, and toggling it adds or takes out
  `is:unread`, `is:starred` or `has:attachment` in the search field and searches again. Each
  chip's tooltip teaches its operator ("Same as `is:starred` in search"). `is:unread` and
  `is:read` (supported by the search all along) are now listed with the other operators.

- **The demo shows the inbox per account**: two made-up connected accounts (a Gmail-style one and a
  work one, reserved domains only) are added at the demo's seeding through `DEMO_ACCOUNTS`, stored
  switched off with no secret; the demo never connects to them. Their cards in Settings → Accounts
  read "Off". The demo's privacy note mentions the proxy's short page-load log, from which only
  daily visit counts are kept.

### Fixed

- **Plain text view**: web and mail addresses are links there too (the view bypassed the linkify),
  and its toggle is one lit *Plain text* button like *Headers*, instead of a lit *HTML* that read as
  HTML being shown.
- **Opening a folder shows its newest message again**: while the new list loaded, the previous
  folder's rows were still shown, and the visit was spent on their newest message (nothing, or a
  404, was opened).
- **Demo**: display choices (theme, density, language, shortcut set) stay in the visitor's browser
  instead of changing the shared demo account for everyone.
- **Proxmox script**: a failing step names itself, shows the end of its log
  (`/tmp/rave-lxc-<date>.log`, `RAVE_LXC_LOG`) and keeps the container, instead of stopping
  silently; the container's HTTPS reach to GitHub is checked before the downloads, which retry.
- **Inbox per account** goes by the address mail was sent to. A message belongs to the connected
  account whose address (its login, or an identity linked to it) is in To, then Cc (header order),
  else in `Delivered-To` / `X-Original-To`; when the account that fetched it is among them, that one;
  else the account that fetched it (`X-Rave-Fetched-From`). So mail one account forwards to another
  (a work address to Gmail), or that an external fetcher delivers, counts as the account it was sent
  to. Case-insensitive, and Gmail addresses also without dots and `+suffix`. Only accounts that
  deliver into that folder count. New mail is classified as it arrives; migrations V087 and V091 make
  the inbox's sources unknown again so the sync worker's backfill classifies them anew (2000 per
  cycle, now also asking the server for `Delivered-To` and `X-Original-To`). Adding or removing an
  account, or changing its address, folder or an identity's address, does the same for the inbox.

- **Attachment text without character references.** Text extracted by Tika could hold `&#32;`,
  `&amp;` and the like; they are decoded (numeric and the common named ones) before indexing, and
  text indexed before is decoded when read back (by AI agents) and when the message is indexed
  again. No reindex needed.

### Security

- **A session on its own mail server keeps its password there.** With
  `ALLOW_CUSTOM_MAIL_SERVERS`, a user who signed in to their own IMAP server had most web requests
  (folders, messages, flags, tags, snooze, quota, drafts, the Sent copy) built with the configured
  `IMAP_HOST`, port and TLS and that user's password, and sending used the configured `SMTP_HOST`.
  Every request now connects to the IMAP server, port and TLS setting the session signed in with;
  sending uses the configured SMTP server only for sessions on the configured IMAP server, else
  the session's own SMTP server. `IMAP_CONNECT_HOST` / `SMTP_CONNECT_HOST` (and the pre-built SMTP
  TLS settings) now apply only to connections to the configured host: before, signing in to a
  custom server also made its TCP connection to the configured server's address. ManageSieve
  (`SIEVE_HOST`) is used only for sessions on the configured server. Background work for a custom
  server's login (vacation replies, forwarding filters, scheduled mail sent while no session is
  signed in) does not fall back to the configured SMTP server, as that login has none known.

## [0.7.0] – 2026-12-07

### Added

- **Keyboard shortcut sets** ([keyboard-shortcuts.md](docs/keyboard-shortcuts.md)): Settings →
  Reading → *Shortcut set*: **Gmail** (default), **Outlook**, **Thunderbird** or **Off**, saved with
  the account (`keyboard_shortcuts` in the display preferences, migration V086), so every device
  follows it. The Gmail set follows Gmail's list where Rave has the feature: `a` reply all, `#`
  delete, `!` spam, `z` undo (the last action that offered Undo), Shift+I / Shift+U read and
  unread, `o`/Enter open, `u` back to the list, `/` search, `v` move, `l` tags, `[` / `]` archive
  and go on, `n` / `p` within a conversation, `x` and `*a`, `*n`, `*r`, `*u`, `*s`, `*t` selection,
  `g i/s/b/t/d/a/c/k` to jump. With messages selected, the action keys act on the selection. The
  actions are defined once and each set is a map of keys (two-key sequences with a 1.5 s timeout,
  modifiers), which drives both the key handler and the `?` list, so the list always shows the
  real keys (grouped like Gmail's, scrollable, Ctrl or ⌘ by platform, the set's name and a link to
  change it; under Off it says how to turn them on). The Move to and Tags menus open from the
  keyboard and are used with the arrow keys. Room for per-action overrides is there; no rebinding
  UI yet.
- **Inbox per account** ([other-accounts.md](docs/other-accounts.md#what-it-does)): Inbox in the folder
  list gets an expander (only when connected accounts deliver into the inbox) with the mailbox's
  own address (mail that arrived directly) and each such account (short name and provider icon),
  each with its unread count; one opens the inbox filtered to that mail. In the URL
  (`#/mail/INBOX?source=3`, `source=direct`), so Back, reload and links work; open or closed is
  remembered per device. Which account a message came from is its `X-Rave-Fetched-From` header,
  now fetched with the list headers and cached (`messages.fetched_from`); mail cached before is
  filled in by the sync worker from cached headers or the server, a bounded batch of the inbox per
  cycle, newest first. Renaming an account carries its cached mail along. New
  `GET /api/folders/{folder}/sources` (unread per account from the unread partial index) and
  `source=` on the message list. Migration V085 (column and partial indexes).
- **Quick filters** above the message list: *Unread*, *Starred*, *Attachments* chips, combinable,
  in any folder, archive year or account's inbox; a scrolling row on phones. Filtered on the
  server (`unread=1`, `flagged=1`, `has_attachment=1` on the list endpoint) with paging and counts
  right, from the cached flags and the BODYSTRUCTURE attachment flag (partial indexes for Starred
  and Attachments). In the URL (`filter=unread,flagged`); opening another folder clears them.
- **Self-signed servers for other accounts, e.g. Proton Mail Bridge** ([other-accounts.md](docs/other-accounts.md#proton-mail-bridge)):
  `TLS_CA_CERT_PATH` is now also trusted (besides the system roots, host names still checked) for
  fetching from other accounts (TLS and STARTTLS) and for identities sending through another SMTP
  server, pinned or not. New `FETCH_SMTP_ALLOWED_PORTS` (default `465,587,2525`) replaces the fixed
  SMTP port list, so Bridge's 1025 can be allowed as its 1143 is through `FETCH_ALLOWED_PORTS`. The
  port error no longer lists the ports. Certificate checks are never turned off.
- **Outlook.com and Microsoft 365 calendars, two-way** ([calendar.md](docs/calendar.md#outlookcom-and-microsoft-365-calendars)):
  a Microsoft connected account's card gets a **Calendar** switch. Turning it on signs in again
  with Microsoft Graph's `Calendars.ReadWrite` added (incremental consent, same app registration;
  the admin adds that delegated permission, see [other-accounts.md](docs/other-accounts.md#sign-in-with-google--microsoft-oauth-20));
  the calendar then borrows the account's refresh token, renewed with the Graph scope, a rotated
  token stored for the account with the existing compare-and-set. A refused Graph renewal marks
  only the calendar *needs consent* (stopped until signed in again); mail is never touched. Calendars
  from `/me/calendars` (name, colour, write access, default, owner) with show/hide and colour;
  events by calendarView delta rounds (a year back, two ahead, re-anchored monthly; the delta link
  stored with the data; 410 / `syncStateNotFound` → a new round; calendars other than the default
  read in full when Graph refuses a per-calendar delta) every 10 minutes, *Sync now*, 429/503
  `Retry-After` honoured, server links followed only on Graph's own origin, UTC times and immutable
  ids. Series masters kept with their rule (as RRULE), occurrences completed from them, so *this /
  following / all* work: *this* changes the occurrence, *all* the master (a moved occurrence moves
  the series on the wall clock), *following* ends the master the day before and creates a new
  series from the occurrence (a Teams meeting asks for its own). Updates PATCH only the changed
  fields (the body only when the description changed, so Teams join blocks stay). New events in
  the user's zone by its Windows name; RRULEs become `patternedRecurrence` (daily, weekly,
  absolute/relative monthly and yearly, end date or count), others refused with the reason.
  Meetings someone else organizes: edits refused (`CALENDAR_NOT_ORGANIZER`), deleting declines,
  **Yes / Maybe / No** in the event (accept / tentativelyAccept / decline with `sendResponse`).
  Teams links shown (https only); Outlook reminders pushed. Not in the demo. Migration V084
  (`cal_sources.kind` adds `graph`, tables rebuilt keeping ids; Graph columns on events; `graph_series`).
- **Invitation answers in the event** for CalDAV meetings too (they were answered only from the
  mail's card), and **Edit hidden** for CalDAV meetings someone else organizes.

- **CalDAV calendars are two-way** ([calendar.md](docs/calendar.md#calendar--contacts-accounts-caldavcarddav-nextcloud-icloud-fastmail-radicale)):
  events in calendars the server lets you change (its `current-user-privilege-set`) are created,
  edited and deleted from Rave; the event form lists those calendars next to Rave's own and
  Google's. Edits change only the touched lines of the event as the server has it (other apps'
  properties, guests' answers and alarms stay byte for byte), raise SEQUENCE and set
  DTSTAMP/LAST-MODIFIED; new events carry a generated VTIMEZONE (iCloud needs one). Writes are
  conditional (`If-Match` / `If-None-Match: *`) and never redirected; an event changed elsewhere
  meanwhile is fetched and the change made again once, else Rave shows the server's version and
  says so (`CALENDAR_CONFLICT`). Repeating events as for Rave's own and Google: *this occurrence*
  as a RECURRENCE-ID exception in the same object (deleting one is an EXDATE, never the object),
  *this and following* ends the series with UNTIL and creates a new object for the rest (taken
  back if the old one cannot be written), *all* moves the series on its own wall clock across
  daylight saving with its exceptions. Answering an invitation from its mail card sets your
  PARTSTAT in the CalDAV copy; servers without `calendar-auto-schedule` also get the iMIP reply by
  mail. Meetings organized by someone else are refused (`CALENDAR_NOT_ORGANIZER`); read-only
  calendars and subscriptions stay read-only; not in the demo. Migration V083 (occurrence keys
  and rules on CalDAV instances; calendars re-expanded once).
- **CalDAV accounts** ([calendar.md](docs/calendar.md#calendar--contacts-accounts-caldavcarddav-nextcloud-icloud-fastmail-radicale)):
  Settings → Accounts → *Add calendar account (CalDAV)* with presets for iCloud, Fastmail,
  Nextcloud, Radicale/Baïkal and other servers (server URL, user name, app password; *Find server*
  from an email address without sending the password). The calendars are found first
  (`/.well-known/caldav`, principal, home set; task lists left out) and the account becomes a card
  among the connected accounts: calendars with show/hide and colour, the status in words, *Sync
  now*, a new-password form when the server refuses the stored one, remove. Events show in all
  views marked *From ‹account› · ‹calendar›*. Sync every 15 minutes by default
  (WebDAV sync tokens, else ctag and etag comparison; only changed events fetched; the token is
  stored together with the data), recurring events with moved and removed occurrences and time
  zones as for subscriptions. Basic over https, Digest when the server asks (Baïkal); the URL and
  app password stored encrypted; every request pinned to the account's origins, so credentials
  never follow a redirect or a listed href to another host (iCloud's calendar host is allowed
  under the same domain over https). A refused password stops the account until a new one is
  entered (iCloud locks, Nextcloud throttles). Private servers through
  `CALENDAR_ALLOWED_PRIVATE_HOSTS`; not in the demo.
- **Settings → Help → About Rave**: the logo, the server version (with the web app's version and
  build id), release notes for the running version and all releases, links to the documentation,
  to report a problem, the source code, a star on GitHub and GitHub Sponsors, the MIT license and
  credits (Rav, oxi), and the privacy policy for the Android app and the push relay. Found by the
  settings search (about, version, help, docs, license, star, donate). Sponsor is left out in the
  Android app (Google Play's payments policy); browsers and the PWA show it.
- **Office previews from the cache only** (`OFFICE_PREVIEW_CACHE_ONLY=true`): previews come only
  from PDFs already in the users' preview caches, no converter is contacted (even with
  `OFFICE_CONVERTER_URL` set), and a document not in the cache gets the download fallback. The
  cache is then only read (nothing added, nothing aged out). Also allowed in `DEMO_MODE`, which
  still never uses a converter.
- **The public demo previews its Word and Excel attachments**: `demo.sh seed` converts them once
  with a Gotenberg that runs only while seeding (on a network of its own, removed afterwards)
  into the demo user's cache, and the demo serves them cache-only (`DEMO_OFFICE_PREVIEWS`,
  default on).
- **Nicer PDFs in the demo mailbox**: invoices and receipts with a header band and mark,
  addresses, an itemised table with VAT and totals and payment details; hosting invoices with a
  usage page (bar chart); e-tickets; 4–6 page A5 print proofs with crop marks, headings, colour
  blocks and picture placeholders. Still vector only and a few KB each. Print proofs and photo
  shoots now name one of the studio's clients instead of the vendor itself.

### Changed

- **`u` goes back to the list in the Gmail set** (as in Gmail) instead of toggling read; read
  and unread are Shift+I and Shift+U. The Thunderbird set toggles read with `m`. The `?` list no
  longer has the separate "In Settings: search settings" row: the search row says it.
- **The public demo shows what it refuses instead of hiding it**: Add account on Settings →
  Accounts, Add calendar account (CalDAV) and Add subscription, Attach files and Insert image in
  compose, vCard import, signing in to another mailbox in the account switcher, and the tag jobs
  (merge, restore as a folder, archive a folder as tags, also in the folder menu) are drawn
  disabled with a short note on why ("Not available in the demo: it can't connect to other
  servers" / "uploads are turned off" / ...). The note sits under the control where there is room,
  otherwise it shows on hover, keyboard focus or a tap; locked controls are `aria-disabled` with the
  note as their description and never do what they normally do. The Sign-in, Security and
  Notifications tabs are listed again but hold one card saying what the tab is for and that the
  demo turns it off, without drawing their controls. Accounts starts with a line saying that your
  own Rave adds Gmail, Outlook and other accounts there. The server refuses the same things as
  before; outside the demo nothing changes.

### Fixed

- **Calendar is a tab on phones by default.** Until Settings › Mobile is changed, the bottom bar shows
  Mail and Calendar (before, a new account had only Mail and no bar).
- **The folder menu on phones is no longer clipped.** It is drawn above the page instead of inside the
  folder drawer, and kept on screen by its real size (it has grown longer).
- **Message lists are up to date after the phone or computer slept.** Opening new mail from a
  notification after a while asleep and going back showed the list without it until a
  pull-to-refresh: the WebSocket could be dead without the page knowing (no close event after sleep
  or a network change), so no more events came and nothing was refetched. When the page comes back
  after 30 s or more (visible again, the network back, restored from the back/forward cache,
  timers that ran far behind, or the Android app's new `resume` message after 30 s in the
  background) it now replaces the socket and refetches the folders, unread counts (and the app's
  badge) and the shown list once the new one is open, or over HTTP after 4 s if it does not open;
  signals within 2 s count once and only shown lists refetch at once. Opening a message from a
  notification (app or browser) also refetches that folder's list.

## [0.6.0] – 2026-12-06

### Added

- **Install without Docker: Debian 13 and Proxmox VE** ([proxmox.md](docs/proxmox.md),
  [deploy/lxc](deploy/lxc/README.md)). `deploy/lxc/proxmox-rave.sh` runs on a Proxmox VE 8/9 host,
  makes an unprivileged Debian 13 container and installs Rave in it; `deploy/lxc/install.sh` does
  the install on any Debian 13 machine: Rave from the release tarball (SHA-256 checked) under
  `/opt/rave/<version>`, Debian's Dovecot 2.4 with the stack's passwd-file, Maildir, LMTP, Sieve and
  doveadm API setup on localhost, Apache Tika 3.4.0 (SHA-512 pinned) with optional OCR, optional
  Caddy and IMAPS, all as sandboxed systemd services. `rave-admin` manages users, administrators,
  exports and backups like `rave-stack`, and updates Rave with a database copy before the switch,
  an automatic return if the new version does not start, and `rave-admin rollback`. No Office
  previews (Gotenberg is Docker-only).

- **Repeating events: create and change them** ([calendar.md](docs/calendar.md#repeating-events)).
  The event form has *+ Repeat*: daily, every weekday, weekly on the start's weekday, monthly on
  its day or its nth weekday, yearly on its date, or a custom rule (every N days, weeks, months or
  years; weekdays; ends never, on a date or after up to 1,000 times), with the rule in words below.
  Changing or deleting an occurrence asks *This event*, *This and following events* or *All
  events*. In Rave's own calendar a changed occurrence is stored as an override (RECURRENCE-ID) and
  a deleted one as an EXDATE, "following" splits the series with UNTIL, and "all" moves the series
  on its wall clock while occurrences changed on their own keep their changes; listing and
  reminders follow the exceptions. In Google calendars: new series with `recurrence` and the
  user's time zone, "all" patches the recurring master with only the changed fields (conference
  data and guests' answers stay), "following" uses Google's split (a new series from the
  occurrence, the old one trimmed with UNTIL; undone if the trim fails), then the calendar syncs.
  Google events organized by someone else whose guests may not change them show no Edit and say
  why; Google's refusal (403) gives the same message. Occurrences of Rave's own series now have
  their own ids (`<event>_<original start>`), so opening one shows that occurrence. Repeat rules
  are checked on the server (daily to yearly only, no BYHOUR/BYMINUTE/BYSECOND, COUNT ≤ 1,000).
  V081 adds the series columns, Google's `recurringEventId`/`originalStartTime` and a
  `google_series` table of series rules, and syncs Google calendars once from the start.

- **Calendar subscriptions** ([calendar.md](docs/calendar.md#subscribing-to-a-calendar)): a
  calendar at an `.ics` or `webcal://` address (holidays, fixtures, school schedules, a Google or
  Outlook "secret address in iCal format") shown read-only in the month, week and day views, with
  its own colour, a visibility switch and an optional "remind N minutes before" (the feed's own
  alarms are ignored). Settings → Accounts lists them compactly with when each was last updated
  and, in words, why a refresh failed; *Refresh now*; a `webcal:` link in a mail opens the add
  dialog (the installed app is also the system's `webcal:` handler). Refreshed in the background
  every 6 hours by default (1 hour to 1 week), with `If-None-Match`/`If-Modified-Since`, ±10 %
  jitter, backoff after failures, at most 4 fetches at once on the server and 2 per user. The URL
  is sealed (it is often a secret); only its host is shown. Fetches go through a guarded client:
  https to public hosts only, redirects followed by hand (at most 5, each target checked again,
  never https → http), 10 MB, 30 s idle and 120 s total; private hosts only when listed in the new
  `CALENDAR_ALLOWED_PRIVATE_HOSTS` (names and ranges; link-local and cloud metadata addresses
  never). Feeds are parsed event by event (one bad event no longer costs the feed), with TZID
  resolution (IANA, Windows names, ids like `/mozilla.org/.../Europe/Stockholm`, else the zone
  whose offsets match the feed's VTIMEZONE, else UTC with a note), recurrence on the event's own
  wall clock (no drift at daylight saving), EXDATE/RDATE, overrides matched by instant or day,
  and caps (20 000 events per feed, 100 000 per user, 50 subscriptions). Events are kept from a
  year back to two years ahead; no raw feed is stored. New tables `cal_sources`, `cal_calendars`,
  `cal_events` (V080) and a `remote_events` view over them and Google's tables, which the calendar
  views, single events and reminders now read. Not in demo mode.
- **Search terms are marked in search results**, as in Gmail: in the subject, the sender, the
  preview line and the attachment that matched (its name and the text around the match). A
  result that matched in its body shows the text around the match as its preview when the body
  is cached. The server sends plain text and `[start, end)` ranges (`highlights`,
  `name_highlights`, `snippet_highlights`; UTF-16 offsets), never HTML, for the page of results
  it returns; matching follows the index's tokenizer (whole words, lowercased, no stemming),
  with `word*` prefixes, quoted phrases, `OR`; `-word`/`NOT word` and filters such as
  `has:attachment` mark nothing, and `from:`/`subject:`/`filename:` mark only their field. A
  message opened from the results has the terms marked too: in the HTML frame by splitting its
  text nodes (no HTML is parsed or built), in plain-text mail as React text.
- **Demo: an "About Rave" link in the banner** (Swedish "Om Rave") when `DEMO_HOME_URL` is set
  (sent as `demo_home_url` in `GET /api/health` in demo mode; empty: no link). It opens in the top
  window, so in the docs site's frame it takes the docs page there. On narrow screens the banner
  reads "Demo · resets hourly · About Rave" so the link stays in view.
- **Release tarballs for installing without Docker** ([development.md](docs/development.md#release-artifacts)):
  each release has `rave_<version>_linux_amd64.tar.gz` and `rave_<version>_linux_arm64.tar.gz`
  (`rave-<version>/bin/rav-email-server`, the web app in `share/rave/web/` for `STATIC_DIR`,
  `README-INSTALL.txt`, `VERSION`, `LICENSE`), `SHA256SUMS` and a build provenance attestation.
  The files are the image's own (exported from the Docker build on each architecture's native
  runner), run on glibc 2.36+ (Debian 12 and 13), and are checked to start and answer
  `/api/health` before upload. They replace the amd64-only `rave-linux-x86_64.tar.gz` and
  `checksums.txt`, whose binary was built against Ubuntu 24.04's glibc (newer than Debian 12's).

### Changed

- **Read-only events offer no Edit or Delete in the context menu** (read-only Google calendars and
  subscriptions); the server refuses changes to subscribed events (403 `CALENDAR_READ_ONLY`).
- **Quoted phrases reach the search index as phrases.** `"quarterly report"` used to lose its
  quotes before the index saw it and matched either word; it now matches the words in a row.
- **deploy/demo: Traefik example.** A second router for static files (`/_next/static/`,
  `/pdfjs/`, icons) with only the in-flight limits, and the request rate limit raised to 30 per
  second with a burst of 120: a browser with an empty cache got 429 on some Next.js chunks and
  stopped with a ChunkLoadError. The docs page's iframe example allows top navigation on a click.
- The index's attachment match ignores negated terms when choosing which attachment to show, and
  a result no longer gets the subject's HTML snippet (with `<b>` shown as text) as its preview.

## [0.5.0] – 2026-12-06

### Security

- **Recurring events cannot tie up the server.** Expanding a series is now bounded by work, not by
  results: at most 50 000 rule steps and 50 ms per series and 500 ms per calendar listing, then it
  logs and shows what it found. A rule starting in 1970 or one with BYHOUR/BYMINUTE/BYSECOND (86 400
  instants a day) could spin for minutes, and was reachable through an `.ics` import. Series
  starting before 1900 or after 2200 are not expanded.
- **Links from calendar events are http(s) only.** A meeting URL from an `.ics` file, an invitation
  or a form, and Google's conference, attachment and event links, are dropped unless they are
  http or https (`tel:` for dial-in numbers), when stored and again when shown; the event detail
  checks them too. A `javascript:` URL in an imported event used to become a clickable link.
- **Proxy variables no longer bypass the private-address guard.** The HTTP clients for hosts named
  in untrusted input (image proxy, mail autoconfig, WKD, one-click unsubscribe, Web Push) ignore
  `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY`: through a proxy the proxy resolved the name and the guard
  never ran. Cloud metadata addresses are always refused, including Azure's wire server
  168.63.129.16, which lies in a public range (also Oracle 192.0.0.192, Alibaba 100.100.100.200,
  AWS `fd00:ec2::254`).
- **Limits on `.ics` import.** At most 2 MB, 5 000 events and 10 000 alarms per file; titles and
  locations are cut at 1 000 characters, descriptions at 32 KB, attendees at 500 per event; an
  event with a UID over 1 000 bytes or a start outside 1900–2200 is skipped, an RRULE over 1 000
  bytes is dropped, and an end before the start becomes the start.

- **Filters never forward in a loop.** A filter's Forward action no longer forwards mail from the
  account's own address or one of its identities, nor mail that a filter forwarded already:
  forwards carry `X-Rave-Forwarded: yes`, and a message with it is not forwarded again (here or by
  another Rave). A rule forwarding to one's own address used to forward its own forward forever.
- **Browser ids are checked.** The `rav_browser` id from a cookie, a login or the WebSocket is used
  only if it looks like one Rave hands out (1–64 letters, digits, `-` and `_`); any other value is
  replaced with a new one instead of becoming a session-store key and going back in `Set-Cookie`.
- **WebSocket frames from clients are capped at 4 KB.** The server only pushes over `/api/ws`; a
  client could send messages of up to 64 MB, which were buffered before being ignored.

### Fixed

- **The Android app recovers after a network switch.** Leaving Wi-Fi for mobile data could leave
  the app on "Could not load Rave", and "Try again" kept failing until the app was restarted. A
  load that fails with a network error is now retried quietly (1 s, 3 s) before the error shows;
  with the error showing, the app tries again when the default network changes (another network,
  validated, other DNS), when it comes to the foreground, and with backoff. Each try first asks
  the server with the app's own HTTP client on the current network, and the WebView is recreated
  when the server answers but the WebView still fails. The error screen names the error and the
  network; `adb logcat -s Rave` shows each step.
- **Links in plain-text mail are clickable.** Web addresses (http, https and www., which opens as
  https) open like links in HTML mail: a new tab without opener or referrer, the browser in the
  Android app; email addresses start a new message in Rave. Punctuation, quotes and an unopened
  closing bracket after a link stay outside it. Everything else is still plain text (no HTML is
  parsed); linking is linear-time and stops after 200 000 characters or 5 000 links. The link
  proxy (`LINK_PROXY_ENABLED`) still only rewrites HTML mail.
- **Reminders of Rave's own events are pushed.** A reminder set on a local event never fired: the
  reminder loop only read Google events and did not run without Google. Local reminders (each
  occurrence of a series too) now go to browsers and the app like Google's, once each; a meeting
  that is both in Rave's calendar and in Google with the same reminder reminds once. Reminder
  titles and places are cut to 200 characters to fit a push message. Events keep the time zone
  they were saved in (migration V079; the zone last seen for older events), so a reminder fires at
  the right instant. An imported `.ics` event takes its first display alarm (of at most five) as
  its reminder; e-mail and procedure alarms, REPEAT and triggers more than four weeks ahead are
  ignored. Accepted invitations still start without one.
- **Recurring events keep their time across daylight saving.** Series were expanded in UTC and sent
  back as UTC times, so a weekly 09:00 meeting showed an hour (or the zone's offset) off and moved in
  March and October. Floating times now recur on the wall clock; UTC series stay in UTC.
- **Recurring events show after their first week.** A series was only listed in a range that
  contained its first occurrence; later weeks and months now show its occurrences.

- **A draft that cannot be saved says so.** A failed save (server error or no network) used to be
  silent, and closing compose then lost the text. An autosave failure now shows "Not saved" in the
  compose header (the reason on hover) until the next save goes through; when the save on close
  (also Back in the Android app) fails, compose comes back with the text and a "Could not save the
  draft" message with Retry and Discard.
- **The notification sound switch works.** Settings → Notifications → Notification sound was saved
  but never used. With it off, browser notifications are now shown silently: Web Push payloads
  carry `silent: true` for browsers and the service worker and the in-tab notification pass it on.
  It is on by default, and migration V077 turns it on for existing users (it used to default to off,
  but browsers played a sound regardless). The Android app is unaffected (it follows the phone's notification
  channels).
- **Printing no longer opens a blank tab.** Browsers print from a hidden sandboxed frame in the page
  (the print dialog opens over Rave); the installed desktop app used to open an empty browser tab.
- **Drafts without recipients are saved.** The server refused a draft with no address yet
  ("missing destination address"), so such a draft was lost on close; it now gets an envelope of
  its own.
- **Back in the Android app saves the draft.** Closing compose with the back gesture went past the
  window's save-and-close and lost unsaved text; it now saves exactly as closing by hand does.

### Changed

- **The public demo refuses the heavy tag jobs.** Merging tags, restoring a tag as a folder,
  archiving a folder as tags and resuming a job get 403 `DEMO_MODE` instead of 3 per hour per
  visitor, and the demo no longer offers them (folder menu, Settings → Tags, settings search).

### Added

- **Settings → Tags.** Every tag in a table with its colour, message count and a switch for the
  sidebar, as a tree for names with "/" (collapsible, sorted by name or by messages). Rename
  changes only the name shown: the IMAP keyword stays, so no message is rewritten and other mail
  programs keep the tag; renaming a parent offers to rename its branch. Recolour, merge into
  another tag (a background job: its messages get the other tag, then it is deleted) and delete.
  The sidebar lists only the tags switched on there (kept per user, V078), as a tree, with a
  "Show all tags" expander and a "Manage tags…" link.
- **Archive a folder as tags**, from the folder's menu or Settings → Tags. Three ways to name the
  tags (one tag, a tag per level, a tag tree), each folder's tags editable in a preview that marks
  tags that exist already and folders that would end up with the same tag; new tags can start
  hidden in the sidebar. It warns about Sieve filters that file into the folders (and can change
  them to tag and file into the archive) and about other accounts delivering into them. A
  background job tags every message in batches, moves it to the archive folder and deletes the
  emptied folders; a message whose keywords the server refuses stays where it was and is listed.
  It resumes after a restart or a lost connection, can be cancelled, and is undone per tag with
  "Restore as folder". Standard folders (Inbox, Sent, Drafts, Trash, Junk, Archive) are refused.
  The public demo refuses these jobs.
- **The public demo (`DEMO_MODE`, [deploy/demo](deploy/demo/README.md)) is hardened for hostile
  visitors.** Changes are counted over all clients as well as per client (IPv6 per /56; past
  50 000 clients newcomers share one count instead of being refused); text values are capped at
  1 KB (bodies 8 KB) and request bodies at 32 KB; visitors' contacts, tags, events, filters,
  groups, templates, saved searches, stickers and folders have a ceiling per table; at most 300
  sessions are kept and unknown browser ids are ignored. Password sign-in, forwarding filters and
  new, deleted or renamed identities are refused, and mail that visitors send to the demo address
  arrives as plain text from the demo identity, marked `[Demo visitor]`. `/privacy.html` is the
  demo's own privacy text, linked from the banner (`DEMO_NAME`, `DEMO_GLOBAL_FACTOR`,
  `DEMO_MAX_SESSIONS` are new). The deployment puts the state on its own fixed-size disk image
  (`demo.sh setup`), seeds with routing off, locks seed/reset/guard against each other, checks
  `/api/health` for `demo` after every start, needs the image pinned by digest, backs the guard
  off (with an optional ntfy alert) when the disk is full for other reasons, drops all
  capabilities, trusts only the proxy network's subnet and documents per-address and overall
  Traefik limits, the iframe embed and host connection limits.
- **Printing in the Android app and on phones.** Print works in the app now: the page sends the
  sandboxed print document over the bridge (`print`, at most 5 MB, else "too large to print") and
  the app prints it through Android's print service from a hidden WebView without JavaScript (a
  printer or Save as PDF). Phones get Print in the message's More menu; phone and tablet browsers
  print through a hidden sandboxed frame instead of a popup, and a desktop browser falls back to
  it when the popup is blocked. The printed copy follows the reader's remote-content choice: remote
  images and stylesheets are left out unless they were allowed for that message (before, printing
  always loaded them). See [docs/android.md](docs/android.md#printing-print).

## [0.4.0] – 2026-12-06

### Security

- **Attachments can no longer run script with Rave's origin.** A downloaded attachment (and a file
  added to a draft) is served with `X-Content-Type-Options: nosniff` and
  `Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; sandbox`, and only PNG,
  JPEG, GIF, WebP, PDF and plain text are `inline`; everything else, SVG and HTML among them, is
  `Content-Disposition: attachment`. Before, an SVG or HTML attachment opened in a tab of its own
  ran its script on the app's origin. Previews (images, PDF, text, calendar, video, audio) work as
  before.
- **Office previews are stricter.** A file is sent to Gotenberg only when it starts like its
  format (ZIP for docx/xlsx/pptx/odt/ods/odp, OLE for doc/xls/ppt, `{\rtf` for rtf and doc);
  otherwise 415, so an HTML file named `.doc` is not converted as HTML. A user has at most 2
  previews in progress (counted before the attachment is fetched; more: 429 with `Retry-After`),
  a few more wait for a free conversion slot and beyond that the answer is 503 with `Retry-After`
  (the preview asks again by itself). A file that failed or timed out is not sent again for 10
  minutes. Converter errors no longer reach the browser (fixed texts; details in the log). The
  converted PDF may be at most 50 MB (was 200), pdf.js decodes images of at most 64 megapixels,
  and a document of more than 500 pages is offered as a download with a note. Cached preview PDFs
  not viewed for 30 days are removed (checked daily and on each conversion), besides the
  `OFFICE_PREVIEW_CACHE_MB` limit.
- **Gotenberg in the stack (`compose.office.yml`)** is on a network of its own (`office`, no way
  out) shared only with Rave, so it cannot reach Dovecot or Tika; its file system is read-only
  (`/tmp` 512 MB and `/home/gotenberg` in memory), with `pids_limit: 256`, one CPU
  (`GOTENBERG_CPUS`), a request limit of 30 MB (`GOTENBERG_BODY_LIMIT`, keep it above
  `OFFICE_PREVIEW_MAX_MB`) and a fresh LibreOffice for every document
  (`--libreoffice-restart-after=1`, about 0.3 s per conversion).

### Fixed

- **Notifications can be turned off on one device.** Settings → Notifications: *New mail notifications* (on all your devices) stays the master; a new *On this device* switch removes only this browser's push subscription and stays off (no auto re-subscribe, no in-page notifications), so the phone keeps getting them.
- **PDF attachments preview everywhere.** The preview draws PDFs with pdf.js (6.5.438) instead of
  the browser's viewer in a frame, which desktop Chrome blocked ("Blocked by Chrome"), Android
  Chrome replaced with an *Open* button and the Android app's WebView could not show at all. Pages
  fit the dialog width, stay white in the dark theme, are drawn sharp for the screen and only near
  the viewport (at most 8 at a time); page counter and zoom (buttons, ctrl+wheel, pinch). A
  password-protected or damaged PDF shows *Download* instead. pdf.js loads only when a PDF is
  opened; its worker and data are served by Rave under `/pdfjs/<version>/` (copied there by the
  frontend build), so no CDN and no CSP change.
- **The account Send switch no longer overwrites other routes.** Turning it on changed the route of
  every address of the account, also one that went out through Mailgun; turning it off removed
  every route through the account without saying so. Now on only routes the account's addresses
  that had none (the others are named), and off lists the addresses that lose their route and asks
  first. Removing an account lists the addresses that send through it, with *Choose another route*
  for each.
- **Duplicate addresses**: a second identity with an address that exists (in any case) is refused
  (`IDENTITY_EMAIL_EXISTS`). Existing duplicates stay; a send uses the one with a route of its own.
- **Replies pick the same identity everywhere** (toolbar, R key, phone): the address the mail was
  sent to, then that address without `+tag`, then the identity of the account that fetched it
  (`X-Rave-Fetched-From`), then the default. The phone's reply and the R key did not look past
  the exact address.
- The phone's Archive button moved the message to a folder literally named "Archive"; it now
  archives like the toolbar and the swipe: the whole conversation, into the server's archive
  folder, with Undo.
- **Cleanup at the source no longer trusts the ledger alone.** A fetched message was moved to the
  other account's trash after N days even when its copy here had silently vanished (a bug, a
  restored backup, a wiped cache). Now it goes only while the copy here is still present, or after
  it was deleted here on purpose (deleted for good in Rave, or from the Trash; recorded per
  message, V071). Otherwise the preview lists it as "kept: missing here" (or "deleted elsewhere"
  when another mail program deleted it outside the Trash).
- **Durable commits**: the per-user databases ran with `synchronous=NORMAL`, which can lose the last
  commits on a power cut, among them fetch ledger rows that cleanup relies on. They now use
  `synchronous=FULL` (about 0.4 ms more per commit on an NVMe disk).
- Delivery of fetched mail and its ledger row are two steps: the row is now written as `pending`
  before delivering, so a crash in between makes the next run check whether the message arrived
  instead of delivering it twice; a `pending` row never counts for cleanup.
- Opening a message while the mail server was out of reach removed it from the list; only a
  message the server no longer has is removed now.
- Server-side link checks (`net_guard`) also refuse 0.0.0.0/8, 192.0.0.0/24, 198.18.0.0/15,
  240.0.0.0/4, fec0::/10, and IPv6 addresses that carry a private IPv4 (NAT64 64:ff9b::/96,
  IPv4-compatible, 6to4).

- The calendar's next/previous month from the 29th–31st skipped a month (31 January went to 3 March); the day is now kept within the month.
- Every sync (30 s) scanned the whole messages table looking for messages to index, reading hundreds of MB each time on a large mailbox; a partial index (V063) makes it nearly free.
- New server features (such as Other accounts) did not show up on a device that had used Rave before a deploy: the server's capability list was cached for good. It is now checked again on each start.
- Add account failed for an account with two-factor authentication: the dialog now asks for the code, like the login page.
- The search index never merged its segments: every indexed message left one behind (28 000 for one mailbox), costing CPU on every search and write and filling the file system cache. Writes now let their merges finish, and an index with more than 200 segments is compacted to one when it is first opened.

### Changed

- **Light mail in the dark theme** (automatic email theme): mail designed for a white background is
  no longer inverted by default (dark logos and images on transparent backgrounds vanished). It is
  shown as designed and dimmed against glare (brightness 85 %); Settings → Reading → *Light mail in
  the dark theme* offers Dim, As designed and Make dark (the old inversion). Text-only and adaptive
  mail still follow the theme; Light and Dark in the reader still force a look (V075).
- **Settings → My account → Accounts** replaces *Mailbox* and *Connected accounts*. On top, every
  address at a glance: where it arrives, how it sends (`via Gmail`, `via smtp.mailgun.org (user)`,
  `via this server`, a red `cannot send yet`), its signature's first words and Reply-To, each
  opening its form in place. Then one card per account: the mailbox first (with links to Sign-in,
  Security, Filters, Vacation and Status), connected accounts, and *Outgoing servers* (Mailgun,
  SendGrid, Amazon SES or any host, one per host and login, made from the addresses' Send
  through). Addresses stay under the account their mail arrives in, with their route as a chip.
  Cards fold to a summary line (services with their state, errors in words, last fetch,
  addresses); with more than two they start closed, remembered per device, and open by themselves
  for a new problem, a new account, a provider's sign-in coming back and a search result. Old links
  (`#/settings/mailbox`, `connected`, `identities`, `otherAccounts`) lead to Accounts.
- `/api/health` lists `smtp_default` when `SMTP_HOST` is set. Without it, *Send through* does not
  offer "this server" and addresses without a route show *cannot send yet*.
- **Full-text indexing is on for new users** (Settings → Search → Search indexing: Full text):
  search over message bodies and attachment text works without changing a setting. Users who
  already saved preferences keep their choice.
- **Settings: My account.** The mailbox and its addresses, connected accounts, sign-in, security
  and PGP keys are one group, *My account*. Status moved to its own group, *Server*. Tab links are
  unchanged.
- The new-version notice compares build ids. It said a new version was out on every start, since
  chunks loaded after start were never in the page.
- Recipients pasted as `mailto:` links are plain addresses, and an address that is not one is
  refused when sending (the message stays open) instead of being retried from the Outbox.
- **Message bodies are no longer kept in the database for ever** ([docs/body-cache.md](docs/body-cache.md)):
  bodies of the last 30 days' mail and of mail opened in the last 14 days stay
  (`BODY_CACHE_DAYS`, `BODY_CACHE_RECENT_OPEN_DAYS`; `BODY_CACHE_DAYS=all` keeps everything); the rest
  are dropped once they are in the search index and fetched from the mail server when opened
  (replies and forwards too). The deep indexer has its own cursor (`indexed`, V070) instead of
  "body cached", and does not store old bodies at all. On a 125k-message mailbox the database goes
  from about 4.5 GB to well under 1 GB.
- **Rebuild search index** no longer needs the cached bodies: headers, attachment names and the
  bodies still cached are indexed at once, the other bodies are fetched again by the deep indexer
  (with their attachment text). It resumes after a restart.
- Without `SMTP_HOST`, mail can still be sent from addresses that send through a connected
  account or another server (*Send through*); sending from an address without one is refused
  with a message that says what to choose. Before, every send was refused.
- The vacation responder replies through the address's *Send through* server when it has one
  (before: always `SMTP_HOST` with the user's login).
- The week's first day is Automatic by default: it follows the language and region (Monday in Swedish, Sunday in US English). Settings still on the old default, Sunday, move to Automatic (V064).
- Calendar on phones: the header's + gave way to a Today button showing today's date (new events come from the floating button).
- The icon rail starts with Mail, then Compose and Contacts; a line sets the calendar apart.
- **Settings are reorganised** into groups in a sidebar: *General* (Appearance, Reading,
  Composing, Mobile, Search, Notifications), *Mail* (Identities, Templates, Filters,
  Vacation), *Calendar* (Calendars) and *Account* (Account, Security, PGP keys, Status).
  The old Display tab is split over the General tabs; links to it open Appearance.
  Every tab has the same layout, and *Reset to defaults* resets only that tab. On phones
  Settings opens with the list of tabs, and each tab opens as its own page with a back
  arrow.

### Added

- **Unread count on the Android app's icon.** Mail pushes carry `unread` (the count of `/api/badge`
  and the tab title); the app numbers its mail notification with it, so launchers show the count.
  When the count changes without new mail (read, deleted or moved elsewhere), app devices get a
  silent `badge` push with the new count: at most one per user every 30 s and 40 per hour, only
  when it differs from what the devices last got, never to browsers. While the app is open the page
  also tells it the count (bridge message `unread`). The installed PWA sets its icon badge from
  `unread` in the push too. Needs a push relay that accepts the kind `badge`.

- **Office attachment previews** (optional, `OFFICE_CONVERTER_URL`). Word, Excel, PowerPoint,
  OpenDocument (Writer, Calc, Impress) and RTF attachments open in the attachment preview: a
  [Gotenberg](https://gotenberg.dev) server turns them into PDF with LibreOffice
  (`GET /api/messages/{folder}/{uid}/attachments/{index}/preview.pdf`) and the pdf.js preview shows
  it (*Converting the document…* the first time). Content type and file name must agree on an
  office format (`.doc`, `.docx`, `.odt`, `.rtf`, `.xls`, `.xlsx`, `.ods`, `.ppt`, `.pptx`, `.odp`);
  at most `OFFICE_PREVIEW_MAX_MB` (25), `OFFICE_PREVIEW_TIMEOUT_SECS` (60) and
  `OFFICE_PREVIEW_CONCURRENCY` (2) at a time. The PDFs are cached per user under
  `DATA_DIR/<user>/office-preview/` by a hash of the file (a moved message still hits), up to
  `OFFICE_PREVIEW_CACHE_MB` (500), least recently viewed removed first; left out of exports.
  Health lists `office_preview` when on; without it nothing changes. Stack: `compose.office.yml`
  (`gotenberg/gotenberg:9.12.0-libreoffice` on the internal network only, no URL downloads,
  webhooks or PDF stages, LibreOffice refused every outgoing address, macros off, memory capped).
  Office attachments also get document, spreadsheet and presentation icons.
- **Server side of the Android app** ([docs/android.md](docs/android.md)). Notifications through a
  push relay (`NATIVE_PUSH_RELAY`, off by default): the app registers a device with its own Web
  Push keys (`POST /api/push/native`, `DELETE /api/push/native/{device_id}`, V076), and Rave sends
  it the same payloads as Web Push, encrypted for it (RFC 8291) and padded to one size, so the
  relay and Google see only ciphertext and timing. App devices are listed and removable under
  Security → Push devices (removing the app you are in also turns its push off); at most 10 per
  user (a new one replaces the one registered longest ago), and one relay ref belongs to one
  device. A registration whose ref the relay rejects is refused with the relay's code, so the app
  registers a fresh token. A device the relay reports gone is dropped only after a day of such
  answers (a successful push in between keeps it); a rate limit is waited out for that device, or
  for all app devices when the relay's own or this server's limit was hit; all devices are pushed
  to at once. `NATIVE_PUSH_RELAY` must be https (http only to localhost) and redirects are never
  followed. OAuth sign-ins (Google/Microsoft accounts, Google calendar) started in the app are
  handed back to it from the browser's Custom Tab and completed in the app, never without the
  sign-in's cookie; a callback the app reloads (`from_app=1`) is never handed back again. The
  Google calendar connection now uses PKCE (S256) like the mail sign-ins, with the verifier in its
  HttpOnly cookie. In the app the page talks to it (new message from a
  `mailto:` link or a share, opening a message from a notification, the Back button) and leaves
  out the browser notification settings and the Linux badge help. Health capability `native_push`.
- **Archive by year.** The archive folder (the one the archive swipe uses) lists its years in the
  folder tree, newest first, each with its number of messages and, subtly, its unread ones;
  collapsed until opened. A year opens the archive's usual list limited to that year (paged,
  sorted by date, every action works), and the address says so (`#/mail/Archive?year=2025`) so
  reload and Back/Forward keep it. Years are counted in the browser's time zone from Rave's cache;
  while the cache does not hold the whole folder yet the tree says how many messages are counted
  so far and the sync fills in the rest. The counts follow mail moved into or out of the archive.
  On by default: Settings → Reading → *Show the archive by year*. `GET /api/folders/{id}/years`,
  and `year` + `tz_offset` on the folder's message list; V074 (a small partial index of unread
  messages, and the setting).
- **Import the whole account (Gmail).** *Existing mail* is now *Only new mail*, *The last N days*
  or, for Gmail, *The whole account* (never preselected). The account card first shows the
  estimate (messages, size, days at the daily limit, room here), then imports Gmail's All Mail
  once in the background: Inbox mail to the Inbox, sent mail to Sent, the rest and the inbox
  categories to Archive, drafts skipped; labels become tags (IMAP keywords) and are kept in
  `X-Gmail-Labels:` / `X-GM-MSGID:` / `X-GM-THRID:` headers; flags and arrival times carry over.
  Written with IMAP APPEND, nothing changes at Gmail. Nothing twice (Gmail's message id, mail the
  ongoing fetch of any account delivered, copies here, mail deleted here on purpose); per-message
  failures are listed and skipped; Stop/Resume, also across restarts; a final pass for mail filed
  meanwhile. A rolling 24-hour download budget per account (`FETCH_IMPORT_DAILY_MB`, default
  2048) keeps under Gmail's limit, with hour-long backoff on Gmail's lockouts. Imported mail is
  quiet (no notification, push, rules, vacation reply or invitation handling) and is never cleaned
  up at the source. Progress and a summary on the card. One import per user. User database
  migration V072.
- **OCR for scanned attachments.** With `TIKA_OCR=true` Rave lets Tika run OCR on PDF pages
  without a text layer and also sends JPEG, PNG and TIFF attachments, from `TIKA_MIN_IMAGE_BYTES`
  (30 KB) up so logos and signatures stay out; `TIKA_TIMEOUT_SECS` then defaults to 60. The stack
  has it as an option, `compose.ocr.yml`: a Tika image built with the Tesseract languages in
  `TIKA_OCR_LANGS` (default `swe+eng`, which the official image lacks), its config, and 2.5 GB for
  the container. When the way attachments are read changes (OCR on, other types or limits, or
  `TIKA_GENERATION` raised), messages whose attachments gave no text or were not sent are found
  and read again in the background (V073), without sending again what already gave text;
  Settings → Server → Status shows it.

- **Share to Rave on Android.** The installed app appears in the share sheet (manifest
  `share_target`): a shared link or text opens a new message with the title as subject, and shared
  files (up to 10, 25 MB each) are attached. The service worker keeps the share on the phone until
  the person is signed in and deletes the files once they are attached.
- **Export and deletion of users from the web** (Administration → Users, stack mode).
  **Export** downloads the user's mail as Maildir (one directory per folder, UTF-8 names, files
  byte for byte), their Sieve scripts and Rave data with a manifest, as a `.tar.gz` streamed
  while it is made; the user is told under My account → Mailbox until they dismiss it.
  **Delete** (type the login to confirm) switches sign-in off, signs the user out and removes
  their Rave data at once, and keeps their mail for `USER_DELETE_GRACE_DAYS` (default 30): listed
  under *Pending deletion* with **Restore** and **Delete now**, then purged by a daily job (mail,
  login, server record; logged as "(scheduled)"). Both are admin-only, need a recent
  re-authentication, are rate limited and logged; administrators cannot delete themselves or each
  other. Rave reaches the mail through Dovecot's doveadm HTTP API (`DOVEADM_API_URL`, key file
  `DOVEADM_API_KEY_FILE`, generated by the stack on the `dovecot-auth` volume) and, for export
  only, a read-only mount of the mail volume: the API returns 8-bit mail altered. `rave-stack`
  gets `restore <login>` and `purge [<login>]`, and `list` shows pending deletions. Server
  database migration V002.
- **App tokens and a badge API** (My account → Security → App tokens): a user can make tokens
  (`rave_<id>_<secret>`, at most 10) that only read the unread count, for programs of their own.
  `GET /api/badge` answers `{"unread": N}` and `GET /api/badge/stream` sends it as Server-Sent
  Events on connect and on every change, with `Authorization: Bearer <token>` (no session or
  cookies). The count is the web app's own (subscribed folders except junk and trash; both sides
  are tested against the same cases). The token is shown once; the server keeps its SHA-256
  (server database, V010). Tokens are revoked by the user, and when an administrator disables the
  user, resets their password or deletes their data; failed bearer attempts are limited per
  address. While a badge client asks, the background watch keeps the mailbox synced, so the count
  is fresh without an open window. `contrib/linux-badge/rave-badge --rave https://…` uses it, so
  no mail password is stored on the desktop any more (the IMAP mode stays).
- **Two-step verification required for administrators** (`RAVE_ADMIN_REQUIRE_2FA`, default
  `true`): every `/api/admin/*` call, re-authentication included, answers 403
  `ADMIN_2FA_REQUIRED` until the administrator has an authenticator app or a passkey, and
  Administration → Users shows that with a link to My account → Security instead of the list.
  `false` keeps the recommendation banner only (for a Rave reachable on a private network alone).
  Upgrading: an administrator without TOTP or a passkey must set one up first, or the operator
  sets the variable to `false`.
- **`LOGIN_CASE`** (`exact`, the default and unchanged behaviour, or `lower`): with `lower`,
  `Anna@example.com` and `anna@example.com` are one person to Rave (one data directory, one row
  in `server.sqlite`, one set of settings and connected accounts), as they already were to a
  mail server that lower-cases logins. The login sent to the mail server stays as typed. A data
  directory made earlier under a mixed-case login is moved to the lower-case one at that
  person's next sign-in (if both exist, the lower-case one is used and the other left alone);
  sessions saved under the old directory are not restored after the switch. `rav-email-server
  user-dir` follows the setting. The stack sets `LOGIN_CASE=lower` (its Dovecot lower-cases
  logins). Do not use `lower` where the mail server's logins are case-sensitive. An unknown value
  stops Rave at start.
- **Administration → Users** for the administrators named in `RAVE_ADMINS`, on a server with a
  user directory helper (`USER_DIRECTORY_COMMAND`; the stack's built-in passwd-file helper):
  the users with their Rave data, last sign-in and two-step status; add a user or reset a
  password with a one-time password shown once, which the user must replace at the next sign-in
  (every other API call answers `PASSWORD_CHANGE_REQUIRED` meanwhile, and the app shows only the
  new-password screen); disable and enable (signed out everywhere, kept out across restarts by
  Rave's server database, even if the mail server would accept them); the administrators' log.
  Admin calls need the password (and two-step code) re-entered within ten minutes, additions and
  resets are rate limited, and administrators cannot act on themselves or each other in the web.
  In the stack: `rave-stack admin <login> on|off` and `adduser --admin`; `deluser` also forgets
  the user in `server.sqlite` (`rav-email-server server-db forget <login>`). The user directory
  helper's `add` of an existing login now exits 4.
- **Password change in the stack**: Settings → Security → Password now works in
  `deploy/stack`. A built-in user directory helper (`rav-email-server user-directory passwd-file
  <path>`) edits Dovecot's passwd-file with the same lock as `rave-stack`, writes ARGON2ID hashes
  in Dovecot's format, and can also add, list, disable (`nologin`), enable and delete logins (not
  in the web yet). It accepts the password change helper's input, so `PASSWORD_CHANGE_COMMAND`
  points straight at it; that command may now carry arguments. The stack's Dovecot no longer
  configures an auth cache (it never applied to the passwd-file), so an old password stops
  working at once.
- **mailto: links open Rave.** The installed app registers as the mail handler (manifest
  `protocol_handlers`) and starts a message with the link's addresses, subject and body. A link
  clicked while signed out waits through the login, and one clicked while the app is open goes
  into that window (`launch_handler`).
- **Edit in the Outbox**: a queued or failed message opens in the editor, with its attachments.
- **Fetch existing mail** of the last N days on a connected account, and the same choices (spam,
  existing mail, Google sign-in or an app password) when mail is added to a calendar-only account.
- **Reclaim space** (Settings → Server → Status): shows what the cached bodies take, the policy,
  and the free space dropped bodies left in the database, and gives it back to the disk. New
  databases use incremental auto_vacuum; an older one is switched by a one-time `VACUUM`, done by
  itself at night (`BODY_CACHE_VACUUM_HOURS`, default 02–05) when the disk has room for it, or
  from the button. `GET /api/status` has `storage.body_cache`; `POST /api/status/reclaim`.
- **Self-hosting bundle** ([deploy/stack](deploy/stack/README.md)): Docker Compose with Rave, a
  preconfigured Dovecot 2.4 as the mail store (passwd-file users, IMAP, LMTP delivery with Sieve,
  ManageSieve, no FTS, optional IMAPS for native apps and optional quota) and Apache Tika, plus
  an optional Caddy for HTTPS. Mail is fetched from connected accounts and sent through them, so
  no MX or SMTP server is needed. `rave-stack` adds, changes, lists, exports and removes users
  and makes consistent backups; an existing Maildir (Maildir++ or fs layout, UTF-8 names, any
  owner) can be mounted instead of the volume. `test.sh` tests the whole stack end to end.
- `rav-email-server user-dir <login>` prints a user's data directory.
- **Search inside attachments with Rave's own index** (`TIKA_URL`, V068): the text of PDF, Office,
  OpenDocument, RTF, text, CSV, HTML and attached e-mail attachments is extracted by an Apache Tika
  server and indexed with the message (at most 1 MB of text per message, not stored in the cache).
  New mail is read by the deep indexer; mail indexed before is filled in by a low-priority backfill
  that fetches only the attachment parts and resumes after restarts. Failures are retried with
  backoff; an unreachable Tika pauses attachment reading without holding up body indexing.
  Results say where they matched: *Match in attachment: offert.pdf* with the text around it, and
  `filename:` searches attachment names. Settings → Security & status → Status shows Tika, the backfill's
  progress and whether the mail server is still searched. `SERVER_SEARCH` (`auto`, `always`,
  `off`): with `auto` Rave stops asking the IMAP server (Dovecot FTS) once its own index covers
  the mailbox, so Dovecot can run without FTS ([docs/search.md](docs/search.md)).
  The index gains fields, so each user's index is rebuilt from the cache on the first start.
- **Accounts** (Settings → Accounts, V069): settings built around accounts. *Your mailbox* has the
  sign-in mailbox and its addresses (sender name, signature, new **Reply-To**, *Send through*);
  *Connected accounts* has a card per account (provider icon, last fetch, errors) with service
  switches: receive, send through the account's own server, its sender identity and, for Google,
  its calendar (one sign-in asks for both scopes). Add account: the address, autoconfig, the
  services, one sign-in; the identity is made from the address. Removing an account asks whether to
  keep its identity and calendar; mail already fetched stays. Existing identities and Google
  calendars are linked to their accounts. Old links to Identities, Other accounts and Account still
  work; the Account tab is now *Sign-in*, the Calendar tab keeps only view settings, and keyboard
  shortcuts moved to Reading.
- **Deliver to folder** per connected account: fetched mail goes into a chosen folder (made when
  missing) instead of the Inbox; spam still goes to Junk; with LMTP and filters, Sieve decides.
- **Other accounts** (Settings → Mail → Other accounts, V065): fetch new mail from other IMAP
  accounts (Gmail, Outlook.com, iCloud, a work account, ...) into this mailbox, also while Rave is
  closed: IMAP IDLE plus a 5-minute check, a ledger of Message-IDs so nothing comes twice (also when
  the source renumbers its folders), and only new mail unless the last N days are asked for (skipping
  what is already here). Delivery over LMTP (`LMTP_HOST`: the server's Sieve, quota and duplicate
  checks run) or IMAP APPEND with the original arrival time and flags. Optional fetching of the
  source's spam folder into Junk, and spam reporting both ways: moving a fetched message into or out
  of Junk here, in any mail program, moves it at the source too. Optional cleanup at the source
  (keep N days, with a preview): only mail proven to have reached this server goes to the source's
  trash (Gmail: from All Mail): delivered according to the ledger, or with a copy here of the same
  Message-ID, sender, Date and size (the user's own mail: in Sent), so a forged Message-ID cannot
  get real mail thrown away. Mail the server here refused, or over `FETCH_MAX_MESSAGE_MB` (50),
  stays at the source, listed as not delivered with the reason. A full mailbox (also LMTP
  552 5.2.2) waits and is retried; a refused LMTP recipient stops fetching without losing mail. The server is found from the address (Thunderbird's ISPDB, the
  domain's autoconfig, DNS SRV; IP literals refused). Passwords and tokens are stored encrypted with a
  key per purpose, bound to the user and account, and a saved password is used only for the server
  and login it was entered for. *Sign in with Google / Microsoft* (OAuth with PKCE, SASL XOAUTH2)
  when the admin sets up the apps; Outlook.com and Hotmail need it. At most `FETCH_MAX_ACCOUNTS`
  (10) accounts per user. Status per
  account in the tab and under Settings → Security & status → Status. See
  [docs/other-accounts.md](docs/other-accounts.md); `FETCH_ACCOUNTS_ENABLED`, `FETCH_ALLOWED_PORTS`,
  `FETCH_ALLOW_PRIVATE_HOSTS`, `FETCH_ALLOW_PLAIN_IMAP` (tests only), `FETCH_MAX_MESSAGE_MB`,
  `FETCH_MAX_ACCOUNTS`, `FETCH_MAX_PARALLEL_DOWNLOADS`, `LMTP_*`, `MICROSOFT_*`. A hostile server
  cannot make Rave reserve memory: async-imap is vendored with a per-command limit on how large
  one answer may make its buffer (4 MiB, the message limit only for a message body), each command
  has a byte budget, metadata commands time out after 30 s, searches go by UID windows of 50 000
  (so a folder with millions of messages stays under the limit), and at most 4 message bodies are
  downloaded at once server-wide.
- **Send through** (Settings → Identities, V066): an identity can send through a connected account
  (its app password or OAuth token) or another SMTP server (host, port, SSL/TLS or STARTTLS, login;
  e.g. a Mailgun relay) instead of the default server, with *Test login* and *Send test message*.
  Send now, undo send, Send later, replies and forwards all use the From identity's server. The
  password is stored encrypted and never shown again, and used only for the server and login it
  was entered for; a connected account's login only goes to that account's own SMTP server (its
  registrable domain by the Public Suffix List, or the very host for an IP address). The
  connection goes to the address checked against private networks. `IDENTITY_SMTP_ENABLED`.
- **Swedish translation** of the app shell and navigation (icon rail, bottom tabs, command
  palette, keyboard shortcuts), the message list, bulk actions, the reading pane and its
  actions, the folder tree and all of Settings, compose (editor, recipients, templates,
  emoji, send later, attachment reminder, PGP prompts) and search (field, results, operator
  tips, date suggestions) and the calendar (month, week and day views, week numbers as
  “v. 50”, the event form and event view, Google guests and answers, stickers, the date
  fields), with their toasts and confirmations. A repeating event says how it repeats
  (“Every 2 weeks on Monday and Wednesday”, “Varannan vecka på måndag och onsdag”). Dates,
  times, numbers and sizes follow the language (24-hour clock and decimal comma in Swedish;
  the ISO date format keeps working). The attachment reminder also skips a forward made in
  Swedish. Compose, search, contacts and the login page (with the two-factor and passkey
  prompts, and Add account) are translated too; before sign-in the login page follows the
  language remembered on the device, else the browser's. The errors users run into most
  (wrong password, mail server unreachable, sending, full mailbox, folder names, filters,
  settings checks) are shown in the language too: the server gives them a stable `code`
  (and a `detail`) besides its English `message`. Rave's Snoozed folder is labelled
  "Snoozade". The calendar is translated too, with repeat rules in words. See [docs/translating.md](docs/translating.md).
- **Language setting** (Settings → Appearance → Language): *Automatic* (the browser's
  language, else English; the new default), English or Svenska. Applies at once, without a
  reload; the settings search also finds Swedish words (“mörkt”, “frånvaro”).
- **Search in Settings**: the field at the top of the settings sidebar (and of the list
  of tabs on phones) finds settings by name and by other words (“dark”, “iso”,
  “2fa”, “out of office”, “signature”, ...). Picking a result opens its tab and
  highlights the setting. In Settings, `/` or Ctrl+K goes to the field; arrows and
  Enter pick a result, Escape clears.
- **Settings → Security → Sessions and devices**: where you are signed in (browser
  and system, address, sign-in time, last active, *This device*). Sign out any other
  session, or all of them at once; it stops working at once, also when it was only
  kept on disk across a restart. Devices getting push notifications are listed too
  and can be removed. A password change now also signs out sessions kept on disk.
- **Settings → Security & status → Status**: the live connection to the mail server, the last
  sync, the background watch and push notifications (devices, last sent); mailbox
  usage, the size of your cache and search index on the server; *Rebuild search
  index* (from the cached mail, no download) and *Clear local cache* (this
  browser's saved mail and the app's offline files, then a reload); the Rave and
  web app versions with a link to the release notes.
- **Swipe actions on phones**: swipe a message right or left to act on it. Each side is
  set in Settings → Mobile → Swipe actions (nothing, archive, delete, mark as
  read/unread, star/unstar, move to spam, snooze); by default right marks read/unread
  and left archives (or deletes when there is no archive folder). Archive, delete and
  spam act on the whole conversation and can be undone. Saved with the account.
- **Swipe in an open message on phones**: by default swiping right goes back to
  the list and swiping left opens the next message. Each side can be set to back to the
  list, previous message, next message or nothing (Settings → Mobile).
  Previous and next follow the list the message was opened from, also search results.
  Wide mails that scroll sideways keep scrolling until their edge; pinch zoom still works.
- **Swiping the calendar on phones and tablets** shows what you swipe to: the month, three
  days or day follows the finger with the next or previous one beside it, events and all.
  Past about a quarter of the width (or with a quick flick) it pages, otherwise it springs
  back. The arrow and Today buttons slide the same way; with animations off or reduced
  motion it switches at once. Week and day keep their scroll position between pages.
- **Templates** (canned replies): the Templates button in the compose toolbar inserts a
  template at the cursor (its subject fills an empty subject) and saves the current text
  and subject as a new one; Settings → Templates lists, renames, edits and deletes them.
  `{name}` and `{first_name}` become the first To recipient's name when it is known.
  Saved with the account.
- `has:invite` (also `has:meeting`, `is:invite`) finds meeting invitations, so they
  can be a saved search.
- The search field suggests values while you type an operator: people for
  `from:`/`to:`/`cc:` (who you write to first), folders for `in:`, and dates for
  `after:`/`before:`/`date:` (quick picks and a month calendar).
- Colour palettes (Settings → Appearance): Rave, Nordic, Forest, Ocean, Rosé,
  Graphite, High contrast, and Custom (an accent colour and a warm/neutral/cool
  background, kept readable), each in light and dark; saved with the account.
- Saved searches can be edited (name and search) with the pencil next to them.
- **Tags are IMAP keywords** on the mail server, so Thunderbird and other mail
  programs see the same tags (Thunderbird's Important/Work/Personal/To Do/Later are
  `$label1`–`$label5`). Keywords other programs set show up as tags; renaming a tag
  keeps its keyword, deleting it removes the keyword from its messages. Tags given
  before are moved to the server on the next sync. On a server that does not allow
  new keywords, tags stay in Rave and the app says so.
- Search: `tag:name` (`tag:"to do"`) and `-tag:name`.
- **Reading layout** (Settings → Reading), saved with the account:
  - *Reading pane*: right of the list (as before), below it (drag the divider; its
    height is remembered), or off (a message opens in place of the list; the back
    arrow or Escape returns to it). The pane button in the list header turns it off
    and back on.
  - *Conversation view* off lists every message on its own row instead of one row
    per conversation, and the reading pane shows just that message.
  - *Mark as read*: on open (as before), after 2, 5 or 10 seconds, or never
    (then only *Mark as read* or `U`). Moving on before the delay leaves the
    message unread.
- Server-side Sieve filters can tag: "Tag with" writes `addflag "<keyword>"`
  (before any `fileinto`, so the filed copy carries the tag), and `addflag`/`setflag`
  with keywords in existing scripts (Roundcube's too) open as tag actions.

### Changed
- Push subscriptions and the background watch's (still encrypted) login are kept in
  each user's database instead of `push.json`/`background.bin` files, which are moved
  over on the first start.
- After a move, the message's new UID comes from the server's `COPYUID` (UIDPLUS)
  instead of a Message-ID search in the destination (still the fallback), also for
  snoozed mail coming back.

### Changed
- Inline (cid:) images are stored apart from the cached HTML (one row per image)
  instead of as base64 inside it: opening a mail with a 1 MB screenshot sends about
  1 KB of JSON instead of 1.3 MB, and the image loads from `/api/inline/…` with its
  own filename. Replies and forwards send quoted images as real inline parts.
  Messages cached before are converted the first time they are opened.
- The app's pages carry a **Content-Security-Policy**: scripts only from Rave
  itself and the inline bootstrap scripts the build hashes (`csp-hashes.json`),
  no plugins, no framing, forms and `<base>` limited to Rave. `CSP_ENABLED=false`
  turns it off.

### Fixed
- Search results show the messages' tags (color dots), as the message list does.
- Deleting a tag removes its keyword from every message on the mail server, in every
  folder (`UID SEARCH KEYWORD`, then batched `UID STORE -FLAGS`), not only from the
  messages Rave had cached. A long removal goes on in the background, and the app
  says so; until it is done the keyword does not come back as a tag.
- A draft scheduled with "Send later" could be opened from Drafts and sent again, so
  the mail went twice. Such a draft now shows "Scheduled for …" in Drafts and opens
  the Outbox (send it now, or cancel it to edit) instead of the editor; and sending a
  draft that is also queued cancels the queued copy (or is refused while the Outbox is
  sending it).
- Negated search operators (`-from:`, `-to:`, `-subject:`, `-in:`, `-has:attachment`,
  `-has:invite`, `-is:read`/`unread`/`starred`, `-tag:`; `-after:`/`-before:` swap)
  work; they were searched as plain text although the search tips offered them.
  `subject:` alone no longer lists all mail, and `is:` filters also apply to hits
  from the full-text index and the mail server's search.
- Answering a meeting invitation sent to a connected Google account answers it in
  Google (as the calendar's Yes/Maybe/No does), so the calendar shows it and Google
  tells the organizer; other accepted invitations are added to Rave's own calendar.
  The invitation card shows your current answer.
- The ISO date format now holds in every date and time field (vacation dates,
  snooze, send later, quiet hours), not only in the event form.
- The image proxy accepts images that a server sends as a generic download
  (`application/octet-stream`) when the bytes are an image (PNG, JPEG, GIF, WebP,
  AVIF, BMP, ICO); they showed as broken.
- Panel dividers follow fast drags, end on release even over a message (pointer
  capture), do not drift at their limits, and move with the arrow keys.

## [0.3.0] – 2026-12-04

The first release of Rave, the fork of [Rav](https://github.com/naust-mail/rav)
(0.2.4) used daily against a Dovecot server with a 100k+ message archive.

### Mail
- Search that answers at once from Rave's own index, with the mail server's
  full-text search (including words in attachments) added afterwards; operators,
  recent searches and **saved searches** in the folder list.
- **Snooze** (back in the inbox at the chosen time, with a push), **send later**,
  **one-click unsubscribe**, an **attachment reminder**, undo send.
- Conversations as a tree; opening one marks all of it read; previews without
  links; stars in search results.
- Compose: emoji picker (English/Swedish search), recipient suggestions ordered by
  who you last wrote to (or A–Z), contacts marked, image sizing, saved image names.
- Server-side Sieve filters as the source of truth (Roundcube/Thunderbird rules
  kept), "always junk from this sender", vacation responder on the server.

### Everywhere
- Web Push notifications, also with no Rave window open (the background watch),
  installable app, unread count on the app icon (`contrib/linux-badge` for Linux).
- Google Calendar sync both ways, reminders as push notifications, meeting
  invitation cards.
- Phone layout: pull to refresh, the floating button replies while reading.
- Privacy image proxy with tracker removal; signed link proxy.

### Speed
- Instant start from a cache kept in IndexedDB and a service-worker app shell;
  thread lists that read one page instead of the whole folder; compressed
  responses; lazy-loaded calendar, contacts, settings and composer; next message
  fetched ahead.

### Security and fixes
- Fixes from a code review: sanitized mail HTML in the app (reply quote,
  signatures), escaped recipient suggestions, WebSocket bound to the session
  cookie, ManageSieve only over TLS, Google OAuth bound to the browser, no data
  loss when a draft save fails, push subscriptions removed on sign-out, search
  index writes no longer lost, junk/trash recognised by special-use flags.

### Running it
- Image `ghcr.io/henrikekblad/rave` (`latest`, `0.3.0`, `0.3`, `sha-…`);
  `docker-compose.yml` and `.env.example`; docs for reverse proxies and for what
  Rave uses from the mail server; `BASE_PATH` works; `BACKGROUND_WATCH=false`.
- Internal names (cookies, storage keys, the `rav-email-server` binary) are
  unchanged, so a Rav installation upgrades without signing anyone out.
