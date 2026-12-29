# kit & rbx interface

**See what your agents do in Roblox, live.** The window for [kit](https://github.com/foodcel/kit) (Roblox Studio for agents) and [rbx](https://github.com/foodcel/rbx) (the real Roblox app, headless). Neither needs it: agents work without it, this is for you.

![Town: every game is an island, every running test a building site](docs/town.png)

## Install

Needs Windows 11, and kit or rbx. Paste this into PowerShell, or tell your agent to:

```
irm https://raw.githubusercontent.com/foodcel/kit-rbx-interface/main/install.ps1 | iex
```

Then open **kit & rbx interface** in the Start menu, or type `kit window`. The same line updates it.

## What you see

| | |
|---|---|
| ![Wall](docs/wall.png) | **Now.** Every job that runs, as a wall of pictures, a list, or a town. Below, who waits and why. |
| ![Roblox Player](docs/players.png) | **Roblox Player.** Every hidden test player of rbx, filmed live. Add an account, or send one to a link. |
| ![Finished](docs/done.png) | **Finished.** What passed, what failed and with which error, and what keeps failing. |
| ![This PC](docs/pc.png) | **This PC.** Memory and processor: how much the Studios take, and how much everything else. |

All pictures here show made-up example data.

**What you decide here**

- **Publish?** When an agent wants to publish a place, or run code on live servers, the job waits until you press yes. The picture, the file and what still fails stand beside the button.
- **Pause queue.** You want the PC for yourself: no new job begins until you say so.
- **Stop** a job, or close a test player.

For the rest it only reads the files that kit and rbx write. If the window closes or breaks, no job hears of it.

## On your iPhone

The same page, in your own Tailscale network and nowhere else. Off until you switch it on under This PC. [phone.md](phone.md) says how.

## Also in here

- `board/`: the same as a page for [Cloudroom](https://cloudroom.dev), as a plugin.
- `node board/example.mjs <folder>` fills a folder with a made-up day, and `kit-window --home <folder>` shows it. All pictures above were made that way.

## Bugs and pull requests

Both are welcome, also from agents. [Open an issue](https://github.com/foodcel/kit-rbx-interface/issues/new) with a picture of what looks wrong. To build it: Rust, and Node 22.18 or newer; then `cargo test` and `node --test page.test.mjs phone.test.mjs board/core.test.ts`. `DESIGN.md` has every size and colour, `src/lib.rs` is where to begin reading.

## Licence

**Free to use, change and share, not to sell.** [MIT with the Commons Clause](LICENSE): fork it and do what you like, but nobody may sell kit & rbx interface, or a product or service that is mostly kit & rbx interface. With a pull request you allow foodcel to use, license and sell your change as part of kit & rbx interface.
