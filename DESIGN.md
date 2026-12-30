# The design, in numbers

For whoever draws the same window without CSS. Unit: CSS px at 100 %. The code in `page.html` wins if both differ. `W` x `H` is the window.
Text widths decide some widths (buttons, switches): measure the text, add the padding. Round a box to whole px.

## Palette

| Name | Hex | Used for |
|---|---|---|
| well | #141414 | recesses: facts, errors, printed text, a picture field before its picture is read, "Free" (with an edge of 1 in rest) |
| bg | #1a1a1a | window, header, waiting line, card in Town; at 90 % (`#1a1a1ae6`) labels and the close button on a picture, and the plates under names in Town |
| card | #222222 | footer, open job, question, cards of This PC, a tile without a picture; a row or tile the mouse points at |
| up | #303030 | buttons, the edge of "Publish anyway" and "Stop now", switches, empty part of a bar, 1 px lines, edge of the close button on a picture; a row, tile or step that is selected or pressed |
| on | #404040 | button pointed at, chosen part of a switch, empty bar on a selected row, edge of the numbers at a graph, scroll thumb |
| rest | #5c5c5c | other programs, passed runs in the hourly graph |
| soft | #a3a3a3 | second-rank text and icons |
| ink | #ededed | text, line under a tab, focus ring, failed runs in the hourly graph |
| kit | #86b0c2 | only: progress, and the Studios' share (memory, processor, time) |
| need | #ff8a2a | only: the owner is needed. Text on it #1d0f02, pointed at #ff9c4a |
| sea | #16303c | behind the Town |
| shade | #000000 60 % | over the window while the question is open |

Lines of a graph and the column that is pointed at: white, 12 %. The Town's drawings keep their own colours (`town.rs`), except the Studios' blocks: kit.

## Type

Segoe UI Variable Display for 24, Segoe UI Variable Text for the rest; on the phone the system font. Error and printed text: Cascadia Mono.

| Size / line | Weight | Used for |
|---|---|---|
| 24 / 32 | 600 | head of a page, title of the open job and of the question |
| 14 / 20 | 400 | everything else |
| 14 / 20 | 600 | name of a game in the list, "Last finished", title of a tile and of a card, what needs the owner, the version in the question, Review, Publish |
| 12 / 16 | 400 | second line of a tile, title and time under a picture of the question, labels, text on a picture, graph, Town; mono text |
| 12 / 16 | 600 | names in Town |

One exception: the choice of game is 16 on the phone, or an iPhone zooms in. Numbers that change (times, counts, GB) use figures of equal width.

## Spacing, radii, icons

- Steps: 4, 8, 12, 16, 24. Text begins 24 from the window's edge (phone 16). The plate of a row reaches 12 further out.
- Radii: 8 plates (row, tile, step, card, well, picture, question), 6 buttons and switches, 4 chosen part of a switch and label on a picture, 0 bars and swatches, and the open job with its picture.
- Icons: 10 x 10, line 1.4, in the colour of the text: tick `1,5.5 4,8 9,2`, cross `1,1 9,9` and `9,1 1,9`, arrow `3,1 7,5 3,9`. Dot of need: 8 across. Swatch: 8 x 8.

## Parts used everywhere

| Part | Box | Rules |
|---|---|---|
| Button | h 32, padding 16 | bg up. "Pause queue" / "Resume" always as wide as the first |
| Switch | h 32 | 2 inside, parts h 28, padding 14; chosen part: on, ink; others soft, no fill |
| Choice of game | h 32 | padding left 12, right 32; arrow down 10 x 10, 12 from the right |
| Icon button | 32 x 32 | no fill, soft; pointed at: ink |
| Row | h 36, on a narrow page 52 | see List. Radius 8 |
| Bar | h 4 | one piece for each step, 2 apart, square ends; over 12 steps one piece. Filled to (step - 0.5) / steps. Who has ended has no bar. The gaps stay where they are, the filling runs under them |
| Well | padding 8 / 12 | facts: rows of 24, name 112 wide in soft, value fills and wraps. Mono text: all of it, at most 176 high, then it scrolls; after 20,000 characters "Cut here" |
| Label | h 16 | 16 above, 8 below, soft |
| Picture | 16 : 9 | fills its box, cut at the edges. Label: 6 from left and bottom, padding 2 / 6, 20 high. On a tile and in the open job a click on it opens the big picture |

## States

