# Changelog

## [Unreleased]

## [0.16.1]

* The numbers of this computer use whatsapp-rust 0.9.0, its latest release on crates.io, with fixes to group sends, identity checks, reconnecting and media downloads.

## [0.16.0]

* Calls no longer fall behind. What the other side says waits at most a fifth of a second to be played; before, up to a second could pile up between the call and the speakers, and stayed for the rest of the call. The camera's pictures are stamped with when they were taken: each one lost on the way used to put the video further behind on the other side. When the call cannot take the pictures as fast as they come, the ones that could not be decoded are not sent until the next key picture, so the other side skips once instead of showing broken pictures for up to two seconds.
* Group calls can be answered on this computer, with the sound: the call rings in the group's chat, named after the group, and says who rings. The others are heard and see the camera off: video in a group call is not drawn here yet. Another member answering or declining no longer ends or answers the call here. A group call that WhatsApp only announces to this computer says to answer it on the phone. Placing a group call from here is not available yet.
* A call made from the phone no longer rings on this computer: WhatsApp tells the linked devices of the account's own calls as offers, and they were shown as calls coming in. Nothing of them rings or shows here now.
* Calls can be left to the phone: Settings > Audio and video has "Calls ring here", on by default. Off, a call that comes in neither shows nor rings on this computer, and is not declined, so it can still be answered on the phone.
* What is written in a chat and not sent stays with that chat: every conversation has its own draft, the reply under way and the people mentioned included. Opening another chat starts from an empty field, and coming back brings the text back where it was. Before, the text followed from one chat to the next. An edit under way is given up on leaving, as Escape does. Drafts last until the application is closed.
* The numbers of this computer use whatsapp-rust 0.8.0, its release on crates.io, instead of a commit of its repository.

## [0.15.2]

* The numbers of this computer speak the WhatsApp of today: whatsapp-rust is moved up to its latest commit, which knows WhatsApp Web 2.3000.1054751086 and brings two months of fixes to sending, receiving, groups and calls. The sessions' store takes one small migration at the first start. Building needs Rust 1.95.

## [0.15.1]

* A vertical video from a phone no longer closes the application: libmpv 0.40 ended the whole program on a video stored on its side with a note to turn it, as phones record them (fixed in mpv 0.42). mpv is now told to leave the turn alone, and the frame is turned by the application, so the video plays upright with any libmpv. Opening a status with such a video closed the window.
* What arrives in chats that are not open is downloaded in the background, so its photos and videos are already there when the chat is opened: up to ten of the newest per chat, behind whatever the chat on screen needs, under the same media policy and the same 25 MB limit as the bubbles. Nothing is fetched ahead under "Never".

## [0.15.0]

* The window no longer stops while the application is busy writing: starring or sending a sticker, editing, reacting, starring, pinning or deleting a message, voting, muting or archiving a chat, a task, a group or profile change, and moving from one status to the next are written in the background, in the order they were made, and the window goes on at once. Moving between statuses while their videos downloaded froze it for seconds.
* Downloads no longer hold everything else up: what is known of each cached file (its size, when it was last used) is kept apart from the file (a migration, once, at the first start, of a few seconds with a large cache). Each file that arrived read the whole cache before; with hundreds of megabytes cached, that took more than a second per file, and sending a message, a star or a status waited behind it.
* A status video whose download failed no longer leaves the viewer waiting for ever: it says it could not be played, and "Try again" downloads it again. "Play" on a video that failed before asks for it again instead of doing nothing.

## [0.14.0]

* Forwarding no longer freezes the window: the sheet opens at once and its chats are read in the background as you type, and pressing send closes it at once while the copies are queued behind it.
* The stickers no longer freeze the window when they open or when one is sent: the grid and its pictures are read in the background, and the several changes a send makes are one reload. The stickers are kept with their files last in the database (a migration, once, at the first start), so listing them reads a few kilobytes instead of every file: about ten times faster.
* A pasted picture no longer holds the window while it is converted: it is made into a file, and its preview drawn, while the sheet says "Reading…". One that cannot be read closes the sheet and says so.
* A video that is not here yet no longer opens an empty player: a click downloads it with its progress on the bubble, a second click does not start it again, and it opens by itself when it arrives if its chat is still on screen and nothing else is open. One that fails shows the button to try again.

