# kit & rbx interface on the iPhone

The PC serves the page itself. The iPhone reaches it through Tailscale, at home and away; nobody else can.

1. **PC:** install Tailscale (tailscale.com/download) and sign in. It is free for private use.
2. **iPhone:** install the app "Tailscale", sign in with the same account, allow the VPN profile. iOS 17.4 or later.
3. **PC:** in the Tailscale admin page, under DNS, switch on MagicDNS and HTTPS Certificates. The PC's name is then in a public list of certificates.
4. **PC:** in a terminal: `tailscale serve --bg --https=8443 4190`. It prints the address, like `https://pc.name.ts.net:8443`. A door of its own: what already stands behind the plain address (`tailscale serve status` says it) stays as it is.
5. **kit & rbx interface:** switch the phone on, with that address and the port 4190.
6. **iPhone:** open the address in Safari. The PC shows a code of six digits for 3 minutes: type it in.
7. **iPhone:** Share, then "Add to Home Screen". Open "Kit" from there and sign in once more with a new code: the app keeps a login of its own.
8. The entry of Safari can now go: throw it out in kit & rbx interface.

- **Lost the iPhone?** Throw it out in kit & rbx interface: it is out at once. Until then, whoever unlocks it can publish.
- **"No answer from the PC":** it is off, asleep, or Tailscale is off on one of the two. It comes back by itself.
- **Signed out by itself:** after 180 days without use, or when iOS needed the space. A new code helps.
- **Never** use `tailscale funnel`: it opens the door to the whole internet. (kit & rbx interface refuses such guests.)
- Put nothing else on this address (`serve --set-path`): it could press Publish in your name. Another program on the same PC name and another port gets the login's cookie too: only your own.
- To end it: switch the phone off in kit & rbx interface, then `tailscale serve --https=8443 off`. Not `tailscale serve reset`: that ends every `serve` and `funnel` of this PC.