| State | Look |
|---|---|
| pointed at (mouse only) | row, tile, waiting line, card in Town: card. Button: on. Tab, switch part, icon: ink. Island: name underlined. Fox: 1.25 times as large |
| pressed | row, tile, waiting line: up. Button: 0.97 times as large. Tabs do not shrink |
| selected (its job is open) | row, tile: up; empty part of its bar: on. Fox: white ring on its roof, 2.3 units |
| focus by keyboard | ring 2, ink, 2 inside the box; Publish and Review: 2 outside; in Town around the drawing, 2 at every size |
| disabled | 40 % opacity, no clicks ("Stopping", first and last arrow in the footer, Publish while kit is silent) |

Colours change at once, never softly.

Keyboard: Tab reaches all that can be clicked, Enter and Space press it. Esc first takes back "Stop now", then closes. Where the open job takes the page's place (under 800 wide) the focus goes into it and back to its row; beside the list it stays in the list.

## Window (from 561 wide)

| Box | x, y, w, h | Rules |
|---|---|---|
| Header | 0, 0, W, 48 | tabs from x 12, padding 12, 8 apart; line under the chosen one 2 high, at y 42, as wide as its text. Tabs: Now, Roblox Player, Finished, This PC. Right edge W - 24, only in Now and Roblox Player, for each holds back its own new jobs: Pause queue, 12, switch List / Wall / Town (in "Now"; "Roblox Player" has List / Wall). No room for the Town: it goes. No room for the switch (under about 590 wide): it stands at the right of the title, and the soft line gets a line of its own, 20 high, below the title. "Pause queue" always keeps its place; where nobody could be paused it is disabled |
| Head | 24, 64, W - 48, 32 | title, 12, then one soft line on the same baseline, cut with an ellipsis; switches at the right |
| Page | 0, 112, W, to the footer | scrolls; the head stays. As soon as it is scrolled a line of 1 in up stands at its upper edge |
| Open job | at the right, 48 to the footer | 360 wide; in a larger window what a list leaves (W - 1180), beside Wall and Town 28 % of W. The page gets the rest. Under 800 wide it takes the page's place |
| Footer | 0, H - 56, W, 56 | only when something waits for the owner's answer, or kit does not answer. A job that keeps failing is no question: it stands at its job, in Town and in the head. Dot at 24, 12, title 600, 12, soft text (one line, cut; who wants to publish: "2 of its jobs still fail" or "None of its jobs fail", what the agent says only when no job has run), arrows with "1 of 2", 12, room for the widest orange button, right edge W - 24. A window up to 640 wide: title and soft text below each other, so that both can be read |

Heads: "12 running" + "412 runs today · 3 jobs still failing" (the jobs nobody has repaired, the same number as in Finished; the runs that failed are only in This PC). In Now the second half has an arrow and opens Finished, all games, Still failing: 28 high, plate 8 around it in up when pointed at; "24 jobs today" + "409 runs today · 1 still failing"; "9.6 GB free" + "22.4 of 32 GB used · 40 waiting for a free Studio". Finished counts the runs of what the filter shows; under "Still failing" it says "2 still failing" + "of 48 jobs today" instead. Under Processor only jobs that wait for the processor are named.

## List and Finished

- No row is wider than on a page of 1180, whatever the window; the switches of Finished end where its rows do.
- Plate x 12, w - 24, text at 24. Job (ink, all else soft), what it does, chat, time (72, right-aligned; what runs has a stopwatch, "0:43", "1:12", what waits or is free "4 min"), 16 between. What and how far belong together at the left, who and since when at the right: job 5.25 of 16 parts of what the time and the gaps leave but at most 284, chat 4 parts but at most 200, what it does the rest. Every column is one line, cut with an ellipsis.
- "What it does": bar min(35 % of the column, 120), 12, text. Ended: tick "Passed", or cross and the error, in the text's place, no bar; it keeps its own result until it is gone. Keeps failing: dot and "Same error 6 times". How it ended and that it keeps failing are in ink.
- Name of a game: 14 / 20, ink, 600; 16 above, 2 below (first: 0 above). 12 jobs in 4 games: 568 high, so that they and the waiting line fit into 1180 x 820, the size at which the window opens.
- Waiting line: 2 below the last row, line of 1 (as wide as the rows, in Wall as the page), then 3 + 36 + 3. It sticks to the lower edge while rows scroll under it. Always one line, text at 24, soft, 10 behind it an arrow: "40 waiting for a free Studio", or "47 waiting · 40 for a free Studio · 7 for memory". A click opens who waits like a job, beside the page: "40 waiting", soft "for a free Studio", 12, rows of 52 (job and time, "game · chat"), nothing to click. Several reasons: the soft line names them all with their numbers, and each group has a heading like a game's name, "For a free Studio", its number soft at the right. After 100 of one reason "and 12 more".
- Finished: the same row. Second column: tick and "Passed after 2 fails" in soft, or cross and error in ink; third "game · chat". At most 200 rows.
- Page narrower than 640 (small window, or beside the open job): every row h 52, two lines. Line 1: job, time at the right. Line 2: what it does or how it ended; at the right the bar, 64, or in Finished the game (at most 40 %). The chat is in the open job.
- Nothing runs: "Last finished" as the name of a game, below it at most five rows as in Finished, also in Wall. A click opens the job beside them.