## [0.13.0]

* The composer's "+" is a menu: photos, videos and files (the file dialog, as before), the camera, a poll and an event. Ctrl+O still opens the file dialog at once.
* An event can be sent from the "+" or the palette ("New event"): a name, when it starts, when it ends if it is said, a description and a place. It starts at the next whole hour unless it is changed, and goes as WhatsApp's own events go, with the secret its answers are encrypted under, made from the message's key so that a send repeated after a drop is one event. With the numbers of this computer; Wuapi Cloud has no way to send an event yet. `Capabilities::events` and `OutgoingContent::Event`.
* A photo can be taken with the camera from the "+": what it sees shows live, "Take photo" takes it and it opens in the sheet that sends files, to caption it like any picture. The camera is the one chosen for calls, through `ffmpeg`, on Linux and macOS; it is let go as soon as the photo is taken or the sheet closed.
* A second photo sent while the first is still going up starts its own upload at once instead of waiting for the first to finish: up to three files go up together. They are still sent in the order they were queued, and a text typed after them still goes after them.
* Statuses are fetched ahead while Status is open: every one not seen yet (up to forty, newest authors first), not only the first of the first twelve authors, so each shows the moment it is opened. With the numbers of this computer, which fetch straight from WhatsApp, videos are fetched ahead too under any media policy but "Nothing"; through Wuapi Cloud, as before, only under "Everything".
* A status whose text has line breaks is described on one line in the list; its lines spilled over the rows under it.

## [0.12.0]

* A voice note goes on playing when another chat is opened, or none. While its chat is not the one on screen, a bar over the chats says who sent it and where, how far it is, and holds play and pause, the speed and × to stop it; a click on the name goes back to the message. The next voice note follows on by itself only in the chat it is in.
* A voice note played a moment ago, in this chat or another, plays again at once: decoded clips are kept across chats, up to about an hour of them. A file that is already here no longer shows the download arrow and "Downloading" while it is decoded.
* The send button saves an edit under way. It sent the new text as a message of its own; only Enter saved the edit.
* Writing in a chat clears the chat list's search: the list is whole again.
* A sticker's buttons stand in one row beside the message's arrow, not under it; the button to react is beside the sticker, as beside a bubble; and its reactions sit under the time instead of over it.
* Updates are looked for every hour instead of every six, and one that is ready is said over the chats, with "Restart now" and "Not now", besides the notice in the rail.

## [0.11.0]

* A message sent shows in the chat the moment Enter is pressed, with its clock. It only showed once it was written to the chats of this computer, and while a number caught up that waited for the catch-up to let go of the database: for seconds the text left the box and nothing was there, as if it had not been sent. The bubble is drawn at once now and the stored one takes its place, one bubble; a message that could not be queued takes its bubble away and its text goes back to the box.
* Queueing a message that waits 100 ms or more, and any write to the chats of this computer that waits for the database or holds it 150 ms or more, is said in the log with where it was asked for, to find the long ones.
* A group's participant has "Message" among their actions in the group's list: it opens the chat with them, the one under their number when there is one, or makes it.

## [0.10.0]

