# The Roblox Player tab: what the tool behind it writes

The tab shows every Roblox Player that agents have open and what they do in it. It opens, starts and installs nothing: it
reads a folder. The tool that opens the players is `rbx` (foodcel/rbx, `src/wall.rs`): it writes this folder as long as hidden
players are open.

- Folder: `KIT_PLAYER_HOME`, else `%LOCALAPPDATA%\kit-player`.
- The files are kit's own, name for name: `now.json` (new every second), `line/`, `jobs/<n>/`, `days/<day>.jsonl`, `pause`.
- `now.json`, `studios`: one entry for each open player, however many: `pid`, `state` (`plays` with `job`, `part` and
  `since`; `empty` when it is open and free, `since` when), `gb`, `cpu`. Optional `name`: what the tool calls that player, "Player 3".
  Never the name of a Roblox account.
- A picture that a job takes lies in `jobs/<n>/`, as with kit. The newest one is what the tab shows.
  `rbx` writes a new one every 2 seconds, `a.jpg` and `b.jpg` in turns: the window lays the newest over the one before.
- While someone looks, the window films the player itself (`film.rs`): on a desktop `live-…` it looks for the window of class `WINDOWSCLIENT`
  whose program is `pid`, from its first picture on, also while `state` is `starts`: a game without the agent's helper, as a public one, never gets further. `still`: true while a job measures: then nobody looks. An `rbx` without that
  field takes no pictures meanwhile, so the film ends when the newest one is 6 s old. Who `plays` with `still` false is filmed without any picture, too.
- `watch`: the one file that the window writes besides `pause`: the `pid` of the player that fills the whole window, new each second. `rbx` slows
  a player down between two jobs, to about 3 pictures a second; not this one, as long as the file is younger than 3 s.
- The tab Now shows the same players under "Roblox Player", below kit's own jobs. Below them, under "PC games", the games from a shop that
  agents have open: no tool writes those down, the window finds them itself (`hidden` in film.rs). One beside the edge of the screen it films.
  One on a desktop of its own it cannot: there the picture comes from whoever opened it, `%LOCALAPPDATA%\kit-games\<number of the
  program>.jpg` (`kit-games` lies beside the player's folder, wherever that is), about once a second, written under another name and then renamed, deleted when the game ends.
- Its jobs count from 1, as kit's do: the window gives them a range of their own (`number` in data.rs), so job 7 here and
  job 7 there never mix.
- `part` and the lines `--@` of `job.luau` are read as with kit; what is no word of kit's is shown as it stands ("walks to
  the shop").
- Pause: the file `pause`. Stop: the program that `now.json` names in `exe`, called as `stop j<n>` with `KIT_HOME` set to this folder.
- It asks nothing: a publish goes through kit alone.