## Wall

- Tiles without a gap between them; each has padding 8 / 12, so pictures are 24 apart. First picture at 24, 120.
- One order on every screen, the phone too: picture, 4, bar, 4, title (14 / 20, 600) and at the right the time (12 / 16, soft), then one line of 12 / 16: whose it is (soft) " · " what it does now or how it ended (passed, failed, same error in ink with their icon). Before an icon there is no " · ". Height = picture + 64.
- Whose: the game; in "Roblox Player" "Player 1 · Slime Shop". There, and where a picture is less than 240 wide, these are two lines, whose and below it what; all tiles are 16 higher.
- Picture less than 240 wide: a title has up to two lines, and when one tile needs two, all are 20 higher.
- Columns: 3 to 6, the fewest with which all fit into H - 112, less 56 for the footer and 45 for the waiting line. To fit, a picture gets lower than 16:9, down to 2.3 : 1, cut above and below. It stays at least 200 wide: more jobs scroll, and a page too narrow for three has two. The same beside the open job. 12 jobs at 1180 x 820: 4 columns, 3 rows, pictures 265 x 138. One job less does not change the number.
- A tile keeps its place while its job runs. A free place goes to a new job, else to the last tile. A new job waits (2.5 s at most) until who has just ended has left: there is never one tile more for that moment.
- A picture this run has taken has the label "This run", on the phone too. The others are of the run before and have none: they are most of a Wall, and a label on each would be noise. Pointed at, and in the open job, they say "Last run, 12:34 pm". The label fades in with its picture. A picture is never dimmed: a Wall of old ones would look switched off.
- No picture: field in card (pointed at: up), its words 16 from the left and 12 from below, 12 / 16, soft, at most three lines: "No picture yet", or the error if it keeps failing. A picture that still loads: field in well.
- Ended: no bar, its place stays.

## Studio and Roblox players in Now

- List and Wall of Now show the Roblox players, too: Studio's jobs first, then the players. As soon as one is open each kind has its name over it, ink, 600, as the name of a game: "Studio", 22 to its first tile, and 16 under its last one "Roblox Player". Without a player there is no name and nothing moves.
- The tiles of both kinds are alike and equally large; with a player there all have two lines below the title: "Player 1 · Portal 2" and what he does. In the List the two names stand before the game: "Studio · Portal 2", "Roblox Player · Portal 2".
- Last, under "PC games", the games from a shop (Steam, Epic Games, GOG, Xbox ...) that agents have open out of sight, as when a port is compared with its original: title the game, below it "Steam" and "Plays". In the List "PC games · Steam". Only what no screen shows, on a desktop of its own or beside the edge of the screen: what can be seen there is the owner's own and never appears here. Nothing to stop and no memory in the open one: it is its agent's.
- The head counts them all: "5 running". "Pause queue", who waits and "still failing" are kit's alone, as before. The Town has Studios only.
- An open player stays in Now, beside the page, as a job does. The switches, the link and the accounts are only in "Roblox Player".

## Roblox Player

The parts of Now, out of the other folder (`player.md`). It opens as Wall; each page keeps its own view, places and pause.