* A chat can be deleted, from the menu of its row, the menu of the conversation and the palette: it asks first, as nothing deleted comes back, and the chat goes once WhatsApp has deleted it, here and on the other devices. When it could not, the question stays and says why, and the button tries again. A group the number is still in is left on the way, as WhatsApp keeps the chat of a group its member is in; the button says "Leave and delete". A chat deleted on the phone now goes from the list too. With the numbers of this computer; Wuapi Cloud has no way to delete a chat yet.
* The name a contact is saved with in the address book is the name shown, in the list, the chat and the search, not the name they gave their own profile. A contact entry that came without a name no longer wiped the saved one, and a contact deleted on the phone is forgotten. The address book is asked for again once, so contacts not written to in a long time are found by the search.
* A picture pasted or files attached open the sheet at once, with a spinner for each file still being read, instead of nothing for a moment with a large photo or a video. The pasted picture is read off the interface's thread. Closing the sheet while it reads drops what was being read; "Send" waits for it.
* The end of a group call no longer opens a chat named after the call (`00B8D52CF21AB…`): WhatsApp says a group call ended from the address of the call service, not the one who called. A call's notices go to the chat it rang in. An existing chat of that kind can be deleted.
* A story the phone hands over with a chat's history is a story, not a message of its author's chat.
* `Capabilities::delete_chat`, `Provider::delete_chat`, `ProviderEvent::ChatRemoved` and `SyncEngine::delete_chat`, for the numbers of this computer.

## [0.9.0]

* A profile picture opens in the viewer with a click, in a contact's panel, a group's and the account's own: at the size it was put up, not the small preview the lists show, with the viewer's zoom, copy and save. The preview shows at once and the whole picture replaces it when WhatsApp sends it; where there is none at that size, the preview is what opens. Closing it goes back to the panel.
* A phone number is copied with a click wherever it is shown: under the name in a profile and in the account's own, beside the name of somebody who writes in a group, in the lists of a group's members and of people to pick, and in the text of a message or a status written with its `+` (`+58 (412) 555-0100`). It is copied as it is dialled (`+584125550100`), and the window says so. The menu of a person's chat, in the header and on its row of the list, has "Copy number".
* A right click on a picture in the viewer opens a menu at the pointer: copy it, save it where you say or straight to Downloads, open it with another application, see it whole or at its actual size and, for a picture of a message, forward the message or go to it. Escape, or a click beside it, closes the menu and leaves the picture.
* A long video being downloaded no longer stops the other chats' messages, coming and going. A download was given up after two minutes however fast its bytes still came, and asked for again 30 seconds later, while the first one went on: the library downloads on a thread of its own that letting go of the request did not stop. A long video on a slow line was soon being downloaded several times over, and took the whole line. A download is given up now only after two minutes without a byte, and one that is given up stops. With the numbers of this computer, which now also say how far a download got.
* A file sent from the sheet shows in the chat at once, as a bubble that waits with its caption, while the picture is read and the file is copied, until it is the message. Before, nothing was there for a moment with a large photo or a video.
* `Provider::fetch_full_avatar`, for the numbers of this computer and of Wuapi Cloud. `SyncEngine::fetch_full_picture` and `client_core::full_picture_url`.

## [0.8.0]

* A group's invite link (`chat.whatsapp.com/…`, or `whatsapp://chat?code=…`) opens a card with the group: its name, how many are in it and its description. "Join" joins it and opens its chat; a group that lets people in after an admin approves says the request waits. A group the number is in already opens at once. Clicked in a message or handed over by the system, as the other WhatsApp links. Until now such a link only said it could not be followed.
* Linux: "Open WhatsApp links with Wuapi" now sticks. The installer wrote the program in the desktop entry in quotes (`Exec="…/wuapi-inbox" %u`); xdg-utils takes the first word of that line, quotes and all, as the program, found none, and so kept choosing another application for `whatsapp:` links, and Settings said so after the button. The installer, and Settings when it puts an entry right, quote the path only when it needs it.
* The forward sheet is the palette with a box on each row: every chat with its picture, its last message, when that was and what is unread, the ones opened last first, and the people of the address book with no chat yet (one is made when the forward is sent). The arrows and the page keys walk the rows, Enter picks one, Ctrl+Enter (⌘↩) sends; what was picked stays as chips over the list while the search changes. Enter typed in its search picked a chat and let it go again at once.
* A voice note that was downloaded no longer asks to be downloaded again after another chat. Under "Everything" (the default with the numbers of this computer) every video and document of a chat was fetched by itself at up to 200 MB, and a few videos pushed the voice notes out of the 500 MB cache. What is fetched without a click is now at most 25 MB, as a picture is; a larger file waits for its button.
* Pressing play on a voice note being fetched ahead puts it first in line, and one that failed a moment before is tried again at once: it no longer says "Downloading" behind the other files, or until the retry is due.
* Under "Everything", the videos of Status download by themselves too, as the pictures do, so that a story plays at once. Fetching one is not seeing it.
* `SyncEngine::want_file_unasked`. `SyncEngine::want_file` on a file already waiting moves it to the front.
* `Capabilities` has `group_join`, and `Provider` has `invite_info` and `join_group` (`JoinOutcome`), for the numbers of this computer and of Wuapi Cloud. `SyncEngine::invite_info` and `SyncEngine::join_group`.

