<h1 align="center">OBS Streamelements Plugin - Chat, Alerts and Ticker Overlays on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-f59e0b?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>OBS StreamElements integration, live chat overlay, donation ticker, stream alerts, Windows streaming plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="OBS Streamelements Plugin on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Download and Install</h2>

<p align="center">
  <a href="https://snow-east.github.io/obs-streamelements-plugin/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A part time variety streamer who has run a small channel for about three years and switched to OBS Streamelements Plugin roughly eight months ago to keep chat, alerts and tips on screen without juggling browser sources.

## Opening question

> Q: What does a normal streaming night look like with the plugin?
​
The user sets up one scene collection and lets the plugin drive everything from there. Chat sits in its own dock, alerts fire through the connected StreamElements account, and the ticker scrolls under the webcam frame. No browser source URLs to paste, no separate window to keep alive. It just runs inside OBS Studio.

## On the workflow

> Q: How do you start a session?

Before going live, the user opens the StreamElements dock, checks that the account token is still valid, and confirms the chat panel is receiving messages. Then it is a matter of loading the saved scene collection, verifying each overlay source is visible in the preview, and hitting start streaming. The token check catches most problems early.

> Q: What are you doing mid stream?

Mid session, the chat dock stays open on the second monitor and the user reads it between matches. Alerts appear in the overlay source without touching anything. When a raid lands, the ticker source is already queued to show the incoming message. Mostly the user just watches the Sources list and toggles visibility on the fly.

> Q: How do you wrap up?
​
At the end of the night the user hits stop streaming, then scrolls the stream session log in the plugin dock to see how many alerts fired and whether any donations failed. The session totals get copied into a spreadsheet before closing OBS Studio. Chat history stays in the dock until OBS Studio restarts.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Browser sources | Overrated once the plugin works |
| Alert sounds | Best kept at defaults |
| Ticker speed | Slower than you think |
| Chat font size | Worth fixing on day one |
| Donation goals | Skip until you stream regularly |

## Closing question

> Q: What would you tell someone starting with OBS Streamelements Plugin today?

Adopt one habit from the start: keep a single scene collection dedicated to the plugin and back it up before every stream. The user also recommends leaving alert sounds and durations at their defaults until the channel actually grows, because customising them early just adds noise to debug when something breaks.

## Notes
​
StreamElements and OBS Studio are trademarks of their respective owners. OBS Streamelements Plugin is an independent integration and is not affiliated with or endorsed by either project. Behaviour of individual overlays depends on the connected StreamElements account.

<!-- m:db103ce28d -->