- Head: "5 players open" + "4 at work · 214 runs today · 2 jobs still failing", without an arrow: Finished has only kit's jobs. On the wall each player has a place of its own, "Player 10" after "Player 9", also while it is free; in the list the free ones come last. Paused: "Paused" + "5 players open · 4 still at work".
- Each player has a name: what the tool calls it, else "Player 1" by its place in the file. It stands before whose job it is: tile "Player 1 · Slime Shop"; list "Player 1 · Shop chat"; narrow row "Player 1 · Walks to the shop"; open job "Player 1 · Slime Shop · Shop chat".
- A free player: the empty picture field says "Open, nothing to do", below it only "Player 3" (soft) and since when; no second line, no bar, no "Stop this job". On the Wall always the last, in the List under "Free", the last heading. Who has just ended a job is not there twice.
- "Pause queue" holds back new jobs in the player only; its name for the screen reader says so. It works whenever the tool's folder is there, also with no player open; without the folder the page has neither views nor pause.
- Nobody is open: "No agent is playing", below it one soft sentence, then the link and the accounts. Now has the same kind of sentence on a day without any job.
- That its folder cannot be read is said only here. A title too long for one line has two, at every width.
- What the tool `live` has to turn stands on the line of the title, at the right, only where that is installed: "Multi-client" soft and "Off | On", 24, "New test players" and "Hidden | Window", 24, "Add account"; a name is 8 before its switch. Where the title with 280 has no room beside them they begin below it, 40 a line, in as many as they need. Soft beside the title, only what he has to know: "Close Roblox once, then it works", "2 test players run", or why it does not answer; too long for there it is a line of its own under the title. A switch turns at the click; a click that did not work turns it back, and the footer says why. While test players run the title is "Roblox Player", without the sentence. It is asked when the page opens and every 5 s while it can be seen.
- "New test players": how those open that start from then on; those that run stay as they are. An older `live` does not know it: then neither this switch nor a link nor "Join" and "Leave".
- "Test accounts", 12 below the link, only where `live` knows of accounts: a card with a head of 48 and one row for each account as in the List, with its columns: name, what it does, the last part of the folder that uses it, since when its game is open. The rows are 40 apart (narrow: 56), for a button is 32 high; text at 40, 4 free under the last. "Playing Slime Shop", "Open in Slime Shop, nothing to do", "In Slime Shop" (he sent it there), "Starts", "Free", "Signed out". At the right one button, all as wide as "Sign in": that for who is signed out, "Join" for who is free, pale until there is a link, "Leave" for who was sent; there neither folder nor time. While a sign-in window is open its row, or for a new account the head, says "Finish in the sign-in window, then close it" and has no button; "Add account" is pale then and cannot be pressed. No account yet: "For agents to play with, beside your own". What came of a sign-in is seen in its row; only what did not work is said, in the footer.
- "Link", once there is an account, is a card of its own right under the title, one row of 48: the name, 12, a field in well with an edge of 1 in up, 32 high, 12, "Paste". Empty it says soft "Paste a game or invite link here", and pressing it is pressing "Paste", which reads the clipboard; Ctrl+V does the same anywhere on this page. With a link: that in ink, without "https://www." and cut where its room ends, and in the field at its right a cross that removes it; then only "Paste" and Ctrl+V put another one there. Nothing is typed in it. One link for all, so several accounts go into the same server one after the other; the head of the accounts says "Paste a link above, then press Join" while there is none, and with one, while nobody is free, "None is free to join". Taken is one line of at most 500 characters that begins with http://, https:// or roblox://, or a number; else the footer says "First copy a game link or an invite link", the link before stays, and what was copied is not shown. The link is a kind of key: it stands in no file and is gone with the window.
- "Join" turns the row to "Joining" at once, "Leave" to "Leaving", without a button until `live` has answered, whatever it says of the account meanwhile. A refusal is said in the footer.
- Link and accounts scroll as one part. With nobody on the Wall it is the rest of the page. Under players it stands at the lower edge and gets at most two fifths of the page, for the pictures are what the page is for: ten accounts scroll in there, and so do the arrow keys while the focus is in it.

## Big picture

- A click on the picture of a tile or of the open job: the picture over the whole window, as large as fits, never cut, well beside it. The words below a tile's picture still open the job.
- Two things on it: the label, "Player 1 · Slime Shop" (its title; for a player his name first), behind it "Last run, 2:05 pm" where it is of an older run; and the close button, 16 from top and right. A click anywhere, that button or Esc closes it.
- It is live, see "Film". For a player it goes on with his next job. Between two jobs, and when a job has ended, the last picture stays and the label ends with "Ended".
- A picture smaller than the window is made larger: a film has the size of the player's own window, a still one of it is only 960 wide.

## Film

- A Roblox player is seen as it moves from its first picture on, wherever its picture is: tile, open job, big picture. Label "Live" (big: behind the title). At most 15 pictures a second, big 30, for a look costs the player something, too. Under a big picture the tiles rest.
- Only while it can be seen: 3 s after the window is covered, minimised, closed or on another page it ends by itself.
- Never while it starts (a sign-in could be seen) and never while its job measures frames. Then, and when a player hangs, the picture stands still and the label is that of a still one.
- A game from a shop beside the edge of the screen is filmed in the same way. It has no still pictures: until the first one comes its field is well with "No picture yet", and once it is closed the big picture closes, too. The moment a part of it is on the screen nobody films it any more.
- One on a desktop of its own is not filmed: what draws through Vulkan, as Portal 2 does there, never gets into its window, and Windows hands out old memory instead, with what stood on the screen before. It shows the picture its agent puts down (`player.md`), a new one about every second, without a label, for that would blink; without one "No picture yet".
- Studio's jobs have no window that could be filmed: their pictures are those that the jobs take.