## [0.7.0]

* Ctrl+P (⌘P) goes to a chat and lists nothing else: each chat with its picture, its last message (or who is typing), when that was and what is unread, and the people of the address book who have no chat yet. The commands are Ctrl+Shift+P (or `>` typed), the messages Ctrl+Shift+F. The chats the list has loaded answer as each letter is typed; the store's read adds the rest. The list scrolls to follow the keyboard.
* Searching ignores accents, in the chat list's field and in the palette, for chats, people and the members of a group: "rene" finds "René Lomelí", and "lomeli" too. `client_core::fold`, which the store gives SQLite as `fold(text)`.
* A video call that rings, placed or coming in, shows the own camera across its card. One that comes in opens the camera as it rings and answers with it. While a call rings, either way, the card steps through the microphones and, with video, the cameras; a call goes over to the devices chosen without hanging up. With the numbers of this computer.
* Opening a chat no longer freezes the window. Marking it read wrote to the database on the interface's thread and waited for whatever the engine was writing: 100 to 700 ms for a chat with unread messages on a real history. It is written in the background; the badge and the rail's count go at once. Opening a chat reads the reactions of the messages it shows, not of the whole chat.
* Sending a message never waits for the engine either: text and polls are queued off the interface's thread, in the order they were sent, and the composer is emptied at once. A message that cannot be queued says so, and what was typed goes back into the composer.
* The start is shorter: `ffmpeg -version` is no longer asked before the window opens, and the chat list is read once, not twice.
* Messages answered elsewhere no longer come back as unread. Back from being closed, a reply written on WhatsApp Web, or the news that a chat was read there, could arrive before the messages it answered, which were then counted as unread. Each chat keeps the moment up to which it is read, and archives from before get it from each chat's last reply, which clears those counts. With the numbers of this computer.
* An answer to a status shows the status it answers, and one somebody else sent says it was to the account's status. WhatsApp names no message of the chat in such an answer, so nothing was drawn.
* The chat list's filters that do not fit in a narrow list go on another line, under the first.
* A video's picture is no longer pixelated before the video is downloaded. The small picture its message carries (about 100 px) was stretched to the whole box; it is now softened and enlarged smoothly, as WhatsApp shows it, once and off the interface's thread, and kept with the media.
* `SyncEngine::marking_read`: whether a chat is still being marked read.

## [0.6.0]

* The interface is in English and Spanish. Settings > Appearance > Language picks System (the language of the computer, which is what it was until now), English or Español, and the palette has "Interface language…". It changes at once, with no restart, in every window, and on macOS in the menu bar too. Every text of the interface comes from a catalog, the conversations, the palette, settings, sign-in, accounts, groups, communities, calls, tasks and status among them, and so do the dates (weekdays and months of the calendar and the tasks), the names of the emoji groups and languages, and the sizes.
* The language of the emoji search stays its own setting.
* A language is added with files, not code: `crates/app/assets/locales/<code>/<area>.json`, one per area (common, commands, chat, accounts, status, groups), and a line in `i18n.rs`. A missing text falls back to English, and tests keep the catalogs in step (same keys, same `{holes}`, plural forms, every key asked for exists). `docs/ARCHITECTURE.md` says how.
* The Spanish was written without a native review; wrong or awkward texts are fixes to the catalogs. Texts that come from the providers and the engine, such as the reasons a forward is refused or the previews in the chat list, are still in English.
* `i18n` (`t`, `tr`, `plural`) and `locale` modules; `Settings::language`.