## Open job (text at 24, 24 free at the right)

1. Picture over the whole width, 16:9, at most `W of the job / 1440` of H and never more than half (360 x 200 at 1180 x 820), a third where the job takes the page's place. No radius, label "Last run, 12:34 pm" (it has ended without a picture: "Earlier run, …"). Close button 32 x 32, 16 from top and right, on bg 90 % with an edge of 1 in up.
2. 16, title (at most 3 lines, 32 free at the right when no picture is above), "game · chat" (one line).
3. Label "Step 4 of 5", at its right "0:43 · 0.7 GB memory", then steps, 28 each: icon 10, 8, text. Done: tick, soft. Now: arrow, ink, plate up, 12 wider at both sides. To come: no icon, soft. Before the steps are read their rows are there, empty. Over nine steps: only the seven around the one it is at, "21 done" with a tick above them, "20 more" below.
   Failed, and its answer says where: the same list, cross at that step, label "Step 3 of 5". It does not say: no steps.
4. It has ended: the same quiet line in the same place, "Step 3 of 5" or "Passed at 6:48 am", at its right "Took 1:12 · 7 runs today". No box. Then label "Printed" and mono well.
5. Foot: 12, button over the full width (200 wide where the job covers the page and is wider than 480), 16. "Stop this job" becomes, from above: "Its work so far is lost." (soft), "Stop now", "Keep running" where "Stop this job" was; 8 between. "Keep running" in up, "Stop now" only an edge of 1 in up (pointed at: filled).

It failed, or keeps failing: title, label "Failed 7 times, 2:00 pm to 3:12 pm", mono well with the error, 16, picture, then 3 to 5.

## This PC

- Cards: x 24, w - 48, padding 16, 12 between. Title row 20 high, 16 below it. The heights below are the least; where the page is higher, the cards grow down to 24 above its end: 60 % for card 1, 40 % for those below it. Before the first run of the day only card 1 grows.
- Window from 1600 wide and at most 920 high: card 1 at the left over the full height, all others in a column at its right, 32 % of the width. Any other window: below each other, over the full height.
- Card 1 (300 high), "Memory today" / "Processor today": the graph, 24 for the hours below it. Scale at the left, 48 wide; lines at 0, half, all, from 320 high at each quarter. They lie over the areas. Areas from the ground line: all programs in rest, the Studios in front in kit, each a line of 2 over a quiet area of 35 % on card. One point for each five minutes, in its middle, joined by straight lines. At its beginning a line goes on, just as steep, for the half step to the edge. Who is still measured ends at "now". 16 behind it, at the height of the middle of its area, each has a swatch, its name (12 / 16, ink) and below that its number now (soft); on a card under 480 wide both stand in one row over the graph. Nothing is said twice: what is free is the title of the page. More than ten minutes unmeasured: a gap. Not ten minutes measured yet: the lines stand, with one sentence. Memory that stays free: dashed line 4 / 4, ink, with its key at the right of the title.
- Cards 2 and 3 side by side from 652 inside, else below each other. Both graphs begin at the same hour, the first that was measured or had a run; its name stands at the left edge, "now" at the right. Runs an hour: the hours share the whole width, columns 3/4 of their share, at most 96 wide; 96 high on a line at 104; lines at round numbers, up to three above 0, from 160 high up to five, the last one not under the highest column; passed in rest, failed on top in ink, to the same scale, at least 1 high. The hour that still runs is called "now", as in the graph above. Studio time: rows of 32 to 64, name 112, 12, bar 4 high, 12, time 88; from 56 on the bar has a line of its own, 8 below the name. A bar is the game's share of all Studio time. At the right of its title "1 h 28 min in all", with "top 5 · " before it when not every game is shown (more than five only beside card 1).
- Last, only in the Windows app: one row of 48, "iPhone", how it stands, and "Set up", once it is on "Manage", which opens its dialog. At 1180 x 820 all of it fits without scrolling.
- Pointing at a graph: its column turns lighter and the numbers stand beside it, at once: bg, edge of 1 in on, radius 8, padding 8 / 12; the time 600, then rows of 20 with swatch, name (soft), number (ink, right). 8 from the column, at its left where the right has no room, as high as the mouse and never outside the graph. On the phone the numbers stand above the graph in the place of the key: a tap, until the next tap elsewhere.