* Incoming webhooks, as the Wuapi dashboard makes them under Integrations: "Incoming webhooks" in a chat's menu (right click on it in the list, or the conversation's menu) opens the chat's webhooks. Each is a URL that sends a WhatsApp message to that chat when something posts JSON `{"text": "…"}` or plain text to it, with no key. The sheet makes a new one by name, renames one, copies a URL, pauses and resumes one, gives one a new URL (the old one stops working at once) and deletes one. Only for numbers of Wuapi Cloud; a number of this computer has nowhere to receive the URL. The URLs are read when the sheet opens and kept nowhere here.
* `Capabilities` has `incoming_webhooks`, and `Provider` has `list_incoming_webhooks`, `create_incoming_webhook`, `update_incoming_webhook` and `delete_incoming_webhook` (`IncomingWebhook`, `IncomingWebhookChange`). They answer `Unsupported` unless a provider has them.
* The wuapi SDK is 0.15, the first with incoming webhooks.
* A community made here is created. WhatsApp answered "400 bad request" to the native numbers' request because it carried a plain group's settings and lacked the community's; it now sends what WhatsApp Web sends.
* A community's announcement group and its general chat show under Communities as soon as the community is made. They had no chat until somebody wrote in them, so a new community did not show at all. They are made when the community is created, when WhatsApp says a group was made and when the groups are listed, which also brings back communities made before this version.
* Scrolling up a long chat no longer freezes the window. Reaching the top shows the window of older messages before it and the view stays on the message it was on; it jumped to the top of what was added, which asked for more again, until the whole history was read, once per wheel event.
* The search in a conversation is asked off the interface's thread, a moment after typing stops, and only in that chat; going to a match reads the history down to it, not the whole chat.
* The chat list's search reads the chats once per letter, not three times.
* A large file no longer stalls the window. A bubble of a document, a video or a voice note read its whole file from the database each time it was drawn, to know whether it was there; while a file was being sent, the conversation was read again several times a second for its progress; and the interface waited for the engine's reads, such as the file being read to upload it. The interface now has its own connection to the database, and the first page of a PDF is read off its thread too.
* The open chat's messages and the chat list are read off the interface's thread: a long history or a long list no longer holds up the window while it is read, at every message that arrives. A chat opens with its newest messages at once and the rest of what it shows follows; what changes during a read is read after it. The chat list asks who each person is once per read, not once per chat.
* `Store::has_media`, `Store::search_chat_messages`, `Store::messages_since`, `Store::has_communities` and `Store::reserve_reader`; `StoreChange::Upload`: how far a file going up is, with nothing stored changed.

## [0.5.3]

* A PDF in a chat shows the top of its first page over its name, and how many pages it has. Before its file is here it is the small picture the message brings; once it is here (with the numbers of this computer it downloads by itself), its own first page is drawn sharp and kept. A click on it reads it in the window.
* A PDF sent from here goes with the top of its first page and how many pages it has, so the other side sees it before downloading it, as with one sent from the phone. With the numbers of this computer; Wuapi Cloud's API takes no picture for a file. A PDF forwarded keeps the picture it came with.
* A voice note that is not here yet has two buttons: its own plays it (downloading it first), and the one beside the waveform only downloads it, with a ring that stops it while it comes. The one button did both, so downloading the next note while one was heard stopped that one and played the next.
* `OutgoingContent::Media` has `preview` (`FilePreview`): the picture the other side shows of a file before downloading it. `PreparedMedia::with_preview` sets it.
* `Media` has `pages`: how many pages a document has, when the message says.

## [0.5.2]