### Your iPhone (the dialog)

As wide as the question. Title, one sentence that says the next step, well with the address; before there is one an example of it, soft. Its buttons are plain: "Paste address"; "Switch on", until then disabled, with "Needs the address first" at its left; switched on, "New code". Off and on are equally high. The address changes only while it is off.

## Town

A real 3D world, drawn by Direct3D (`world.rs`, `world.hlsl`); names and cards are flat and lie over it. `town.rs` puts everything there, `camera.rs` looks at it. A unit: a house is 1.6 wide.

- Mouse: drag moves the ground under the pointer, a drag with the right or middle button (or with Shift) turns and tilts, the wheel comes nearer to what is pointed at. Under 4 px of way it is a click. A click on an island flies there; on its name: Now, List, at that game; nothing runs there: Finished, that game.
- Keys: W A S D or the arrows move, Q and E turn, + and - come nearer and go away, Home shows everything. They work while they are held.
- The camera: first from a corner (45 degrees round, 34 up) with everything in the picture, islands and names, and it keeps everything in while the town changes. As soon as he moves it, it is his: nothing moves it but him, until "Whole town" (lower right) or Home. Never under 9 degrees or over 86 and never lower than most roofs, never nearer than 16 units, never so far that the town is lost. Let go, it glides on and rests within a second, inside the same limits. Before he has done any of it the same corner says "Drag to move, right-drag to turn, scroll to zoom".
- The PC lies in the middle, 0.7 times as large as the rest, the raft before it. A new game takes the free place nearest to it, 7 units of water from every other, and keeps it. Large ones first.
- A plot is one to-do; above 40 of them on one island a plot stands for several, on every island for as many. A game without to-dos: 4 plots.
- Light: one sun from the left behind him with real shadows, no glare. The water is still where nothing runs, also when a question or a cloud is there: then nothing is drawn. While jobs run it moves, 30 pictures a second; 60 while the camera moves.
- Words are 12 / 16 px, in a window from 1.4 times the usual size on 14 / 20, on a plate (bg, 90 %, radius 6, padding 4 and 8). The name stands under its island, else on the front of its own ground: where it covers the least, and it stays there until another place is much better. Under 675 x 482: only names, no second line, no card.
- Island: name, below it "23 of 37 to-dos · 3 running"; no dot, the boat or the cloud says it. It is hit where it is drawn, not in the box around it. Boat: in open water at the end of a pier 3 units long, its flag out to sea, "Publish?" in need under it. Raft: "40 waiting", opens who waits beside the Town. PC: blocks for 1/32 of the memory, the Studios' in kit; chimneys for the processor; "22 of 32 GB · 42% busy".
- Fox: 1.45 units high, at least 22 px at any distance, looks at him. The first of an island builds the next house, the others are on the highest roofs; each stays there while its job runs, and the windows below it are lit. The house it builds is as high as the job is far. Ended: a tick or a cross at its head for as long as the row stays in the list. Each takes clicks in a square of at least 24 px. Pointed at: its job's name over it, when it has no card.
- Cards: up to 5, and one more for each of what keeps failing (3 at most). They lie on the water near their fox, at most a quarter of a card over land; without such a place there is none, and none while he looks from far away. First the open job, then what keeps failing (dot and "Same error 6 times"), the most errors first. Then the newest picture of each game, then more pictures. A seventh of the room wide (150 to 300), bg, radius 8, frame of 4, picture 16 : 9 with radius 5, below it the job's name in one line or two; a picture that is not of this run says so below that, soft: "Last run, 5:47 am". What keeps failing never shows a picture of an earlier run. While the camera moves a card stays at its fox's side and no other one comes.
- The line of a card: 1.5 wide, to the fox of that job; what keeps failing hangs at the cloud, also while it tries again. Lines lie under names and cards.

## Question