* A picture, a video or a document whose caption was edited keeps its file. The edit carries the new caption and not the file again, and it replaced the whole message, so the picture showed as "Not available · From before this number was linked". Ones edited before this version stay so.
* Media downloads by itself as it comes into view, videos, audio and documents included, with the numbers of this computer: "Automatic", the new default of Settings > Download media automatically, is everything for them and images, stickers and GIFs through Wuapi Cloud. Images, Never and Everything are still there; a choice of Never or Everything made before this version is kept.
* Link a number outlines only the place chosen: Wuapi Cloud, the recommended one, was outlined too and read as chosen beside This computer.
* A quote names who the quoted message mentions ("@Ana"), as the message itself does, instead of the digits of their id. The text that comes with an answer is the one typed on the phone; the quote takes the local copy of the message, or names the people it lists when there is none.
* `ReplyRef` has `mentions`: who the quoted text mentions.
* A message is reacted to from beside its bubble: a face shows next to it while the pointer is on the row (on the right of what others write, on the left of one's own), and a click opens the six reactions and the rest right there, over it.
* WhatsApp links open here: `wa.me/<number>`, `whatsapp://send`, and `api.whatsapp.com/send` and `web.whatsapp.com/send`. The chat with that number opens, with the link's text in the composer, ready to send and never sent by itself. A link with a text and no number opens New chat, and the text goes to the person chosen there. A link that comes before there is a number to write from waits until there is one. A group's invite link is said to be not followed: joining from a link cannot be done here yet.
* Settings > About says what opens WhatsApp links on this computer, and "Open WhatsApp links with Wuapi" makes it this application; the palette has the same. On Linux the desktop entry is put right first, for an entry installed before this version. On Windows a choice made in Windows' settings is changed there, and they are opened for it. On macOS the system may ask to confirm.
* A WhatsApp link in a message opens here instead of in the browser.
* One window at a time: a second start, by hand or from a link, brings the window already open to the front and hands it its link, instead of opening a second copy over the same data.
* `wuapi-inbox <link>` opens a WhatsApp link, and the desktop entry and the macOS bundle declare the `whatsapp:` scheme.

## [0.5.1]

* A video plays with its sound. The player asked for a sound output that does not exist and fell back to none, so every video (a chat's and a story's) played silent.
* The player has a button for the sound, and M: a video muted stays so for the next one, until it is turned on again.
* A video of a chat shows as a video: its first frame, the play button and how long it is, and a click plays it in the window (it was a card of a file, with "Download and open"). Save as… is on its corner. The first frame comes in the message, so videos received before this version show the play button on black.
* A sticker sent as an answer shows the message it answers above it, as a bubble does.
* A chat's gallery shows its pictures: a page of it asked for more at once than the downloads waiting could hold, so they pushed each other out and stayed "Loading…". A page is 60 now.
* `Media` has `thumbnail`: a small picture of a video, as the message carries it.

## [0.5.0]

* Tasks. A task is written in the tasks pane, or made from a message: "Create task" in the message's menu, or T, opens it with the message as its title. Each task has notes and a day (today, tomorrow, next week, or any day on a calendar). They are grouped as late, today, coming up and no date, with the done ones folded at the end, and "This chat" shows only the open chat's. A task made from a message shows its chat and goes back to the message, and that message has a mark while the task is to do.
* The tasks pane stands beside the conversation, so a chat and the tasks are read together, and stays open from chat to chat until it is closed. It opens from its button on the rail, which counts the tasks due today or late, or with Alt+T; "New task" is in the palette. In a narrow window it lies over the conversation instead of squeezing it. Tasks are kept in the encrypted store of this computer and leave with the number their message came to; WhatsApp has no tasks, so nothing of them is sent.
* A message is pinned at the top of its chat for everyone in it, for 24 hours, 7 days or 30 days: "Pin" in its menu, or P, and the same to unpin. A bar under the chat's header shows the pinned message and goes to it; a chat keeps three, and one more replaces the one that ends first. Pins made on the phone or by others in the chat show too. With the numbers of this computer; Wuapi Cloud's API cannot pin yet, so the entry is not there.
* Videos play inside the window, everywhere: a story's video, a chat's video and a GIF. Releases did not include the video player before, so story videos could not be played in any of them (on macOS too).
* A video of a chat opens in a player in the window: Space plays and holds, the bar goes anywhere in it, the arrows go five seconds back and forward, with Save as… and the way to open it with another application.
* A GIF plays in its bubble, without sound and over and over, once it is downloaded (it was a file to open). With reduced motion it stays a tile.
* Albums are one bubble: the pictures and videos sent as an album show as a grid (two side by side, three as two over one, four or more as two rows of two with how many more over the last), however few they are and however long they took to arrive. The message that opens an album no longer shows as a message this version cannot show. A click opens a picture in the viewer, whose arrows go through the rest. With the numbers of this computer, which WhatsApp tells which album a picture is in; with Wuapi Cloud, whose API does not say, four or more pictures the same person sent one after the other, each within a minute of the one before, are taken for an album.
* A chat's photos and videos, files and links are listed from its panel, for a person and for a group ("Media, files and links"): by month, newest first, with who sent each and when, and the way to the message in the conversation.
* A video whose sound cannot play (no sound card, or one in use) plays without sound instead of saying it cannot be played.
* A chat's picture is no longer downloaded again at every start when the chat list names it differently from the picture itself.
* The chats on this computer move to a newer format when 0.5.0 first opens them. 0.4.0 cannot open them after that, so going back to it is not done by itself.
* The provider trait has `pin_message`, the `pins` capability, `MessageExtras::pinned_until`, `PinFor`, and `MessageExtras::album` (the album a picture was sent in).
* Releases build their video player on each platform, from pinned sources: libmpv with FFmpeg, LGPL only (`packaging/video/build-libmpv.sh`, `video-runtime.yml`). A release without it fails. On macOS it is signed with the application's Developer ID.
* Releases try stapling the notarization ticket on macOS a few times before failing (`packaging/macos/staple.sh`).

## [0.4.0]

* A PDF somebody sent is read inside the window: its pages one under the other, scrolled with the wheel, the arrows, Space and the page keys, with the page being read and their number in the toolbar, zoom, Save as… and the way to open it with another application. A PDF that asks for a password, and any other kind of file, still opens with the system's application.
* The list of people behind `@`: Up and Down move in it and Tab picks (the text field kept those keys to itself), and each person is shown with their picture.
* Copying or saving the picture in the viewer says so over the picture. It was said above the chat list, behind the viewer.
* A picture is retouched before it is sent: the sheet of files opens large on a picture, with tools over it to turn it, crop it, draw on it, put a rectangle around something, hide a part (turned into blocks) and write words on it, in a few colours, and Undo. What is sent is the retouched picture; with every edit taken back, the file as it came.
* Far up a conversation, a button in its corner goes back to the newest message.
* A message somebody wrote in a group is answered in private: "Reply privately" in its menu (Shift+R) opens the chat with them, and what is sent there quotes the message of the group. A click on that quote goes back to the group. With Wuapi Cloud and with the numbers of this computer.
* The provider trait has the `private_replies` capability: `OutgoingMessage::reply_to` may then name a message of a group, sent to the chat with whoever wrote it.
* A group's "Manage" page is laid out as cards: what the group is (name, description, picture), its invite link, and what participants may do. A question asked on that page stays inside its card.
* New dependencies: `hayro` (draws the pages of a PDF) and `ab_glyph` (the words written on a picture).

## [0.3.0]

* A provider with no API behind it: `provider-native` speaks WhatsApp's own protocol from this computer, through whatsapp-rust. Each number is linked to the phone like WhatsApp Web, by QR code or by a code typed on the phone, and its keys are kept encrypted on this computer. In a build with the `provider-native` feature: `--provider native`. See "How the native adapter is built" and its known gaps in `docs/PROVIDERS.md`.
* Calls, where the provider carries them (the native provider: voice, one to one). A call that comes in shows a card with Answer and Decline, a person's chat has a call button, and a call nobody answered leaves its line in the chat.
* Calls with video on the native provider, where `ffmpeg` is installed: a video button beside the call button, the other side's picture with the own camera in its corner, and a switch for the camera. Without `ffmpeg`, calls are voice only.
* Calls use the microphone and speakers chosen in Settings > Audio and video, which also chooses the camera. A call's card shows how long it has been on.
* A call rings: a chord that repeats when somebody calls, a soft tone while a call the account placed rings there, on the speakers chosen in the settings.
* Every call leaves its line in the chat and moves the chat up: which way it went and how long it lasted, or that it was declined or not answered.
* A call's card is dragged to wherever it is wanted in the window, and made larger or smaller by its corner.
* Somebody is added to a call that is on, from its card: a search of the number's chats and contacts. In a call with several and video, each person has a place in the picture. On the native provider.
* The native provider links as "Wuapi", a desktop application, in the phone's list of linked devices (it was an unnamed "other device"). Read by WhatsApp when a number is linked.
* Linking a number: Wuapi Cloud is offered first, with what each place means for the number, and it can be connected from the form. The place a number connects from is chosen from the number and the computer's time zone, and the list to change it is folded.
* Starting with several numbers that have many chats no longer holds the window: a change reads the chats of the number on screen only, and counts the others.
* The provider trait has calls: `start_call`, `accept_call`, `end_call`, `mute_call`, `set_call_camera`, `call_video`, `set_call_devices`, `call_cameras`, `ProviderEvent::Call`, and the `calls` and `video_calls` capabilities.
* Both at once: in a build with `provider-native`, the application starts on the numbers linked to this computer with no sign-in, and Wuapi Cloud is connected from the window (the start screen, or Settings) to add its numbers beside them. Signing out of Wuapi Cloud removes its numbers and leaves the others. A new number is linked to this computer or to the cloud, as chosen in the form. `--provider wuapi` and `--provider native` still run either alone.
* A window with no number yet says what to do first: link a WhatsApp number, with the steps on the phone, and what Wuapi Cloud adds.
* `provider-hub`: a provider made of others, which is what runs the two side by side. The trait has `capabilities_for` and `owner_of` for it.
* A release is built with `provider-native`: started with no `--provider`, the application runs the numbers of this computer and Wuapi Cloud side by side. `--provider wuapi` is the client of wuapi alone, as before, on the database it had; `--no-default-features` builds it without the native provider.
* Building needs Rust 1.94.

## [0.2.0]

* The app is called Wuapi, and its macOS bundle is `Wuapi.app`. The name in the menu bar and the About window is the same.
* A menu bar item on macOS: the chats, the status and the updates, from the menu bar.
* Search does not block: the chat list finds messages a moment after the last key, and a word typed is one question.
* Updates install themselves: an installed copy checks, downloads and asks you to restart. A copy that runs from a disk image is asked once to move to Applications.
* The macOS disk image is designed (`cargo xtask dmg`).
* Communities. A "Communities" filter above the chat list groups the chats of each community under its name, the announcement group first. A group's details say which community it is in. A click on a community opens it: the groups it links (the ones you have not joined are marked), its members, and, for an admin, adding an existing group, making a new group inside it and taking a group out. "New community" in the chat list's menu makes a community.
* Linux: an AppImage in every release, one file that runs without installing. The application tells about new versions instead of replacing it, as with the packages.
* Linux: a one-line installer (`install.sh`), which installs under `~/.local` and keeps the self-updater working.
* Linux: `.deb` and `.rpm` packages, which install under `/usr` and are updated by the system's package manager.

## [0.1.1]

* A number linked from another device appears without restarting.
* Story videos play in the app. If this build has no video runtime, the story says it cannot be played here and does not open another application.
* GIFs and stickers download with pictures, up to 25 MB. A story GIF plays in the viewer once it arrives. A GIF in a chat still opens outside the app when you click it. A normal video still waits for a click. With downloads set to nothing, none of these start on their own.

## [0.1.0]

* First release.