- 496 wide, in the middle, card, radius 8, padding 24 at the sides. 488 high when each fact and each name takes one line. It never changes its height or place while it is open.
- 16, title, soft sentence, 16, tests (always 60 high), 12, well with facts, 16, three pictures 141 x 78 with their time as a label, 12 apart, 4, below each its title (12 / 16, ink, at most two lines), 24, buttons, 24.
- Facts: Version (600), Last published, Place, Asked by ("Shop chat"), Agent said ("4 min ago: …", soft: a claim from when it asked). It said nothing: the time stands behind the chat.
- Tests: tick "None of its jobs fail"; while some of them run no tick, but "5 still running, none fail so far" (the footer: "Its jobs pass so far"); or cross and "7 of its jobs still fail", an arrow behind it (every job of this folder whose last run today failed), below it as many whole names as fit and "and 4 more": a plate, a click shows all of them (Finished, that game, Still failing); then one soft line, at the same x. kit silent or its folder unreadable: no icon, "No answer from kit, these results may be old", Publish disabled. Pictures are chosen when it opens; their fields are there first.
- Buttons at the right, 8 apart: "Don't publish" (up), "Publish" (need, always 136 wide). While a job still fails: "Publish anyway", only an edge of 1 in up. A refusal stands at their left, 12 / 16.
- Under 512 high the text scrolls and the buttons stay.
- While it is open "Review" in the footer is up, not need: one orange button at a time.

## Phone (up to 560 wide; iPhone 393 x 852, safe areas `t` above, `b` below)

Sizes here: names, buttons and steps 16 / 22, what stands second 14 / 20, labels 13 / 18, tabs 11 / 14; heads 24, titles of a sheet 22 / 28.

| Box | x, y, w, h | Rules |
|---|---|---|
| Head | 16, t + 8, W - 32 | title 36 high, Pause queue at its right (only in Now and Player: elsewhere nothing runs), below it the soft line over the full width: "40 waiting · 412 runs today · 3 jobs still failing", the last one a button as in the window. Nothing of it is cut, a long one takes a second line; then 12 lower one row of its own for switches, over the full width. The title with its button stays, the soft line and the switches scroll away under it, and the line of the scroll goes over the full width. Nothing at work: no switch List / Wall |
| Page | text at 16, plates at 4 | rows 56, two lines, as in a narrow page: name and time; what it does and its bar, or how it ended and its game. Names of games 16 / 22, 600, 16 above. The last row of Now, List and Wall, is who waits: 44 high, soft, one line, its words where the titles begin, a small arrow behind them; it scrolls with the page. The end of every page stands 24 above the bar |
| Wall | two columns, pictures at 16, 12 apart | picture, 4, bar, 4, title (up to two lines) and at the right the time (13 / 20, soft), below it whose it is, and below that what it does (13 / 20, a line each). A row is as tall as its tallest tile. No picture: the same tile, its field in card says "No picture yet", or the error if it keeps failing |
| Player | the same wall (first choice) or list | "Player 1 · Slime Shop" where Now has the game; in the list "Player 1 · Walks to the shop" as second line. Free ones last, in the same tile: the empty field says "Open, nothing to do", below it "Player 3" and since when, no title, no bar, no click |
| This PC | cards below each other | names and numbers of both areas in one row over the graph. The graph ends with "now" at its right edge. Its hours are the PC's own, asked for at every start, so only what the PC did not measure is a gap |
| Footer | 0, above the tabs, W, 64 | two lines of 14 / 20, each cut: "Publish Slime Shop?" (600) and "2 of its jobs still fail" or "None of its jobs fail" (soft; what the agent says only when no job has run); for a job its title and "Same error 6 times". Arrows 44 x 44, 8 apart, their icons 10 from the outer edges, "1 of 3" (13) between those; 8; button at least 76 wide, its room is kept: the arrows never move |
| Tabs | 0, H - b - 50, W, 50 + b | Now, Player, Finished, This PC: icon 24, line 1.6, its name below; chosen: ink. A tap on the chosen one goes to the top |
| Open job, question | a sheet: 0, on the lower edge, W, as high as what it says, at most H - t - 8 | card, radius 12 above, grip 36 x 5 at 6, shade behind it. What scrolls ends above the iPhone's own bar, at a line of 1 in up while there is more below. x: a circle of 32, 16 from top and right; that, the shade and a pull down are the ways out. Foot 48 high, b + 12 above the edge. Job: "Stop this job"; asked: note, "Stop now" (only an edge of 1 in up, filled under the finger), "Keep running" (up). A player's job: "Player 1 · game · chat" below the title |
| Who waits | a sheet like the open job | "40 waiting", below it soft "for a free Studio"; both stay, the rows scroll: title, "game · chat", how long. Several reasons: the soft line names them all, and each group has a heading like a game's name, its number soft at the right |
| Question | the same sheet | title, sentence; 16, our own result (cross, "7 of its jobs still fail" and the names that fit, a tap shows all; or tick), its soft line at the same x; 16, facts, "Agent said" last; 12, pictures, the time as a label on them, below only the title. "Don't publish" up, "Publish anyway" only an edge, "Publish" need |
| Code page, before the login | in the middle | fox 64, "Enter the code", field, "Sign in", one soft sentence that says where the PC shows the code. The sixth digit sends it |

Buttons, switches and choices are 36 high and take a finger within 44, those at the foot of a sheet 48. No Town. Nothing is only there for a mouse. Two fingers zoom, two taps do not.

## Movement

Only position, size and opacity move. "Less movement" in the system: nothing moves. While something moves each picture of the display gets its own, at rest nothing is drawn.

- "spring", for places and sizes: critically damped, stiffness 6.64 / ms, so it never swings over; 95 % of the way after 140 ms, 99 % after 200. Sent elsewhere on its way it goes on from where it stands and as fast as it is.
- "fade", for opacity: cubic-bezier(.2, .8, .2, 1), most of it at once. "ease": cubic-bezier(.25, .1, .25, 1). On the phone "out" is the curve of "fade".
- The first picture after a click already shows the first step (16 ms). What is on its way out takes no clicks. A click hits what is seen, there where it is just now.

| What | From | To | ms | Curve |
|---|---|---|---|---|
| page changes, its rows get another form, or Finished another game or "Still failing" | 8 lower, opacity .3 | in place | 200, opacity 140 | spring, fade |
| chosen tab, chosen part of a switch | old place and width | new | 200 | spring |
| row, name, waiting line that gets another place | old place | new | 200 | spring |
| new row or tile | opacity 0, 8 higher: it moves the way the others make room | in place | 200 | spring, ease |
| open job comes / goes | outside at the right | in place / back | 200 | spring; the page gets narrower or wider with it, in one movement. Below 800 it comes over the page |
| tile, when the open job comes or goes | old place and size, when it keeps its column and row, and always the opened one, over the others | new | 200 | spring |
| tile that gets another column or row | 8 higher, opacity .3 | in place | 200, opacity 140 | spring, fade |
| another job in the open job's place | opacity .3 | 1 | 140 | fade |
| opened job or tile that is not all in sight | | the page scrolls to it | 200 | spring |
| from Town to a game | | the list begins there, nothing scrolls | 0 | |
| ended row or tile | stays 2300 as it is | opacity 0 | 200 | ease |
| gap after it | from 2500 on: the others glide | closed | 200 | spring |
| job that was stopped or lost | as it is | opacity 0 | 110 | fade; the others close the gap meanwhile |
| filling of a bar, shares of memory and processor | old share | new | 200 | spring |
| tick or cross of who ended | 0.3 times as large | 1 | 200 | spring |
| wheel, keys that scroll | | 100 for a notch | 200 | spring; turned round it goes back from what is seen. A touchpad: at once |
| pointed at comes / goes; selected or held | | | 80 / 120; at once | fade |
| camera flies to an island, or back to everything | where it is | there | about 500 | spring without overshoot; the mouse takes over at any moment |
| name or card in Town gets a better place | old place | new | 200 | spring |
| fox, its scaffold and crane, cloud, boat, card, island come | fox and cloud small, scaffold on the ground, boat out at sea, card with opacity 0, island under water | in place | 200 | spring |
| fox goes; card goes | in place | small; opacity 0 | 200 | spring |
| job takes its next step | | its fox hops once (0.4 units), house and hook go on | 200 | spring |
| to-do is done: its house | 15 % high | whole | 200 | spring |
| chimneys of the PC | old height | new | 200 | spring |
| picture that was not read before arrives | opacity 0, over the last one | 1 | 140 | ease-out |
| big picture comes / goes | opacity 0 | in place / back | 140 / 110 | fade |
| question comes / goes | 8 lower, opacity 0 (the shade only opacity) | in place / back | 140 / 110 | fade |
| list of games comes / goes | 8 higher, opacity 0 | in place / back | 140 / 110 | fade |
| "Stop this job" asks / is taken back | opacity 0 | 1 / 0 | 140 | fade; the last button stays where it is |
| footer comes / goes | below the edge | in place / back | 200 | spring; the page makes room with it |
| another line in the footer | opacity .3 | 1 | 140 | fade; the arrows stay where they are |
| button pressed | 1 | 0.97 | 100 | ease |
| phone: a sheet comes | below the edge, no shade | in place | 220 | out |
| phone: it goes | in place, or where the finger left it | below the edge | 220 | ease-in, after a pull ease-out |
| phone: a sheet gets another height | old upper edge | new | 220 | out |
| phone: a sheet is pulled | follows the finger, the shade gets lighter. Let go after a third of its height or with a swing: it goes, else it springs back | | | |
